//! Protected PDFs on the phone (#183): Rupert asks for the password once
//! and shows the document itself, as Quick Look (iPhone) and other apps
//! (Android) can't be handed one: with PDFKit on the iPhone, with Android's
//! PDF renderer on Android 15, or 12 to 14 with the system updates that
//! brought it. On older Android phones the document goes to another app,
//! which asks for the password itself.
//!
//! The passwords stay in the phone's keychain (on Android: encrypted with a
//! key in the Android Keystore) and aren't given to `rupert_core::passwords`:
//! what protected PDFs say would then end up in the phone's index, which is
//! part of its backup. So the phone finds them by name only.

use rupert_core::FileKind;
use rupert_core::i18n::tr;
use rupert_core::words;
use std::path::Path;
use tauri::AppHandle;

use crate::{CmdResult, blocking, device, err};

/// The kept passwords: a JSON list, the latest first.
const KEY: &str = "pdf-passwords";

// MARK: - Kept passwords

fn kept(app: &AppHandle) -> Vec<String> {
    let saved = device(app).keychain_get(KEY).ok().flatten();
    saved
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// Puts a password that opened something first in line.
fn with_first(mut passwords: Vec<String>, password: &str) -> Vec<String> {
    passwords.retain(|p| p != password);
    passwords.insert(0, password.to_string());
    passwords
}

/// Keeps a password. If the keychain refuses, it's asked for again next time.
pub fn keep(app: &AppHandle, password: &str) {
    let before = kept(app);
    let after = with_first(before.clone(), password);
    if after == before {
        return;
    }
    let saved = serde_json::to_string(&after)
        .map_err(err)
        .and_then(|json| device(app).keychain_set_private(KEY, &json).map_err(err));
    if let Err(e) = saved {
        eprintln!("rupert: couldn't keep a PDF's password: {e}");
    }
}

// MARK: - Opening

pub enum Access {
    /// Opens without a password (or isn't a PDF).
    Open,
    /// Needs a password nobody has entered yet.
    Locked,
    /// Opens with this one.
    With(String),
}

/// How the (downloaded) document at `path` opens: with `typed`, if there is
/// one, or else with the kept passwords.
pub fn access(app: &AppHandle, path: &Path, typed: Option<&str>) -> CmdResult<Access> {
    if !cfg!(any(target_os = "ios", target_os = "android"))
        || FileKind::from_path(path) != FileKind::Pdf
    {
        return Ok(Access::Open);
    }
    let mut tries = match typed {
        Some(typed) => words::readings(typed),
        None => kept(app),
    };
    let found = device(app)
        .pdf_password(&path.to_string_lossy(), &tries)
        .map_err(err)?;
    Ok(match (found.locked, found.index) {
        (false, _) => Access::Open,
        (true, Some(i)) if i < tries.len() => Access::With(tries.swap_remove(i)),
        (true, _) => Access::Locked,
    })
}

/// Shows a downloaded document. `false`: it needs a password first.
pub fn show(app: &AppHandle, path: &Path, typed: Option<&str>) -> CmdResult<bool> {
    let at = path.to_string_lossy();
    match access(app, path, typed)? {
        Access::Open => device(app).preview(&at).map_err(err)?,
        Access::With(password) => {
            device(app)
                .preview_protected(&at, &password, tr("Close"))
                .map_err(err)?;
            keep(app, &password);
        }
        Access::Locked if typed.is_some() => {
            return Err(tr("This password doesn't open the PDF.").into());
        }
        Access::Locked => return Ok(false),
    }
    Ok(true)
}

/// A document with the library's password isn't sent from the phone, also
/// when its catalog entry hasn't arrived yet: it would open with the
/// password of the whole library.
pub fn refuse_library_password(app: &AppHandle, path: &Path) -> CmdResult<()> {
    match access(app, path, None)? {
        Access::With(p) if words::is_library_password(&p) => Err(not_from_the_phone()),
        _ => Ok(()),
    }
}

pub fn not_from_the_phone() -> String {
    tr("This document is encrypted with your library password. Send it from your computer.").into()
}

// MARK: - Commands

/// Settings ▸ Protected PDFs: how many passwords are kept.
#[tauri::command]
pub async fn pdf_passwords_count(app: AppHandle) -> CmdResult<usize> {
    blocking(move || Ok(kept(&app).len())).await
}

#[tauri::command]
pub async fn forget_pdf_passwords(app: AppHandle) -> CmdResult<()> {
    blocking(move || device(&app).keychain_delete(KEY).map_err(err)).await
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::with_first;

    #[test]
    fn the_latest_password_is_first_and_kept_once() {
        let list = with_first(vec!["a".into(), "b".into()], "b");
        assert_eq!(list, ["b", "a"]);
        assert_eq!(with_first(list, "c"), ["c", "b", "a"]);
    }
}
