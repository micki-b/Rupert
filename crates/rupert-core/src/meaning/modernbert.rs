//! The ModernBERT encoder, for the meaning model (#114).
//!
//! Adapted from `candle-transformers` 0.11.1 (`models/modernbert.rs`,
//! MIT OR Apache-2.0, © the Candle authors), keeping only the encoder.
//! Changes: the feed-forward activation follows the model's config (the
//! Granite embedding model uses SiLU, candle's copy always GELU); weight
//! names without the `model.` prefix, as embedding models save them; the
//! large vocabulary table stays in bfloat16 (as stored), halving the
//! memory it takes, and the rest runs in `f32`.

use std::sync::Arc;

use candle_core::{D, DType, Device, Module, Result, Tensor};
use candle_nn::{
    Embedding, LayerNorm, Linear, VarBuilder, embedding, layer_norm_no_bias, linear_no_bias,
    ops::softmax,
};
use serde::Deserialize;

// MARK: - Config

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub vocab_size: usize,
    pub hidden_size: usize,
    pub num_hidden_layers: usize,
    pub num_attention_heads: usize,
    pub intermediate_size: usize,
    pub max_position_embeddings: usize,
    pub layer_norm_eps: f64,
    pub global_attn_every_n_layers: usize,
    pub global_rope_theta: f64,
    pub local_attention: usize,
    pub local_rope_theta: f64,
    #[serde(default)]
    pub hidden_activation: String,
    pub cls_token_id: u32,
    pub sep_token_id: u32,
}

// MARK: - Rotary position embedding

struct Rotary {
    sin: Tensor,
    cos: Tensor,
}

impl Rotary {
    fn new(config: &Config, theta: f64, dev: &Device) -> Result<Self> {
        let dim = config.hidden_size / config.num_attention_heads;
        let inv_freq: Vec<f32> = (0..dim)
            .step_by(2)
            .map(|i| 1f32 / theta.powf(i as f64 / dim as f64) as f32)
            .collect();
        let n = inv_freq.len();
        let inv_freq = Tensor::from_vec(inv_freq, (1, n), dev)?;
        let len = config.max_position_embeddings;
        let t = Tensor::arange(0u32, len as u32, dev)?
            .to_dtype(DType::F32)?
            .reshape((len, 1))?;
        let freqs = t.matmul(&inv_freq)?;
        Ok(Self {
            sin: freqs.sin()?,
            cos: freqs.cos()?,
        })
    }

    fn apply(&self, q: &Tensor, k: &Tensor) -> Result<(Tensor, Tensor)> {
        let seq = q.dim(2)?;
        let (cos, sin) = (self.cos.narrow(0, 0, seq)?, self.sin.narrow(0, 0, seq)?);
        Ok((
            candle_nn::rotary_emb::rope(&q.contiguous()?, &cos, &sin)?,
            candle_nn::rotary_emb::rope(&k.contiguous()?, &cos, &sin)?,
        ))
    }
}

// MARK: - Layers

struct Attention {
    qkv: Linear,
    proj: Linear,
    heads: usize,
    head_size: usize,
    rotary: Arc<Rotary>,
}

impl Attention {
    fn load(vb: VarBuilder, config: &Config, rotary: Arc<Rotary>) -> Result<Self> {
        let h = config.hidden_size;
        Ok(Self {
            qkv: linear_no_bias(h, h * 3, vb.pp("Wqkv"))?,
            proj: linear_no_bias(h, h, vb.pp("Wo"))?,
            heads: config.num_attention_heads,
            head_size: h / config.num_attention_heads,
            rotary,
        })
    }

    fn forward(&self, xs: &Tensor, mask: &Tensor) -> Result<Tensor> {
        let (b, seq, d) = xs.dims3()?;
        let qkv = xs
            .apply(&self.qkv)?
            .reshape((b, seq, 3, self.heads, self.head_size))?
            .permute((2, 0, 3, 1, 4))?;
        let (q, k) = self.rotary.apply(&qkv.get(0)?, &qkv.get(1)?)?;
        let v = qkv.get(2)?;
        let q = (q * (self.head_size as f64).powf(-0.5))?;
        let att = q.matmul(&k.transpose(D::Minus2, D::Minus1)?)?;
        let att = softmax(&att.broadcast_add(mask)?, D::Minus1)?;
        att.matmul(&v.contiguous()?)?
            .transpose(1, 2)?
            .reshape((b, seq, d))?
            .apply(&self.proj)
    }
}

struct Mlp {
    wi: Linear,
    wo: Linear,
    silu: bool,
}

impl Mlp {
    fn load(vb: VarBuilder, config: &Config) -> Result<Self> {
        let (h, i) = (config.hidden_size, config.intermediate_size);
        Ok(Self {
            wi: linear_no_bias(h, i * 2, vb.pp("Wi"))?,
            wo: linear_no_bias(i, h, vb.pp("Wo"))?,
            silu: config.hidden_activation == "silu",
        })
    }
}

impl Module for Mlp {
    fn forward(&self, xs: &Tensor) -> Result<Tensor> {
        let xs = xs.apply(&self.wi)?.chunk(2, D::Minus1)?;
        let act = if self.silu {
            xs[0].silu()?
        } else {
            xs[0].gelu_erf()?
        };
        (act * &xs[1])?.apply(&self.wo)
    }
}

struct Layer {
    attn: Attention,
    mlp: Mlp,
    /// The first layer has none.
    attn_norm: Option<LayerNorm>,
    mlp_norm: LayerNorm,
    local: bool,
}

impl Layer {
    fn forward(&self, xs: &Tensor, global: &Tensor, local: &Tensor) -> Result<Tensor> {
        let normed = match &self.attn_norm {
            Some(n) => xs.apply(n)?,
            None => xs.clone(),
        };
        let mask = if self.local {
            &global.broadcast_add(local)?
        } else {
            global
        };
        let xs = (self.attn.forward(&normed, mask)? + xs)?;
        let mlp = xs.apply(&self.mlp_norm)?.apply(&self.mlp)?;
        xs + mlp
    }
}

// MARK: - The encoder

pub struct ModernBert {
    tokens: Embedding,
    norm: LayerNorm,
    layers: Vec<Layer>,
    final_norm: LayerNorm,
    local_window: usize,
}

impl ModernBert {
    pub fn load(vb: VarBuilder, config: &Config) -> Result<Self> {
        let (h, eps) = (config.hidden_size, config.layer_norm_eps);
        let dev = vb.device().clone();
        let global = Arc::new(Rotary::new(config, config.global_rope_theta, &dev)?);
        let local = Arc::new(Rotary::new(config, config.local_rope_theta, &dev)?);
        let layers = (0..config.num_hidden_layers)
            .map(|i| {
                let vb = vb.pp(format!("layers.{i}"));
                let is_local = i % config.global_attn_every_n_layers != 0;
                let rotary = if is_local { &local } else { &global };
                Ok(Layer {
                    attn: Attention::load(vb.pp("attn"), config, rotary.clone())?,
                    mlp: Mlp::load(vb.pp("mlp"), config)?,
                    attn_norm: layer_norm_no_bias(h, eps, vb.pp("attn_norm")).ok(),
                    mlp_norm: layer_norm_no_bias(h, eps, vb.pp("mlp_norm"))?,
                    local: is_local,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            tokens: embedding(
                config.vocab_size,
                h,
                vb.clone()
                    .set_dtype(DType::BF16)
                    .pp("embeddings.tok_embeddings"),
            )?,
            norm: layer_norm_no_bias(h, eps, vb.pp("embeddings.norm"))?,
            layers,
            final_norm: layer_norm_no_bias(h, eps, vb.pp("final_norm"))?,
            local_window: config.local_attention / 2,
        })
    }

    /// Hidden states of one unpadded sequence of token ids: `(1, len, h)`.
    pub fn forward(&self, ids: &Tensor) -> Result<Tensor> {
        let seq = ids.dim(1)?;
        let dev = ids.device();
        // Nothing is padded: every token may see every other one.
        let global = Tensor::zeros((1, 1, seq, seq), DType::F32, dev)?;
        let local = local_mask(seq, self.local_window, dev)?;
        let mut xs = ids
            .apply(&self.tokens)?
            .to_dtype(DType::F32)?
            .apply(&self.norm)?;
        for layer in &self.layers {
            xs = layer.forward(&xs, &global, &local)?;
        }
        xs.apply(&self.final_norm)
    }
}

/// Tokens further apart than `window` don't see each other in the
/// layers with local attention.
fn local_mask(seq: usize, window: usize, dev: &Device) -> Result<Tensor> {
    let mask: Vec<f32> = (0..seq)
        .flat_map(|i| {
            (0..seq).map(move |j| {
                if i.abs_diff(j) > window {
                    f32::NEG_INFINITY
                } else {
                    0.
                }
            })
        })
        .collect();
    Tensor::from_slice(&mask, (seq, seq), dev)
}
