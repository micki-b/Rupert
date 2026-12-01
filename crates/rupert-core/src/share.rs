//! Sending documents (#69): the file the system's share menu or a new
//! email gets. Usually the document itself; a copy where it has to differ:
//! - an inbox scan goes under its new name ("2026-11-18 Ridgeview Tire &
//!   Auto receipt.pdf", not "Scan 2026-11-18 08.31.pdf");
//! - a PDF goes without the notes Rupert keeps inside it, unless the user
//!   includes them (Settings ▸ Library). The copy is rewritten whole, since
//!   earlier revisions of an updated PDF still hold the old details.
//!
//! - a protected PDF (#183) goes with a password of its own for this one
//!   time, or unprotected, never as it is: it would open with the password
//!   of the whole library. A copy with a password is made in memory; the
//!   disk only gets it encrypted.
//!
//! Copies wait in the app's cache (`sending/`) and are removed a day later,
//! unprotected ones of protected PDFs after an hour.
//! Making one reads the file, so an online-only file is downloaded, as
//! when it's opened: the user asked to send it.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::file_kind::FileKind;
use crate::fileops;
use crate::i18n::tr;
use crate::listing::{CloudState, cloud_state};
use crate::meta::DocMeta;
use crate::pdf_meta;
use crate::rename::split_name;
use crate::{encrypt, passwords, words};

/// The folder for copies, in the app's cache.
const DIR: &str = "sending";
/// How long copies are kept (the app that got them may still read them).
const KEEP: Duration = Duration::from_secs(24 * 60 * 60);
/// How long unprotected copies of protected PDFs are, and what their
/// folders' names start with.
pub const KEEP_PLAIN: Duration = Duration::from_secs(60 * 60);
const PLAIN_PREFIX: &str = "plain-";
/// A password for sending has at least this many characters.
const MIN_PASSWORD: usize = 6;

// MARK: - Protection

/// How PDFs are sent (#183).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Protect {
    /// As they are; one with the library's password isn't sent.
    #[default]
    AsIs,
    /// Protected ones without their protection.
    Unprotected,
    /// Every PDF with this password, for this one time.
    Password(String),
}

/// What the window chose, before it's a [`Protect`]: nothing is as they are.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProtectChoice {
    Unprotected,
    Password(String),
}

impl Protect {
    pub fn from_choice(choice: Option<&ProtectChoice>) -> Result<Self> {
        match choice {
            None => Ok(Self::AsIs),
            Some(ProtectChoice::Unprotected) => Ok(Self::Unprotected),
            Some(ProtectChoice::Password(p)) => Self::with_password(p),
        }
    }

    /// With a password someone typed: plain characters only, since some PDF
    /// programs don't take others.
    pub fn with_password(password: &str) -> Result<Self> {
        let password = password.trim();
        if password.chars().count() < MIN_PASSWORD
            || !password.chars().all(|c| c.is_ascii_graphic() || c == ' ')
        {
            return Err(Error::InvalidValue(
                tr("Use at least six characters, without accents or other special letters.").into(),
            ));
        }
        Ok(Self::Password(password.to_string()))
    }
}

/// The PDF at `path` as `protect` wants it, and whether that's an
/// unprotected copy of a protected one. `None`: it goes as it would anyway.
/// Reads the file (an online-only one is downloaded).
fn protected_bytes(
    path: &Path,
    include_notes: bool,
    protect: &Protect,
) -> Result<Option<(Vec<u8>, bool)>> {
    if *protect == Protect::AsIs || FileKind::from_path(path) != FileKind::Pdf {
        return Ok(None);
    }
    let bytes = fs::read(path)?;
    let opened = match pdf_meta::open_bytes(&bytes) {
        Ok(o) => o,
        // Someone else's, and its password isn't known: it keeps it.
        Err(Error::Locked) if !crate::catalog::says_library(path) => return Ok(None),
        Err(e) => return Err(e),
    };
    let was_protected = opened.access.is_some();
    if let Some(why) = pdf_meta::unwritable(&opened) {
        return match &opened.access {
            Some(a) if passwords::library().as_deref() == Some(&a.password) => {
                Err(Error::Unsupported(why.sending_reason()))
            }
            // Someone else's protection that can't be changed stays.
            Some(_) => Ok(None),
            None if matches!(protect, Protect::Password(_)) => {
                Err(Error::Unsupported(why.sending_reason()))
            }
            None => Ok(None),
        };
    }
    if !was_protected && *protect == Protect::Unprotected {
        return Ok(None);
    }
    // Without the notes, and nothing of earlier revisions.
    let meta = pdf_meta::read_doc(&opened).meta.into_meta();
    let opened = if !include_notes && meta.notes.is_some() {
        let without = DocMeta {
            notes: None,
            ..meta
        };
        pdf_meta::open_bytes(&pdf_meta::with_meta(bytes, &without)?)?
    } else {
        opened
    };
    let mut doc = opened.doc;
    encrypt::whole(&doc)?;
    doc.prune_objects();
    Ok(Some(match protect {
        Protect::Password(p) => {
            // Nobody has the owner's: the copy opens no other way.
            let owner = words::generate(words::LIBRARY_WORDS)?;
            (encrypt::protected_copy(&doc, p, &owner)?, false)
        }
        _ => (encrypt::plain_copy(&doc)?, was_protected),
    }))
}

// MARK: - Preparing

/// The file to send for the document at `path`. `name`: the name (without
/// extension) to send it under, if not its own. `include_notes`: send a
/// PDF's notes along. `cache`: the app's cache folder.
pub fn prepare(
    path: &Path,
    name: Option<&str>,
    include_notes: bool,
    protect: &Protect,
    cache: &Path,
) -> Result<PathBuf> {
    let dir = cache.join(DIR);
    clean(cache);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| Error::InvalidPath(path.display().to_string()))?;
    let (_, ext) = split_name(file_name);
    let send_as = match name.map(|n| fileops::clean_name(n, ext.trim_start_matches('.'))) {
        Some(n) if !n.is_empty() => format!("{n}{ext}"),
        _ => file_name.to_string(),
    };
    if let Some((bytes, plain)) = protected_bytes(path, include_notes, protect)? {
        let folder = new_folder(&dir, if plain { PLAIN_PREFIX } else { "" })?;
        let copy = folder.join(&send_as);
        fs::write(&copy, bytes)?;
        return Ok(copy);
    }
    let pdf = FileKind::from_path(path) == FileKind::Pdf;
    let local = cloud_state(path)? == CloudState::Local;
    if pdf {
        refuse_library_password(path)?;
        if !local && crate::meta::known_protected(path)? {
            return Err(Error::Unsupported(
                tr("It's online-only: download it first.").into(),
            ));
        }
    }
    // A local file that can go as it is (an online-only PDF is only known
    // once it's here).
    let clean_needed = pdf && !include_notes && (!local || needs_cleaning(path));
    // (An online-only PDF is copied, to look at it once it's here.)
    if send_as == file_name && !clean_needed && (local || !pdf) {
        return Ok(path.to_path_buf());
    }
    let folder = new_folder(&dir, "")?;
    let copy = folder.join(&send_as);
    fs::copy(path, &copy)?;
    if pdf && let Err(e) = refuse_library_password(&copy) {
        let _ = fs::remove_dir_all(&folder);
        return Err(e);
    }
    if clean_needed && needs_cleaning(&copy) {
        leave_out_notes(&copy)?;
    }
    Ok(copy)
}

fn new_folder(dir: &Path, prefix: &str) -> Result<PathBuf> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let folder = dir.join(format!("{prefix}{nanos:x}"));
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

/// The copy would open with the password of the whole library (#183).
fn refuse_library_password(path: &Path) -> Result<()> {
    if crate::encrypt::with_library_password(path)? || crate::catalog::says_library(path) {
        return Err(Error::Unsupported(
            tr("This document is encrypted with your library password, so it isn't sent as it is.")
                .into(),
        ));
    }
    Ok(())
}

/// Whether a PDF holds notes, or earlier revisions that might.
fn needs_cleaning(path: &Path) -> bool {
    let notes = pdf_meta::read(path)
        .map(|r| r.meta.notes.is_some())
        .unwrap_or(false);
    notes || revisions(path).unwrap_or(1) > 1
}

/// How many times the PDF was saved: each incremental update ends with
/// another `%%EOF`.
fn revisions(path: &Path) -> Result<usize> {
    let bytes = fs::read(path)?;
    Ok(bytes.windows(5).filter(|w| w == b"%%EOF").count())
}

/// Takes the notes out of a PDF copy and rewrites it whole. When that can't
/// be done (an encrypted or signed PDF) and it does hold notes, it isn't
/// sent: the user didn't want the notes to go along.
fn leave_out_notes(copy: &Path) -> Result<()> {
    let read = pdf_meta::read(copy)?;
    let had_notes = read.meta.notes.is_some();
    let result = (|| {
        if had_notes {
            let mut meta = read.meta.into_meta();
            meta.notes = None;
            pdf_meta::write(copy, &meta)?;
        }
        pdf_meta::rewrite_whole(copy)
    })();
    match result {
        Ok(()) => Ok(()),
        Err(_) if !had_notes => Ok(()),
        Err(_) => Err(Error::Unsupported(
            tr("Rupert can't take the notes out of this PDF. To send it anyway, include notes in Settings ▸ Library.").into(),
        )),
    }
}

/// Removes copies that were kept long enough.
pub fn clean(cache: &Path) {
    clean_if(cache, |plain, age| {
        age > if plain { KEEP_PLAIN } else { KEEP }
    });
}

/// Removes every unprotected copy of a protected PDF (when Rupert starts).
pub fn clean_plain(cache: &Path) {
    clean_if(cache, |plain, _| plain);
}

fn clean_if(cache: &Path, remove: impl Fn(bool, Duration) -> bool) {
    let Ok(entries) = fs::read_dir(cache.join(DIR)) else {
        return;
    };
    let now = SystemTime::now();
    for e in entries.flatten() {
        let plain = e.file_name().to_string_lossy().starts_with(PLAIN_PREFIX);
        let age = e
            .metadata()
            .and_then(|m| m.modified())
            .map(|t| now.duration_since(t).unwrap_or_default())
            .unwrap_or_default();
        if remove(plain, age) {
            let _ = fs::remove_dir_all(e.path());
        }
    }
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    fn noted() -> DocMeta {
        DocMeta {
            title: Some("Ridgeview Auto invoice".into()),
            tags: vec!["Car".into()],
            notes: Some("Paid by card, warranty until 2027".into()),
            document_date: Some("2026-03-03".into()),
            ..Default::default()
        }
    }

    #[test]
    fn sends_the_document_itself_when_nothing_differs() {
        let dir = tempfile::tempdir().unwrap();
        let (cache, doc) = (dir.path().join("cache"), dir.path().join("Plain.pdf"));
        pdf_meta::tests::make_pdf(&doc, None);
        assert_eq!(
            prepare(&doc, None, false, &Protect::AsIs, &cache).unwrap(),
            doc
        );
        // Other kinds: never copied for notes (theirs stay in the sidecar).
        let txt = dir.path().join("note.txt");
        fs::write(&txt, "hello").unwrap();
        assert_eq!(
            prepare(&txt, None, false, &Protect::AsIs, &cache).unwrap(),
            txt
        );
    }

    #[test]
    fn leaves_the_notes_out_of_a_copy_even_from_earlier_revisions() {
        let dir = tempfile::tempdir().unwrap();
        let (cache, doc) = (dir.path().join("cache"), dir.path().join("Invoice.pdf"));
        pdf_meta::tests::make_pdf(&doc, None);
        pdf_meta::write(&doc, &noted()).unwrap();
        let sent = prepare(&doc, None, false, &Protect::AsIs, &cache).unwrap();
        assert_ne!(sent, doc);
        assert_eq!(sent.file_name().unwrap(), "Invoice.pdf");
        let meta = pdf_meta::read(&sent).unwrap().meta;
        assert_eq!(meta.notes, None);
        assert_eq!(meta.title.as_deref(), Some("Ridgeview Auto invoice"));
        // Not anywhere in the bytes either (no older revision left).
        let bytes = fs::read(&sent).unwrap();
        assert!(
            !bytes.windows(7).any(|w| w == b"Paid by"),
            "old notes left in the copy"
        );
        assert_eq!(revisions(&sent).unwrap(), 1);
        // The original keeps its notes.
        assert!(pdf_meta::read(&doc).unwrap().meta.notes.is_some());

        // Notes removed earlier still sit in an older revision: cleaned too.
        let mut no_notes = noted();
        no_notes.notes = None;
        pdf_meta::write(&doc, &no_notes).unwrap();
        let sent = prepare(&doc, None, false, &Protect::AsIs, &cache).unwrap();
        assert_ne!(sent, doc);
        assert!(!fs::read(&sent).unwrap().windows(7).any(|w| w == b"Paid by"));

        // Included on request: the document itself.
        assert_eq!(
            prepare(&doc, None, true, &Protect::AsIs, &cache).unwrap(),
            doc
        );
    }

    #[test]
    fn sends_an_inbox_scan_under_its_new_name() {
        let dir = tempfile::tempdir().unwrap();
        let (cache, doc) = (
            dir.path().join("cache"),
            dir.path().join("Scan 2026-11-18 08.31.pdf"),
        );
        pdf_meta::tests::make_pdf(&doc, None);
        let sent = prepare(
            &doc,
            Some("2026-11-18 Ridgeview Tire: receipt"),
            true,
            &Protect::AsIs,
            &cache,
        )
        .unwrap();
        assert_eq!(
            sent.file_name().unwrap(),
            "2026-11-18 Ridgeview Tire receipt.pdf"
        );
        assert!(doc.exists());
    }

    #[test]
    fn removes_old_copies() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join(DIR).join("abc");
        let plain = dir.path().join(DIR).join("plain-abc");
        fs::create_dir_all(&old).unwrap();
        fs::create_dir_all(&plain).unwrap();
        clean(dir.path());
        assert!(old.exists() && plain.exists());
        clean_plain(dir.path());
        assert!(old.exists() && !plain.exists());
        std::thread::sleep(Duration::from_millis(10));
        clean_if(dir.path(), |_, age| age > Duration::ZERO);
        assert!(!old.exists());
    }

    /// Whether `word` can be read in any file below `dir`.
    fn readable_below(dir: &Path, word: &str) -> bool {
        fs::read_dir(dir).into_iter().flatten().flatten().any(|e| {
            let p = e.path();
            if p.is_dir() {
                readable_below(&p, word)
            } else {
                pdf_meta::tests::readable_in(&p, word)
            }
        })
    }

    fn opens(path: &Path, password: &str) -> bool {
        pdf_meta::opens_with(path, password).unwrap()
    }

    #[test]
    fn an_ordinary_pdf_goes_with_a_password() {
        let dir = tempfile::tempdir().unwrap();
        let (cache, doc) = (dir.path().join("cache"), dir.path().join("Invoice.pdf"));
        pdf_meta::tests::make_pdf(&doc, None);
        pdf_meta::write(&doc, &noted()).unwrap();
        let before = fs::read(&doc).unwrap();
        let protect = Protect::with_password("send-ordinary 1").unwrap();
        let sent = prepare(&doc, Some("Receipt"), false, &protect, &cache).unwrap();
        assert_eq!(sent.file_name().unwrap(), "Receipt.pdf");
        assert!(opens(&sent, "send-ordinary 1"));
        assert!(!opens(&sent, "anything else"));
        // Nothing readable was written on the way, notes or anything else.
        for word in ["Ridgeview", "Paid by"] {
            assert!(!readable_below(&cache, word), "{word} is readable");
        }
        let copy = pdf_meta::open_with_password(&fs::read(&sent).unwrap(), "send-ordinary 1");
        let meta = pdf_meta::read_doc(&copy.unwrap()).meta;
        assert_eq!(meta.title.as_deref(), Some("Ridgeview Auto invoice"));
        assert_eq!(meta.notes, None);
        assert_eq!(fs::read(&doc).unwrap(), before);
        // "Unprotected" changes nothing about it.
        assert_eq!(
            prepare(&doc, None, true, &Protect::Unprotected, &cache).unwrap(),
            doc
        );
        // Other kinds can't have a password.
        let txt = dir.path().join("note.txt");
        fs::write(&txt, "hello").unwrap();
        assert_eq!(prepare(&txt, None, false, &protect, &cache).unwrap(), txt);
    }

    #[test]
    fn a_document_with_the_library_password_never_goes_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let (cache, doc) = (dir.path().join("cache"), dir.path().join("Pass.pdf"));
        pdf_meta::tests::make_pdf(&doc, None);
        pdf_meta::write(&doc, &noted()).unwrap();
        pdf_meta::tests::protect(&doc, "send-library", "send-library", true);
        let _library = passwords::TestLibrary::set("send-library");
        let before = fs::read(&doc).unwrap();
        for notes in [true, false] {
            assert!(prepare(&doc, None, notes, &Protect::AsIs, &cache).is_err());
        }
        assert!(!readable_below(&cache, "Ridgeview"));

        let protect = Protect::with_password("send-once").unwrap();
        let sent = prepare(&doc, None, false, &protect, &cache).unwrap();
        assert!(opens(&sent, "send-once"));
        assert!(
            !opens(&sent, "send-library"),
            "the library's password stays here"
        );
        assert!(!readable_below(&cache, "Ridgeview"));

        let plain = prepare(&doc, None, false, &Protect::Unprotected, &cache).unwrap();
        let read = pdf_meta::read(&plain).unwrap();
        assert!(!read.protection.is_protected());
        assert_eq!(read.meta.notes, None);
        assert!(!pdf_meta::tests::readable_in(&plain, "Paid by"));
        clean_plain(&cache);
        assert!(!plain.exists() && sent.exists());
        assert_eq!(fs::read(&doc).unwrap(), before);
    }

    #[test]
    fn other_peoples_protection_that_cant_change_stays() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("cache");
        let protect = Protect::with_password("send-other").unwrap();
        // Locked, and one that forbids changes.
        let locked = dir.path().join("locked.pdf");
        pdf_meta::tests::make_pdf(&locked, None);
        pdf_meta::tests::protect(&locked, "send-never-known", "x", true);
        let restricted = dir.path().join("restricted.pdf");
        pdf_meta::tests::make_pdf(&restricted, None);
        pdf_meta::tests::protect(&restricted, "send-restricted", "x", false);
        passwords::add("send-restricted");
        for doc in [&locked, &restricted] {
            for p in [&protect, &Protect::Unprotected] {
                assert_eq!(&prepare(doc, None, true, p, &cache).unwrap(), doc);
            }
        }
        // A locked one the catalog knows to have the library's password.
        let root = dir.path();
        let entry = crate::catalog::CatalogEntry::protected("locked.pdf", 1, Some(1), true);
        crate::catalog::write(root, &entry).unwrap();
        assert!(prepare(&locked, None, true, &protect, &cache).is_err());
        // An ordinary one that can't take a password isn't sent without.
        let open = dir.path().join("open.pdf");
        pdf_meta::tests::make_pdf(&open, None);
        pdf_meta::tests::protect(&open, "", "x", false);
        assert!(prepare(&open, None, true, &protect, &cache).is_err());
    }

    #[test]
    fn passwords_for_sending_are_plain_and_long_enough() {
        assert!(Protect::with_password("short").is_err());
        assert!(Protect::with_password("contraseña").is_err());
        assert!(Protect::with_password("      ").is_err());
        assert_eq!(
            Protect::with_password(" four-random-words-here ").unwrap(),
            Protect::Password("four-random-words-here".into())
        );
        assert_eq!(Protect::from_choice(None).unwrap(), Protect::AsIs);
    }
}
