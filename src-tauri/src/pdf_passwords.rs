//! Passwords of protected PDFs (#183): asked for once, kept in the system's
//! keychain, and handed to `rupert_core::passwords` at startup. Never in
//! settings files.

use tauri::{AppHandle, Emitter, Manager};

use crate::{AppState, CmdResult, err};
use rupert_core::chatgpt::{join_from_keychain, keychain_part_count, split_for_keychain};
use rupert_core::i18n::tr;
use rupert_core::indexer::Job;
use rupert_core::{CloudState, FileKind, passwords, pdf_meta};

/// Sent after a password was added or the passwords were forgotten: what
/// can be shown changed.
const PASSWORDS_CHANGED: &str = "pdf-passwords-changed";
/// The entry naming how many parts follow (`pdf-passwords.1`, …).
const ENTRY: &str = "pdf-passwords";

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
}

fn save(app: &AppHandle) -> Result<(), String> {
    let before = saved_parts(app);
    let json = serde_json::to_string(&passwords::known()).map_err(err)?;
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
        if FileKind::from_path(&path) != FileKind::Pdf
            || !pdf_meta::opens_with(&path, &password).map_err(err)?
        {
            return Err(tr("This password doesn't open the PDF.").into());
        }
        let new = passwords::add(&password);
        // A keychain that can't be written to is said, but the document is
        // open until Rupert quits.
        let saved = if new { save(&app) } else { Ok(()) };

        let mut docs = state.index.lock().unwrap().locked_docs().map_err(err)?;
        let this = (source_id, rel_path);
        if !docs.contains(&this) {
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
                || !pdf_meta::opens_with(&path, &password).unwrap_or(false)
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
        let _ = app.emit(PASSWORDS_CHANGED, ());
        saved.map(|()| opened)
    })
    .await
    .map_err(err)?
}

/// How many passwords Rupert keeps.
#[tauri::command]
pub fn pdf_passwords_count() -> usize {
    passwords::known().len()
}

/// Forgets every PDF password, and what was read with them.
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
