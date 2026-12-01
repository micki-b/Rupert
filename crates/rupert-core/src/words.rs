//! Passwords made of words (#183): easy to read off a recovery sheet and to
//! type on a phone, plain ASCII (Apple's PDF software refuses some others).
//!
//! The list is the English BIP-39 one, 2,048 words of 3 to 8 letters (from
//! python-mnemonic, MIT, © 2013–2016 Pavol Rusnak), so each word is 11 bits:
//! six are 66 bits.

use ring::rand::{SecureRandom, SystemRandom};

use crate::error::{Error, Result};

const LIST: &str = include_str!("words_en.txt");
/// How many words the library's password has.
pub const LIBRARY_WORDS: usize = 6;
/// How many a generated password for sending has: it protects one copy.
pub const SENDING_WORDS: usize = 4;

fn list() -> Vec<&'static str> {
    LIST.lines().collect()
}

/// `count` random words, "-" between them.
pub fn generate(count: usize) -> Result<String> {
    let list = list();
    let rng = SystemRandom::new();
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let mut two = [0u8; 2];
        rng.fill(&mut two)
            .map_err(|_| Error::Unsupported("no random numbers".into()))?;
        // 2,048 divides 65,536: every word is as likely.
        out.push(list[u16::from_be_bytes(two) as usize % list.len()]);
    }
    Ok(out.join("-"))
}

/// A library password as Rupert writes it, from what someone typed:
/// capitals, spaces or line breaks between the words, even the numbers a
/// recovery sheet puts before them. `None` if it isn't one.
pub fn tidy_library_password(typed: &str) -> Option<String> {
    let words: Vec<String> = typed
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !w.chars().all(|c| c.is_ascii_digit()))
        .map(str::to_lowercase)
        .collect();
    let list = list();
    (words.len() == LIBRARY_WORDS && words.iter().all(|w| list.contains(&w.as_str())))
        .then(|| words.join("-"))
}

/// What a typed password may stand for, in the order to try: as typed, then
/// as a library password.
pub fn readings(typed: &str) -> Vec<String> {
    let mut out = vec![typed.to_string()];
    if let Some(tidy) = tidy_library_password(typed)
        && tidy != typed
    {
        out.push(tidy);
    }
    out
}

/// Whether `password` is one Rupert makes for a library.
pub fn is_library_password(password: &str) -> bool {
    tidy_library_password(password).as_deref() == Some(password)
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_whole_and_plain() {
        let list = list();
        assert_eq!(list.len(), 2048);
        assert!(
            list.iter()
                .all(|w| (3..=8).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_lowercase()))
        );
        let unique: std::collections::HashSet<_> = list.iter().collect();
        assert_eq!(unique.len(), 2048);
    }

    #[test]
    fn words_are_random_and_read_back() {
        let a = generate(LIBRARY_WORDS).unwrap();
        let b = generate(LIBRARY_WORDS).unwrap();
        assert_ne!(a, b);
        assert_eq!(a.split('-').count(), 6);
        assert_eq!(tidy_library_password(&a).as_deref(), Some(a.as_str()));
        let sheet: String = a
            .split('-')
            .enumerate()
            .map(|(i, w)| format!("{}. {}\n", i + 1, w.to_uppercase()))
            .collect();
        assert_eq!(tidy_library_password(&sheet), Some(a.clone()));
        assert_eq!(readings(&a).len(), 1);
        assert!(is_library_password(&a));
        let spoken = a.replace('-', " ");
        assert_eq!(readings(&spoken), [spoken.clone(), a.clone()]);
        assert!(!is_library_password(&spoken));
        assert_eq!(readings("blue heron"), ["blue heron"]);
        assert_eq!(tidy_library_password(&a.replace('-', "  ")), Some(a));
        assert_eq!(tidy_library_password("correct horse battery staple"), None);
        assert_eq!(
            tidy_library_password("abandon ability able about above xyzzy"),
            None
        );
    }
}
