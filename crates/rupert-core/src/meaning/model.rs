//! The meaning model (#114) running inside Rupert: tokenizer and encoder,
//! on the CPU (with Apple's Accelerate on the Mac).
//!
//! It takes about 400 MB of memory while loaded, so [`Service`] loads it
//! when there's something to embed or search and lets it go again after a
//! couple of minutes without use.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use tokenizers::Tokenizer;

use super::modernbert::{Config, ModernBert};
use super::{Embedder, MAX_CHUNKS, MODEL};
use crate::error::{Error, Result};

/// Tokens per piece, the two markers included.
const PIECE_TOKENS: usize = 512;
/// The model is let go after this long without use.
const UNLOAD_AFTER: Duration = Duration::from_secs(120);

fn model_error(e: impl std::fmt::Display) -> Error {
    Error::Meaning(e.to_string())
}

// MARK: - Files

/// Where the model's files are kept, below the app's data folder.
pub fn dir(data_dir: &Path) -> PathBuf {
    data_dir.join("models").join(MODEL.id)
}

/// The model's files are all there, at their sizes.
pub fn installed(dir: &Path) -> bool {
    MODEL.files.iter().all(|f| {
        std::fs::metadata(dir.join(f.name))
            .map(|m| m.len() == f.size)
            .unwrap_or(false)
    })
}

// MARK: - Model

pub struct Model {
    encoder: ModernBert,
    tokenizer: Tokenizer,
    cls: u32,
    sep: u32,
    device: Device,
}

impl Model {
    pub fn load(dir: &Path) -> Result<Self> {
        let mut config: Config = serde_json::from_slice(&std::fs::read(dir.join("config.json"))?)?;
        // Pieces are never longer; the position tables needn't be either.
        config.max_position_embeddings = config.max_position_embeddings.min(PIECE_TOKENS);
        let device = Device::Cpu;
        // SAFETY: the file is Rupert's own, and isn't changed while mapped
        // (only while loading; the weights are copied).
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(
                &[dir.join("model.safetensors")],
                DType::F32,
                &device,
            )
        }
        .map_err(model_error)?;
        let encoder = ModernBert::load(vb, &config).map_err(model_error)?;
        let mut tokenizer =
            Tokenizer::from_file(dir.join("tokenizer.json")).map_err(model_error)?;
        tokenizer.with_truncation(None).map_err(model_error)?;
        tokenizer.with_padding(None);
        Ok(Self {
            encoder,
            tokenizer,
            cls: config.cls_token_id,
            sep: config.sep_token_id,
            device,
        })
    }

    /// The text's tokens, without the markers.
    fn tokens(&self, text: &str) -> Result<Vec<u32>> {
        Ok(self
            .tokenizer
            .encode(text, false)
            .map_err(model_error)?
            .get_ids()
            .to_vec())
    }

    /// The unit-length vector of one piece (at most `PIECE_TOKENS - 2`
    /// tokens): the first token's state, as the model was trained.
    fn embed_piece(&self, tokens: &[u32]) -> Result<Vec<f32>> {
        let mut ids = Vec::with_capacity(tokens.len() + 2);
        ids.push(self.cls);
        ids.extend_from_slice(tokens);
        ids.push(self.sep);
        let run = || -> candle_core::Result<Vec<f32>> {
            let x = Tensor::new(ids.as_slice(), &self.device)?.unsqueeze(0)?;
            self.encoder.forward(&x)?.get(0)?.get(0)?.to_vec1()
        };
        let v = run().map_err(model_error)?;
        let norm = v
            .iter()
            .map(|x| x * x)
            .sum::<f32>()
            .sqrt()
            .max(f32::EPSILON);
        Ok(v.into_iter().map(|x| x / norm).collect())
    }

    /// Pieces of a document's text, each a vector (at most [`MAX_CHUNKS`]).
    pub fn pieces(&self, input: &str) -> Result<Vec<Vec<u32>>> {
        let tokens = self.tokens(input)?;
        Ok(tokens
            .chunks(PIECE_TOKENS - 2)
            .take(MAX_CHUNKS)
            .map(<[u32]>::to_vec)
            .collect())
    }

    pub fn embed_document(&self, input: &str) -> Result<Vec<Vec<f32>>> {
        self.pieces(input)?
            .iter()
            .map(|p| self.embed_piece(p))
            .collect()
    }

    pub fn embed_query(&self, query: &str) -> Result<Vec<f32>> {
        let mut tokens = self.tokens(query)?;
        tokens.truncate(PIECE_TOKENS - 2);
        self.embed_piece(&tokens)
    }
}

// MARK: - Service

/// The model for the whole app: loaded when first needed, let go when
/// unused, and only used while search by meaning is turned on.
#[derive(Clone)]
pub struct Service {
    inner: Arc<Inner>,
}

struct Inner {
    dir: PathBuf,
    enabled: AtomicBool,
    loaded: Mutex<Option<Loaded>>,
}

struct Loaded {
    model: Arc<Model>,
    used: Instant,
}

impl Service {
    /// `dir`: where the model's files are ([`dir`]).
    pub fn new(dir: PathBuf, enabled: bool) -> Self {
        let inner = Arc::new(Inner {
            dir,
            enabled: AtomicBool::new(enabled),
            loaded: Mutex::new(None),
        });
        let weak = Arc::downgrade(&inner);
        let _ = std::thread::Builder::new()
            .name("rupert-meaning".into())
            .spawn(move || unload_when_unused(weak));
        Self { inner }
    }

    pub fn dir(&self) -> &Path {
        &self.inner.dir
    }

    pub fn set_enabled(&self, on: bool) {
        self.inner.enabled.store(on, Ordering::SeqCst);
        if !on {
            *self.inner.loaded.lock().unwrap() = None;
        }
    }

    pub fn enabled(&self) -> bool {
        self.inner.enabled.load(Ordering::SeqCst)
    }

    /// The model, loading it if needed.
    fn model(&self) -> Result<Arc<Model>> {
        let mut loaded = self.inner.loaded.lock().unwrap();
        if let Some(l) = loaded.as_mut() {
            l.used = Instant::now();
            return Ok(l.model.clone());
        }
        let model = Arc::new(Model::load(&self.inner.dir)?);
        *loaded = Some(Loaded {
            model: model.clone(),
            used: Instant::now(),
        });
        Ok(model)
    }
}

/// Lets the model go once it hasn't been used for a while; ends with the
/// service.
fn unload_when_unused(inner: Weak<Inner>) {
    loop {
        std::thread::sleep(Duration::from_secs(20));
        let Some(inner) = inner.upgrade() else { return };
        let mut loaded = inner.loaded.lock().unwrap();
        // Still in use by a caller holding its `Arc`: wait for it.
        if loaded
            .as_ref()
            .is_some_and(|l| l.used.elapsed() > UNLOAD_AFTER && Arc::strong_count(&l.model) == 1)
        {
            *loaded = None;
        }
    }
}

impl Embedder for Service {
    fn model(&self) -> &str {
        MODEL.id
    }

    fn ready(&self) -> bool {
        self.enabled() && installed(&self.inner.dir)
    }

    fn embed_document(&self, input: &str) -> Result<Vec<Vec<f32>>> {
        // The lock is held only to take the model, never while embedding,
        // so a search doesn't wait for the indexer's work.
        let model = self.model()?;
        model
            .pieces(input)?
            .iter()
            .map(|p| model.embed_piece(p))
            .collect()
    }

    fn embed_query(&self, query: &str) -> Result<Vec<f32>> {
        self.model()?.embed_query(query)
    }
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    /// With the model downloaded (`RUPERT_MEANING_MODEL=<dir>`): the same
    /// vectors as IBM's reference code, and related texts close.
    #[test]
    fn matches_the_reference() {
        let Ok(dir) = std::env::var("RUPERT_MEANING_MODEL") else {
            return;
        };
        let model = Model::load(Path::new(&dir)).unwrap();
        let v = model.embed_query("car insurance").unwrap();
        // sentence-transformers, same model and revision.
        let want = [-0.01038, -0.03540, 0.01599, -0.04004, -0.00897, 0.00424];
        for (a, b) in v.iter().zip(want) {
            assert!((a - b).abs() < 0.002, "{:?}", &v[..6]);
        }
        let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
        let kfz = model
            .embed_query("Kfz-Versicherung Beitragsrechnung 2024")
            .unwrap();
        let pie = model
            .embed_query("Recipe: apple pie with cinnamon")
            .unwrap();
        assert!(dot(&v, &kfz) > dot(&v, &pie) + 0.1);
        // The reference phrases' vectors built into Rupert are this model's
        // (`RUPERT_MEANING_WRITE_REFERENCE=1` writes them).
        let refs: Vec<Vec<f32>> = super::super::REFERENCE_PHRASES
            .iter()
            .map(|p| model.embed_query(p).unwrap())
            .collect();
        if std::env::var("RUPERT_MEANING_WRITE_REFERENCE").is_ok() {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/meaning/reference.bin");
            std::fs::write(path, super::super::Vectors::pack(&refs).as_bytes()).unwrap();
        } else {
            let built_in = super::super::reference();
            assert_eq!(built_in.len(), refs.len());
            for (a, b) in built_in.iter().zip(&refs) {
                assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.01));
            }
        }
        // A long text is cut into pieces.
        let long = "Insurance policy renewal. ".repeat(400);
        let pieces = model.embed_document(&long).unwrap();
        assert!(pieces.len() > 1 && pieces.len() <= MAX_CHUNKS);
    }
}
