//! Sealing what Rupert keeps beside a protected PDF (#183), for PDFs that
//! can't take it themselves (they forbid changes, or are signed): AES-256
//! (GCM) with a key made from the PDF's password (PBKDF2, SHA-256). Anyone
//! who can open the PDF can open this, on any computer; nobody else can.
//!
//! The key comes from the password, not from the PDF's own key, so it still
//! opens after another program saved the PDF again.
//!
//! Layout (then base64): version (1), rounds (u32, big-endian), salt (16),
//! nonce (12), sealed bytes with their tag.
//!
//! What goes in the shared catalog is sealed with the library's password
//! instead ([`seal_for_library`]), one small file per document, thousands
//! of them. So their key is made once and kept in memory: the salt is
//! always the same, which a password of six random words can afford.
//! Layout (then base64): version (1), nonce (12), sealed bytes with tag.

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::pbkdf2;
use ring::rand::{SecureRandom, SystemRandom};

use crate::error::{Error, Result};

const VERSION: u8 = 1;
/// OWASP's recommendation for PBKDF2 with SHA-256. (Few in tests, which
/// seal a lot; the number is kept with what's sealed.)
const ROUNDS: u32 = if cfg!(test) { 1_000 } else { 600_000 };
/// A damaged or hostile file mustn't keep the computer busy.
const MAX_ROUNDS: u32 = 5_000_000;
const SALT_LEN: usize = 16;
const HEADER_LEN: usize = 1 + 4 + SALT_LEN + NONCE_LEN;

fn failed<E>(_: E) -> Error {
    Error::Unsupported("encryption failed".into())
}

fn key(password: &str, salt: &[u8], rounds: u32) -> Option<LessSafeKey> {
    let mut bytes = [0u8; 32];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(rounds)?,
        salt,
        password.as_bytes(),
        &mut bytes,
    );
    Some(LessSafeKey::new(
        UnboundKey::new(&AES_256_GCM, &bytes).ok()?,
    ))
}

/// Seals `plain` with `password`.
pub fn seal(plain: &[u8], password: &str) -> Result<String> {
    let mut random = [0u8; SALT_LEN + NONCE_LEN];
    SystemRandom::new().fill(&mut random).map_err(failed)?;
    let (salt, nonce) = random.split_at(SALT_LEN);
    let mut out = Vec::with_capacity(HEADER_LEN + plain.len() + 16);
    out.push(VERSION);
    out.extend_from_slice(&ROUNDS.to_be_bytes());
    out.extend_from_slice(&random);
    let key = key(password, salt, ROUNDS).ok_or_else(|| failed(()))?;
    let mut sealed = plain.to_vec();
    key.seal_in_place_append_tag(
        Nonce::try_assume_unique_for_key(nonce).map_err(failed)?,
        Aad::empty(),
        &mut sealed,
    )
    .map_err(failed)?;
    out.extend_from_slice(&sealed);
    Ok(STANDARD.encode(out))
}

/// What `sealed` holds, with the first of `passwords` that opens it.
pub fn open(sealed: &str, passwords: &[String]) -> Option<Vec<u8>> {
    let bytes = STANDARD.decode(sealed).ok()?;
    if bytes.len() < HEADER_LEN || bytes[0] != VERSION {
        return None;
    }
    let rounds = u32::from_be_bytes(bytes[1..5].try_into().ok()?);
    if rounds > MAX_ROUNDS {
        return None;
    }
    let salt = &bytes[5..5 + SALT_LEN];
    let nonce = &bytes[5 + SALT_LEN..HEADER_LEN];
    passwords.iter().find_map(|p| {
        let mut data = bytes[HEADER_LEN..].to_vec();
        let key = key(p, salt, rounds)?;
        let plain = key
            .open_in_place(
                Nonce::try_assume_unique_for_key(nonce).ok()?,
                Aad::empty(),
                &mut data,
            )
            .ok()?;
        Some(plain.to_vec())
    })
}

// MARK: - With the library's password

const LIBRARY_VERSION: u8 = 1;
/// Says what the key is for; a change of it or of [`LIBRARY_ROUNDS`] needs
/// a new [`LIBRARY_VERSION`].
const LIBRARY_SALT: &[u8] = b"Rupert shared catalog, 1";
const LIBRARY_ROUNDS: u32 = if cfg!(test) { 1_000 } else { 600_000 };

/// The key of the last library password asked for.
fn library_key(password: &str) -> Option<Arc<LessSafeKey>> {
    static LAST: Mutex<Option<(String, Arc<LessSafeKey>)>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((of, key)) = last.as_ref()
        && of == password
    {
        return Some(key.clone());
    }
    let made = Arc::new(key(password, LIBRARY_SALT, LIBRARY_ROUNDS)?);
    *last = Some((password.to_string(), made.clone()));
    Some(made)
}

/// Seals `plain` with the library's `password`. It opens only together
/// with the same `about` (what it describes), so it can't be passed off as
/// another document's.
pub fn seal_for_library(plain: &[u8], about: &[u8], password: &str) -> Result<String> {
    let mut nonce = [0u8; NONCE_LEN];
    SystemRandom::new().fill(&mut nonce).map_err(failed)?;
    let mut sealed = plain.to_vec();
    library_key(password)
        .ok_or_else(|| failed(()))?
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(about),
            &mut sealed,
        )
        .map_err(failed)?;
    let mut out = vec![LIBRARY_VERSION];
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    Ok(STANDARD.encode(out))
}

/// What [`seal_for_library`] sealed, if it's this password and `about`.
pub fn open_for_library(sealed: &str, about: &[u8], password: &str) -> Option<Vec<u8>> {
    let bytes = STANDARD.decode(sealed).ok()?;
    let (version, rest) = bytes.split_first()?;
    if *version != LIBRARY_VERSION || rest.len() < NONCE_LEN {
        return None;
    }
    let (nonce, data) = rest.split_at(NONCE_LEN);
    let mut data = data.to_vec();
    let plain = library_key(password)?
        .open_in_place(
            Nonce::try_assume_unique_for_key(nonce).ok()?,
            Aad::from(about),
            &mut data,
        )
        .ok()?;
    Some(plain.to_vec())
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_librarys_opens_with_its_password_and_document_only() {
        let sealed = seal_for_library(b"Reisepass", b"a", "one-two").unwrap();
        let open = |about: &[u8], pw: &str| open_for_library(&sealed, about, pw);
        assert_eq!(open(b"a", "one-two").as_deref(), Some(&b"Reisepass"[..]));
        assert_eq!(open(b"b", "one-two"), None);
        assert_eq!(open(b"a", "one-three"), None);
        // Again, after another password's key was made.
        assert!(open(b"a", "one-two").is_some());
        assert_ne!(
            sealed,
            seal_for_library(b"Reisepass", b"a", "one-two").unwrap()
        );
        assert_eq!(open_for_library("", b"a", "one-two"), None);
        assert_eq!(open_for_library("AQID", b"a", "one-two"), None);
    }

    #[test]
    fn opens_with_its_password_only() {
        let sealed = seal("Reisepass, Notiz".as_bytes(), "kérosène 7").unwrap();
        assert!(!sealed.contains("Reisepass"));
        let pw = |p: &str| vec![p.to_string()];
        assert_eq!(
            open(&sealed, &["nope".into(), "kérosène 7".into()]).as_deref(),
            Some("Reisepass, Notiz".as_bytes())
        );
        assert_eq!(open(&sealed, &pw("nope")), None);
        assert_eq!(open(&sealed, &[]), None);
        // The same contents never look the same twice.
        assert_ne!(
            sealed,
            seal("Reisepass, Notiz".as_bytes(), "kérosène 7").unwrap()
        );
    }

    #[test]
    fn damaged_contents_dont_open() {
        let pw = vec!["pw".to_string()];
        let sealed = seal(b"secret", "pw").unwrap();
        let mut bytes = STANDARD.decode(&sealed).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        assert_eq!(open(&STANDARD.encode(&bytes), &pw), None);
        // Absurd rounds are refused, not worked through.
        bytes[1..5].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(open(&STANDARD.encode(&bytes), &pw), None);
        assert_eq!(open("not base64!", &pw), None);
        assert_eq!(open("", &pw), None);
    }
}
