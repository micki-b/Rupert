//! Listing one folder of a source, without ever reading file contents.
//!
//! Everything here comes from directory enumeration and file attributes, so
//! online-only files (iCloud "Optimize Storage", OneDrive Files On-Demand)
//! are never downloaded just because Rupert looked at them.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;

use crate::error::{Error, Result};
use crate::file_kind::{FileKind, is_ignored_name};

// MARK: - Types

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CloudState {
    /// The file's contents are on this disk.
    Local,
    /// Only a placeholder is on disk; opening the file downloads it.
    CloudOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    /// Path relative to the source root, `/`-separated on every platform.
    pub rel_path: String,
    pub is_dir: bool,
    /// `None` for folders.
    pub kind: Option<FileKind>,
    /// Bytes; 0 for folders and when unknown.
    pub size: u64,
    /// Milliseconds since the Unix epoch.
    pub modified_ms: Option<i64>,
    pub cloud: CloudState,
}

// MARK: - Relative paths

/// Joins a `/`-separated path (from the UI) onto a source root, refusing
/// anything that could escape the root.
pub fn resolve(root: &Path, rel: &str) -> Result<PathBuf> {
    let mut path = root.to_path_buf();
    for part in rel.split('/').filter(|p| !p.is_empty()) {
        let mut components = Path::new(part).components();
        match (components.next(), components.next()) {
            // A backslash is a separator on Windows but an ordinary
            // character in macOS and Linux file names.
            (Some(Component::Normal(c)), None) if !(cfg!(windows) && part.contains('\\')) => {
                path.push(c)
            }
            _ => return Err(Error::InvalidPath(rel.to_string())),
        }
    }
    Ok(path)
}

/// The inverse of [`resolve`]: `root/a/b` → `"a/b"`. `None` if `path` is not
/// inside `root`.
pub fn relative(root: &Path, path: &Path) -> Option<String> {
    let rest = path.strip_prefix(root).ok()?;
    let parts: Vec<_> = rest
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    Some(parts.join("/"))
}

fn join_rel(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_string()
    } else {
        format!("{parent}/{name}")
    }
}

// MARK: - Listing

/// Every folder under `root` (its own hidden `.rupert` folders aside), as
/// paths relative to it, from directory listings only: nothing is opened,
/// so online-only files stay where they are. Unreadable folders are skipped.
pub fn all_dirs(root: &Path) -> Vec<String> {
    fn walk(root: &Path, rel: &str, out: &mut Vec<String>) {
        let Ok(entries) = list_dir(root, rel, false) else {
            return;
        };
        for e in entries.into_iter().filter(|e| e.is_dir) {
            out.push(e.rel_path.clone());
            walk(root, &e.rel_path, out);
        }
    }
    let mut out = Vec::new();
    walk(root, "", &mut out);
    out
}

/// Lists the folders and files directly inside `rel` (not recursive).
/// Folders come first, then files, each sorted case-insensitively. Unless
/// `show_all_types` is set, only document files are included.
pub fn list_dir(root: &Path, rel: &str, show_all_types: bool) -> Result<Vec<Entry>> {
    let dir = resolve(root, rel)?;
    let mut entries = Vec::new();
    // A drive that streams files without marking them (Google Drive on
    // Windows): everything on it counts as online-only.
    let streamed = crate::cloud::streams_on_demand(&dir);

    for item in fs::read_dir(&dir)? {
        let Ok(item) = item else { continue };
        let raw_name = item.file_name().to_string_lossy().into_owned();
        if is_ignored_name(&raw_name) {
            continue;
        }

        // Pre-Sonoma iCloud placeholder: ".Name.pdf.icloud" stands for "Name.pdf".
        let (name, placeholder) = match icloud_placeholder_name(&raw_name) {
            Some(real) => (real, true),
            None => (raw_name, false),
        };
        if name.starts_with('.') {
            continue;
        }

        // `DirEntry::metadata` doesn't follow symlinks and, on Windows, comes
        // from the directory listing itself, so it never opens the file.
        let Ok(mut meta) = item.metadata() else {
            continue;
        };
        if meta.file_type().is_symlink() {
            match fs::metadata(item.path()) {
                Ok(target) => meta = target,
                Err(_) => continue, // broken link
            }
        }
        if is_hidden(&meta) {
            continue;
        }

        let is_dir = meta.is_dir();
        // A Finder alias is a pointer, not a document (its "PDF" is bookmark
        // data). Told from its Finder flags, without reading the file.
        if !is_dir && is_alias(&item.path()) {
            continue;
        }
        let kind = (!is_dir).then(|| FileKind::from_path(&name));
        if let Some(kind) = kind
            && !show_all_types
            && !kind.is_document()
        {
            continue;
        }

        let cloud = if placeholder || (!is_dir && (streamed || is_cloud_only(&meta))) {
            CloudState::CloudOnly
        } else {
            CloudState::Local
        };

        entries.push(Entry {
            rel_path: join_rel(rel.trim_matches('/'), &name),
            name,
            is_dir,
            kind,
            size: if is_dir || placeholder { 0 } else { meta.len() },
            modified_ms: meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as i64),
            cloud,
        });
    }

    entries.sort_by_cached_key(|e| (!e.is_dir, e.name.to_lowercase()));
    Ok(entries)
}

/// A folder in the sidebar tree, and whether it can be expanded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeFolder {
    pub name: String,
    pub rel_path: String,
    /// Holds a folder that [`list_dir`] would show.
    pub has_subfolders: bool,
}

/// The folders directly inside `rel`, sorted as [`list_dir`] sorts them,
/// each with whether it holds folders of its own (so the tree only offers
/// to expand those). One more directory listing per folder: names and
/// attributes only, nothing is opened.
pub fn list_folders(root: &Path, rel: &str) -> Result<Vec<TreeFolder>> {
    Ok(list_dir(root, rel, false)?
        .into_iter()
        .filter(|e| e.is_dir)
        .map(|e| TreeFolder {
            has_subfolders: resolve(root, &e.rel_path).is_ok_and(|p| holds_folder(&p)),
            name: e.name,
            rel_path: e.rel_path,
        })
        .collect())
}

/// Whether `dir` holds a folder that [`list_dir`] would list, stopping at
/// the first one. Unreadable counts as empty.
fn holds_folder(dir: &Path) -> bool {
    let Ok(items) = fs::read_dir(dir) else {
        return false;
    };
    items.flatten().any(|item| {
        let name = item.file_name().to_string_lossy().into_owned();
        if is_ignored_name(&name) || name.starts_with('.') {
            return false;
        }
        // Files are told apart from the listing itself, without a lookup.
        match item.file_type() {
            Ok(t) if t.is_file() => return false,
            Err(_) => return false,
            Ok(_) => {}
        }
        let meta = match item.metadata() {
            Ok(m) if m.file_type().is_symlink() => fs::metadata(item.path()),
            other => other,
        };
        meta.is_ok_and(|m| m.is_dir() && !is_hidden(&m))
    })
}

/// Whether a single file is online-only, read from its parent's directory
/// listing (the same no-download path `list_dir` uses).
pub fn cloud_state(path: &Path) -> Result<CloudState> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::InvalidPath(path.display().to_string()))?;
    if crate::cloud::streams_on_demand(parent) && fs::symlink_metadata(path)?.is_file() {
        return Ok(CloudState::CloudOnly);
    }
    let name = path
        .file_name()
        .ok_or_else(|| Error::InvalidPath(path.display().to_string()))?;
    for item in fs::read_dir(parent)?.flatten() {
        let raw = item.file_name();
        if raw == name {
            let meta = item.metadata()?;
            return Ok(if is_cloud_only(&meta) {
                CloudState::CloudOnly
            } else {
                CloudState::Local
            });
        }
        if icloud_placeholder_name(&raw.to_string_lossy()).as_deref()
            == Some(&*name.to_string_lossy())
        {
            return Ok(CloudState::CloudOnly);
        }
    }
    Err(Error::Io(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("{} not found", path.display()),
    )))
}

// MARK: - Platform attributes
//
// The decoders are compiled on every platform so their tests run in CI
// everywhere; each OS only calls its own.

/// macOS `SF_DATALESS`: the file is a placeholder whose data lives in the
/// cloud (APFS dataless file, used by iCloud Drive and File Provider apps
/// such as OneDrive).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const SF_DATALESS: u32 = 0x4000_0000;

/// Windows Cloud Files attributes that mean "reading this will download it".
#[cfg_attr(not(windows), allow(dead_code))]
const FILE_ATTRIBUTE_OFFLINE: u32 = 0x0000_1000;
#[cfg_attr(not(windows), allow(dead_code))]
const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
#[cfg_attr(not(windows), allow(dead_code))]
const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
#[cfg_attr(not(windows), allow(dead_code))]
const FILE_ATTRIBUTE_HIDDEN: u32 = 0x0000_0002;
#[cfg_attr(not(windows), allow(dead_code))]
const FILE_ATTRIBUTE_SYSTEM: u32 = 0x0000_0004;

#[cfg_attr(not(any(target_os = "macos", target_os = "ios")), allow(dead_code))]
fn dataless_flags(flags: u32) -> bool {
    flags & SF_DATALESS != 0
}

#[cfg_attr(not(windows), allow(dead_code))]
fn cloud_only_attributes(attrs: u32) -> bool {
    attrs
        & (FILE_ATTRIBUTE_OFFLINE
            | FILE_ATTRIBUTE_RECALL_ON_OPEN
            | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS)
        != 0
}

#[cfg_attr(not(windows), allow(dead_code))]
fn hidden_attributes(attrs: u32) -> bool {
    attrs & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0
}

#[cfg(target_os = "macos")]
fn is_cloud_only(meta: &fs::Metadata) -> bool {
    use std::os::macos::fs::MetadataExt;
    dataless_flags(meta.st_flags())
}

/// iOS File Provider folders (iCloud Drive, OneDrive) use the same
/// dataless files; older iCloud placeholders are `.name.icloud` files.
#[cfg(target_os = "ios")]
fn is_cloud_only(meta: &fs::Metadata) -> bool {
    use std::os::ios::fs::MetadataExt;
    dataless_flags(meta.st_flags())
}

#[cfg(windows)]
fn is_cloud_only(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    cloud_only_attributes(meta.file_attributes())
}

/// Linux sync clients keep full copies, so nothing is ever online-only.
#[cfg(not(any(target_os = "macos", target_os = "ios", windows)))]
fn is_cloud_only(_meta: &fs::Metadata) -> bool {
    false
}

#[cfg(windows)]
fn is_hidden(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    hidden_attributes(meta.file_attributes())
}

/// Elsewhere "hidden" means a leading dot, which the listing already skips.
#[cfg(not(windows))]
fn is_hidden(_meta: &fs::Metadata) -> bool {
    false
}

/// Whether a file is a Finder alias: the "is alias" Finder flag (0x8000 in
/// `com.apple.FinderInfo`). An extended attribute, so an online-only file
/// isn't downloaded to tell.
#[cfg(target_os = "macos")]
pub fn is_alias(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c_path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    let mut info = [0u8; 32];
    // SAFETY: NUL-terminated path and name, a buffer of the size given.
    let n = unsafe {
        libc::getxattr(
            c_path.as_ptr(),
            c"com.apple.FinderInfo".as_ptr(),
            info.as_mut_ptr().cast(),
            info.len(),
            0,
            libc::XATTR_NOFOLLOW,
        )
    };
    n >= 10 && u16::from_be_bytes([info[8], info[9]]) & 0x8000 != 0
}

/// Elsewhere aliases are other files (Windows shortcuts are `.lnk`, not a
/// document kind).
#[cfg(not(target_os = "macos"))]
pub fn is_alias(_path: &Path) -> bool {
    false
}

fn icloud_placeholder_name(name: &str) -> Option<String> {
    let inner = name.strip_prefix('.')?.strip_suffix(".icloud")?;
    (!inner.is_empty()).then(|| inner.to_string())
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn finder_aliases_are_left_out() {
        use std::os::unix::ffi::OsStrExt;
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("bill.pdf"), b"%PDF-1.4").unwrap();
        let alias = dir.path().join("bill alias.pdf");
        fs::write(&alias, b"book\0\0\0\0mark\0\0\0\0").unwrap();
        // As Finder marks an alias: flag 0x8000 at bytes 8–9 of FinderInfo.
        let mut info = [0u8; 32];
        info[8] = 0x80;
        let c_path = std::ffi::CString::new(alias.as_os_str().as_bytes()).unwrap();
        // SAFETY: NUL-terminated path and name, a buffer of the size given.
        let set = unsafe {
            libc::setxattr(
                c_path.as_ptr(),
                c"com.apple.FinderInfo".as_ptr(),
                info.as_ptr().cast(),
                info.len(),
                0,
                0,
            )
        };
        assert_eq!(set, 0);
        assert!(is_alias(&alias));
        assert!(!is_alias(&dir.path().join("bill.pdf")));
        assert_eq!(
            names(&list_dir(dir.path(), "", false).unwrap()),
            ["bill.pdf"]
        );
    }

    fn names(entries: &[Entry]) -> Vec<&str> {
        entries.iter().map(|e| e.name.as_str()).collect()
    }

    fn fixture() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("Taxes/2025")).unwrap();
        fs::create_dir(root.join("archive")).unwrap();
        fs::create_dir(root.join(".rupert")).unwrap();
        for f in [
            "b-scan.pdf",
            "A-receipt.JPG",
            "setup.exe",
            ".DS_Store",
            ".hidden.pdf",
            "Taxes/W-2.pdf",
        ] {
            fs::write(root.join(f), b"x").unwrap();
        }
        dir
    }

    #[test]
    fn lists_documents_folders_first_sorted() {
        let dir = fixture();
        let entries = list_dir(dir.path(), "", false).unwrap();
        assert_eq!(
            names(&entries),
            ["archive", "Taxes", "A-receipt.JPG", "b-scan.pdf"]
        );
        let taxes = &entries[1];
        assert!(taxes.is_dir && taxes.kind.is_none() && taxes.rel_path == "Taxes");
        let scan = &entries[3];
        assert_eq!(scan.kind, Some(FileKind::Pdf));
        assert_eq!(scan.size, 1);
        assert_eq!(scan.cloud, CloudState::Local);
        assert!(scan.modified_ms.is_some());
    }

    #[test]
    fn show_all_types_includes_non_documents() {
        let dir = fixture();
        let entries = list_dir(dir.path(), "", true).unwrap();
        assert!(names(&entries).contains(&"setup.exe"));
        assert!(!names(&entries).contains(&".DS_Store"));
    }

    #[test]
    fn nested_rel_paths() {
        let dir = fixture();
        let entries = list_dir(dir.path(), "Taxes", false).unwrap();
        assert_eq!(names(&entries), ["2025", "W-2.pdf"]);
        assert_eq!(entries[1].rel_path, "Taxes/W-2.pdf");
        assert_eq!(entries[0].rel_path, "Taxes/2025");
    }

    #[test]
    fn tree_folders_know_whether_they_hold_folders() {
        let dir = fixture();
        let root = dir.path();
        // Only hidden or ignored folders, or only files: nothing to expand.
        fs::create_dir_all(root.join("archive/.rupert")).unwrap();
        fs::write(root.join("archive/old.pdf"), b"x").unwrap();
        fs::create_dir(root.join("Empty")).unwrap();
        // A link to a folder counts as one, as in the listing.
        #[cfg(unix)]
        {
            fs::create_dir(root.join("Links")).unwrap();
            std::os::unix::fs::symlink(root.join("Taxes"), root.join("Links/taxes")).unwrap();
        }
        let folders = list_folders(root, "").unwrap();
        let got: Vec<(&str, bool)> = folders
            .iter()
            .map(|f| (f.name.as_str(), f.has_subfolders))
            .collect();
        let mut want = vec![("archive", false), ("Empty", false)];
        #[cfg(unix)]
        want.push(("Links", true));
        want.push(("Taxes", true));
        assert_eq!(got, want);
        assert_eq!(folders.last().unwrap().rel_path, "Taxes");
        let inner = list_folders(root, "Taxes").unwrap();
        assert_eq!(inner.len(), 1);
        assert_eq!(
            (inner[0].rel_path.as_str(), inner[0].has_subfolders),
            ("Taxes/2025", false)
        );
    }

    #[test]
    fn resolve_rejects_escapes() {
        let root = Path::new("/lib");
        assert_eq!(resolve(root, "a/b").unwrap(), Path::new("/lib/a/b"));
        assert_eq!(resolve(root, "").unwrap(), Path::new("/lib"));
        for bad in ["..", "a/../../etc", "./a"] {
            assert!(resolve(root, bad).is_err(), "{bad}");
        }
        let odd = resolve(root, "Scans/TITLE 4;\\ BOAT.pdf");
        if cfg!(windows) {
            assert!(odd.is_err());
            assert!(resolve(root, "a\\..\\b").is_err());
        } else {
            assert_eq!(odd.unwrap(), Path::new("/lib/Scans/TITLE 4;\\ BOAT.pdf"));
        }
    }

    #[test]
    fn relative_round_trips() {
        let root = Path::new("/lib");
        assert_eq!(
            relative(root, Path::new("/lib/a/b")).as_deref(),
            Some("a/b")
        );
        assert_eq!(relative(root, Path::new("/lib")).as_deref(), Some(""));
        assert_eq!(relative(root, Path::new("/other")), None);
    }

    #[test]
    fn icloud_placeholders_map_to_real_names() {
        assert_eq!(
            icloud_placeholder_name(".Lease.pdf.icloud").as_deref(),
            Some("Lease.pdf")
        );
        assert_eq!(icloud_placeholder_name("Lease.pdf"), None);
        assert_eq!(icloud_placeholder_name("..icloud"), None);

        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(".Lease.pdf.icloud"), b"plist").unwrap();
        let entries = list_dir(dir.path(), "", false).unwrap();
        assert_eq!(names(&entries), ["Lease.pdf"]);
        assert_eq!(entries[0].cloud, CloudState::CloudOnly);
        assert_eq!(entries[0].size, 0);
    }

    #[test]
    fn decodes_platform_flags() {
        assert!(dataless_flags(0x4000_0000));
        assert!(!dataless_flags(0x0000_0020));
        assert!(cloud_only_attributes(0x0040_0000 | 0x20));
        assert!(cloud_only_attributes(0x1000));
        assert!(!cloud_only_attributes(0x0008_0000 | 0x20)); // pinned, local
        assert!(hidden_attributes(0x2));
        assert!(!hidden_attributes(0x20));
    }
}
