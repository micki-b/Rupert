//! The shared catalog: a copy of each document's metadata and extracted text
//! in `<source root>/.rupert/catalog/`, synced with the documents, so other
//! machines can show and search files that are online-only there.
//!
//! One small gzip'd JSON file per document, named after a hash of its path,
//! so machines never write the same file unless describing the same
//! document — and then only when something actually changed. The catalog
//! is a cache: entries are trusted only if the file's size and modification
//! time still match.

use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::Result;
use crate::meaning::{self, Stored, Vectors};
use crate::meta::{DocMeta, Storage};
use crate::{passwords, sealed, sidecar};

const VERSION: u32 = 1;
const EXT: &str = "json.gz";
/// Sync services round modification times differently; allow a little slack.
const MTIME_SLACK_MS: i64 = 2_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEntry {
    pub version: u32,
    pub rel_path: String,
    pub size: u64,
    pub modified_ms: Option<i64>,
    pub meta: DocMeta,
    pub storage: StorageTag,
    pub text: Option<String>,
    /// Search by meaning (#114): the vectors of its title and text, made by
    /// whichever computer got to it first. Older versions ignore it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meaning: Option<Stored>,
    /// A protected PDF (#183): nothing readable is said about it here, only
    /// that it's one, so no computer downloads it again to find out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub protected: bool,
    /// It's protected with the library's password: never sent as it is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub library: bool,
    /// One with the library's password: its [`Private`] part, sealed with
    /// that password. Only computers that know it can read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed: Option<String>,
}

/// What an encrypted document's entry says to computers that know the
/// library's password (#183).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Private {
    pub meta: DocMeta,
    pub storage: StorageTag,
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meaning: Option<Stored>,
}

impl Private {
    /// [`meaning::text_hash`] of its title and text, if it has text.
    pub fn text_hash(&self) -> Option<String> {
        text_hash(&self.meta, self.text.as_deref())
    }
}

fn text_hash(meta: &DocMeta, text: Option<&str>) -> Option<String> {
    meaning::input(meta.title.as_deref(), text).map(|i| meaning::text_hash(&i))
}

/// Serializable mirror of [`Storage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StorageTag {
    Embedded,
    Sidecar,
    None,
}

impl From<Storage> for StorageTag {
    fn from(s: Storage) -> Self {
        match s {
            Storage::Embedded => Self::Embedded,
            Storage::Sidecar => Self::Sidecar,
            Storage::None => Self::None,
        }
    }
}

impl From<StorageTag> for Storage {
    fn from(s: StorageTag) -> Self {
        match s {
            StorageTag::Embedded => Self::Embedded,
            StorageTag::Sidecar => Self::Sidecar,
            StorageTag::None => Self::None,
        }
    }
}

impl CatalogEntry {
    pub fn new(
        rel_path: &str,
        size: u64,
        modified_ms: Option<i64>,
        meta: DocMeta,
        storage: Storage,
        text: Option<String>,
    ) -> Self {
        Self {
            version: VERSION,
            rel_path: rel_path.into(),
            size,
            modified_ms,
            meta,
            storage: storage.into(),
            text,
            meaning: None,
            protected: false,
            library: false,
            sealed: None,
        }
    }

    /// The entry of a protected PDF: no details, no text, no vectors.
    /// [`write_protected`] adds what's sealed.
    pub fn protected(rel_path: &str, size: u64, modified_ms: Option<i64>, library: bool) -> Self {
        Self {
            protected: true,
            library,
            ..Self::new(
                rel_path,
                size,
                modified_ms,
                DocMeta::default(),
                Storage::None,
                None,
            )
        }
    }

    /// [`meaning::text_hash`] of its title and text, if it has text.
    pub fn text_hash(&self) -> Option<String> {
        text_hash(&self.meta, self.text.as_deref())
    }

    /// Its vectors, if `model` made them from its current title and text.
    pub fn vectors(&self, model: &str) -> Option<Vectors> {
        let hash = self.text_hash()?;
        self.meaning.as_ref()?.vectors_for(model, &hash)
    }

    /// What it's sealed together with: the file it describes, but not its
    /// path, so moving the document needn't open it.
    fn about(&self) -> Vec<u8> {
        format!("{} {:?}", self.size, self.modified_ms).into_bytes()
    }

    /// An encrypted document's details and text, if this computer knows the
    /// library's password.
    pub fn unseal(&self) -> Option<Private> {
        let sealed = self.sealed.as_deref()?;
        let gz = sealed::open_for_library(sealed, &self.about(), &passwords::library()?)?;
        let mut json = Vec::new();
        GzDecoder::new(&gz[..]).read_to_end(&mut json).ok()?;
        serde_json::from_slice(&json).ok()
    }

    fn seal(&mut self, private: &Private, password: &str) -> Result<()> {
        let gz = gzip(&serde_json::to_vec(private)?)?;
        self.sealed = Some(sealed::seal_for_library(&gz, &self.about(), password)?);
        Ok(())
    }

    /// Whether this entry still describes a file with this size and time.
    pub fn matches(&self, size: u64, modified_ms: Option<i64>) -> bool {
        self.size == size
            && match (self.modified_ms, modified_ms) {
                (Some(a), Some(b)) => (a - b).abs() <= MTIME_SLACK_MS,
                _ => false,
            }
    }
}

// MARK: - Paths

pub fn dir(root: &Path) -> PathBuf {
    root.join(sidecar::DIR_NAME).join("catalog")
}

fn key(rel_path: &str) -> String {
    Sha256::digest(rel_path.as_bytes())
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn entry_path(root: &Path, rel_path: &str) -> PathBuf {
    let k = key(rel_path);
    dir(root).join(&k[..2]).join(format!("{k}.{EXT}"))
}

// MARK: - Read / write

pub fn read(root: &Path, rel_path: &str) -> Result<Option<CatalogEntry>> {
    match fs::read(entry_path(root, rel_path)) {
        Ok(bytes) => Ok(parse(&bytes, rel_path)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// When a document's entry was last changed, if it has one.
pub fn modified_ms(root: &Path, rel_path: &str) -> Option<i64> {
    let modified = fs::metadata(entry_path(root, rel_path))
        .ok()?
        .modified()
        .ok()?;
    modified
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_millis() as i64)
}

/// Decodes an entry fetched by other means (e.g. downloaded from OneDrive).
/// `None` if it is damaged or half-synced, or describes another document.
pub fn parse(bytes: &[u8], rel_path: &str) -> Option<CatalogEntry> {
    let mut json = Vec::new();
    GzDecoder::new(bytes).read_to_end(&mut json).ok()?;
    serde_json::from_slice::<CatalogEntry>(&json)
        .ok()
        .filter(|e| e.rel_path == rel_path)
}

/// Where a document's entry lives, relative to the source root.
pub fn entry_rel_path(rel_path: &str) -> String {
    let k = key(rel_path);
    format!("{}/catalog/{}/{k}.{EXT}", sidecar::DIR_NAME, &k[..2])
}

/// Writes the entry unless an identical one is already there (so machines
/// that agree don't keep re-uploading it). Returns whether it wrote.
///
/// Vectors already there (#114) are kept while the title and text they
/// were made from stay the same, even by a computer that doesn't make any.
pub fn write(root: &Path, entry: &CatalogEntry) -> Result<bool> {
    let old = read(root, &entry.rel_path)?;
    let mut entry = entry.clone();
    if entry.meaning.is_none()
        && let Some(m) = old.as_ref().and_then(|o| o.meaning.as_ref())
        && entry.text_hash().as_deref() == Some(m.hash.as_str())
    {
        entry.meaning = Some(m.clone());
    }
    if old.as_ref() == Some(&entry) {
        return Ok(false);
    }
    let entry = &entry;
    let path = entry_path(root, &entry.rel_path);
    let parent = path.parent().expect("entry has a parent");
    fs::create_dir_all(parent)?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, gzip(&serde_json::to_vec(entry)?)?)?;
    fs::rename(&tmp, &path)?;
    Ok(true)
}

fn gzip(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(bytes)?;
    Ok(gz.finish()?)
}

/// [`write`] for a protected PDF's `entry`. `private` is what this computer
/// knows of it; only a document with the library's password takes it, and
/// only sealed. A computer that doesn't know the password keeps what's
/// sealed there for this version of the file.
///
/// What's sealed looks different every time, so it's compared opened:
/// computers that agree don't keep re-uploading it.
pub fn write_protected(
    root: &Path,
    entry: &CatalogEntry,
    private: Option<Private>,
) -> Result<bool> {
    let mut entry = entry.clone();
    if !entry.library {
        return write(root, &entry);
    }
    let old = read(root, &entry.rel_path)?
        .filter(|o| o.protected && o.library && o.matches(entry.size, entry.modified_ms));
    match (private, passwords::library()) {
        (Some(mut private), Some(password)) => {
            if let Some(known) = old.as_ref().and_then(CatalogEntry::unseal) {
                if private.meaning.is_none()
                    && let Some(m) = &known.meaning
                    && private.text_hash().as_deref() == Some(m.hash.as_str())
                {
                    private.meaning = known.meaning.clone();
                }
                if private == known {
                    return Ok(false);
                }
            }
            entry.seal(&private, &password)?;
        }
        _ if old.is_some_and(|o| o.sealed.is_some()) => return Ok(false),
        _ => {}
    }
    write(root, &entry)
}

pub fn remove(root: &Path, rel_path: &str) -> Result<()> {
    match fs::remove_file(entry_path(root, rel_path)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// Whether the catalog of the library folder around `path` says it's a
/// protected PDF (#183). For files that aren't read (online-only).
pub fn says_protected(path: &Path) -> bool {
    entries_of(path).any(|e| e.protected)
}

/// The same, with the library's password.
pub fn says_library(path: &Path) -> bool {
    entries_of(path).any(|e| e.library)
}

fn entries_of(path: &Path) -> impl Iterator<Item = CatalogEntry> {
    path.ancestors().skip(1).filter_map(move |root| {
        if !dir(root).is_dir() {
            return None;
        }
        let rel = crate::listing::relative(root, path)?;
        read(root, &rel).ok().flatten()
    })
}

/// Deletes entries for documents that no longer exist, plus leftovers such
/// as sync-conflict copies ("…-MacBook.json.gz") and temp files.
pub fn prune(root: &Path, live_rel_paths: &HashSet<String>) -> Result<usize> {
    let live: HashSet<String> = live_rel_paths.iter().map(|p| key(p)).collect();
    let mut removed = 0;
    let Ok(shards) = fs::read_dir(dir(root)) else {
        return Ok(0);
    };
    for shard in shards.flatten() {
        let Ok(files) = fs::read_dir(shard.path()) else {
            continue;
        };
        for file in files.flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            let keep = name
                .strip_suffix(&format!(".{EXT}"))
                .is_some_and(|k| k.len() == 32 && live.contains(k));
            if !keep && fs::remove_file(file.path()).is_ok() {
                removed += 1;
            }
        }
        let _ = fs::remove_dir(shard.path()); // only if now empty
    }
    Ok(removed)
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str) -> CatalogEntry {
        CatalogEntry::new(
            path,
            100,
            Some(1_700_000_000_000),
            DocMeta {
                title: Some("Lease".into()),
                ..Default::default()
            },
            Storage::Embedded,
            Some("The tenant agrees".into()),
        )
    }

    #[test]
    fn write_read_skip_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let e = entry("Home/lease.pdf");
        assert!(write(dir.path(), &e).unwrap());
        assert!(
            !write(dir.path(), &e).unwrap(),
            "identical entry not rewritten"
        );
        assert_eq!(read(dir.path(), "Home/lease.pdf").unwrap(), Some(e));
        assert_eq!(read(dir.path(), "Home/other.pdf").unwrap(), None);
    }

    fn private(title: &str) -> Private {
        Private {
            meta: DocMeta {
                title: Some(title.into()),
                ..Default::default()
            },
            storage: StorageTag::Embedded,
            text: Some("Passport number".into()),
            meaning: None,
        }
    }

    #[test]
    fn sealed_for_the_library_only() {
        let dir = tempfile::tempdir().unwrap();
        let library = passwords::TestLibrary::set("catalog-sealed");
        let e = CatalogEntry::protected("pass.pdf", 100, Some(1_700_000_000_000), true);
        assert!(write_protected(dir.path(), &e, Some(private("Reisepass"))).unwrap());
        assert!(!write_protected(dir.path(), &e, Some(private("Reisepass"))).unwrap());
        let there = read(dir.path(), "pass.pdf").unwrap().unwrap();
        assert_eq!(there.unseal(), Some(private("Reisepass")));
        let json = serde_json::to_string(&there).unwrap();
        assert!(!json.contains("Reisepass") && !json.contains("Passport"));

        // It belongs to this version of the file, wherever it's moved.
        let mut moved = there.clone();
        moved.rel_path = "Papers/pass.pdf".into();
        assert!(moved.unseal().is_some());
        let mut other = there.clone();
        other.size += 1;
        assert!(other.unseal().is_none());

        // Changed details are sealed anew.
        assert!(write_protected(dir.path(), &e, Some(private("Pass"))).unwrap());
        let there = read(dir.path(), "pass.pdf").unwrap().unwrap();
        assert_eq!(there.unseal(), Some(private("Pass")));

        // One with a password of its own gets nothing sealed.
        let bank = CatalogEntry::protected("bank.pdf", 1, Some(1), false);
        write_protected(dir.path(), &bank, Some(private("Bank"))).unwrap();
        assert_eq!(read(dir.path(), "bank.pdf").unwrap(), Some(bank));

        // Without the password it's kept for this file, not for a new one.
        drop(library);
        assert!(!write_protected(dir.path(), &e, None).unwrap());
        assert!(there.unseal().is_none());
        assert_eq!(read(dir.path(), "pass.pdf").unwrap(), Some(there));
        let new = CatalogEntry::protected("pass.pdf", 101, Some(1_700_000_900_000), true);
        assert!(write_protected(dir.path(), &new, None).unwrap());
        assert_eq!(read(dir.path(), "pass.pdf").unwrap(), Some(new));
    }

    #[test]
    fn vectors_are_kept_while_the_text_stays() {
        let dir = tempfile::tempdir().unwrap();
        let mut e = entry("Home/lease.pdf");
        let v = Vectors::pack(&[vec![1.0; meaning::DIMS]]);
        e.meaning = Some(Stored::new(meaning::MODEL.id, &e.text_hash().unwrap(), &v));
        assert!(write(dir.path(), &e).unwrap());
        assert_eq!(e.vectors(meaning::MODEL.id), Some(v.clone()));

        // A computer that doesn't make vectors rewrites the entry (new
        // tags): they stay.
        let mut retagged = entry("Home/lease.pdf");
        retagged.meta.tags = vec!["home".into()];
        assert!(write(dir.path(), &retagged).unwrap());
        let read_back = read(dir.path(), "Home/lease.pdf").unwrap().unwrap();
        assert_eq!(read_back.vectors(meaning::MODEL.id), Some(v));
        // Writing the same again changes nothing.
        assert!(!write(dir.path(), &retagged).unwrap());

        // New text: they no longer fit, and go.
        let mut rewritten = entry("Home/lease.pdf");
        rewritten.text = Some("The landlord agrees".into());
        write(dir.path(), &rewritten).unwrap();
        assert_eq!(
            read(dir.path(), "Home/lease.pdf").unwrap().unwrap().meaning,
            None
        );
    }

    #[test]
    fn matches_with_mtime_slack() {
        let e = entry("a.pdf");
        assert!(e.matches(100, Some(1_700_000_001_500)));
        assert!(!e.matches(100, Some(1_700_000_005_000)));
        assert!(!e.matches(101, Some(1_700_000_000_000)));
    }

    #[test]
    fn prune_removes_dead_entries_and_conflict_copies() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), &entry("keep.pdf")).unwrap();
        write(dir.path(), &entry("gone.pdf")).unwrap();
        let shard = entry_path(dir.path(), "keep.pdf")
            .parent()
            .unwrap()
            .to_path_buf();
        fs::write(shard.join("abc-MacBook.json.gz"), b"x").unwrap();

        let live = HashSet::from(["keep.pdf".to_string()]);
        assert_eq!(prune(dir.path(), &live).unwrap(), 2);
        assert!(read(dir.path(), "keep.pdf").unwrap().is_some());
        assert!(read(dir.path(), "gone.pdf").unwrap().is_none());
    }

    #[test]
    fn damaged_entry_reads_as_missing() {
        let dir = tempfile::tempdir().unwrap();
        let path = entry_path(dir.path(), "a.pdf");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"not gzip").unwrap();
        assert_eq!(read(dir.path(), "a.pdf").unwrap(), None);
    }
}
