//! Watching sources for changes made outside Rupert (Finder, Explorer, sync
//! clients) and reporting which folders changed, or that changes were missed
//! (#181) and everything should be looked at again.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use notify_debouncer_mini::notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, Debouncer, new_debouncer};
use serde::Serialize;

use crate::error::Result;
use crate::file_kind::is_ignored_name;
use crate::listing::relative;
use crate::sidecar;
use crate::source::Source;

const DEBOUNCE: Duration = Duration::from_millis(400);
/// The least time between two "changes were missed" calls: a busy folder can
/// overflow the system's change buffer again and again, and each call means
/// looking at every source again.
const MISSED_GAP: Duration = Duration::from_secs(60);

// MARK: - DirChange

/// A folder whose contents changed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirChange {
    pub source_id: String,
    /// `/`-separated, relative to the source root; `""` is the root.
    pub rel_dir: String,
}

// MARK: - LibraryWatcher

#[derive(Debug, Clone)]
struct WatchedRoot {
    source_id: String,
    /// The path as the user chose it.
    root: PathBuf,
    /// The fully resolved path. Some backends (FSEvents) report resolved
    /// paths, e.g. `/private/var/...` for `/var/...`.
    canonical: PathBuf,
}

/// Watches every source root recursively and calls `on_change` with the
/// folders whose contents changed, batched and de-duplicated.
///
/// When the system says changes were lost (#181: on Windows, a change buffer
/// that overflowed in a busy folder; FSEvents' "must scan subdirectories";
/// inotify's queue overflow), it calls `on_missed` instead, at most once a
/// minute: then every source should be synced again.
pub struct LibraryWatcher {
    debouncer: Debouncer<RecommendedWatcher>,
    roots: Arc<RwLock<Vec<WatchedRoot>>>,
}

impl LibraryWatcher {
    pub fn new(
        on_change: impl Fn(Vec<DirChange>) + Send + 'static,
        on_missed: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self> {
        let roots: Arc<RwLock<Vec<WatchedRoot>>> = Arc::default();
        let roots_for_events = Arc::clone(&roots);
        let missed = Throttle::new(MISSED_GAP, on_missed);
        let debouncer = new_debouncer(DEBOUNCE, move |result: DebounceEventResult| {
            let events = match result {
                Ok(DebouncedEventBatch::Events(events)) => events,
                Ok(DebouncedEventBatch::Rescan) => {
                    missed.hit();
                    return;
                }
                _ => return,
            };
            let roots = roots_for_events.read().unwrap();
            let changes: BTreeSet<DirChange> = events
                .iter()
                .flat_map(|e| changed_dirs(&roots, &e.path))
                .collect();
            if !changes.is_empty() {
                on_change(changes.into_iter().collect());
            }
        })?;
        Ok(Self { debouncer, roots })
    }

    /// Makes the watched set match `sources`. Unavailable roots are skipped;
    /// call again when they come back.
    pub fn set_sources(&mut self, sources: &[Source]) -> Result<()> {
        let mut roots = self.roots.write().unwrap();
        for old in roots.drain(..) {
            let _ = self.debouncer.watcher().unwatch(&old.root);
        }
        // One folder that can't be watched mustn't leave the others unwatched.
        let mut failed = None;
        for source in sources.iter().filter(|s| s.is_available()) {
            if let Err(e) = self
                .debouncer
                .watcher()
                .watch(&source.root, RecursiveMode::Recursive)
            {
                failed.get_or_insert(e);
                continue;
            }
            roots.push(WatchedRoot {
                source_id: source.id.clone(),
                root: source.root.clone(),
                canonical: std::fs::canonicalize(&source.root)
                    .unwrap_or_else(|_| source.root.clone()),
            });
        }
        match failed {
            Some(e) => Err(e.into()),
            None => Ok(()),
        }
    }
}

/// The changed folder in every source holding `path`: sources can be nested
/// (an inbox added as its own source inside a synced folder).
fn changed_dirs<'a>(
    roots: &'a [WatchedRoot],
    path: &'a Path,
) -> impl Iterator<Item = DirChange> + 'a {
    roots.iter().filter_map(|root| changed_dir(root, path))
}

/// Maps a changed path to the folder that contains it, or `None` if the
/// change is irrelevant (outside every source, or inside ignored files such
/// as `.rupert/catalog/` or `.DS_Store`). A changed sidecar
/// (`Taxes/.rupert/W-2.pdf.json`, e.g. synced from another machine) counts
/// as a change to the document's folder.
fn changed_dir(root: &WatchedRoot, path: &Path) -> Option<DirChange> {
    if !path.starts_with(&root.canonical) && !path.starts_with(&root.root) {
        return None;
    }
    let base = if path.starts_with(&root.canonical) {
        &root.canonical
    } else {
        &root.root
    };
    let rel = relative(base, path)?;
    if rel.is_empty() {
        return None; // the root itself
    }
    let rel = sidecar_owner(&rel).unwrap_or(rel);
    if rel.split('/').any(is_ignored_name) {
        return None;
    }
    let rel_dir = rel.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    Some(DirChange {
        source_id: root.source_id.clone(),
        rel_dir: rel_dir.to_string(),
    })
}

// MARK: - Throttle

/// Calls `f` at most once per `gap`. A hit within the gap isn't lost: it
/// calls `f` once when the gap is over, however many hits came meanwhile.
#[derive(Clone)]
struct Throttle {
    gap: Duration,
    f: Arc<dyn Fn() + Send + Sync>,
    state: Arc<Mutex<ThrottleState>>,
}

#[derive(Default)]
struct ThrottleState {
    last: Option<Instant>,
    /// A call is waiting for the gap to end.
    waiting: bool,
}

impl Throttle {
    fn new(gap: Duration, f: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            gap,
            f: Arc::new(f),
            state: Arc::default(),
        }
    }

    fn hit(&self) {
        let mut state = self.state.lock().unwrap();
        if state.waiting {
            return;
        }
        let wait = state
            .last
            .map(|last| self.gap.saturating_sub(last.elapsed()))
            .unwrap_or_default();
        if wait.is_zero() {
            state.last = Some(Instant::now());
            drop(state);
            (self.f)();
            return;
        }
        state.waiting = true;
        drop(state);
        let this = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(wait);
            {
                let mut state = this.state.lock().unwrap();
                state.waiting = false;
                state.last = Some(Instant::now());
            }
            (this.f)();
        });
    }
}

/// `Taxes/.rupert/W-2.pdf.json` → `Taxes/W-2.pdf`.
fn sidecar_owner(rel: &str) -> Option<String> {
    let (parent, name) = rel.rsplit_once('/').unwrap_or(("", rel));
    let dir = parent.strip_suffix(sidecar::DIR_NAME)?;
    if !(dir.is_empty() || dir.ends_with('/')) {
        return None;
    }
    let file = name.strip_suffix(".json")?;
    Some(format!("{dir}{file}"))
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn root(id: &str, path: &str) -> WatchedRoot {
        WatchedRoot {
            source_id: id.into(),
            root: path.into(),
            canonical: path.into(),
        }
    }

    #[test]
    fn maps_paths_to_parent_folders() {
        let roots = [root("a", "/lib/a"), root("b", "/lib/b")];
        let change = |p: &str| changed_dirs(&roots, Path::new(p)).next();

        assert_eq!(
            change("/lib/a/Taxes/W-2.pdf"),
            Some(DirChange {
                source_id: "a".into(),
                rel_dir: "Taxes".into()
            })
        );
        assert_eq!(change("/lib/b/scan.pdf").unwrap().rel_dir, "");
        assert_eq!(change("/lib/b/scan.pdf").unwrap().source_id, "b");
        assert_eq!(change("/lib/a"), None);
        assert_eq!(change("/elsewhere/x.pdf"), None);
        assert_eq!(change("/lib/a/.DS_Store"), None);
        assert_eq!(
            change("/lib/a/Taxes/.rupert/W-2.pdf.json").unwrap().rel_dir,
            "Taxes"
        );
        assert_eq!(change("/lib/a/.rupert/scan.pdf.json").unwrap().rel_dir, "");
        // A folder's own details (favorite) re-sync that folder.
        assert_eq!(
            change("/lib/a/Taxes/.rupert/.folder.json").unwrap().rel_dir,
            "Taxes"
        );
        assert_eq!(change("/lib/a/.rupert/.folder.json").unwrap().rel_dir, "");
        assert_eq!(change("/lib/a/Taxes/.rupert/W-2.pdf.json.tmp"), None);
        assert_eq!(change("/lib/a/.rupert/catalog/ab/ab12.json.gz"), None);
        assert_eq!(change("/lib/a/.rupert/catalog/ab.json"), None);
        assert_eq!(
            change("/lib/a/x.rupert/a.json").unwrap().rel_dir,
            "x.rupert"
        );
    }

    #[test]
    fn reports_every_source_holding_the_path() {
        let roots = [root("outer", "/lib"), root("inbox", "/lib/Inbox")];
        let changes: Vec<_> = changed_dirs(&roots, Path::new("/lib/Inbox/scan.pdf"))
            .map(|c| (c.source_id, c.rel_dir))
            .collect();
        assert_eq!(
            changes,
            [
                ("outer".to_string(), "Inbox".to_string()),
                ("inbox".to_string(), String::new()),
            ]
        );
    }

    #[test]
    fn throttle_calls_at_once_then_once_after_the_gap() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        let throttle = Throttle::new(Duration::from_millis(300), move || {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        throttle.hit();
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "the first hit calls at once"
        );
        for _ in 0..5 {
            throttle.hit();
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1, "hits within the gap wait");
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "and make one call after it"
        );
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "nothing more without a hit"
        );
        throttle.hit();
        assert_eq!(
            calls.load(Ordering::SeqCst),
            3,
            "a hit after the gap calls at once"
        );
    }

    #[test]
    fn reports_new_file_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("Inbox")).unwrap();
        let mut store = crate::source::SourceStore::load(dir.path().join("sources.json")).unwrap();
        let source = store.add(dir.path().join("Inbox"), None).unwrap();

        let (tx, rx) = mpsc::channel();
        let mut watcher = LibraryWatcher::new(
            move |changes| {
                let _ = tx.send(changes);
            },
            || {},
        )
        .unwrap();
        watcher.set_sources(store.sources()).unwrap();

        // Give the backend a moment to start (FSEvents can miss very early writes).
        std::thread::sleep(Duration::from_millis(500));
        std::fs::write(dir.path().join("Inbox/scan.pdf"), b"x").unwrap();

        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) {
            let Ok(changes) = rx.recv_timeout(left) else {
                break;
            };
            if changes
                .iter()
                .any(|c| c.source_id == source.id && c.rel_dir.is_empty())
            {
                return;
            }
        }
        panic!("no change reported for the new file");
    }
}
