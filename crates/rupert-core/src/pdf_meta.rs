//! Reading and writing Rupert's metadata inside PDFs.
//!
//! Writes are **incremental updates** (ISO 32000 §7.5.6): the original bytes
//! are never rewritten; a new XMP stream, Info dictionary, cross-reference
//! section and trailer are appended. The file is changed in place (same
//! file, same extended attributes), and the append is undone if anything
//! goes wrong.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use lopdf::{
    Dictionary, Document, IncrementalDocument, LoadOptions, Object, ObjectId, Permissions, Stream,
    text_string,
};
use serde::Serialize;

use crate::error::{Error, Result};
use crate::i18n::tr;
use crate::meta::{DocMeta, PartialMeta, split_keywords};
use crate::passwords;
use crate::xmp;

// MARK: - Clean copies

/// Rewrites the PDF at `path` whole, keeping only the objects in use, so
/// nothing of its earlier revisions is left (incremental updates keep the
/// old details, e.g. notes since removed). For copies that are sent away;
/// never for the user's own files.
pub fn rewrite_whole(path: &Path) -> Result<()> {
    let mut opened = open(path)?;
    if let Some(why) = unwritable(&opened) {
        return Err(Error::Unsupported(why.sidecar_reason()));
    }
    let doc = &mut opened.doc;
    doc.prune_objects();
    if opened.access.is_some() {
        // Protected: it stays so, with the same passwords (#183). Opening
        // it decrypted it, and saving it as it is now would leave it so.
        let state = doc
            .encryption_state
            .clone()
            .ok_or_else(|| Error::Pdf("the PDF's protection is missing".into()))?;
        doc.encrypt(&state).map_err(pdf_err)?;
    }
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).map_err(Error::Io)?;
    // Never write a protected PDF that came out readable.
    if opened.access.is_some() != open_bytes(&bytes)?.access.is_some() {
        return Err(Error::Pdf("the rewritten PDF isn't protected".into()));
    }
    fs::write(path, bytes)?;
    Ok(())
}

// MARK: - Opening

/// Whether a PDF needs a password, and whether Rupert has it (#183). A PDF
/// that anyone can open but that restricts what they do with it isn't
/// protected in this sense.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Protection {
    #[default]
    None,
    /// Needs a password Rupert doesn't know.
    Locked,
    /// Opened with a known password.
    Unlocked,
}

impl Protection {
    pub fn is_protected(self) -> bool {
        self != Self::None
    }
}

/// How a protected PDF was opened.
pub(crate) struct Access {
    pub password: String,
    /// With its owner's password, which allows everything.
    owner: bool,
}

pub(crate) struct Opened {
    pub doc: Document,
    /// `None` if it needs no password.
    pub access: Option<Access>,
}

/// Opens a PDF, with a known password if it needs one ([`Error::Locked`]
/// if none fits).
pub(crate) fn open(path: &Path) -> Result<Opened> {
    open_bytes(&fs::read(path)?)
}

pub(crate) fn open_bytes(bytes: &[u8]) -> Result<Opened> {
    open_with(bytes, &passwords::known())
}

fn open_with(bytes: &[u8], passwords: &[String]) -> Result<Opened> {
    let doc = match Document::load_mem(bytes) {
        Ok(doc) if !doc.is_encrypted() => return Ok(Opened { doc, access: None }),
        Ok(doc) => Some(doc),
        // Too damaged to tell, unless it names its encryption.
        Err(_) if bytes.windows(8).any(|w| w == b"/Encrypt") => None,
        Err(e) => return Err(pdf_err(e)),
    };
    for password in passwords {
        if doc
            .as_ref()
            .is_some_and(|d| d.authenticate_password(password).is_err())
        {
            continue;
        }
        if let Ok(opened) =
            Document::load_mem_with_options(bytes, LoadOptions::with_password(password))
            && !opened.is_encrypted()
        {
            let owner = doc
                .as_ref()
                .is_some_and(|d| d.authenticate_owner_password(password).is_ok());
            return Ok(Opened {
                doc: opened,
                access: Some(Access {
                    password: password.clone(),
                    owner,
                }),
            });
        }
    }
    Err(Error::Locked)
}

/// [`open_bytes`] with this password only.
pub(crate) fn open_with_password(bytes: &[u8], password: &str) -> Result<Opened> {
    open_with(bytes, &[password.to_string()])
}

/// Whether `password` opens the PDF at `path`. `Ok(false)` too if the PDF
/// needs none.
pub fn opens_with(path: &Path, password: &str) -> Result<bool> {
    match open_with(&fs::read(path)?, &[password.to_string()]) {
        Ok(o) => Ok(o.access.is_some()),
        Err(Error::Locked) => Ok(false),
        Err(e) => Err(e),
    }
}

/// The password that opens the PDF at `path`: `None` if it needs none,
/// [`Error::Locked`] if it's not known. Parses the file only if it names an
/// encryption (which is always readable).
pub(crate) fn password_of(path: &Path) -> Result<Option<String>> {
    let bytes = fs::read(path)?;
    if !bytes.windows(8).any(|w| w == b"/Encrypt") {
        return Ok(None);
    }
    match open_bytes(&bytes) {
        Ok(o) => Ok(o.access.map(|a| a.password)),
        Err(Error::Pdf(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

// MARK: - Reading

pub struct PdfRead {
    /// XMP values, with gaps filled from the Info dictionary.
    pub meta: PartialMeta,
    /// `Some(reason)` if Rupert won't write into this PDF.
    pub unwritable_reason: Option<String>,
    /// Whether a (known) password was needed.
    pub protection: Protection,
    /// The password that opened it.
    pub(crate) password: Option<String>,
}

/// [`Error::Locked`] if it needs a password Rupert doesn't know.
pub fn read(path: &Path) -> Result<PdfRead> {
    Ok(read_doc(&open(path)?))
}

pub(crate) fn read_doc(opened: &Opened) -> PdfRead {
    let doc = &opened.doc;
    let from_xmp = existing_xmp(doc)
        .map(|(_, xml)| xmp::read(&xml))
        .unwrap_or_default();
    let from_info = info_dict(doc).map(read_info).unwrap_or_default();
    PdfRead {
        meta: from_xmp.or(from_info),
        unwritable_reason: unwritable(opened).map(Unwritable::sidecar_reason),
        protection: match opened.access {
            Some(_) => Protection::Unlocked,
            None => Protection::None,
        },
        password: opened.access.as_ref().map(|a| a.password.clone()),
    }
}

fn read_info(info: &Dictionary) -> PartialMeta {
    let text = |key: &[u8]| {
        info.get(key)
            .ok()
            .and_then(|o| lopdf::decode_text_string(o).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    PartialMeta {
        title: text(b"Title"),
        tags: text(b"Keywords").map(|k| split_keywords(&k)),
        notes: text(b"Subject"),
        ..Default::default()
    }
}

fn info_dict(doc: &Document) -> Option<&Dictionary> {
    match doc.trailer.get(b"Info").ok()? {
        Object::Reference(id) => doc.get_dictionary(*id).ok(),
        Object::Dictionary(d) => Some(d),
        _ => None,
    }
}

/// The catalog's XMP stream: its object id (if indirect) and its text.
fn existing_xmp(doc: &Document) -> Option<(Option<ObjectId>, String)> {
    let catalog = doc.catalog().ok()?;
    let (id, stream) = match catalog.get(b"Metadata").ok()? {
        Object::Reference(id) => (Some(*id), doc.get_object(*id).ok()?.as_stream().ok()?),
        Object::Stream(s) => (None, s),
        _ => return None,
    };
    let bytes = stream
        .decompressed_content()
        .unwrap_or_else(|_| stream.content.clone());
    Some((id, String::from_utf8_lossy(&bytes).into_owned()))
}

/// Why Rupert won't change a PDF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unwritable {
    Encrypted,
    /// Protected, and it doesn't allow changes (or leaves its details
    /// readable without the password).
    Protected,
    /// Protected and signed.
    ProtectedSigned,
    SignaturePermissions,
    Signed,
}

impl Unwritable {
    /// Why its details are kept in a sidecar.
    pub(crate) fn sidecar_reason(self) -> String {
        match self {
            Unwritable::Encrypted => {
                tr("the PDF is encrypted, so details are kept in a sidecar file")
            }
            Unwritable::Protected => {
                tr("the PDF doesn't allow changes, so details are kept beside it, encrypted with its password")
            }
            Unwritable::ProtectedSigned => {
                tr("the PDF is digitally signed, so details are kept beside it, encrypted with its password")
            }
            Unwritable::SignaturePermissions => {
                tr("the PDF has signature permissions, so details are kept in a sidecar file")
            }
            Unwritable::Signed => {
                tr("the PDF is digitally signed, so details are kept in a sidecar file")
            }
        }
        .into()
    }

    /// Why it isn't sent with another password, or without one.
    pub(crate) fn sending_reason(self) -> String {
        match self {
            Unwritable::Signed | Unwritable::ProtectedSigned | Unwritable::SignaturePermissions => {
                tr("This PDF is digitally signed, so its protection can't be changed for sending.")
            }
            _ => tr(
                "This PDF doesn't allow changes, so its protection can't be changed for sending.",
            ),
        }
        .into()
    }

    /// Why it gets no text layer.
    pub(crate) fn text_layer_reason(self) -> String {
        match self {
            Unwritable::Encrypted => {
                tr("the PDF is encrypted, so Rupert won't add a text layer to it")
            }
            Unwritable::Protected => {
                tr("the PDF doesn't allow changes, so Rupert won't add a text layer to it")
            }
            Unwritable::SignaturePermissions => {
                tr("the PDF has signature permissions, so Rupert won't add a text layer to it")
            }
            Unwritable::Signed | Unwritable::ProtectedSigned => {
                tr("the PDF is digitally signed, so Rupert won't add a text layer to it")
            }
        }
        .into()
    }
}

/// Restricted or signed PDFs are left untouched; their metadata goes to a
/// sidecar instead. So do protected ones (#183) that don't allow changes;
/// the others can be changed once opened.
pub(crate) fn unwritable(opened: &Opened) -> Option<Unwritable> {
    let doc = &opened.doc;
    match (&opened.access, &doc.encryption_state) {
        (None, state) => {
            if doc.trailer.has(b"Encrypt") || state.is_some() {
                return Some(Unwritable::Encrypted);
            }
        }
        (Some(access), state) => {
            if signature(doc).is_some() {
                return Some(Unwritable::ProtectedSigned);
            }
            let allowed = state.as_ref().is_some_and(|s| {
                s.encrypt_metadata()
                    && (access.owner || s.permissions().contains(Permissions::MODIFIABLE))
            });
            return (!allowed).then_some(Unwritable::Protected);
        }
    }
    signature(doc)
}

/// Why a signature means it isn't changed.
fn signature(doc: &Document) -> Option<Unwritable> {
    let catalog = doc.catalog().ok()?;
    if catalog.has(b"Perms") {
        return Some(Unwritable::SignaturePermissions);
    }
    let acroform = match catalog.get(b"AcroForm").ok()? {
        Object::Reference(id) => doc.get_dictionary(*id).ok(),
        Object::Dictionary(d) => Some(d),
        _ => None,
    };
    let sig_flags = acroform
        .and_then(|f| f.get(b"SigFlags").ok())
        .and_then(|o| o.as_i64().ok())
        .unwrap_or(0);
    (sig_flags != 0).then_some(Unwritable::Signed)
}

// MARK: - Writing

/// Appends an incremental update carrying `meta` to the PDF at `path`.
///
/// Returns [`Error::Unsupported`] for PDFs Rupert won't modify (restricted,
/// signed), [`Error::Locked`] for ones whose password it doesn't know, and
/// [`Error::Pdf`] for PDFs it can't parse; the file is unchanged
/// in both cases.
pub fn write(path: &Path, meta: &DocMeta) -> Result<()> {
    let before = fs::metadata(path)?;
    let original = fs::read(path)?;
    let prev_len = original.len();
    let updated = with_meta(original, meta)?;

    // Don't append if someone (e.g. a sync client) changed the file meanwhile.
    let now = fs::metadata(path)?;
    if now.len() != before.len() || now.modified().ok() != before.modified().ok() {
        return Err(Error::InvalidValue(
            tr("the file changed while saving; please try again").into(),
        ));
    }

    append(path, prev_len as u64, &updated[prev_len..])
}

/// The PDF `original` with an update carrying `meta` appended, checked to
/// read back as it.
pub(crate) fn with_meta(original: Vec<u8>, meta: &DocMeta) -> Result<Vec<u8>> {
    let mut inc = incremental_bytes(original, Unwritable::sidecar_reason)?;
    let prev = inc.get_prev_documents();

    let catalog_id = prev
        .trailer
        .get(b"Root")
        .and_then(Object::as_reference)
        .map_err(pdf_err)?;
    let (xmp_id, old_xmp) = match existing_xmp(prev) {
        Some((id, xml)) => (id, Some(xml)),
        None => (None, None),
    };
    let info_id = prev
        .trailer
        .get(b"Info")
        .and_then(Object::as_reference)
        .ok();
    let mut info = info_dict(prev).cloned().unwrap_or_default();

    // XMP: replace the existing stream object, or add one and point the catalog at it.
    let xml = xmp::merge(old_xmp.as_deref(), meta, &utc_now());
    let mut stream = Stream::new(
        Dictionary::from_iter([
            ("Type", Object::Name(b"Metadata".to_vec())),
            ("Subtype", Object::Name(b"XML".to_vec())),
        ]),
        xml.into_bytes(),
    );
    stream.allows_compression = false; // XMP must stay readable by scanners
    match xmp_id {
        Some(id) => inc.new_document.set_object(id, stream),
        None => {
            let id = inc.new_document.add_object(stream);
            inc.opt_clone_object_to_new_document(catalog_id)
                .map_err(pdf_err)?;
            inc.new_document
                .get_object_mut(catalog_id)
                .and_then(Object::as_dict_mut)
                .map_err(pdf_err)?
                .set("Metadata", Object::Reference(id));
        }
    }

    // Info dictionary: the same fields, for software that ignores XMP.
    set_or_remove(&mut info, "Title", meta.title.as_deref());
    let keywords = (!meta.tags.is_empty()).then(|| meta.tags.join(", "));
    set_or_remove(&mut info, "Keywords", keywords.as_deref());
    set_or_remove(&mut info, "Subject", meta.notes.as_deref());
    let info_id = match info_id {
        Some(id) => {
            inc.new_document.set_object(id, info);
            id
        }
        None => inc.new_document.add_object(info),
    };

    // Trailer for the update: only the keys that belong in it.
    let prev_trailer = inc.get_prev_documents().trailer.clone();
    let mut trailer = Dictionary::new();
    for key in [&b"Root"[..], b"ID", b"Prev"] {
        if let Ok(value) = inc
            .new_document
            .trailer
            .get(key)
            .or_else(|_| prev_trailer.get(key))
        {
            trailer.set(key.to_vec(), value.clone());
        }
    }
    trailer.set("Info", Object::Reference(info_id));
    inc.new_document.trailer = trailer;

    // Build the whole updated file in memory and check it before touching disk.
    let mut updated = Vec::new();
    inc.save_to(&mut updated).map_err(pdf_err)?;
    verify(&updated, meta)?;
    Ok(updated)
}

/// The PDF at `path`, ready for an incremental update; a protected one
/// opened, so what's appended is encrypted like the rest. `reason` words
/// why it can't be changed ([`Error::Unsupported`]).
pub(crate) fn incremental(
    path: &Path,
    reason: impl Fn(Unwritable) -> String,
) -> Result<IncrementalDocument> {
    incremental_bytes(fs::read(path)?, reason)
}

fn incremental_bytes(
    bytes: Vec<u8>,
    reason: impl Fn(Unwritable) -> String,
) -> Result<IncrementalDocument> {
    let opened = open_bytes(&bytes)?;
    if let Some(why) = unwritable(&opened) {
        return Err(Error::Unsupported(reason(why)));
    }
    Ok(IncrementalDocument::create_from(bytes, opened.doc))
}

fn set_or_remove(dict: &mut Dictionary, key: &str, value: Option<&str>) {
    match value {
        Some(v) => dict.set(key, text_string(v)),
        None => {
            dict.remove(key.as_bytes());
        }
    }
}

/// Parses the updated file and confirms it reads back as `meta`.
fn verify(updated: &[u8], meta: &DocMeta) -> Result<()> {
    let opened =
        open_bytes(updated).map_err(|e| Error::Pdf(format!("updated PDF didn't parse: {e}")))?;
    let read_back = read_doc(&opened).meta.into_meta();
    if &read_back != meta {
        return Err(Error::Pdf(format!(
            "updated PDF read back differently: {read_back:?}"
        )));
    }
    Ok(())
}

/// Appends `tail` to the file, restoring the original length on failure.
pub(crate) fn append(path: &Path, original_len: u64, tail: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new().append(true).open(path)?;
    let result = file.write_all(tail).and_then(|_| file.sync_all());
    if let Err(e) = result {
        let _ = file.set_len(original_len);
        return Err(e.into());
    }
    Ok(())
}

fn pdf_err(e: impl std::fmt::Display) -> Error {
    Error::Pdf(e.to_string())
}

// MARK: - Time

/// Current UTC time as `YYYY-MM-DDTHH:MM:SSZ` (XMP date format).
fn utc_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_utc(secs)
}

/// Today's date (UTC) as `YYYY-MM-DD`.
pub fn utc_today() -> String {
    utc_now()[..10].to_string()
}

pub(crate) fn format_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

// MARK: - Tests

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use lopdf::content::{Content, Operation};
    use lopdf::dictionary;

    /// A minimal one-page PDF, optionally with an Info dictionary.
    pub(crate) fn make_pdf(path: &Path, info: Option<Dictionary>) {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let content = Content {
            operations: vec![Operation::new("BT", vec![]), Operation::new("ET", vec![])],
        };
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Contents" => content_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        });
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => vec![page_id.into()],
                "Count" => 1,
            }),
        );
        let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
        doc.trailer.set("Root", catalog_id);
        if let Some(info) = info {
            let info_id = doc.add_object(info);
            doc.trailer.set("Info", info_id);
        }
        doc.save(path).unwrap();
    }

    /// Protects the PDF at `path` (AES-256): `user` opens it, and `owner`
    /// allows everything. `modifiable`: it allows changes to anyone.
    pub(crate) fn protect(path: &Path, user: &str, owner: &str, modifiable: bool) {
        use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
        use lopdf::{EncryptionState, EncryptionVersion};
        use std::sync::Arc;
        let mut doc = Document::load(path).unwrap();
        let id = Object::string_literal("0123456789abcdef");
        doc.trailer.set("ID", Object::Array(vec![id.clone(), id]));
        let filter: Arc<dyn CryptFilter> = Arc::new(Aes256CryptFilter);
        let mut permissions = Permissions::all();
        permissions.set(Permissions::MODIFIABLE, modifiable);
        let state = EncryptionState::try_from(EncryptionVersion::V5 {
            encrypt_metadata: true,
            crypt_filters: [(b"StdCF".to_vec(), filter)].into(),
            file_encryption_key: &[7; 32],
            stream_filter: b"StdCF".to_vec(),
            string_filter: b"StdCF".to_vec(),
            owner_password: owner,
            user_password: user,
            permissions,
        })
        .unwrap();
        doc.encrypt(&state).unwrap();
        doc.save(path).unwrap();
    }

    /// Whether `word` can be read in the file's bytes, as is or as a PDF
    /// string (UTF-16).
    pub(crate) fn readable_in(path: &Path, word: &str) -> bool {
        let bytes = fs::read(path).unwrap();
        let wide: Vec<u8> = word.encode_utf16().flat_map(u16::to_be_bytes).collect();
        bytes
            .windows(word.len())
            .any(|w| w.eq_ignore_ascii_case(word.as_bytes()))
            || bytes.windows(wide.len()).any(|w| w == wide)
    }

    // Passwords are shared by all tests: each test has its own, and one
    // that's never added stays unknown.

    #[test]
    fn protected_pdfs_open_with_a_known_password() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        make_pdf(
            &path,
            Some(dictionary! { "Title" => text_string("Geheimnis") }),
        );
        protect(&path, "open-a", "owner-a", true);
        assert!(!readable_in(&path, "Geheimnis"));

        assert!(matches!(read(&path), Err(Error::Locked)));
        assert!(matches!(password_of(&path), Err(Error::Locked)));
        assert!(matches!(write(&path, &sample()), Err(Error::Locked)));
        assert!(!opens_with(&path, "wrong").unwrap());
        assert!(opens_with(&path, "open-a").unwrap());
        assert!(opens_with(&path, "owner-a").unwrap());

        passwords::add("open-a");
        let got = read(&path).unwrap();
        assert_eq!(got.protection, Protection::Unlocked);
        assert_eq!(got.unwritable_reason, None);
        assert_eq!(got.meta.title.as_deref(), Some("Geheimnis"));
        assert_eq!(password_of(&path).unwrap().as_deref(), Some("open-a"));

        // A PDF that needs none.
        let plain = dir.path().join("b.pdf");
        make_pdf(&plain, None);
        assert_eq!(password_of(&plain).unwrap(), None);
        assert!(!opens_with(&plain, "open-a").unwrap());
        assert_eq!(read(&plain).unwrap().protection, Protection::None);
    }

    #[test]
    fn details_go_encrypted_into_a_protected_pdf() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        make_pdf(&path, None);
        protect(&path, "open-details", "owner-details", true);
        let before = fs::read(&path).unwrap();
        passwords::add("open-details");

        write(&path, &sample()).unwrap();
        let after = fs::read(&path).unwrap();
        assert!(after.starts_with(&before), "appended");
        for word in ["facture", "Utilities", "Paid", "84.20", "documentDate"] {
            assert!(!readable_in(&path, word), "{word} is readable");
        }
        assert_eq!(read(&path).unwrap().meta.into_meta(), sample());
        // Again, over the first update.
        let other = DocMeta {
            title: Some("Neu".into()),
            ..sample()
        };
        write(&path, &other).unwrap();
        assert_eq!(read(&path).unwrap().meta.into_meta(), other);
        // Still protected, and other software can open it too.
        assert!(open_with(&fs::read(&path).unwrap(), &[]).is_err());
        if let Some(pdfium) = crate::text::tests::shared_pdfium() {
            assert_eq!(pdfium.page_count(&path).unwrap(), 1);
        }
    }

    #[test]
    fn restrictions_and_signatures_are_respected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        make_pdf(&path, None);
        protect(&path, "open-restricted", "owner-restricted", false);
        let before = fs::read(&path).unwrap();
        passwords::add("open-restricted");
        assert!(matches!(
            write(&path, &sample()),
            Err(Error::Unsupported(_))
        ));
        assert_eq!(fs::read(&path).unwrap(), before);
        // Its owner may change it.
        let opened = open_with(&before, &["owner-restricted".into()]).unwrap();
        assert_eq!(unwritable(&opened), None);

        // Anyone can open this one, but it's restricted: as before #183.
        let plain = dir.path().join("b.pdf");
        make_pdf(&plain, None);
        protect(&plain, "", "owner-only", false);
        let got = read(&plain).unwrap();
        assert_eq!(got.protection, Protection::None);
        assert!(got.unwritable_reason.is_some());
        assert_eq!(password_of(&plain).unwrap(), None);

        // Signed.
        let signed = dir.path().join("c.pdf");
        make_pdf(&signed, None);
        let mut doc = Document::load(&signed).unwrap();
        let catalog = doc.trailer.get(b"Root").unwrap().as_reference().unwrap();
        doc.get_object_mut(catalog)
            .and_then(Object::as_dict_mut)
            .unwrap()
            .set("AcroForm", dictionary! { "SigFlags" => 3 });
        doc.save(&signed).unwrap();
        protect(&signed, "open-signed", "owner-signed", true);
        let opened = open_with(&fs::read(&signed).unwrap(), &["owner-signed".into()]).unwrap();
        assert_eq!(unwritable(&opened), Some(Unwritable::ProtectedSigned));
    }

    #[test]
    fn rewriting_keeps_the_protection() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        make_pdf(&path, None);
        protect(&path, "open-rewrite", "owner-rewrite", true);
        passwords::add("open-rewrite");
        write(&path, &sample()).unwrap();
        let no_notes = DocMeta {
            notes: None,
            ..sample()
        };
        write(&path, &no_notes).unwrap();
        rewrite_whole(&path).unwrap();
        assert!(open_with(&fs::read(&path).unwrap(), &[]).is_err());
        for word in ["facture", "Utilities", "Paid"] {
            assert!(!readable_in(&path, word), "{word} is readable");
        }
        assert_eq!(read(&path).unwrap().meta.into_meta(), no_notes);
        assert!(opens_with(&path, "owner-rewrite").unwrap());
        if let Some(pdfium) = crate::text::tests::shared_pdfium() {
            assert_eq!(pdfium.page_count(&path).unwrap(), 1);
        }
    }

    #[test]
    fn protected_pdfs_with_object_streams_open() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        make_pdf(
            &path,
            Some(dictionary! { "Title" => text_string("Geheimnis") }),
        );
        protect(&path, "open-objstm", "owner-objstm", true);
        // As most programs write them: objects packed and compressed. The
        // encryption dictionary and the trailer stay readable.
        let mut doc = open_with(&fs::read(&path).unwrap(), &["open-objstm".into()])
            .unwrap()
            .doc;
        let state = doc.encryption_state.clone().unwrap();
        doc.encrypt(&state).unwrap();
        let mut bytes = Vec::new();
        doc.save_modern(&mut bytes).unwrap();
        fs::write(&path, &bytes).unwrap();
        assert!(matches!(read(&path), Err(Error::Locked)));
        assert!(opens_with(&path, "open-objstm").unwrap());
        passwords::add("open-objstm");
        write(&path, &sample()).unwrap();
        assert_eq!(read(&path).unwrap().meta.into_meta(), sample());
    }

    fn sample() -> DocMeta {
        DocMeta {
            id: Some("id-1".into()),
            title: Some("Électricité – facture".into()),
            tags: vec!["Utilities".into(), "Home".into()],
            notes: Some("Paid".into()),
            document_date: Some("2026-10-31".into()),
            favorite: true,
            sender: Some("Électricité de France".into()),
            amount: Some("84.20".into()),
            currency: Some("EUR".into()),
            due_date: Some("2026-11-15".into()),
            remind: Some("1w".into()),
            done: None,
            snoozed: None,
        }
    }

    #[test]
    fn reads_info_dictionary_written_by_other_apps() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.pdf");
        make_pdf(
            &path,
            Some(
                dictionary! { "Title" => text_string("Lease"), "Keywords" => text_string("home; legal") },
            ),
        );
        let meta = read(&path).unwrap().meta.into_meta();
        assert_eq!(meta.title.as_deref(), Some("Lease"));
        assert_eq!(meta.tags, ["home", "legal"]);
    }

    #[test]
    fn incremental_write_round_trips_and_keeps_original_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("scan.pdf");
        make_pdf(
            &path,
            Some(dictionary! { "Producer" => text_string("ScanSnap") }),
        );
        let original = fs::read(&path).unwrap();

        write(&path, &sample()).unwrap();
        let updated = fs::read(&path).unwrap();
        assert!(updated.starts_with(&original), "original bytes preserved");
        assert!(updated.len() > original.len());

        let doc = Document::load(&path).unwrap();
        assert_eq!(read(&path).unwrap().meta.into_meta(), sample());
        let info = info_dict(&doc).unwrap();
        assert_eq!(
            lopdf::decode_text_string(info.get(b"Producer").unwrap()).unwrap(),
            "ScanSnap",
            "other Info entries kept"
        );

        // A second edit appends another update and reads back the new values.
        let mut edited = sample();
        edited.title = None;
        edited.tags = vec!["Taxes".into()];
        write(&path, &edited).unwrap();
        assert_eq!(read(&path).unwrap().meta.into_meta(), edited);
    }

    #[test]
    fn writes_pdf_without_info_dictionary() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bare.pdf");
        make_pdf(&path, None);
        write(&path, &sample()).unwrap();
        assert_eq!(read(&path).unwrap().meta.into_meta(), sample());
    }

    #[test]
    fn refuses_signed_pdfs() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("signed.pdf");
        make_pdf(&path, None);
        // Mark the catalog as having signatures.
        let mut doc = Document::load(&path).unwrap();
        let root = doc.trailer.get(b"Root").unwrap().as_reference().unwrap();
        doc.get_object_mut(root)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set(
                "AcroForm",
                dictionary! { "SigFlags" => 3, "Fields" => vec![] },
            );
        doc.save(&path).unwrap();
        let before = fs::read(&path).unwrap();

        assert!(matches!(
            write(&path, &sample()),
            Err(Error::Unsupported(_))
        ));
        assert_eq!(fs::read(&path).unwrap(), before);
        assert!(read(&path).unwrap().unwritable_reason.is_some());
    }

    #[test]
    fn formats_utc_dates() {
        assert_eq!(format_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc(1_795_000_000), "2026-11-18T11:06:40Z");
        assert_eq!(format_utc(951_782_400), "2000-02-29T00:00:00Z");
    }
}
