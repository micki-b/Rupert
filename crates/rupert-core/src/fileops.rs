//! File operations Rupert performs on the user's behalf: renaming, moving,
//! copying in and trashing documents. They change the real files right away, take the
//! document's sidecar along, and never overwrite anything.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::catalog;
use crate::error::{Error, Result};
use crate::file_kind::{FileKind, is_ignored_name};
use crate::i18n::{tr, trf};
use crate::listing::{CloudState, cloud_state, list_dir};
use crate::sidecar;
use crate::source::{Provider, Source};

/// Longest file name Rupert creates (bytes, before the extension); well
/// under every platform's limit, and short enough for synced paths.
const MAX_NAME_BYTES: usize = 150;

/// Moves and/or renames the document at `from` to `dest_dir/name`, keeping
/// its extension. If that name is taken, " (2)", " (3)", … is added. The
/// sidecar (if any) moves too. Returns the new path.
pub fn move_document(from: &Path, dest_dir: &Path, name: &str) -> Result<PathBuf> {
    if !from.is_file() {
        return Err(Error::InvalidPath(from.display().to_string()));
    }
    if !dest_dir.is_dir() {
        return Err(Error::NotADirectory(dest_dir.to_path_buf()));
    }
    let ext = from
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = clean_name(name, &ext);
    if stem.is_empty() {
        return Err(Error::InvalidValue(tr("the file name is empty").into()));
    }

    let target = free_name(from, dest_dir, &stem, &ext);
    if target == from {
        return Ok(target); // nothing to do
    }
    move_with_sidecar(from, &target, true)?;
    Ok(target)
}

/// `dest_dir/stem.ext`, or with " (2)", " (3)", … added if that's taken by
/// something other than `from` itself. `from` if it already is that file.
fn free_name(from: &Path, dest_dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let with_ext = |s: &str| {
        if ext.is_empty() {
            s.to_string()
        } else {
            format!("{s}.{ext}")
        }
    };
    let mut target = dest_dir.join(with_ext(stem));
    let mut n = 2;
    while fs::symlink_metadata(&target).is_ok() {
        if same_file(from, &target) {
            return from.to_path_buf();
        }
        target = dest_dir.join(with_ext(&format!("{stem} ({n})")));
        n += 1;
    }
    target
}

/// Moves a document to `target` and its sidecar (if any) along with it.
/// `copy_across_disks`: copy and delete when a rename can't cross volumes
/// (never for online-only files: copying reads them).
/// If the sidecar can't follow, the document is moved back, so the two are
/// never separated.
fn move_with_sidecar(from: &Path, target: &Path, copy_across_disks: bool) -> Result<()> {
    let old_side = sidecar::path_for(from)?;
    let new_side = sidecar::path_for(target)?;
    move_file(from, target, copy_across_disks)?;

    // The sidecar follows its document.
    if old_side.is_file() {
        let side_dir = new_side.parent().expect("sidecar has a parent");
        let made_dir = !side_dir.exists();
        let moved = (|| {
            if made_dir {
                fs::create_dir(side_dir)?;
                sidecar::hide(side_dir);
            }
            move_file(&old_side, &new_side, true)
        })();
        if let Err(e) = moved {
            if made_dir {
                let _ = fs::remove_dir(side_dir);
            }
            return match move_file(target, from, copy_across_disks) {
                Ok(()) => Err(Error::InvalidValue(trf(
                    "its details file couldn't be moved ({0}), so it was left where it was",
                    &[&e],
                ))),
                Err(back) => Err(Error::InvalidValue(trf(
                    "its details file couldn't be moved ({0}), and moving the document back \
                     failed too ({1}): it is at {2}, its details file still in {3}",
                    &[
                        &e,
                        &back,
                        &target.display(),
                        &old_side
                            .parent()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default(),
                    ],
                ))),
            };
        }
        if let Some(dir) = old_side.parent() {
            let _ = fs::remove_dir(dir); // only if now empty
        }
    }
    Ok(())
}

/// Rename, or (if allowed) copy and delete across volumes.
fn move_file(from: &Path, to: &Path, copy_across_disks: bool) -> Result<()> {
    match fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::CrossesDevices && !copy_across_disks => {
            Err(Error::InvalidValue(online_only_elsewhere().into()))
        }
        Err(e) if e.kind() == ErrorKind::CrossesDevices => {
            let len = fs::copy(from, to)?;
            if len != fs::metadata(from)?.len() {
                let _ = fs::remove_file(to);
                return Err(Error::InvalidValue(tr("copying the file failed").into()));
            }
            fs::remove_file(from)?;
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}

/// Whether two paths are the same file (e.g. a case-only rename on a
/// case-insensitive disk).
fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

/// A file name that's safe on macOS, Windows and Linux: no path separators
/// or reserved characters, no trailing dots or spaces, no doubled
/// extension, sensible length.
pub fn clean_name(name: &str, ext: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if !ext.is_empty() {
        let suffix = format!(".{}", ext.to_lowercase());
        if s.to_lowercase().ends_with(&suffix) {
            s.truncate(s.len() - suffix.len());
        }
    }
    let mut s = s
        .trim_matches(|c: char| c == '.' || c.is_whitespace())
        .to_string();
    if s.len() > MAX_NAME_BYTES {
        let mut cut = MAX_NAME_BYTES;
        while !s.is_char_boundary(cut) {
            cut -= 1;
        }
        s.truncate(cut);
        s = s.trim_end().to_string();
    }
    s
}

// MARK: - Moving to another folder

/// Why an online-only file can't go where it was asked to.
fn online_only_elsewhere() -> &'static str {
    tr(
        "it's online-only, and moving it out of its cloud folder would download it. Download it \
        first (open it once), then move it",
    )
}

/// Where a document or folder went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    /// Its path in the destination source.
    pub rel_path: String,
    pub is_dir: bool,
}

/// Moves the document (with its sidecar) or folder at `rel_path` in `from`
/// into the folder `dest_dir` of `to`, which may be another source. Its name
/// is kept, with " (2)" etc. added if taken. Its catalog entries move too,
/// so online-only documents keep their details and text in the index.
///
/// Nothing is read or downloaded. An online-only document (or a folder
/// holding one) only moves within its source, or between two sources of the
/// same cloud service; anything else would download it. Folders move only
/// within one disk (a rename), never by copying.
pub fn move_entry(from: &Source, rel_path: &str, to: &Source, dest_dir: &str) -> Result<Moved> {
    let rel_path = rel_path.trim_matches('/');
    let dest_dir = dest_dir.trim_matches('/');
    if rel_path.is_empty() {
        return Err(Error::InvalidPath(
            tr("a source itself can't be moved").into(),
        ));
    }
    if dest_dir.split('/').any(|p| p == sidecar::DIR_NAME) {
        return Err(Error::InvalidPath(dest_dir.into()));
    }
    let path = crate::listing::resolve(&from.root, rel_path)?;
    let dest = crate::listing::resolve(&to.root, dest_dir)?;
    // `symlink_metadata` only asks the file system; it doesn't open the file.
    let is_dir = fs::symlink_metadata(&path)?.is_dir();
    if !dest.is_dir() {
        return Err(Error::NotADirectory(dest));
    }
    let name = path
        .file_name()
        .ok_or_else(|| Error::InvalidPath(rel_path.into()))?
        .to_string_lossy()
        .into_owned();
    // Already there.
    if path.parent().is_some_and(|p| same_file(p, &dest)) {
        return Ok(Moved {
            rel_path: rel_path.into(),
            is_dir,
        });
    }
    if is_dir
        && let (Ok(p), Ok(d)) = (fs::canonicalize(&path), fs::canonicalize(&dest))
        && d.starts_with(&p)
    {
        return Err(Error::InvalidValue(trf(
            "“{0}” can't be moved into itself",
            &[&name],
        )));
    }

    // Every document being moved (a folder: all of them, from its listing).
    let docs = if is_dir {
        let mut docs = Vec::new();
        walk_files(&from.root, rel_path, &mut docs)?;
        docs
    } else {
        vec![(rel_path.to_string(), cloud_state(&path)?)]
    };
    let stays_in_cloud =
        from.id == to.id || (from.provider == to.provider && from.provider != Provider::Local);
    if !stays_in_cloud
        && let Some((doc, _)) = docs.iter().find(|(_, c)| *c == CloudState::CloudOnly)
    {
        let doc_name = doc.rsplit('/').next().unwrap_or(doc);
        return Err(Error::InvalidValue(trf(
            "Can't move “{0}”: {1}.",
            &[&doc_name, &online_only_elsewhere()],
        )));
    }

    let target = if is_dir {
        free_name(&path, &dest, &name, "")
    } else {
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| name.clone());
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default();
        free_name(&path, &dest, &stem, &ext)
    };
    let new_rel = crate::listing::relative(&to.root, &target)
        .ok_or_else(|| Error::InvalidPath(target.display().to_string()))?;
    let renamed = |old: &str| format!("{new_rel}{}", &old[rel_path.len()..]);

    // Catalog entries are written at the new paths before the move, so the
    // indexer finds them as soon as it sees the moved documents (and drops
    // the old ones when it sees them gone).
    let mut written = Vec::new();
    if from.shares_catalog() && to.shares_catalog() {
        for (doc, _) in &docs {
            if let Some(mut entry) = catalog::read(&from.root, doc)? {
                entry.rel_path = renamed(doc);
                catalog::write(&to.root, &entry)?;
                written.push(entry.rel_path);
            }
        }
    }

    let result = if is_dir {
        fs::rename(&path, &target).map_err(|e| {
            if e.kind() == ErrorKind::CrossesDevices {
                Error::InvalidValue(trf(
                    "“{0}” is a folder on another disk. Folders can be moved only within the \
                     same disk; move it in the Finder or File Explorer instead",
                    &[&name],
                ))
            } else {
                e.into()
            }
        })
    } else {
        let local = docs[0].1 == CloudState::Local;
        move_with_sidecar(&path, &target, local)
    };
    if let Err(e) = result {
        for rel in &written {
            let _ = catalog::remove(&to.root, rel);
        }
        return Err(e);
    }
    for (doc, _) in &docs {
        let _ = catalog::remove(&from.root, doc);
    }
    Ok(Moved {
        rel_path: new_rel,
        is_dir,
    })
}

// MARK: - Moving back (Undo, #104)

/// Undoes a move: puts what's now at `now_rel` in `now` back at `was_rel`
/// in `was`, under its old name. Only if it's still where the move left it
/// and its old place is free; otherwise nothing is touched and the error
/// says why. Like any move, its sidecar and catalog entries go along.
pub fn move_back(now: &Source, now_rel: &str, was: &Source, was_rel: &str) -> Result<Moved> {
    let now_rel = now_rel.trim_matches('/');
    let was_rel = was_rel.trim_matches('/');
    let here = crate::listing::resolve(&now.root, now_rel)?;
    let name_of = |rel: &str| rel.rsplit('/').next().unwrap_or(rel).to_string();
    if fs::symlink_metadata(&here).is_err() {
        return Err(Error::InvalidValue(trf(
            "“{0}” isn't where Rupert put it any more",
            &[&name_of(now_rel)],
        )));
    }
    let there = crate::listing::resolve(&was.root, was_rel)?;
    if fs::symlink_metadata(&there).is_ok() && !same_file(&here, &there) {
        return Err(Error::InvalidValue(trf(
            "something else is called “{0}” there now",
            &[&name_of(was_rel)],
        )));
    }
    let was_dir = was_rel.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let moved = move_entry(now, now_rel, was, was_dir)?;
    // It came in under another name (" (2)") or was renamed by the filing.
    if moved.rel_path != was_rel {
        return rename_entry(was, &moved.rel_path, &name_of(was_rel));
    }
    Ok(moved)
}

// MARK: - Renaming

/// Characters no file name may hold on at least one of macOS, Windows and
/// Linux (libraries sync between them).
const FORBIDDEN: &[char] = &['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// Names Windows keeps for devices, with or without an extension.
const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Checks a new name as typed, before anything is tried: the reason it's
/// refused, in the user's language. Names are taken as they are, never
/// quietly changed.
pub fn check_name(name: &str) -> Result<()> {
    let refuse = |why: String| Err(Error::InvalidValue(why));
    if name.trim().is_empty() {
        return refuse(tr("The name is empty.").into());
    }
    if let Some(c) = name
        .chars()
        .find(|c| FORBIDDEN.contains(c) || c.is_control())
    {
        let shown = if c.is_control() {
            "?".to_string()
        } else {
            c.to_string()
        };
        return refuse(trf(
            "Names can't contain “{0}”: it isn't allowed in file names on every computer \
             (/ \\ : * ? \" < > | aren't).",
            &[&shown],
        ));
    }
    if name.starts_with('.') {
        return refuse(tr("Names can't start with a dot: the file would be hidden.").into());
    }
    if name.ends_with('.')
        || name.ends_with(char::is_whitespace)
        || name.starts_with(char::is_whitespace)
    {
        return refuse(tr("Names can't start or end with a space, or end with a dot.").into());
    }
    let base = name
        .split('.')
        .next()
        .unwrap_or(name)
        .trim()
        .to_ascii_uppercase();
    if RESERVED.contains(&base.as_str()) {
        return refuse(trf("“{0}” is a name Windows keeps for itself.", &[&base]));
    }
    if name.len() > 255 {
        return refuse(tr("The name is too long.").into());
    }
    if name.eq_ignore_ascii_case(sidecar::DIR_NAME) || is_ignored_name(name) {
        return refuse(trf("“{0}” is a name Rupert keeps for itself.", &[&name]));
    }
    Ok(())
}

/// Renames the document (with its sidecar) or folder at `rel_path` in
/// `source` to `new_name`, in the same folder. Never replaces anything: a
/// taken name is refused (a change of case only is allowed). Its catalog
/// entries follow, and nothing is read or downloaded, so online-only files
/// rename like any other.
pub fn rename_entry(source: &Source, rel_path: &str, new_name: &str) -> Result<Moved> {
    let rel_path = rel_path.trim_matches('/');
    if rel_path.is_empty() {
        return Err(Error::InvalidPath(
            tr("a source itself can't be renamed here").into(),
        ));
    }
    check_name(new_name)?;
    let path = crate::listing::resolve(&source.root, rel_path)?;
    let is_dir = fs::symlink_metadata(&path)?.is_dir();
    let parent = path
        .parent()
        .ok_or_else(|| Error::InvalidPath(rel_path.into()))?;
    let target = parent.join(new_name);
    if target == path {
        return Ok(Moved {
            rel_path: rel_path.into(),
            is_dir,
        });
    }
    if fs::symlink_metadata(&target).is_ok() && !same_file(&path, &target) {
        return Err(Error::InvalidValue(trf(
            "“{0}” is already taken in this folder. Choose another name.",
            &[&new_name],
        )));
    }
    let new_rel = crate::listing::relative(&source.root, &target)
        .ok_or_else(|| Error::InvalidPath(target.display().to_string()))?;
    let renamed = |old: &str| format!("{new_rel}{}", &old[rel_path.len()..]);

    let docs = if is_dir {
        let mut docs = Vec::new();
        walk_files(&source.root, rel_path, &mut docs)?;
        docs
    } else {
        vec![(rel_path.to_string(), cloud_state(&path)?)]
    };
    // As when moving: the catalog first, so the indexer finds it at once.
    let mut written = Vec::new();
    if source.shares_catalog() {
        for (doc, _) in &docs {
            if let Some(mut entry) = catalog::read(&source.root, doc)? {
                entry.rel_path = renamed(doc);
                catalog::write(&source.root, &entry)?;
                written.push(entry.rel_path);
            }
        }
    }
    let result = if is_dir {
        fs::rename(&path, &target).map_err(Error::from)
    } else {
        // Same folder: a rename, never a copy.
        move_with_sidecar(&path, &target, false)
    };
    if let Err(e) = result {
        for rel in &written {
            let _ = catalog::remove(&source.root, rel);
        }
        return Err(e);
    }
    // A change of case only leaves the entries at the same (case-folded)
    // path on some disks: remove the old ones only if they're different.
    for (doc, _) in &docs {
        if !written.iter().any(|w| w == doc) {
            let _ = catalog::remove(&source.root, doc);
        }
    }
    Ok(Moved {
        rel_path: new_rel,
        is_dir,
    })
}

/// Makes the folder `name` inside `parent_rel` of `source` (#63's New
/// folder…), with the same name rules as renaming. Returns its path.
pub fn create_folder(source: &Source, parent_rel: &str, name: &str) -> Result<String> {
    check_name(name)?;
    let parent_rel = parent_rel.trim_matches('/');
    if parent_rel.split('/').any(|p| p == sidecar::DIR_NAME) {
        return Err(Error::InvalidPath(parent_rel.into()));
    }
    let parent = crate::listing::resolve(&source.root, parent_rel)?;
    if !parent.is_dir() {
        return Err(Error::NotADirectory(parent));
    }
    let target = parent.join(name);
    match fs::create_dir(&target) {
        Ok(()) => {}
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            return Err(Error::InvalidValue(trf(
                "“{0}” is already taken in this folder. Choose another name.",
                &[&name],
            )));
        }
        Err(e) => return Err(e.into()),
    }
    crate::listing::relative(&source.root, &target)
        .ok_or_else(|| Error::InvalidPath(target.display().to_string()))
}

/// Whether `rel_path` is the folder `dir` or inside it.
pub fn is_within(rel_path: &str, dir: &str) -> bool {
    let (rel_path, dir) = (rel_path.trim_matches('/'), dir.trim_matches('/'));
    dir.is_empty() || rel_path == dir || rel_path.starts_with(&format!("{dir}/"))
}

/// Every file under `rel_dir` with whether it's online-only, from directory
/// listings only (every type, hidden `.rupert` folders aside).
pub(crate) fn walk_files(
    root: &Path,
    rel_dir: &str,
    out: &mut Vec<(String, CloudState)>,
) -> Result<()> {
    for e in list_dir(root, rel_dir, true)? {
        if e.is_dir {
            walk_files(root, &e.rel_path, out)?;
        } else {
            out.push((e.rel_path, e.cloud));
        }
    }
    Ok(())
}

// MARK: - Copying files in

/// Copies a file dropped onto Rupert from another app (its `name` and
/// contents) into `dest_dir`. It keeps its name, with " (2)" etc. added if
/// that's taken, and its modification time. With `only_documents`, files
/// Rupert wouldn't show there (see [`FileKind::is_document`]) are refused.
///
/// The file is written under a hidden name first and renamed when complete,
/// so the indexer and the inbox never see half of it. Returns its path.
pub fn copy_in(
    dest_dir: &Path,
    name: &str,
    contents: &[u8],
    modified: Option<SystemTime>,
    only_documents: bool,
) -> Result<PathBuf> {
    if !dest_dir.is_dir() {
        return Err(Error::NotADirectory(dest_dir.to_path_buf()));
    }
    // Only the last part, in case a path came along.
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let name_path = Path::new(name);
    let ext = name_path
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = clean_name(name, &ext);
    if stem.is_empty() || name.starts_with('.') || is_ignored_name(name) {
        return Err(Error::InvalidValue(
            tr("it's a hidden or system file").into(),
        ));
    }
    if only_documents && !FileKind::from_path(name_path).is_document() {
        return Err(Error::InvalidValue(
            tr(
                "it isn't a kind of document Rupert shows in this source. To add it, turn on \
                “Show all file types” for the source first",
            )
            .into(),
        ));
    }

    let part = dest_dir.join(format!(".{stem}.rupert-copy"));
    let written = (|| -> Result<PathBuf> {
        let mut file = fs::File::create_new(&part)?;
        file.write_all(contents)?;
        if let Some(time) = modified {
            file.set_modified(time)?;
        }
        file.sync_all()?;
        drop(file);
        let target = free_name(&part, dest_dir, &stem, &ext);
        fs::rename(&part, &target)?;
        Ok(target)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    written
}

// MARK: - Trash

/// Moves the document at `rel_path` (with its sidecar), or a whole folder,
/// to the system Trash / Recycle Bin. A source's own root can't be trashed
/// (it's removed from Rupert instead). Nothing is read or downloaded: an
/// online-only file is moved as it is, and its cloud service keeps it with
/// its deleted items. Returns whether it was a folder.
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub fn trash(root: &Path, rel_path: &str) -> Result<bool> {
    trash_with(root, rel_path, &|path| {
        trash_context()
            .delete(path)
            .map_err(|e| Error::InvalidValue(trf("couldn't move it to the trash: {0}", &[&e])))
    })
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn trash_context() -> trash::TrashContext {
    #[allow(unused_mut)]
    let mut ctx = trash::TrashContext::default();
    // NSFileManager rather than asking the Finder: no automation prompt.
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        ctx.set_delete_method(DeleteMethod::NsFileManager);
    }
    ctx
}

/// [`trash`] with the deleting done by `delete` (tests use a stand-in).
#[cfg_attr(any(target_os = "ios", target_os = "android"), allow(dead_code))]
fn trash_with(root: &Path, rel_path: &str, delete: &dyn Fn(&Path) -> Result<()>) -> Result<bool> {
    if rel_path.trim_matches('/').is_empty() {
        return Err(Error::InvalidPath(
            tr("a source itself can't be moved to the trash").into(),
        ));
    }
    let path = crate::listing::resolve(root, rel_path)?;
    // `symlink_metadata` only asks the file system; it doesn't open the file.
    let is_dir = fs::symlink_metadata(&path)?.is_dir();
    delete(&path)?;
    if !is_dir {
        // The sidecar follows its document. The document is already gone,
        // so a sidecar that won't go is left (it reattaches if the file
        // comes back) rather than reported.
        let side = sidecar::path_for(&path)?;
        if side.is_file()
            && delete(&side).is_ok()
            && let Some(dir) = side.parent()
        {
            let _ = fs::remove_dir(dir); // only if now empty
        }
    }
    Ok(is_dir)
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_folders_but_never_twice() {
        let dir = tempfile::tempdir().unwrap();
        let src = Source {
            id: "s".into(),
            name: "S".into(),
            root: dir.path().to_path_buf(),
            provider: Provider::Local,
            show_all_types: false,
            download_online_only: false,
            offline: false,
            bookmark: None,
        };
        assert_eq!(create_folder(&src, "", "Boats").unwrap(), "Boats");
        assert_eq!(
            create_folder(&src, "Boats", "Sol y Mar").unwrap(),
            "Boats/Sol y Mar"
        );
        assert!(dir.path().join("Boats/Sol y Mar").is_dir());
        assert!(create_folder(&src, "Boats", "Sol y Mar").is_err(), "taken");
        assert!(create_folder(&src, "Boats", "a/b").is_err(), "bad name");
        assert!(
            create_folder(&src, "Nowhere", "x").is_err(),
            "no such parent"
        );
    }

    #[test]
    fn names_are_checked_before_renaming() {
        assert!(check_name("2026-03-01 Water bill.pdf").is_ok());
        assert!(check_name("Rechnung für März.pdf").is_ok());
        for bad in [
            "",
            "  ",
            "a/b",
            "a:b",
            "a\\b",
            "what?",
            "x|y",
            "\"q\"",
            ".hidden",
            "trailing.",
            " lead",
            "tail ",
            "CON",
            "nul.txt",
            "Com1.pdf",
            ".rupert",
        ] {
            assert!(check_name(bad).is_err(), "{bad:?} should be refused");
        }
        assert!(check_name(&"x".repeat(256)).is_err());
        assert!(
            check_name("Console.pdf").is_ok(),
            "only the exact device names"
        );
    }

    #[test]
    fn rename_takes_the_sidecar_and_catalog_and_never_replaces() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("Bills")).unwrap();
        fs::write(root.join("Bills/scan.pdf"), b"%PDF").unwrap();
        fs::write(root.join("Bills/other.pdf"), b"%PDF").unwrap();
        let side = sidecar::path_for(&root.join("Bills/scan.pdf")).unwrap();
        fs::create_dir_all(side.parent().unwrap()).unwrap();
        fs::write(&side, "{}").unwrap();
        let src = Source {
            id: "s".into(),
            name: "S".into(),
            root: root.to_path_buf(),
            provider: Provider::OneDrive,
            show_all_types: false,
            download_online_only: false,
            offline: false,
            bookmark: None,
        };
        catalog::write(
            root,
            &catalog::CatalogEntry::new(
                "Bills/scan.pdf",
                4,
                Some(1),
                Default::default(),
                crate::meta::Storage::None,
                Some("text".into()),
            ),
        )
        .unwrap();

        let moved = rename_entry(&src, "Bills/scan.pdf", "2026-03-01 Water bill.pdf").unwrap();
        assert_eq!(moved.rel_path, "Bills/2026-03-01 Water bill.pdf");
        assert!(root.join("Bills/2026-03-01 Water bill.pdf").is_file());
        assert!(
            sidecar::path_for(&root.join("Bills/2026-03-01 Water bill.pdf"))
                .unwrap()
                .is_file()
        );
        assert!(
            catalog::read(root, "Bills/2026-03-01 Water bill.pdf")
                .unwrap()
                .is_some()
        );
        assert!(catalog::read(root, "Bills/scan.pdf").unwrap().is_none());

        // Taken: refused, both files untouched.
        assert!(rename_entry(&src, "Bills/2026-03-01 Water bill.pdf", "other.pdf").is_err());
        assert!(root.join("Bills/other.pdf").is_file());

        // A folder, with what's inside.
        let moved = rename_entry(&src, "Bills", "Utilities").unwrap();
        assert!(moved.is_dir);
        assert!(root.join("Utilities/2026-03-01 Water bill.pdf").is_file());
        assert!(
            catalog::read(root, "Utilities/2026-03-01 Water bill.pdf")
                .unwrap()
                .is_some()
        );

        // A change of case only.
        rename_entry(&src, "Utilities/other.pdf", "Other.pdf").unwrap();
        assert!(
            fs::read_dir(root.join("Utilities"))
                .unwrap()
                .flatten()
                .any(|e| e.file_name() == "Other.pdf")
        );

        // Bad names never reach the disk; a source can't be renamed here.
        assert!(rename_entry(&src, "Utilities/Other.pdf", "a:b.pdf").is_err());
        assert!(rename_entry(&src, "", "x").is_err());
    }
    use crate::meta::DocMeta;

    #[test]
    fn cleans_names() {
        assert_eq!(
            clean_name("2026-04-29 Acme: auto / policy?", "pdf"),
            "2026-04-29 Acme auto policy"
        );
        assert_eq!(clean_name("Bill.PDF", "pdf"), "Bill");
        assert_eq!(clean_name("  ..Notes.  ", "txt"), "Notes");
        assert_eq!(clean_name(&"é".repeat(200), "pdf").len(), 150);
    }

    #[test]
    fn copies_in_keeping_name_and_time() {
        let dir = tempfile::tempdir().unwrap();
        let when = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        let first = copy_in(dir.path(), "Bill March.pdf", b"one", Some(when), true).unwrap();
        assert_eq!(first, dir.path().join("Bill March.pdf"));
        assert_eq!(fs::read(&first).unwrap(), b"one");
        assert_eq!(fs::metadata(&first).unwrap().modified().unwrap(), when);

        // Never overwrites; and only the name of a path is used.
        let second = copy_in(
            dir.path(),
            "../elsewhere/Bill March.pdf",
            b"two",
            None,
            true,
        )
        .unwrap();
        assert_eq!(second, dir.path().join("Bill March (2).pdf"));
        assert_eq!(fs::read(&first).unwrap(), b"one");

        // Nothing half-written is left behind.
        let names: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 2, "{names:?}");
    }

    #[test]
    fn copies_in_only_what_the_source_shows() {
        let dir = tempfile::tempdir().unwrap();
        assert!(copy_in(dir.path(), "archive.zip", b"z", None, true).is_err());
        assert!(copy_in(dir.path(), "archive.zip", b"z", None, false).is_ok());
        assert!(copy_in(dir.path(), ".DS_Store", b"", None, false).is_err());
        assert!(copy_in(dir.path(), ".hidden.pdf", b"", None, false).is_err());
        assert!(copy_in(&dir.path().join("missing"), "a.pdf", b"", None, true).is_err());
    }

    #[test]
    fn moves_with_sidecar_and_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let inbox = dir.path().join("Inbox");
        let dest = dir.path().join("Insurance");
        fs::create_dir_all(&inbox).unwrap();
        fs::create_dir_all(&dest).unwrap();
        let scan = inbox.join("scan001.jpg");
        fs::write(&scan, b"jpeg").unwrap();
        sidecar::write_meta(
            &scan,
            Some(DocMeta {
                title: Some("Acme".into()),
                ..Default::default()
            }),
            false,
            false,
        )
        .unwrap();
        fs::write(dest.join("Acme notice.jpg"), b"other").unwrap();

        let moved = move_document(&scan, &dest, "Acme notice").unwrap();
        assert_eq!(moved, dest.join("Acme notice (2).jpg"));
        assert_eq!(fs::read(&moved).unwrap(), b"jpeg");
        assert_eq!(
            fs::read(dest.join("Acme notice.jpg")).unwrap(),
            b"other",
            "not overwritten"
        );
        assert!(!scan.exists());
        let side = sidecar::read(&moved).unwrap().unwrap();
        assert_eq!(side.meta.unwrap().title.as_deref(), Some("Acme"));
        assert!(
            !inbox.join(".rupert").exists(),
            "empty sidecar folder removed"
        );

        // Renaming in place to its own name is a no-op.
        assert_eq!(
            move_document(&moved, &dest, "Acme notice (2)").unwrap(),
            moved
        );
    }

    #[test]
    fn moves_back_only_when_nothing_changed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("Inbox")).unwrap();
        fs::create_dir_all(root.join("Taxes")).unwrap();
        fs::write(root.join("Inbox/scan.pdf"), "%PDF").unwrap();
        let src = source("s", root, Provider::Local);
        // Filed: moved and renamed; then undone.
        let filed = move_document(
            &root.join("Inbox/scan.pdf"),
            &root.join("Taxes"),
            "2025 Return",
        )
        .unwrap();
        assert!(filed.ends_with("Taxes/2025 Return.pdf"));
        let back = move_back(&src, "Taxes/2025 Return.pdf", &src, "Inbox/scan.pdf").unwrap();
        assert_eq!(back.rel_path, "Inbox/scan.pdf");
        assert!(root.join("Inbox/scan.pdf").is_file());
        assert!(!root.join("Taxes/2025 Return.pdf").exists());

        // Gone meanwhile: nothing happens.
        assert!(move_back(&src, "Taxes/missing.pdf", &src, "Inbox/missing.pdf").is_err());
        // Its old place taken meanwhile: nothing happens.
        fs::write(root.join("Taxes/a.pdf"), "A").unwrap();
        fs::write(root.join("Inbox/a.pdf"), "new").unwrap();
        assert!(move_back(&src, "Taxes/a.pdf", &src, "Inbox/a.pdf").is_err());
        assert!(root.join("Taxes/a.pdf").is_file(), "left where it was");
        assert_eq!(fs::read_to_string(root.join("Inbox/a.pdf")).unwrap(), "new");
    }

    fn source(id: &str, root: &Path, provider: Provider) -> Source {
        Source {
            id: id.into(),
            name: id.into(),
            root: root.to_path_buf(),
            provider,
            show_all_types: false,
            download_online_only: false,
            offline: false,
            bookmark: None,
        }
    }

    fn titled(title: &str) -> DocMeta {
        DocMeta {
            title: Some(title.into()),
            ..Default::default()
        }
    }

    fn catalog_entry(rel: &str, title: &str) -> catalog::CatalogEntry {
        catalog::CatalogEntry::new(
            rel,
            4,
            Some(1_000),
            titled(title),
            crate::meta::Storage::Sidecar,
            Some("text".into()),
        )
    }

    #[test]
    fn move_takes_details_and_catalog_to_another_source() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let from = source("a", a.path(), Provider::OneDrive);
        let to = source("b", b.path(), Provider::OneDrive);
        fs::create_dir_all(a.path().join("Boat")).unwrap();
        fs::create_dir_all(b.path().join("Archive")).unwrap();
        let doc = a.path().join("Boat/Quote.docx");
        fs::write(&doc, b"word").unwrap();
        sidecar::write_meta(&doc, Some(titled("Quote")), false, false).unwrap();
        catalog::write(a.path(), &catalog_entry("Boat/Quote.docx", "Quote")).unwrap();
        fs::write(b.path().join("Archive/Quote.docx"), b"other").unwrap();

        let moved = move_entry(&from, "Boat/Quote.docx", &to, "Archive").unwrap();
        assert_eq!(
            moved,
            Moved {
                rel_path: "Archive/Quote (2).docx".into(),
                is_dir: false
            }
        );
        let new = b.path().join("Archive/Quote (2).docx");
        assert_eq!(fs::read(&new).unwrap(), b"word");
        assert_eq!(
            fs::read(b.path().join("Archive/Quote.docx")).unwrap(),
            b"other",
            "not overwritten"
        );
        // The details file followed; the emptied `.rupert` went away.
        let side = sidecar::read(&new).unwrap().unwrap();
        assert_eq!(side.meta.unwrap().title.as_deref(), Some("Quote"));
        assert!(!doc.exists());
        assert!(!a.path().join("Boat/.rupert").exists());
        // So did the catalog entry, under its new path.
        let entry = catalog::read(b.path(), "Archive/Quote (2).docx")
            .unwrap()
            .unwrap();
        assert_eq!(entry.meta.title.as_deref(), Some("Quote"));
        assert_eq!(entry.text.as_deref(), Some("text"));
        assert!(
            catalog::read(a.path(), "Boat/Quote.docx")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn move_into_a_local_source_leaves_no_catalog() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let from = source("a", a.path(), Provider::ICloud);
        let to = source("b", b.path(), Provider::Local);
        fs::write(a.path().join("bill.pdf"), b"%PDF").unwrap();
        catalog::write(a.path(), &catalog_entry("bill.pdf", "Bill")).unwrap();

        move_entry(&from, "bill.pdf", &to, "").unwrap();
        assert!(b.path().join("bill.pdf").is_file());
        assert!(!catalog::dir(b.path()).exists());
        assert!(catalog::read(a.path(), "bill.pdf").unwrap().is_none());
    }

    #[test]
    fn move_folders_with_everything_inside() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let src = source("a", root, Provider::OneDrive);
        fs::create_dir_all(root.join("Boat/Engine")).unwrap();
        fs::create_dir_all(root.join("Old")).unwrap();
        let doc = root.join("Boat/Engine/manual.pdf");
        fs::write(&doc, b"%PDF").unwrap();
        sidecar::write_meta(&doc, Some(titled("Manual")), false, false).unwrap();
        catalog::write(root, &catalog_entry("Boat/Engine/manual.pdf", "Manual")).unwrap();

        let moved = move_entry(&src, "Boat", &src, "Old").unwrap();
        assert_eq!(moved.rel_path, "Old/Boat");
        assert!(moved.is_dir);
        let new = root.join("Old/Boat/Engine/manual.pdf");
        assert!(new.is_file());
        assert!(sidecar::read(&new).unwrap().is_some(), "details came along");
        assert!(!root.join("Boat").exists());
        let entry = catalog::read(root, "Old/Boat/Engine/manual.pdf").unwrap();
        assert_eq!(entry.unwrap().meta.title.as_deref(), Some("Manual"));
        assert!(
            catalog::read(root, "Boat/Engine/manual.pdf")
                .unwrap()
                .is_none()
        );

        // Already in that folder: nothing happens.
        assert_eq!(
            move_entry(&src, "Old/Boat", &src, "Old").unwrap().rel_path,
            "Old/Boat"
        );
        // Not into itself, not the source itself, not into `.rupert`.
        assert!(move_entry(&src, "Old", &src, "Old/Boat/Engine").is_err());
        assert!(move_entry(&src, "Old", &src, "Old").is_err());
        assert!(move_entry(&src, "", &src, "Old").is_err());
        assert!(move_entry(&src, "Old/Boat", &src, ".rupert/catalog").is_err());
        assert!(move_entry(&src, "missing.pdf", &src, "Old").is_err());
        assert!(move_entry(&src, "Old/Boat", &src, "Old/Boat/Engine/manual.pdf").is_err());
    }

    #[test]
    fn a_document_stays_put_if_its_details_cant_follow() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let src = source("a", root, Provider::Local);
        fs::create_dir_all(root.join("In")).unwrap();
        fs::create_dir_all(root.join("Out")).unwrap();
        let doc = root.join("In/scan.pdf");
        fs::write(&doc, b"%PDF").unwrap();
        sidecar::write_meta(&doc, Some(titled("Scan")), false, false).unwrap();
        // A file where the destination's `.rupert` folder would go.
        fs::write(root.join("Out/.rupert"), b"in the way").unwrap();

        assert!(move_entry(&src, "In/scan.pdf", &src, "Out").is_err());
        assert!(doc.is_file(), "moved back");
        assert!(!root.join("Out/scan.pdf").exists());
        assert!(sidecar::read(&doc).unwrap().is_some());
    }

    #[test]
    fn within() {
        assert!(is_within("Boat/Inbox", "Boat"));
        assert!(is_within("Boat", "Boat"));
        assert!(is_within("Boat", ""));
        assert!(!is_within("Boats", "Boat"));
        assert!(!is_within("Boat", "Boat/Inbox"));
    }

    /// Moves into `bin` instead of the real trash.
    fn fake_trash(bin: &Path) -> impl Fn(&Path) -> Result<()> + '_ {
        move |p: &Path| {
            let to = bin.join(p.file_name().unwrap());
            fs::rename(p, to)?;
            Ok(())
        }
    }

    #[test]
    fn trash_takes_the_sidecar_along() {
        let dir = tempfile::tempdir().unwrap();
        let bin = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("Boat")).unwrap();
        fs::write(root.join("Boat/Quote.docx"), b"x").unwrap();
        fs::write(root.join("Boat/Keep.docx"), b"y").unwrap();
        let meta = DocMeta {
            title: Some("Quote".into()),
            ..Default::default()
        };
        for name in ["Quote.docx", "Keep.docx"] {
            sidecar::write_meta(
                &root.join("Boat").join(name),
                Some(meta.clone()),
                false,
                false,
            )
            .unwrap();
        }
        let delete = fake_trash(bin.path());

        assert!(!trash_with(root, "Boat/Quote.docx", &delete).unwrap());
        assert!(!root.join("Boat/Quote.docx").exists());
        assert!(bin.path().join("Quote.docx").is_file());
        assert!(bin.path().join("Quote.docx.json").is_file());
        // The other document's sidecar stays, and so does `.rupert/`.
        assert!(root.join("Boat/.rupert/Keep.docx.json").is_file());

        assert!(!trash_with(root, "Boat/Keep.docx", &delete).unwrap());
        assert!(!root.join("Boat/.rupert").exists());
    }

    #[test]
    fn trash_folders_but_not_the_source() {
        let dir = tempfile::tempdir().unwrap();
        let bin = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("Old/Inner")).unwrap();
        fs::write(root.join("Old/Inner/a.pdf"), b"%PDF").unwrap();
        fs::write(root.join("plain.txt"), b"t").unwrap();
        let delete = fake_trash(bin.path());

        assert!(trash_with(root, "Old", &delete).unwrap());
        assert!(bin.path().join("Old/Inner/a.pdf").is_file());
        assert!(!trash_with(root, "plain.txt", &delete).unwrap());
        assert!(trash_with(root, "", &delete).is_err());
        assert!(trash_with(root, "/", &delete).is_err());
        assert!(trash_with(root, "../x", &delete).is_err());
        assert!(trash_with(root, "missing.pdf", &delete).is_err());
    }
}
