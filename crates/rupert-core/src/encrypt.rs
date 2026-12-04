//! Encrypting PDFs with the library's password, and removing it again
//! (#183): the standard PDF protection (AES-256), so any PDF program opens
//! them with the password.
//!
//! The whole file is rewritten, so nothing of it stays readable, and it may
//! be the only copy. Nothing is written before the new file was read back
//! and found the same: every object (lopdf), and what every page shows and
//! says (PDFium). Then it's put in the place of the old one in one step.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
use lopdf::xref::XrefEntry;
use lopdf::{Dictionary, Document, EncryptionState, EncryptionVersion, Object, Permissions};
use ring::rand::{SecureRandom, SystemRandom};

use crate::error::{Error, Result};
use crate::file_kind::FileKind;
use crate::i18n::tr;
use crate::listing::{CloudState, cloud_state};
use crate::pdf_meta::{self, Opened, Unwritable};
use crate::text::TextExtractor;
use crate::{passwords, sidecar};

// MARK: - Encrypting

/// Encrypts the PDF at `path` with `password`.
pub fn encrypt(path: &Path, password: &str, pdfium: &TextExtractor) -> Result<()> {
    let original = read_local(path)?;
    let Opened { doc, access } = pdf_meta::open_bytes(&original)?;
    if access.is_some() {
        return Err(refused(tr(
            "This PDF is already protected with a password.",
        )));
    }
    let opened = Opened { doc, access: None };
    match pdf_meta::unwritable(&opened) {
        None => {}
        Some(Unwritable::Signed | Unwritable::SignaturePermissions) => {
            return Err(refused(tr(
                "This PDF is digitally signed. Encrypting it would break the signature.",
            )));
        }
        Some(_) => return Err(refused(tr("This PDF doesn't allow changes."))),
    }
    whole(&opened.doc)?;
    let before = pdfium.page_prints(original.clone(), None)?;

    let bytes = protected_copy(&opened.doc, password, password)?;
    if pdfium.page_prints(bytes.clone(), Some(password))? != before {
        return Err(failed());
    }
    replace(path, &original, &bytes)
}

/// `doc` (as it was read whole) as an encrypted PDF, checked: nothing opens
/// it without the password, and with it, it's the same.
pub(crate) fn protected_copy(doc: &Document, user: &str, owner: &str) -> Result<Vec<u8>> {
    let bytes = encrypted(doc, user, owner)?;
    if !matches!(pdf_meta::open_with_password(&bytes, ""), Err(Error::Locked)) {
        return Err(failed());
    }
    let back = pdf_meta::open_with_password(&bytes, user)?;
    if back.access.is_none() || !same_document(doc, &back.doc) {
        return Err(failed());
    }
    Ok(bytes)
}

/// `doc` as a PDF that needs no password, checked to be the same.
pub(crate) fn plain_copy(doc: &Document) -> Result<Vec<u8>> {
    let mut plain = doc.clone();
    unprotect(&mut plain);
    let mut bytes = Vec::new();
    plain.save_to(&mut bytes)?;
    let back = pdf_meta::open_with_password(&bytes, "")?;
    if back.access.is_some() || back.doc.is_encrypted() || !same_document(doc, &back.doc) {
        return Err(failed());
    }
    Ok(bytes)
}

/// Drops what's left of an opened document's own protection.
fn unprotect(doc: &mut Document) {
    if let Some(id) = doc
        .encryption_state
        .take()
        .and_then(|s| s.encrypt_object_id())
    {
        doc.objects.remove(&id);
    }
    doc.trailer.remove(b"Encrypt");
}

/// `doc` as an encrypted PDF (AES-256, details included); everything is
/// allowed to whoever opens it.
fn encrypted(doc: &Document, user: &str, owner: &str) -> Result<Vec<u8>> {
    let mut random = [0u8; 32 + 16];
    SystemRandom::new()
        .fill(&mut random)
        .map_err(|_| Error::Unsupported("no random numbers".into()))?;
    let (key, id) = random.split_at(32);
    let mut doc = doc.clone();
    unprotect(&mut doc);
    if !doc.trailer.has(b"ID") {
        let id = Object::string_literal(id.to_vec());
        doc.trailer.set("ID", Object::Array(vec![id.clone(), id]));
    }
    // This protection is PDF 2.0's.
    doc.version = "2.0".into();
    let filter: Arc<dyn CryptFilter> = Arc::new(Aes256CryptFilter);
    let state = EncryptionState::try_from(EncryptionVersion::V5 {
        encrypt_metadata: true,
        crypt_filters: BTreeMap::from([(b"StdCF".to_vec(), filter)]),
        file_encryption_key: key,
        stream_filter: b"StdCF".to_vec(),
        string_filter: b"StdCF".to_vec(),
        owner_password: owner,
        user_password: user,
        permissions: Permissions::all(),
    })
    .map_err(pdf_err)?;
    doc.encrypt(&state).map_err(pdf_err)?;
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)?;
    Ok(bytes)
}

// MARK: - Removing

/// Removes the protection of the PDF at `path`, whose password is known.
/// One that doesn't allow changes to whoever only opens it stays protected.
pub fn remove(path: &Path, pdfium: &TextExtractor) -> Result<()> {
    let original = read_local(path)?;
    let opened = pdf_meta::open_bytes(&original)?;
    let Some(access) = &opened.access else {
        return Err(refused(tr("This PDF isn't protected with a password.")));
    };
    match pdf_meta::unwritable(&opened) {
        None => {}
        Some(Unwritable::ProtectedSigned) => {
            return Err(refused(tr(
                "This PDF is digitally signed. Removing its encryption would break the signature.",
            )));
        }
        Some(_) => return Err(refused(tr("This PDF doesn't allow changes."))),
    }
    whole(&opened.doc)?;
    let before = pdfium.page_prints(original.clone(), Some(&access.password))?;

    let bytes = plain_copy(&opened.doc)?;
    if pdfium.page_prints(bytes.clone(), None)? != before {
        return Err(failed());
    }
    // What's sealed beside it can be read by anyone who can read it now.
    let private =
        sidecar::read(path)?.map(|s| (s.sealed.is_some(), s.unseal_trying(Some(&access.password))));
    if let Some((true, None)) = private {
        return Err(refused(tr(
            "The details beside this PDF are encrypted with another password. Enter that one too.",
        )));
    }
    replace(path, &original, &bytes)?;
    if let Some((true, Some(private))) = private {
        sidecar::write(
            path,
            &sidecar::Sidecar {
                meta: private.meta,
                text: private.text,
                text_source: private.text_source,
                ..Default::default()
            },
            true,
        )?;
    }
    Ok(())
}

/// Whether the PDF at `path` opens with the library's password (a local
/// file; an online-only one isn't read).
pub fn with_library_password(path: &Path) -> Result<bool> {
    let Some(library) = passwords::library() else {
        return Ok(false);
    };
    if FileKind::from_path(path) != FileKind::Pdf || cloud_state(path)? != CloudState::Local {
        return Ok(false);
    }
    match pdf_meta::password_of(path) {
        Ok(p) => Ok(p.as_deref() == Some(library.as_str())),
        Err(Error::Locked) => Ok(false),
        Err(e) => Err(e),
    }
}

// MARK: - Folders kept encrypted

/// The PDFs at `rel_path` in the source at `root`, a document or every one
/// in a folder, by relative path: what goes into a folder kept encrypted
/// with it. From directory listings only.
pub fn pdfs_at(root: &Path, rel_path: &str) -> Result<Vec<String>> {
    let path = crate::resolve(root, rel_path)?;
    if !path.is_dir() {
        let pdf = FileKind::from_path(&path) == FileKind::Pdf;
        return Ok(if pdf {
            vec![rel_path.to_string()]
        } else {
            Vec::new()
        });
    }
    let mut files = Vec::new();
    crate::fileops::walk_files(root, rel_path, &mut files)?;
    Ok(files
        .into_iter()
        .map(|(rel, _)| rel)
        .filter(|rel| FileKind::from_path(Path::new(rel)) == FileKind::Pdf)
        .collect())
}

/// Encrypts a PDF that went into a folder kept encrypted, and secures its
/// details beside it. One protected with a password already stays as it
/// is. Whether it was encrypted now.
pub fn keep(path: &Path, password: &str, pdfium: &TextExtractor) -> Result<bool> {
    let original = read_local(path)?;
    match pdf_meta::open_bytes(&original) {
        Err(Error::Locked) => return Ok(false),
        Ok(o) if o.access.is_some() => return Ok(false),
        _ => {}
    }
    encrypt(path, password, pdfium)?;
    crate::meta::secure_beside(path)?;
    Ok(true)
}

// MARK: - Checking

fn read_local(path: &Path) -> Result<Vec<u8>> {
    if FileKind::from_path(path) != FileKind::Pdf {
        return Err(refused(tr("Only PDFs can be encrypted.")));
    }
    if cloud_state(path)? != CloudState::Local {
        return Err(refused(tr("It's online-only: download it first.")));
    }
    Ok(fs::read(path)?)
}

/// Refuses a PDF that wasn't read completely: rewriting it would lose the
/// rest.
pub(crate) fn whole(doc: &Document) -> Result<()> {
    // The protection itself is left out once it's open.
    let protection = doc
        .encryption_state
        .as_ref()
        .and_then(|s| s.encrypt_object_id())
        .map(|(id, _)| id);
    let missing = doc.reference_table.entries.iter().any(|(id, entry)| {
        if Some(*id) == protection {
            return false;
        }
        let found = match entry {
            // Apple's PDF software lists numbers it doesn't use at 0, where
            // the file's own header is: there's nothing to read.
            XrefEntry::Normal { offset: 0, .. } => true,
            XrefEntry::Normal { generation, .. } => doc.objects.contains_key(&(*id, *generation)),
            XrefEntry::Compressed { .. } => doc.objects.contains_key(&(*id, 0)),
            _ => true,
        };
        !found
    });
    if missing || doc.xref_recovery.is_some() {
        return Err(refused(tr(
            "Parts of this PDF are damaged, so Rupert won't rewrite it.",
        )));
    }
    Ok(())
}

/// Whether two PDFs hold the same objects.
fn same_document(a: &Document, b: &Document) -> bool {
    let objects = |d: &Document| -> BTreeMap<(u32, u16), Object> {
        d.objects
            .iter()
            .filter(|(id, o)| {
                // Written anew with every file, and the protection itself.
                !matches!(o.type_name(), Ok(t) if [&b"ObjStm"[..], b"XRef", b"Linearized"].contains(&t))
                    && d.encryption_state.as_ref().and_then(|s| s.encrypt_object_id()) != Some(**id)
            })
            .map(|(id, o)| (*id, o.clone()))
            .collect()
    };
    let (x, y) = (objects(a), objects(b));
    let trailer = |d: &Document, key: &[u8]| d.trailer.get(key).ok().cloned();
    x.len() == y.len()
        && x.iter()
            .all(|(id, o)| y.get(id).is_some_and(|p| same_object(o, p)))
        && [&b"Root"[..], b"Info"]
            .iter()
            .all(|k| match (trailer(a, k), trailer(b, k)) {
                (Some(p), Some(q)) => same_object(&p, &q),
                (None, None) => true,
                _ => false,
            })
}

fn same_object(a: &Object, b: &Object) -> bool {
    match (a, b) {
        // However it's written, "(…)" or "<…>".
        (Object::String(x, _), Object::String(y, _)) => x == y,
        (Object::Real(x), Object::Real(y)) => (x - y).abs() <= x.abs() * 1e-5 + 1e-6,
        // "1.0" may be written as "1".
        (Object::Real(r), Object::Integer(i)) | (Object::Integer(i), Object::Real(r)) => {
            (*r as f64 - *i as f64).abs() < 1e-6
        }
        (Object::Array(x), Object::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same_object(p, q))
        }
        (Object::Dictionary(x), Object::Dictionary(y)) => same_dict(x, y, false),
        (Object::Stream(x), Object::Stream(y)) => {
            x.content == y.content && same_dict(&x.dict, &y.dict, true)
        }
        _ => a == b,
    }
}

/// `stream`: not its length, which may be written as a reference.
fn same_dict(a: &Dictionary, b: &Dictionary, stream: bool) -> bool {
    let keys = |d: &Dictionary| {
        d.iter()
            .filter(|(k, _)| !(stream && k.as_slice() == b"Length"))
            .count()
    };
    keys(a) == keys(b)
        && a.iter()
            .filter(|(k, _)| !(stream && k.as_slice() == b"Length"))
            .all(|(k, v)| b.get(k).is_ok_and(|w| same_object(v, w)))
}

fn pdf_err(e: impl std::fmt::Display) -> Error {
    Error::Pdf(e.to_string())
}

fn refused(why: &str) -> Error {
    Error::Unsupported(why.into())
}

fn failed() -> Error {
    refused(tr(
        "The rewritten PDF wasn't the same as the original, so nothing was changed.",
    ))
}

// MARK: - Replacing the file

/// Puts `bytes` in the place of the file at `path` in one step, if it still
/// holds `original`. The new file keeps the old one's Finder tags and other
/// attributes where the system can.
fn replace(path: &Path, original: &[u8], bytes: &[u8]) -> Result<()> {
    let hidden = path
        .parent()
        .ok_or_else(|| Error::InvalidPath(path.display().to_string()))?
        .join(sidecar::DIR_NAME);
    let made = !hidden.exists();
    if made {
        fs::create_dir(&hidden)?;
        sidecar::hide(&hidden);
    }
    let name = format!("{}.tmp", uuid::Uuid::new_v4());
    let fresh = hidden.join(name);
    let result = (|| {
        write_synced(&fresh, bytes)?;
        if fs::read(&fresh)? != bytes {
            return Err(failed());
        }
        if fs::read(path)? != original {
            return Err(Error::InvalidValue(
                tr("the file changed while saving; please try again").into(),
            ));
        }
        swap(path, &fresh)
    })();
    let _ = fs::remove_file(&fresh);
    if made {
        let _ = fs::remove_dir(&hidden); // only if it's empty again
    }
    result?;
    if fs::read(path)? != bytes {
        return Err(Error::Pdf("the file isn't what was written".into()));
    }
    Ok(())
}

fn write_synced(path: &PathBuf, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut file = fs::File::create_new(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

/// macOS: as apps save documents; keeps tags, dates and access rights.
#[cfg(target_os = "macos")]
fn swap(path: &Path, fresh: &Path) -> Result<()> {
    use objc2_foundation::{NSFileManager, NSFileManagerItemReplacementOptions, NSString, NSURL};
    let url = |p: &Path| NSURL::fileURLWithPath(&NSString::from_str(&p.to_string_lossy()));
    NSFileManager::defaultManager()
        .replaceItemAtURL_withItemAtURL_backupItemName_options_resultingItemURL_error(
            &url(path),
            &url(fresh),
            None,
            NSFileManagerItemReplacementOptions::empty(),
            None,
        )
        .map_err(|e| Error::Io(std::io::Error::other(e.localizedDescription().to_string())))
}

/// Windows: keeps attributes, streams and access rights.
#[cfg(windows)]
fn swap(path: &Path, fresh: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::ReplaceFileW;
    let wide = |p: &Path| -> Vec<u16> { p.as_os_str().encode_wide().chain([0]).collect() };
    let (to, from) = (wide(path), wide(fresh));
    // SAFETY: both are null-terminated and live through the call.
    let ok = unsafe {
        ReplaceFileW(
            to.as_ptr(),
            from.as_ptr(),
            std::ptr::null(),
            0,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if ok == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", windows)))]
fn swap(path: &Path, fresh: &Path) -> Result<()> {
    fs::set_permissions(fresh, fs::metadata(path)?.permissions())?;
    fs::rename(fresh, path)?;
    Ok(())
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::{self, DocMeta, Storage};
    use crate::pdf_meta::Protection;
    use crate::pdf_meta::tests::{make_pdf, protect, readable_in};
    use crate::text::tests::shared_pdfium;

    /// A PDF whose table lists object 4, which the page refers to, at
    /// `offset`.
    fn listing_at(offset: usize) -> Document {
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 9 9] /StructParent 4 0 R >>",
        ];
        let mut pdf = String::from("%PDF-1.4\n");
        let mut table = String::from("xref\n0 5\n0000000000 65535 f \n");
        for (i, o) in objects.iter().enumerate() {
            table += &format!("{:010} 00000 n \n", pdf.len());
            pdf += &format!("{} 0 obj\n{o}\nendobj\n", i + 1);
        }
        table += &format!("{offset:010} 00000 n \n");
        let start = pdf.len();
        pdf += &table;
        pdf += &format!("trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n");
        Document::load_mem(pdf.as_bytes()).unwrap()
    }

    #[test]
    fn a_number_listed_at_0_isnt_damage() {
        // As Preview and PDFKit write it when merging documents.
        assert!(whole(&listing_at(0)).is_ok());
        // An object that should be there and isn't.
        assert!(whole(&listing_at(200)).is_err());
    }

    fn titled() -> DocMeta {
        DocMeta {
            title: Some("Reisepass Müller".into()),
            tags: vec!["Ausweis".into()],
            notes: Some("Nummer im Safe".into()),
            ..Default::default()
        }
    }

    #[test]
    fn keeps_what_goes_into_a_folder_encrypted() {
        let Some(pdfium) = shared_pdfium() else {
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("Taxes/2025")).unwrap();
        make_pdf(&root.join("Taxes/2025/w2.pdf"), None);
        make_pdf(&root.join("Taxes/own.pdf"), None);
        protect(
            &root.join("Taxes/own.pdf"),
            "a-password-nobody-knows",
            "x",
            true,
        );
        fs::write(root.join("Taxes/note.txt"), "note").unwrap();

        let mut pdfs = pdfs_at(root, "Taxes").unwrap();
        pdfs.sort();
        assert_eq!(pdfs, ["Taxes/2025/w2.pdf", "Taxes/own.pdf"]);
        assert_eq!(
            pdfs_at(root, "Taxes/2025/w2.pdf").unwrap(),
            ["Taxes/2025/w2.pdf"]
        );
        assert!(pdfs_at(root, "Taxes/note.txt").unwrap().is_empty());

        let password = "keep-folder-encrypted";
        passwords::add(password);
        let w2 = root.join("Taxes/2025/w2.pdf");
        assert!(keep(&w2, password, pdfium).unwrap());
        assert_eq!(
            meta::read_meta(&w2).unwrap().protection,
            Protection::Unlocked
        );
        // Not twice, and one with its own password stays as it is.
        assert!(!keep(&w2, password, pdfium).unwrap());
        let own = fs::read(root.join("Taxes/own.pdf")).unwrap();
        assert!(!keep(&root.join("Taxes/own.pdf"), password, pdfium).unwrap());
        assert_eq!(fs::read(root.join("Taxes/own.pdf")).unwrap(), own);
    }

    #[test]
    fn encrypts_and_removes_again() {
        let Some(pdfium) = shared_pdfium() else {
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        make_pdf(&path, None);
        let saved = meta::write_meta(&path, titled(), true).unwrap().meta;
        let plain = fs::read(&path).unwrap();
        assert!(readable_in(&path, "Reisepass"));

        passwords::add("encrypt-there-and-back");
        encrypt(&path, "encrypt-there-and-back", pdfium).unwrap();
        for word in ["Reisepass", "Ausweis", "Safe"] {
            assert!(!readable_in(&path, word), "{word} is readable");
        }
        assert!(!dir.path().join(sidecar::DIR_NAME).exists(), "tidied up");
        let record = meta::read_meta(&path).unwrap();
        assert_eq!(record.protection, Protection::Unlocked);
        assert_eq!(record.meta, saved);
        assert_eq!(record.storage, Storage::Embedded);
        // Details still go inside it, and it isn't encrypted twice.
        let renamed = DocMeta {
            title: Some("Neuer Titel".into()),
            ..saved.clone()
        };
        assert_eq!(
            meta::write_meta(&path, renamed.clone(), true)
                .unwrap()
                .storage,
            Storage::Embedded
        );
        assert!(!readable_in(&path, "Neuer Titel"));
        assert!(encrypt(&path, "another", pdfium).is_err());

        remove(&path, pdfium).unwrap();
        let record = meta::read_meta(&path).unwrap();
        assert_eq!(record.protection, Protection::None);
        assert_eq!(record.meta, renamed);
        let bytes = fs::read(&path).unwrap();
        assert!(!bytes.windows(8).any(|w| w == b"/Encrypt"));
        assert_eq!(
            pdfium.page_prints(bytes, None).unwrap(),
            pdfium.page_prints(plain, None).unwrap()
        );
        assert!(remove(&path, pdfium).is_err(), "nothing to remove");
    }

    #[test]
    fn refuses_what_it_shouldnt_rewrite() {
        let Some(pdfium) = shared_pdfium() else {
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let untouched = |path: &Path| {
            let before = fs::read(path).unwrap();
            assert!(encrypt(path, "pw", pdfium).is_err());
            assert_eq!(fs::read(path).unwrap(), before);
        };
        // Not a PDF, a restricted one, a signed one, a damaged one.
        let text = dir.path().join("a.txt");
        fs::write(&text, "hello").unwrap();
        untouched(&text);
        let restricted = dir.path().join("b.pdf");
        make_pdf(&restricted, None);
        protect(&restricted, "", "owner", false);
        untouched(&restricted);
        let signed = dir.path().join("c.pdf");
        make_pdf(&signed, None);
        let mut doc = Document::load(&signed).unwrap();
        let catalog = doc.trailer.get(b"Root").unwrap().as_reference().unwrap();
        doc.get_object_mut(catalog)
            .and_then(Object::as_dict_mut)
            .unwrap()
            .set("AcroForm", lopdf::dictionary! { "SigFlags" => 3 });
        doc.save(&signed).unwrap();
        untouched(&signed);
        let damaged = dir.path().join("d.pdf");
        make_pdf(&damaged, None);
        let mut bytes = fs::read(&damaged).unwrap();
        let at = bytes.windows(9).position(|w| w == b"startxref").unwrap();
        bytes.truncate(at);
        fs::write(&damaged, bytes).unwrap();
        untouched(&damaged);
        // Someone else's protection that forbids changes isn't removed.
        let statement = dir.path().join("e.pdf");
        make_pdf(&statement, None);
        protect(&statement, "encrypt-statement", "bank", false);
        passwords::add("encrypt-statement");
        let before = fs::read(&statement).unwrap();
        assert!(remove(&statement, pdfium).is_err());
        assert_eq!(fs::read(&statement).unwrap(), before);
    }

    #[test]
    fn a_file_changed_meanwhile_isnt_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        fs::write(&path, "newer").unwrap();
        assert!(replace(&path, b"older", b"rewritten").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"newer");
        assert!(!dir.path().join(sidecar::DIR_NAME).exists());
        replace(&path, b"newer", b"rewritten").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"rewritten");
        assert!(!dir.path().join(sidecar::DIR_NAME).exists());
    }

    #[test]
    fn changed_objects_are_noticed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        make_pdf(&path, None);
        let a = Document::load(&path).unwrap();
        assert!(same_document(&a, &a.clone()));
        let mut b = a.clone();
        b.add_object(Object::Integer(1));
        assert!(!same_document(&a, &b));
        let mut b = a.clone();
        let page = b.get_pages()[&1];
        b.get_object_mut(page)
            .and_then(Object::as_dict_mut)
            .unwrap()
            .set("Rotate", 90);
        assert!(!same_document(&a, &b));
        assert!(same_object(&Object::Real(1.0), &Object::Integer(1)));
        assert!(!same_object(&Object::Real(1.1), &Object::Integer(1)));
    }

    #[test]
    fn documents_with_the_library_password_arent_sent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        make_pdf(&path, None);
        protect(&path, "encrypt-library-pw", "owner", true);
        let library = passwords::TestLibrary::set("encrypt-library-pw");
        assert!(with_library_password(&path).unwrap());
        assert!(crate::share::prepare(&path, None, true, &Default::default(), dir.path()).is_err());
        drop(library);
        assert!(!with_library_password(&path).unwrap());
    }
}
