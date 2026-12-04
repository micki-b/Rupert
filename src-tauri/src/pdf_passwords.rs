//! Passwords of protected PDFs (#183): asked for once, kept in the system's
//! keychain, and handed to `rupert_core::passwords` at startup. Never in
//! settings files.

use tauri::{AppHandle, Emitter, Manager};

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use crate::{AppState, CmdResult, err};
use rupert_core::chatgpt::{join_from_keychain, keychain_part_count, split_for_keychain};
use rupert_core::i18n::tr;
use rupert_core::indexer::Job;
use rupert_core::source::Source;
use rupert_core::tag_edit::DocRef;
use rupert_core::{
    CloudState, FileKind, encrypt, fileops, folder_info, passwords, pdf_meta, words,
};

/// Sent after a password was added or the passwords were forgotten: what
/// can be shown changed.
const PASSWORDS_CHANGED: &str = "pdf-passwords-changed";
/// The entry naming how many parts follow (`pdf-passwords.1`, …).
const ENTRY: &str = "pdf-passwords";
/// The library's password, in an entry of its own.
const LIBRARY_ENTRY: &str = "library-password";

// MARK: - Keychain

/// Under the app's own identifier, so a test instance has its own.
fn entry(app: &AppHandle, part: usize) -> Result<keyring::Entry, String> {
    let name = match part {
        0 => ENTRY.to_string(),
        n => format!("{ENTRY}.{n}"),
    };
    keyring::Entry::new(&app.config().identifier, &name).map_err(err)
}

fn read(app: &AppHandle, part: usize) -> Option<String> {
    entry(app, part).ok()?.get_password().ok()
}

fn delete(app: &AppHandle, part: usize) -> Result<(), String> {
    match entry(app, part)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(err(e)),
    }
}

fn saved_parts(app: &AppHandle) -> usize {
    read(app, 0)
        .and_then(|first| keychain_part_count(&first))
        .unwrap_or(0)
}

/// Before anything is indexed: the saved passwords.
pub fn load(app: &AppHandle) {
    let saved = read(app, 0)
        .and_then(|first| join_from_keychain(&first, |i| read(app, i)))
        .and_then(|json| serde_json::from_str::<Vec<String>>(&json).ok());
    passwords::set(saved.unwrap_or_default());
    passwords::set_library(library_entry(app).ok().and_then(|e| e.get_password().ok()));
}

fn library_entry(app: &AppHandle) -> Result<keyring::Entry, String> {
    keyring::Entry::new(&app.config().identifier, LIBRARY_ENTRY).map_err(err)
}

/// Makes `password` the library's on this computer. In the keychain first:
/// nothing may be encrypted with a password that isn't kept.
fn keep_library_password(app: &AppHandle, password: &str) -> Result<(), String> {
    let entry = library_entry(app)?;
    entry.set_password(password).map_err(err)?;
    if entry.get_password().ok().as_deref() != Some(password) {
        return Err(tr("The password couldn't be kept in this computer's keychain.").into());
    }
    passwords::set_library(Some(password.to_string()));
    Ok(())
}

fn save(app: &AppHandle) -> Result<(), String> {
    let before = saved_parts(app);
    let json = serde_json::to_string(&passwords::entered()).map_err(err)?;
    let values = split_for_keychain(&json).map_err(err)?;
    // The parts first, then the entry that names them.
    for (i, value) in values.iter().enumerate().skip(1) {
        entry(app, i)?.set_password(value).map_err(err)?;
    }
    entry(app, 0)?.set_password(&values[0]).map_err(err)?;
    for i in values.len()..=before {
        delete(app, i)?;
    }
    Ok(())
}

// MARK: - Commands

/// Tries `password` on a protected PDF. If it opens it, Rupert keeps it and
/// reads every document it opens; their details kept readable beside them
/// are secured. How many documents it opened.
#[tauri::command]
pub async fn unlock_document(
    source_id: String,
    rel_path: String,
    password: String,
    app: AppHandle,
) -> CmdResult<usize> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let source = state.source(&source_id)?;
        let path = rupert_core::resolve(&source.root, &rel_path).map_err(err)?;
        if FileKind::from_path(&path) != FileKind::Pdf {
            return Err(tr("This password doesn't open the PDF.").into());
        }
        // As typed, or a library password with spaces or capitals.
        let tidy = words::tidy_library_password(&password);
        let opens = |p: &str| pdf_meta::opens_with(&path, p).map_err(err);
        let password = if opens(&password)? {
            password
        } else {
            match tidy.clone() {
                Some(t) if opens(&t)? => t,
                _ => return Err(tr("This password doesn't open the PDF.").into()),
            }
        };
        // A library password made on another computer is this one's too.
        // A keychain that can't be written to is said, but the document is
        // open until Rupert quits.
        let saved = if tidy.as_deref() == Some(&password) && passwords::library().is_none() {
            let kept = keep_library_password(&app, &password);
            if kept.is_err() {
                passwords::add(&password);
            }
            kept
        } else if passwords::library().as_deref() != Some(&password) && passwords::add(&password) {
            save(&app)
        } else {
            Ok(())
        };
        let opened = read_with(&app, &password, Some((source_id, rel_path)))?;
        saved.map(|()| opened)
    })
    .await
    .map_err(err)?
}

/// A password was added: reads every locked document on this computer it
/// opens (and `this`). How many.
fn read_with(
    app: &AppHandle,
    password: &str,
    this: Option<(String, String)>,
) -> Result<usize, String> {
    let state = app.state::<AppState>();
    let mut docs = state.index.lock().unwrap().locked_docs().map_err(err)?;
    if let Some(this) = this
        && !docs.contains(&this)
    {
        docs.push(this);
    }
    let mut opened = 0;
    for (source_id, rel_path) in docs {
        let Ok(source) = state.source(&source_id) else {
            continue;
        };
        let Ok(path) = rupert_core::resolve(&source.root, &rel_path) else {
            continue;
        };
        // Never download one just to try.
        if rupert_core::cloud_state(&path).ok() != Some(CloudState::Local)
            || !pdf_meta::opens_with(&path, password).unwrap_or(false)
        {
            continue;
        }
        opened += 1;
        if let Err(e) = rupert_core::meta::secure_beside(&path) {
            eprintln!("rupert: details beside {rel_path}: {e}");
        }
        state.thumbs.try_again(&path);
        let inbox = state.settings.lock().unwrap().get().inbox.clone();
        let dir = rel_path.rsplit_once('/').map_or("", |(d, _)| d);
        if inbox.is_some_and(|i| i.source_id == source_id && i.rel_path == dir) {
            state.intake.redo(rel_path.clone());
        }
        state.indexer.send(Job::File { source, rel_path });
    }
    // Online-only documents: their sealed catalog entries open now.
    if passwords::library().as_deref() == Some(password) {
        let online = state.index.lock().unwrap().locked_online_docs();
        for (source_id, rel_path) in online.map_err(err)? {
            if let Ok(source) = state.source(&source_id) {
                state.indexer.send(Job::File { source, rel_path });
            }
        }
    }
    let _ = app.emit(PASSWORDS_CHANGED, ());
    Ok(opened)
}

// MARK: - The library's password

/// Whether this computer has the library's password.
#[tauri::command]
pub fn library_password_set() -> bool {
    passwords::library().is_some()
}

/// The library's password, for its recovery sheet.
#[tauri::command]
pub fn library_password_show() -> Option<String> {
    passwords::library()
}

/// A new one to show and write down; nothing keeps it yet.
#[tauri::command]
pub fn library_password_new() -> CmdResult<String> {
    words::generate(words::LIBRARY_WORDS).map_err(err)
}

/// Keeps the library's password: the one just made and written down, or
/// the one typed from another computer's recovery sheet. How many locked
/// documents it opened.
#[tauri::command]
pub async fn library_password_keep(words: String, app: AppHandle) -> CmdResult<usize> {
    tauri::async_runtime::spawn_blocking(move || {
        let password = words::tidy_library_password(&words).ok_or_else(|| {
            tr("That isn't a library password: it's six words from the recovery sheet.").to_string()
        })?;
        match passwords::library() {
            Some(p) if p != password => {
                return Err(tr("This computer already has another library password.").into());
            }
            Some(_) => {}
            None => keep_library_password(&app, &password)?,
        }
        read_with(&app, &password, None)
    })
    .await
    .map_err(err)?
}

/// Prints the recovery sheet the page shows for printing.
#[tauri::command]
pub fn print_recovery_sheet(window: tauri::WebviewWindow) -> CmdResult<()> {
    window.print().map_err(err)
}

// MARK: - Encrypting

/// Progress of Encrypt… and Remove Encryption…: `{ done, total, name }`.
const PROGRESS: &str = "encrypt-progress";
/// Set by Stop; checked between documents.
static STOP: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    done: usize,
    total: usize,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Encrypted {
    pub done: usize,
    /// Documents left as they were, with why.
    pub failed: Vec<(String, String)>,
    pub stopped: bool,
}

/// Encrypts `docs` with the library's password, or with `remove` takes
/// their protection away.
#[tauri::command]
pub async fn encrypt_documents(
    docs: Vec<DocRef>,
    remove: bool,
    app: AppHandle,
) -> CmdResult<Encrypted> {
    STOP.store(false, Ordering::SeqCst);
    tauri::async_runtime::spawn_blocking(move || {
        let password = passwords::library();
        if !remove && password.is_none() {
            return Err(tr("This computer has no library password yet.").into());
        }
        let state = app.state::<AppState>();
        let mut out = Encrypted {
            done: 0,
            failed: Vec::new(),
            stopped: false,
        };
        let total = docs.len();
        for (i, d) in docs.into_iter().enumerate() {
            if STOP.load(Ordering::SeqCst) {
                out.stopped = true;
                break;
            }
            let name = d
                .rel_path
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .to_string();
            let _ = app.emit(
                PROGRESS,
                Progress {
                    done: i,
                    total,
                    name: name.clone(),
                },
            );
            let result = (|| {
                let source = state.source(&d.source_id)?;
                let path = rupert_core::resolve(&source.root, &d.rel_path).map_err(err)?;
                if remove {
                    encrypt::remove(&path, &state.extractor).map_err(err)?;
                } else {
                    let password = password.as_deref().unwrap_or_default();
                    // It replaces a picture and readable details made so far.
                    state.thumbs.forget_kept(&path);
                    encrypt::encrypt(&path, password, &state.extractor).map_err(err)?;
                    rupert_core::meta::secure_beside(&path).map_err(err)?;
                }
                state.indexer.send(Job::File {
                    source,
                    rel_path: d.rel_path.clone(),
                });
                Ok::<_, String>(())
            })();
            match result {
                Ok(()) => out.done += 1,
                Err(e) => out.failed.push((name, e)),
            }
        }
        let _ = app.emit(PASSWORDS_CHANGED, ());
        Ok(out)
    })
    .await
    .map_err(err)?
}

#[tauri::command]
pub fn encrypt_stop() {
    STOP.store(true, Ordering::SeqCst);
}

// MARK: - Folders kept encrypted

/// Said instead of filing, moving or copying a PDF into a folder kept
/// encrypted on a computer without the library's password: the window asks
/// for the six words and tries again.
pub const LIBRARY_PASSWORD_NEEDED: &str = "rupert:library-password-needed";
/// Sent when PDFs that went into a folder kept encrypted couldn't be
/// encrypted: `[{ name, why }]`.
const KEPT_FAILED: &str = "kept-encrypted-failed";
/// One folder's PDFs at a time.
static KEEPING: Mutex<()> = Mutex::new(());

/// A folder kept encrypted, for the lock in the folder tree.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptFolder {
    source_id: String,
    rel_path: String,
}

/// Every folder kept encrypted (the folders inside them are too).
#[tauri::command]
pub fn encrypted_folders(app: AppHandle) -> CmdResult<Vec<KeptFolder>> {
    let state = app.state::<AppState>();
    let folders = state
        .index
        .lock()
        .unwrap()
        .encrypted_folders()
        .map_err(err)?;
    Ok(folders
        .into_iter()
        .map(|(source_id, rel_path)| KeptFolder {
            source_id,
            rel_path,
        })
        .collect())
}

/// A folder's encryption, for Keep Encrypted… and Stop Keeping Encrypted….
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderEncryption {
    /// The folder that keeps this one encrypted: itself or one above it.
    kept_by: Option<String>,
    /// It holds the inbox or is in it: it can't be kept encrypted.
    inbox: bool,
    /// The PDFs to encrypt: on this computer and without a password.
    pdfs: Vec<DocRef>,
    /// PDFs that are online-only: they're encrypted once downloaded.
    online: usize,
    /// PDFs protected already, with the library's password or their own.
    protected: usize,
    /// Other documents, which stay readable.
    others: usize,
}

fn holds_inbox(state: &AppState, source_id: &str, rel_dir: &str) -> bool {
    state
        .settings
        .lock()
        .unwrap()
        .get()
        .inbox
        .as_ref()
        .is_some_and(|i| {
            i.source_id == source_id
                && (fileops::is_within(&i.rel_path, rel_dir)
                    || fileops::is_within(rel_dir, &i.rel_path))
        })
}

#[tauri::command]
pub fn folder_encryption(
    source_id: String,
    rel_dir: String,
    app: AppHandle,
) -> CmdResult<FolderEncryption> {
    let state = app.state::<AppState>();
    let source = state.source(&source_id)?;
    let hits = state
        .index
        .lock()
        .unwrap()
        .hits_under(&source_id, &rel_dir)
        .map_err(err)?;
    let mut out = FolderEncryption {
        kept_by: folder_info::kept_encrypted_by(&source.root, &rel_dir),
        inbox: holds_inbox(&state, &source_id, &rel_dir),
        pdfs: Vec::new(),
        online: 0,
        protected: 0,
        others: 0,
    };
    for h in hits {
        if h.kind != FileKind::Pdf {
            out.others += 1;
        } else if h.protected {
            out.protected += 1;
        } else if h.cloud != CloudState::Local {
            out.online += 1;
        } else {
            out.pdfs.push(DocRef {
                source_id: h.source_id,
                rel_path: h.rel_path,
            });
        }
    }
    Ok(out)
}

/// Keeps a folder encrypted, or stops: what's filed or moved there in
/// Rupert from then on is encrypted. The PDFs already there are encrypted
/// by Encrypt… (`encrypt_documents`); stopping leaves them encrypted.
#[tauri::command]
pub fn set_folder_encrypted(
    source_id: String,
    rel_dir: String,
    on: bool,
    app: AppHandle,
) -> CmdResult<()> {
    let state = app.state::<AppState>();
    let source = state.source(&source_id)?;
    if on && holds_inbox(&state, &source_id, &rel_dir) {
        return Err(tr("The inbox can't be in a folder kept encrypted.").into());
    }
    if on && passwords::library().is_none() {
        return Err(tr("This computer has no library password yet.").into());
    }
    let dir = rupert_core::resolve(&source.root, &rel_dir).map_err(err)?;
    folder_info::set_encrypted(&dir, on).map_err(err)?;
    state
        .index
        .lock()
        .unwrap()
        .set_folder(&source_id, &rel_dir, folder_info::read(&dir).as_ref())
        .map_err(err)?;
    let _ = app.emit(crate::INDEX_CHANGED, ());
    Ok(())
}

/// Before PDFs go into `dest_dir` of `to`: if that folder is kept encrypted
/// and this computer has no library password, [`LIBRARY_PASSWORD_NEEDED`].
/// `any_pdf` is only asked then.
pub fn check_kept(to: &Source, dest_dir: &str, any_pdf: impl FnOnce() -> bool) -> CmdResult<()> {
    if passwords::library().is_none()
        && folder_info::kept_encrypted_by(&to.root, dest_dir).is_some()
        && any_pdf()
    {
        return Err(LIBRARY_PASSWORD_NEEDED.into());
    }
    Ok(())
}

#[derive(Clone, Serialize)]
struct KeptFailure {
    name: String,
    why: String,
}

/// After a document or folder was filed, moved or copied to `rel_path`:
/// if it went into a folder kept encrypted, its PDFs are encrypted, in the
/// background. Those that can't be (signed ones) are said, and stay in
/// Library health.
pub fn encrypt_if_kept(app: &AppHandle, source: Source, rel_path: String) {
    let dir = rel_path.rsplit_once('/').map_or("", |(d, _)| d);
    if folder_info::kept_encrypted_by(&source.root, dir).is_none() {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _one = KEEPING.lock().unwrap_or_else(|e| e.into_inner());
        let Some(password) = passwords::library() else {
            return;
        };
        let state = app.state::<AppState>();
        let pdfs = encrypt::pdfs_at(&source.root, &rel_path).unwrap_or_default();
        let mut failed = Vec::new();
        let mut any = false;
        for rel in pdfs {
            let Ok(path) = rupert_core::resolve(&source.root, &rel) else {
                continue;
            };
            // Online-only ones wait in Library health: reading them would
            // download them.
            if rupert_core::cloud_state(&path).ok() != Some(CloudState::Local) {
                continue;
            }
            let name = rel.rsplit('/').next().unwrap_or_default().to_string();
            // It replaces a picture made so far.
            state.thumbs.forget_kept(&path);
            match encrypt::keep(&path, &password, &state.extractor) {
                Ok(true) => {
                    any = true;
                    state.indexer.send(Job::File {
                        source: source.clone(),
                        rel_path: rel,
                    });
                }
                Ok(false) => {}
                Err(e) => failed.push(KeptFailure {
                    name,
                    why: e.to_string(),
                }),
            }
        }
        if any {
            let _ = app.emit(PASSWORDS_CHANGED, ());
        }
        if !failed.is_empty() {
            let _ = app.emit(KEPT_FAILED, failed);
        }
    });
}

// MARK: - Forgetting

/// How many passwords Rupert keeps.
#[tauri::command]
pub fn pdf_passwords_count() -> usize {
    passwords::entered().len()
}

/// Forgets every PDF password the user entered (not the library's), and
/// what was read with them.
#[tauri::command]
pub async fn forget_pdf_passwords(app: AppHandle) -> CmdResult<()> {
    tauri::async_runtime::spawn_blocking(move || {
        for i in (0..=saved_parts(&app)).rev() {
            delete(&app, i)?;
        }
        passwords::set(Vec::new());
        let state = app.state::<AppState>();
        let docs = state.index.lock().unwrap().protected_docs().map_err(err)?;
        let mut paths = Vec::new();
        for (source_id, rel_path) in docs {
            let Ok(source) = state.source(&source_id) else {
                continue;
            };
            if let Ok(path) = rupert_core::resolve(&source.root, &rel_path) {
                paths.push(path);
            }
            // Its text leaves the index; an online-only one isn't read.
            state.indexer.send(Job::File { source, rel_path });
        }
        state.thumbs.forget(&paths);
        let _ = app.emit(PASSWORDS_CHANGED, ());
        Ok(())
    })
    .await
    .map_err(err)?
}
