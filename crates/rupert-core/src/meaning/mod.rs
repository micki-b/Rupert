//! Search by meaning (#114): each document's text as a few vectors made by
//! a small multilingual model that runs inside Rupert, so a search finds
//! documents that say the same thing in other words or another language
//! ("car insurance" → "Kfz-Versicherung").
//!
//! This part needs no model: what is embedded and its hash, the vectors
//! as stored (in the index, and in the catalog of cloud sources so other
//! computers needn't make them again), and which documents count as
//! related. Making vectors is [`model`] (the `meaning-model` feature, the
//! desktop app), behind the [`Embedder`] seam.
//!
//! Everything here can be rebuilt from the files: the vectors are a cache
//! of the text, keyed by its hash and the model that made them.

#[cfg(feature = "meaning-model")]
pub mod download;
#[cfg(feature = "meaning-model")]
pub mod model;
#[cfg(feature = "meaning-model")]
mod modernbert;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::Result;

// MARK: - The model

/// One file of the model, as downloaded.
#[derive(Debug, Clone, Copy)]
pub struct ModelFile {
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// The model: IBM's Granite Embedding 97M Multilingual R2 (Apache 2.0),
/// pinned to one revision so every computer makes the same vectors.
pub struct ModelInfo {
    /// Stored with every vector: vectors of different models can't be
    /// compared.
    pub id: &'static str,
    pub repo: &'static str,
    pub revision: &'static str,
    pub files: &'static [ModelFile],
}

pub const MODEL: ModelInfo = ModelInfo {
    id: "granite-embedding-97m-multilingual-r2",
    repo: "ibm-granite/granite-embedding-97m-multilingual-r2",
    revision: "835ad14087e140460703cf0fae09f97d469d65c2",
    files: &[
        ModelFile {
            name: "config.json",
            size: 1216,
            sha256: "de948b0bdc6f356afad7a84b276d8dd7e7fe10fb9add1bb5e610621c28e41ebc",
        },
        ModelFile {
            name: "tokenizer.json",
            size: 25_301_672,
            sha256: "4f2842d568e2724370aec203652a42ac783c7937f8347a1a2cc7506d71f1582f",
        },
        ModelFile {
            name: "model.safetensors",
            size: 194_889_568,
            sha256: "f3ea88b230492811046145513710e76b4cc8c2ad49e8708da0e7247e548903be",
        },
    ],
};

impl ModelInfo {
    /// Bytes to download.
    pub fn size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
}

/// Numbers per vector.
pub const DIMS: usize = 384;
/// Pieces of a document embedded (about 500 tokens each, so the first
/// few pages): enough to say what a document is about.
pub const MAX_CHUNKS: usize = 8;
/// Text read for those pieces; the rest isn't tokenized at all.
pub const MAX_INPUT_CHARS: usize = 24_000;

// MARK: - What is embedded

/// What is embedded for a document: its title and text. `None` without
/// text: such documents are found by their name and details as before.
pub fn input(title: Option<&str>, body: Option<&str>) -> Option<String> {
    let body = body.map(str::trim).filter(|b| !b.is_empty())?;
    let mut s = String::new();
    if let Some(t) = title.map(str::trim).filter(|t| !t.is_empty()) {
        s.push_str(t);
        s.push('\n');
    }
    // Cut at a character boundary.
    let end = body
        .char_indices()
        .nth(MAX_INPUT_CHARS)
        .map_or(body.len(), |(i, _)| i);
    s.push_str(&body[..end]);
    Some(s)
}

/// The hash vectors are kept under: the same text has the same vectors,
/// wherever and whatever the file is called.
pub fn text_hash(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    digest[..16].iter().map(|b| format!("{b:02x}")).collect()
}

// MARK: - Vectors

/// A document's vectors, one per piece, packed small: per piece a scale
/// (`f32`, little-endian) and [`DIMS`] signed bytes. A quarter of the
/// space of floats, and close enough for ranking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vectors(Vec<u8>);

const PIECE: usize = 4 + DIMS;

impl Vectors {
    /// Packs unit-length vectors.
    pub fn pack(pieces: &[Vec<f32>]) -> Self {
        let mut out = Vec::with_capacity(pieces.len() * PIECE);
        for v in pieces {
            let max = v.iter().fold(0f32, |m, x| m.max(x.abs()));
            let scale = if max > 0.0 { max / 127.0 } else { 1.0 };
            out.extend_from_slice(&scale.to_le_bytes());
            out.extend(
                v.iter()
                    .map(|x| (x / scale).round().clamp(-127.0, 127.0) as i8 as u8),
            );
        }
        Self(out)
    }

    /// Stored bytes, if they're whole pieces.
    pub fn from_bytes(bytes: Vec<u8>) -> Option<Self> {
        (!bytes.is_empty() && bytes.len().is_multiple_of(PIECE)).then_some(Self(bytes))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len() / PIECE
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The pieces as floats (close to what was packed).
    pub fn unpack(&self) -> Vec<Vec<f32>> {
        self.0
            .as_chunks::<PIECE>()
            .0
            .iter()
            .map(|p| {
                let scale = f32::from_le_bytes([p[0], p[1], p[2], p[3]]);
                p[4..].iter().map(|&b| (b as i8) as f32 * scale).collect()
            })
            .collect()
    }

    /// How close the document is to anything at all: its average score
    /// for [`REFERENCE_PHRASES`]. Some documents (bank statements, scans
    /// with garbled text) score high for every search; their related
    /// score is taken down by this much.
    pub fn hub(&self) -> f32 {
        let refs = reference();
        if refs.is_empty() {
            return 0.0;
        }
        refs.iter().map(|r| self.score(r)).sum::<f32>() / refs.len() as f32
    }

    /// How close the document is to a (unit-length) question: its closest
    /// piece's cosine similarity.
    pub fn score(&self, query: &[f32]) -> f32 {
        self.0
            .as_chunks::<PIECE>()
            .0
            .iter()
            .map(|p| {
                let scale = f32::from_le_bytes([p[0], p[1], p[2], p[3]]);
                let dot: f32 = p[4..]
                    .iter()
                    .zip(query)
                    .map(|(&b, q)| (b as i8) as f32 * q)
                    .sum();
                dot * scale
            })
            .fold(f32::MIN, f32::max)
    }
}

// MARK: - Shared through the catalog

/// A document's vectors in its catalog entry, so other computers (and
/// later the phones) use them without making them again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stored {
    pub model: String,
    /// [`text_hash`] of what was embedded.
    pub hash: String,
    /// [`Vectors`], base64.
    pub vectors: String,
}

impl Stored {
    pub fn new(model: &str, hash: &str, vectors: &Vectors) -> Self {
        Self {
            model: model.into(),
            hash: hash.into(),
            vectors: BASE64.encode(vectors.as_bytes()),
        }
    }

    /// The vectors, if they were made by `model` from text with `hash`.
    pub fn vectors_for(&self, model: &str, hash: &str) -> Option<Vectors> {
        if self.model != model || self.hash != hash {
            return None;
        }
        Vectors::from_bytes(BASE64.decode(&self.vectors).ok()?)
    }
}

// MARK: - Which documents are related

/// Searches that have nothing to do with anyone's documents. A document's
/// [`Vectors::hub`] is its average score for these.
pub const REFERENCE_PHRASES: &[&str] = &[
    "xyzzy",
    "qwerty asdf",
    "lorem ipsum dolor",
    "abc 123",
    "the",
    "hello",
    "invoice",
    "letter",
    "contract",
    "receipt",
    "report",
    "statement",
    "manual",
    "form",
    "Rechnung",
    "Brief",
    "Vertrag",
    "factura",
    "carta",
    "contrato",
    "weather tomorrow",
    "football game",
    "birthday party",
    "cooking dinner",
    "music concert",
    "garden flowers",
    "computer software",
    "holiday travel",
    "family photos",
    "news today",
];

/// The model's vectors of [`REFERENCE_PHRASES`], packed, so a document's
/// [`Vectors::hub`] needs no model (written by the model's test with
/// `RUPERT_MEANING_WRITE_REFERENCE=1`).
const REFERENCE: &[u8] = include_bytes!("reference.bin");

pub(crate) fn reference() -> &'static [Vec<f32>] {
    static REF: std::sync::OnceLock<Vec<Vec<f32>>> = std::sync::OnceLock::new();
    REF.get_or_init(|| {
        Vectors::from_bytes(REFERENCE.to_vec())
            .map(|v| v.unpack())
            .unwrap_or_default()
    })
}

/// At most this many related documents are shown.
pub const RELATED_LIMIT: usize = 10;
/// The scores here are a document's similarity to the search less its
/// [`Vectors::hub`]. Unless the best one reaches this, nothing is related:
/// the search has nothing to do with the library ("pizza delivery").
/// Tuned on a real library of 1,700 documents (2026-11-28): searches with
/// matching documents reached 0.098 to 0.156, ones without at most 0.077.
const GATE: f32 = 0.09;
/// Then the documents this close to the best one…
const WINDOW: f32 = 0.03;
/// …and at least this close to the search.
const FLOOR: f32 = 0.06;

/// The related documents among `scored` (every document the search's
/// filters allow, with its similarity less its hub), best first.
pub fn pick<T>(mut scored: Vec<(T, f32)>, limit: usize) -> Vec<(T, f32)> {
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    let Some(best) = scored.first().map(|s| s.1).filter(|&b| b >= GATE) else {
        return Vec::new();
    };
    let cut = (best - WINDOW).max(FLOOR);
    scored
        .into_iter()
        .take_while(|s| s.1 >= cut)
        .take(limit)
        .collect()
}

// MARK: - Making vectors

/// Makes vectors: the model in the desktop app ([`model::Service`]), or a
/// stand-in in tests.
pub trait Embedder: Send + Sync {
    /// [`ModelInfo::id`] of the model.
    fn model(&self) -> &str;
    /// Turned on, and the model is on this computer.
    fn ready(&self) -> bool;
    /// One vector per piece of a document's [`input`] (at most
    /// [`MAX_CHUNKS`]).
    fn embed_document(&self, input: &str) -> Result<Vec<Vec<f32>>>;
    /// The vector of a search.
    fn embed_query(&self, query: &str) -> Result<Vec<f32>>;
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(seed: usize) -> Vec<f32> {
        let v: Vec<f32> = (0..DIMS)
            .map(|i| (((i * 31 + seed * 17) % 97) as f32 - 48.0) / 48.0)
            .collect();
        let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        v.into_iter().map(|x| x / n).collect()
    }

    fn dot(a: &[f32], b: &[f32]) -> f32 {
        a.iter().zip(b).map(|(x, y)| x * y).sum()
    }

    #[test]
    fn packed_vectors_score_like_floats() {
        let (a, b, q) = (unit(1), unit(2), unit(3));
        let packed = Vectors::pack(&[a.clone(), b.clone()]);
        assert_eq!(packed.len(), 2);
        assert_eq!(packed.as_bytes().len(), 2 * (4 + DIMS));
        let want = dot(&a, &q).max(dot(&b, &q));
        assert!(
            (packed.score(&q) - want).abs() < 0.01,
            "{} vs {want}",
            packed.score(&q)
        );
        // A document is as close as its closest piece.
        assert!((Vectors::pack(std::slice::from_ref(&a)).score(&a) - 1.0).abs() < 0.01);
    }

    #[test]
    fn stored_vectors_belong_to_one_model_and_text() {
        let v = Vectors::pack(&[unit(1)]);
        let s = Stored::new(MODEL.id, "abc", &v);
        assert_eq!(s.vectors_for(MODEL.id, "abc"), Some(v));
        assert_eq!(s.vectors_for(MODEL.id, "abd"), None);
        assert_eq!(s.vectors_for("another-model", "abc"), None);
        assert_eq!(Vectors::from_bytes(vec![1, 2, 3]), None);
    }

    #[test]
    fn input_is_title_and_text() {
        assert_eq!(input(Some("Bill"), None), None);
        assert_eq!(input(Some("Bill"), Some("  ")), None);
        assert_eq!(input(None, Some(" text ")).as_deref(), Some("text"));
        assert_eq!(
            input(Some("Bill"), Some("text")).as_deref(),
            Some("Bill\ntext")
        );
        let long = "ä".repeat(MAX_INPUT_CHARS + 10);
        assert_eq!(
            input(None, Some(&long)).unwrap().chars().count(),
            MAX_INPUT_CHARS
        );
        assert_eq!(text_hash("a"), text_hash("a"));
        assert_ne!(text_hash("a"), text_hash("b"));
        assert_eq!(text_hash("a").len(), 32);
    }

    #[test]
    fn related_documents_are_close_enough() {
        let mut scored: Vec<(usize, f32)> = (0..40).map(|i| (i, (i % 5) as f32 * 0.01)).collect();
        scored.push((100, 0.13));
        scored.push((101, 0.11));
        scored.push((102, 0.09)); // too far below the best
        let picked: Vec<usize> = pick(scored.clone(), RELATED_LIMIT)
            .into_iter()
            .map(|p| p.0)
            .collect();
        assert_eq!(picked, vec![100, 101]);
        assert_eq!(pick(scored, 1).len(), 1);
        // The best isn't close enough: nothing is related.
        let weak: Vec<(usize, f32)> = vec![(1, 0.08), (2, 0.07), (3, 0.0)];
        assert!(pick(weak, RELATED_LIMIT).is_empty());
        // One document is enough; the floor holds below a weak best.
        assert_eq!(
            pick(vec![(1, 0.095), (2, 0.07), (3, 0.05)], RELATED_LIMIT).len(),
            2
        );
        assert!(pick(Vec::<(usize, f32)>::new(), RELATED_LIMIT).is_empty());
    }

    #[test]
    fn reference_vectors_are_built_in() {
        let refs = reference();
        assert_eq!(refs.len(), REFERENCE_PHRASES.len());
        assert!(refs.iter().all(|r| r.len() == DIMS));
        // A vector made of the references themselves is close to them.
        let v = Vectors::pack(&refs[..2]);
        assert!(v.hub() > 0.0);
    }
}
