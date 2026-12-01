//! Passwords of protected PDFs (#183), as far as this computer knows them.
//!
//! They're tried, one after another, on every PDF that needs one. The list
//! is only in memory here: the app keeps it in the system's keychain and
//! hands it over at startup ([`set`]). It is process-wide, like the
//! language, since PDFs are opened all over (indexing, previews, details).

use std::sync::{RwLock, RwLockReadGuard};

static KNOWN: RwLock<Vec<String>> = RwLock::new(Vec::new());
/// The one Rupert encrypts this library's documents with.
static LIBRARY: RwLock<Option<String>> = RwLock::new(None);

fn list() -> RwLockReadGuard<'static, Vec<String>> {
    KNOWN.read().unwrap_or_else(|e| e.into_inner())
}

/// Replaces the known passwords.
pub fn set(passwords: Vec<String>) {
    let mut known = KNOWN.write().unwrap_or_else(|e| e.into_inner());
    known.clear();
    for p in passwords {
        if !p.is_empty() && !known.contains(&p) {
            known.push(p);
        }
    }
}

/// Adds a password, first in line. Whether it was new.
pub fn add(password: &str) -> bool {
    let mut known = KNOWN.write().unwrap_or_else(|e| e.into_inner());
    if password.is_empty() || known.iter().any(|p| p == password) {
        return false;
    }
    known.insert(0, password.to_string());
    true
}

/// The known passwords, in the order they're tried: the library's first.
pub fn known() -> Vec<String> {
    let library = library();
    let mut out: Vec<String> = library.iter().cloned().collect();
    out.extend(
        list()
            .iter()
            .filter(|p| Some(*p) != library.as_ref())
            .cloned(),
    );
    out
}

/// The passwords the user entered, without the library's.
pub fn entered() -> Vec<String> {
    list().clone()
}

/// The library's password (#183), if it has one.
pub fn library() -> Option<String> {
    LIBRARY.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn set_library(password: Option<String>) {
    *LIBRARY.write().unwrap_or_else(|e| e.into_inner()) = password.filter(|p| !p.is_empty());
}

// MARK: - Tests

/// A library password for one test: tests with one take turns.
#[cfg(test)]
pub(crate) struct TestLibrary(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);

#[cfg(test)]
impl TestLibrary {
    pub(crate) fn set(password: &str) -> Self {
        static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let guard = TURN.lock().unwrap_or_else(|e| e.into_inner());
        set_library(Some(password.to_string()));
        Self(guard)
    }
}

#[cfg(test)]
impl Drop for TestLibrary {
    fn drop(&mut self) {
        set_library(None);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn added_once_and_never_empty() {
        // The list is shared with other tests: only this test's passwords.
        assert!(super::add("passwords-test-one"));
        assert!(!super::add("passwords-test-one"));
        assert!(!super::add(""));
        let known = super::known();
        assert_eq!(
            known.iter().filter(|p| *p == "passwords-test-one").count(),
            1
        );
        assert!(!known.contains(&String::new()));
    }
}
