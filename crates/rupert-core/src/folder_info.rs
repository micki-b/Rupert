//! Details about a folder itself, such as being a favorite. Kept in the
//! folder's own hidden `.rupert/.folder.json`, so they follow the folder
//! when it is renamed or moved (in Rupert or elsewhere) and sync to other
//! machines with it. The leading dot keeps the name apart from document
//! sidecars, which are named after their (never hidden) documents.
//!
//! A folder kept encrypted (#183) has `.rupert/.encrypted.json` instead of a
//! flag in `.folder.json`: the phone and older versions rewrite that file
//! when someone stars the folder, and would drop a flag they don't know.
//! The folders inside it are kept encrypted too.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::sidecar;

const VERSION: u32 = 1;
/// The file's name inside a folder's `.rupert` directory.
pub const FILE_NAME: &str = ".folder.json";
/// There when the folder is kept encrypted (#183).
pub const ENCRYPTED_NAME: &str = ".encrypted.json";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderInfo {
    #[serde(default)]
    pub favorite: bool,
    /// Kept encrypted (#183): its own file, never in `.folder.json`.
    #[serde(skip)]
    pub encrypted: bool,
}

impl FolderInfo {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

#[derive(Serialize, Deserialize)]
struct FolderFile {
    version: u32,
    #[serde(flatten)]
    info: FolderInfo,
}

/// Where a folder's details live.
pub fn path_for(dir: &Path) -> PathBuf {
    dir.join(sidecar::DIR_NAME).join(FILE_NAME)
}

/// The same, relative to a source root, for a folder's relative path.
pub fn rel_path_for(rel_dir: &str) -> String {
    let rel_dir = rel_dir.trim_matches('/');
    if rel_dir.is_empty() {
        format!("{}/{FILE_NAME}", sidecar::DIR_NAME)
    } else {
        format!("{rel_dir}/{}/{FILE_NAME}", sidecar::DIR_NAME)
    }
}

/// A folder's details; `None` if it has none (or the file is damaged).
pub fn read(dir: &Path) -> Option<FolderInfo> {
    let mut info = fs::read(path_for(dir))
        .ok()
        .and_then(|bytes| parse(&bytes))
        .unwrap_or_default();
    info.encrypted = encrypted_path(dir).exists();
    (!info.is_empty()).then_some(info)
}

/// Decodes details fetched by other means (e.g. from OneDrive).
pub fn parse(bytes: &[u8]) -> Option<FolderInfo> {
    serde_json::from_slice::<FolderFile>(bytes)
        .ok()
        .map(|f| f.info)
        .filter(|i| !i.is_empty())
}

/// The file's contents, for writing it by other means (the phone writes
/// through iOS or OneDrive).
pub fn to_bytes(info: &FolderInfo) -> Vec<u8> {
    let file = FolderFile {
        version: VERSION,
        info: info.clone(),
    };
    serde_json::to_vec_pretty(&file).expect("plain data serializes")
}

/// Saves a folder's favorite; without one the file goes (and the
/// `.rupert` folder if nothing else is in it). Whether it's kept encrypted
/// is [`set_encrypted`]'s.
pub fn write(dir: &Path, info: &FolderInfo) -> Result<()> {
    let path = path_for(dir);
    let hidden = path.parent().expect("has a parent");
    if !info.favorite {
        match fs::remove_file(&path) {
            Ok(()) => {
                let _ = fs::remove_dir(hidden); // only if empty
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        return Ok(());
    }
    if !hidden.exists() {
        fs::create_dir(hidden)?;
        sidecar::hide(hidden);
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, to_bytes(info))?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

// MARK: - Kept encrypted (#183)

fn encrypted_path(dir: &Path) -> PathBuf {
    dir.join(sidecar::DIR_NAME).join(ENCRYPTED_NAME)
}

#[derive(Serialize)]
struct EncryptedFile {
    version: u32,
}

/// Keeps the folder encrypted, or stops.
pub fn set_encrypted(dir: &Path, on: bool) -> Result<()> {
    let path = encrypted_path(dir);
    let hidden = path.parent().expect("has a parent");
    if !on {
        match fs::remove_file(&path) {
            Ok(()) => {
                let _ = fs::remove_dir(hidden); // only if empty
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        return Ok(());
    }
    if !hidden.exists() {
        fs::create_dir(hidden)?;
        sidecar::hide(hidden);
    }
    let json = serde_json::to_vec_pretty(&EncryptedFile { version: VERSION })
        .expect("plain data serializes");
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

/// The folder at or above `rel_dir` (in the source at `root`) that keeps it
/// encrypted, if any. Only asks whether small files exist, so nothing
/// online-only is downloaded.
pub fn kept_encrypted_by(root: &Path, rel_dir: &str) -> Option<String> {
    let mut rel = rel_dir.trim_matches('/').to_string();
    loop {
        let dir = if rel.is_empty() {
            root.to_path_buf()
        } else {
            root.join(&rel)
        };
        if encrypted_path(&dir).exists() {
            return Some(rel);
        }
        if rel.is_empty() {
            return None;
        }
        rel = rel
            .rsplit_once('/')
            .map(|(p, _)| p.to_string())
            .unwrap_or_default();
    }
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorite_round_trip_and_cleanup() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("Boat");
        fs::create_dir(&folder).unwrap();
        assert_eq!(read(&folder), None);

        write(
            &folder,
            &FolderInfo {
                favorite: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            read(&folder),
            Some(FolderInfo {
                favorite: true,
                ..Default::default()
            })
        );
        let json = fs::read_to_string(path_for(&folder)).unwrap();
        assert!(
            json.contains("\"favorite\": true") && json.contains("\"version\": 1"),
            "{json}"
        );

        // Moving the folder takes the favorite along.
        let moved = dir.path().join("Boating");
        fs::rename(&folder, &moved).unwrap();
        assert_eq!(
            read(&moved),
            Some(FolderInfo {
                favorite: true,
                ..Default::default()
            })
        );

        // Unfavoriting removes the file and the then-empty hidden folder.
        write(&moved, &FolderInfo::default()).unwrap();
        assert_eq!(read(&moved), None);
        assert!(!moved.join(sidecar::DIR_NAME).exists());
    }

    #[test]
    fn keeps_document_sidecars_when_unfavoriting() {
        let dir = tempfile::tempdir().unwrap();
        let doc = dir.path().join("lease.txt");
        fs::write(&doc, "lease").unwrap();
        sidecar::write_text(&doc, "lease text", "test", false).unwrap();
        write(
            dir.path(),
            &FolderInfo {
                favorite: true,
                ..Default::default()
            },
        )
        .unwrap();
        write(dir.path(), &FolderInfo::default()).unwrap();
        assert!(sidecar::read(&doc).unwrap().is_some(), "sidecar untouched");
        assert!(dir.path().join(sidecar::DIR_NAME).is_dir());
    }

    #[test]
    fn kept_encrypted_apart_from_the_favorite() {
        let dir = tempfile::tempdir().unwrap();
        let taxes = dir.path().join("Taxes");
        fs::create_dir_all(taxes.join("2026")).unwrap();
        set_encrypted(&taxes, true).unwrap();
        assert_eq!(
            read(&taxes),
            Some(FolderInfo {
                favorite: false,
                encrypted: true
            })
        );
        assert!(!path_for(&taxes).exists(), "not in .folder.json");

        // Starring (here, or on a phone that doesn't know the flag) keeps it.
        write(
            &taxes,
            &FolderInfo {
                favorite: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            read(&taxes),
            Some(FolderInfo {
                favorite: true,
                encrypted: true
            })
        );
        write(&taxes, &FolderInfo::default()).unwrap();
        assert_eq!(read(&taxes).map(|i| i.encrypted), Some(true));

        // Folders inside are kept encrypted by it; others aren't.
        assert_eq!(
            kept_encrypted_by(dir.path(), "Taxes/2026"),
            Some("Taxes".into())
        );
        assert_eq!(kept_encrypted_by(dir.path(), "Taxes"), Some("Taxes".into()));
        assert_eq!(kept_encrypted_by(dir.path(), ""), None);
        assert_eq!(kept_encrypted_by(dir.path(), "Boat"), None);

        set_encrypted(&taxes, false).unwrap();
        assert_eq!(read(&taxes), None);
        assert!(!taxes.join(sidecar::DIR_NAME).exists());
    }

    #[test]
    fn relative_paths_and_parsing() {
        assert_eq!(rel_path_for(""), ".rupert/.folder.json");
        assert_eq!(
            rel_path_for("Boat/Engine/"),
            "Boat/Engine/.rupert/.folder.json"
        );
        assert_eq!(
            parse(br#"{"version":1,"favorite":true}"#),
            Some(FolderInfo {
                favorite: true,
                ..Default::default()
            })
        );
        assert_eq!(parse(br#"{"version":1}"#), None, "nothing set");
        assert_eq!(parse(b"garbage"), None);
        let fav = FolderInfo {
            favorite: true,
            ..Default::default()
        };
        assert_eq!(parse(&to_bytes(&fav)), Some(fav));
    }
}
