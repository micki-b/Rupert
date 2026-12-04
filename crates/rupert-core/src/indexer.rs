//! Background indexing: keeps the search index in step with the sources.
//!
//! Runs on its own thread and processes [`Job`]s: a full sync at startup
//! (only changed files are re-read), folder syncs when the watcher reports
//! changes, and single files after Rupert saves metadata.
//!
//! Online-only files are never read, unless the source has "download
//! online-only files to index them" turned on. Their entry comes from the
//! shared catalog when another machine has indexed them, from the file's
//! sidecar (metadata, imported text), and otherwise from the name.
//!
//! With downloading on, once the regular work is done the worker fetches
//! online-only documents whose text is unknown a few at a time, indexes
//! them, records them in the catalog (even when they turn out to have no
//! text, so no machine fetches them again) and frees the space again.
//!
//! With search by meaning on (#114), what's left of idle time goes to
//! making vectors of documents' text, a few at a time, unless another
//! computer already put them in the catalog.
//!
//! In [`Mode::Viewer`] (the phone) the indexer only reads: it uses the
//! catalog and sidecars of every source but never writes, prunes or
//! downloads anything.

use std::collections::{HashMap, HashSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::catalog::{self, CatalogEntry};
use crate::cloud;
use crate::error::{Error, Result};
use crate::file_kind::FileKind;
use crate::folder_info::{self, FolderInfo};
use crate::index::{DocRow, Index, Stamp, TextState};
use crate::listing::{CloudState, Entry, cloud_state, list_dir};
use crate::meaning::{self, Embedder, Stored, Vectors};
use crate::meta::{self, DocMeta, PartialMeta, Storage};
use crate::pdf_meta::Protection;
use crate::sidecar::{self, Sidecar};
use crate::source::Source;
use crate::text::TextExtractor;
use crate::thumbs::Thumbnails;

/// Online-only files fetched at once (downloads are slow but not
/// bandwidth-bound, so a few in parallel help a lot).
const DOWNLOAD_BATCH: usize = 6;
/// Larger files aren't downloaded just to read their text.
const MAX_DOWNLOAD_BYTES: u64 = 100 * 1024 * 1024;
/// Kept pictures made per turn of the idle loop, so a new job waits at
/// most a few renders.
const PICTURE_BATCH: usize = 4;
/// Texts embedded per turn of the idle loop (#114): a fraction of a
/// second each, so a new job waits little.
const MEANING_BATCH: usize = 4;

// MARK: - Options

/// What the indexer may change besides its own index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Full Rupert: keeps the catalog of cloud sources current and
    /// downloads online-only files for sources that ask for it.
    #[default]
    Library,
    /// A viewer such as the phone app: reads the catalog and sidecars of
    /// every source (its sync folders don't reveal the provider) and never
    /// writes, prunes or downloads.
    Viewer,
}

/// Called with a hidden `.rupert` folder before it is read, so a viewer can
/// have the sync service fetch it first. Only those small folders are
/// passed; documents are never.
pub type PrepareHidden = Box<dyn Fn(&Path) + Send>;

#[derive(Default)]
pub struct Options {
    pub mode: Mode,
    pub prepare_hidden: Option<PrepareHidden>,
    /// Where to keep a picture of each PDF in a cloud folder while it's on
    /// this computer (#62), so it still has one once it's online-only.
    pub pictures: Option<Thumbnails>,
    /// Makes vectors for search by meaning (#114) in idle time, while it's
    /// [`Embedder::ready`].
    pub meaning: Option<Arc<dyn Embedder>>,
}

// MARK: - Jobs and progress

#[derive(Debug, Clone)]
pub enum Job {
    /// Bring every source up to date and drop sources not listed.
    SyncAll(Vec<Source>),
    /// Bring one source up to date (e.g. just added, or its filter changed).
    SyncSource(Source),
    /// One folder changed (non-recursive, plus vanished/new subfolders).
    SyncDir {
        source: Source,
        rel_dir: String,
    },
    /// One file changed (e.g. Rupert just saved its metadata).
    File {
        source: Source,
        rel_path: String,
    },
    RemoveSource(String),
    /// "Index this folder" (#78): re-read every document in a folder and
    /// its subfolders, even unchanged ones, and download its online-only
    /// PDFs and text files to read them (then free the space again), even
    /// if the source doesn't download on its own.
    IndexFolder {
        source: Source,
        rel_dir: String,
    },
    /// Search by meaning was turned on or its model arrived (#114): work
    /// through the texts without vectors.
    Meaning,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub active: bool,
    pub done: usize,
    pub total: usize,
    pub current: Option<String>,
    /// False when PDFium couldn't be loaded: PDFs get no body text.
    pub pdf_text: bool,
    /// Online-only documents being downloaded to read their text.
    pub download_done: usize,
    pub download_total: usize,
    /// Stopped by the user (#78): nothing is indexed, downloaded or drawn
    /// until [`IndexerHandle::resume`].
    pub stopped: bool,
    /// Kept pictures being made in idle time for documents already
    /// indexed (#62).
    pub picture_done: usize,
    pub picture_total: usize,
    /// Texts with vectors for search by meaning, of all texts (#114); both
    /// 0 when it's off or done.
    pub meaning_done: usize,
    pub meaning_total: usize,
}

#[derive(Clone)]
pub struct IndexerHandle {
    tx: Sender<Job>,
    stop: Arc<AtomicBool>,
}

impl IndexerHandle {
    pub fn send(&self, job: Job) {
        let _ = self.tx.send(job);
    }

    /// Stops indexing, downloading and picture making after the file in
    /// hand (#78). Jobs sent meanwhile are dropped, except removing a
    /// source; [`Self::resume`] and a sync bring everything up to date.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    /// Lets work happen again. The caller then sends the syncs it wants
    /// (on the computer, a `SyncAll`).
    pub fn resume(&self) {
        self.stop.store(false, Ordering::SeqCst);
    }
}

/// Starts the indexer thread. `on_progress` is called while work is in
/// progress (throttled) and once when idle; `on_changed` after the index
/// changed, so the UI can refresh searches and tag lists.
pub fn spawn(
    index_path: PathBuf,
    extractor: TextExtractor,
    on_progress: impl Fn(Progress) + Send + 'static,
    on_changed: impl Fn() + Send + 'static,
) -> Result<IndexerHandle> {
    spawn_with(
        index_path,
        extractor,
        Options::default(),
        on_progress,
        on_changed,
    )
}

/// [`spawn`] with [`Options`], e.g. read-only for a viewer.
pub fn spawn_with(
    index_path: PathBuf,
    extractor: TextExtractor,
    options: Options,
    on_progress: impl Fn(Progress) + Send + 'static,
    on_changed: impl Fn() + Send + 'static,
) -> Result<IndexerHandle> {
    let index = Index::open(&index_path)?;
    let (tx, rx) = mpsc::channel();
    let stop = Arc::new(AtomicBool::new(false));
    let stopping = stop.clone();
    std::thread::Builder::new()
        .name("rupert-indexer".into())
        .spawn(move || {
            let mut worker = Worker {
                index,
                extractor,
                on_progress: Box::new(on_progress),
                on_changed: Box::new(on_changed),
                progress: Progress::default(),
                last_report: Instant::now(),
                dirty: false,
                downloads: Downloads::default(),
                mode: options.mode,
                prepare_hidden: options.prepare_hidden,
                pictures: Pictures {
                    thumbs: options.pictures,
                    ..Pictures::default()
                },
                meaning: MeaningWork {
                    embedder: options.meaning,
                    due: true,
                    failed: HashSet::new(),
                },
                stop: stopping,
            };
            worker.run(rx);
        })?;
    Ok(IndexerHandle { tx, stop })
}

// MARK: - Worker

struct Worker {
    index: Index,
    extractor: TextExtractor,
    on_progress: Box<dyn Fn(Progress) + Send>,
    on_changed: Box<dyn Fn() + Send>,
    progress: Progress,
    last_report: Instant,
    dirty: bool,
    downloads: Downloads,
    mode: Mode,
    prepare_hidden: Option<PrepareHidden>,
    pictures: Pictures,
    meaning: MeaningWork,
    /// Set by [`IndexerHandle::stop`].
    stop: Arc<AtomicBool>,
}

/// Kept pictures still to make for documents already indexed, in idle time.
#[derive(Default)]
struct Pictures {
    thumbs: Option<Thumbnails>,
    queue: VecDeque<PathBuf>,
    /// Queued or tried this session, so nothing is rendered twice.
    seen: HashSet<PathBuf>,
}

/// Vectors still to make for search by meaning (#114), in idle time.
struct MeaningWork {
    embedder: Option<Arc<dyn Embedder>>,
    /// There may be texts without vectors (set by changes; cleared when
    /// none are left).
    due: bool,
    /// Texts that couldn't be embedded this session, never tried again.
    failed: HashSet<String>,
}

/// The queue of online-only documents to download and index.
#[derive(Default)]
struct Downloads {
    queue: VecDeque<(String, String)>,
    queued: HashSet<(String, String)>,
    /// Tried this session (whatever the outcome); never queued again, so a
    /// file that can't be read or evicted can't loop.
    attempted: HashSet<(String, String)>,
    /// Asked for with "Index this folder": downloaded even if the source
    /// doesn't download on its own.
    forced: HashSet<(String, String)>,
    /// Set aside by Stop, back in the queue on Resume.
    paused: VecDeque<(String, String)>,
    /// Latest settings of every source seen, by id.
    sources: HashMap<String, Source>,
}

/// A document file found on disk.
struct Found {
    rel_path: String,
    entry: Entry,
    /// Modification time of its sidecar, if it has one.
    sidecar_ms: Option<i64>,
    /// A viewer: modification time of its catalog entry (#176).
    catalog_ms: Option<i64>,
}

impl Found {
    fn new(entry: Entry, sidecars: &HashMap<String, i64>) -> Self {
        Found {
            rel_path: entry.rel_path.clone(),
            sidecar_ms: sidecars.get(&entry.name).copied(),
            catalog_ms: None,
            entry,
        }
    }
}

impl Worker {
    fn run(&mut self, rx: Receiver<Job>) {
        self.progress.pdf_text = self.extractor.pdf_supported();
        self.report(true);
        loop {
            if self.stopped() {
                self.pause_queues();
            } else if !self.downloads.paused.is_empty() {
                self.unpause_queues();
            }
            // Jobs come first; downloads, then pictures, then vectors fill
            // the idle time between them.
            let meaning_due = self.meaning_due();
            let first = if self.downloads.queue.is_empty()
                && self.pictures.queue.is_empty()
                && !meaning_due
            {
                match rx.recv() {
                    Ok(job) => job,
                    Err(_) => return,
                }
            } else {
                match rx.try_recv() {
                    Ok(job) => job,
                    Err(TryRecvError::Empty) => {
                        if !self.downloads.queue.is_empty() {
                            self.download_batch();
                        } else if !self.pictures.queue.is_empty() {
                            self.picture_batch();
                        } else {
                            self.meaning_batch();
                        }
                        continue;
                    }
                    Err(TryRecvError::Disconnected) => return,
                }
            };
            // Coalesce whatever queued up meanwhile; a full sync covers the rest.
            let mut jobs = vec![first];
            jobs.extend(rx.try_iter());
            let jobs = coalesce(jobs);

            // Stopped: only removing a source still happens.
            let jobs: Vec<Job> = if self.stopped() {
                jobs.into_iter()
                    .filter(|j| matches!(j, Job::RemoveSource(_)))
                    .collect()
            } else {
                jobs
            };

            self.progress.active = true;
            self.report(true);
            for job in jobs {
                if let Err(e) = self.handle(job) {
                    eprintln!("rupert: indexing error: {e}");
                }
            }
            self.progress = Progress {
                pdf_text: self.extractor.pdf_supported(),
                download_done: self.progress.download_done,
                download_total: self.progress.download_total,
                picture_done: self.progress.picture_done,
                picture_total: self.progress.picture_total,
                meaning_done: self.progress.meaning_done,
                meaning_total: self.progress.meaning_total,
                ..Default::default()
            };
            // Anything indexed may have new text to embed.
            if self.dirty {
                self.meaning.due = true;
            }
            self.flush_changed();
            self.report(true);
        }
    }

    fn handle(&mut self, job: Job) -> Result<()> {
        match job {
            Job::SyncAll(sources) => {
                let ids: Vec<&str> = sources.iter().map(|s| s.id.as_str()).collect();
                self.index.retain_sources(&ids)?;
                self.dirty = true;
                self.downloads
                    .sources
                    .retain(|id, _| ids.contains(&id.as_str()));
                for source in &sources {
                    self.sync(source, "", true)?;
                    self.queue_downloads(source)?;
                    self.queue_pictures(source)?;
                }
                // Vectors of texts no document has any more.
                if !self.stopped() {
                    self.index.prune_meaning(meaning::MODEL.id)?;
                }
            }
            Job::SyncSource(source) => {
                self.sync(&source, "", true)?;
                self.queue_downloads(&source)?;
                self.queue_pictures(&source)?;
            }
            Job::SyncDir { source, rel_dir } => {
                self.sync(&source, &rel_dir, false)?;
                self.queue_downloads(&source)?;
            }
            Job::File { source, rel_path } => {
                let parent = rel_path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
                let found = list_dir(&source.root, parent, source.show_all_types)?
                    .into_iter()
                    .find(|e| !e.is_dir && e.rel_path == rel_path);
                match found {
                    Some(entry) => {
                        let sidecars = self.sidecar_mtimes(&source.root.join(parent));
                        let found = self.with_catalog_ms(&source, Found::new(entry, &sidecars));
                        self.index_file(&source, &found)?
                    }
                    None => self.remove_file(&source, &rel_path)?,
                }
            }
            Job::IndexFolder { source, rel_dir } => self.index_folder(&source, &rel_dir)?,
            Job::RemoveSource(id) => {
                self.index.remove_source(&id)?;
                self.downloads.sources.remove(&id);
                self.dirty = true;
            }
            Job::Meaning => {
                self.meaning.due = true;
                self.meaning.failed.clear();
            }
        }
        Ok(())
    }

    /// Brings the index in line with disk at `rel_dir`: everything below it
    /// if `recursive`, otherwise the folder's own files plus subfolders that
    /// appeared or disappeared.
    fn sync(&mut self, source: &Source, rel_dir: &str, recursive: bool) -> Result<()> {
        if !source.is_available() {
            return Ok(()); // keep what we know until it comes back
        }
        let rel_dir = rel_dir.trim_matches('/');
        if rel_dir.is_empty() && recursive {
            self.prepare(&catalog::dir(&source.root));
        }
        let mut found = Vec::new();
        let mut subdirs = Vec::new();
        if recursive {
            let mut dirs = Vec::new();
            self.walk(source, rel_dir, &mut found, &mut dirs);
            // Folder details (favorites) of every folder walked.
            let infos: Vec<(String, FolderInfo)> = dirs
                .into_iter()
                .filter_map(|d| folder_info::read(&source.root.join(&d)).map(|i| (d, i)))
                .collect();
            self.dirty |= self
                .index
                .replace_folders_under(&source.id, rel_dir, &infos)?;
        } else {
            let sidecars = self.sidecar_mtimes(&source.root.join(rel_dir));
            for entry in list_dir(&source.root, rel_dir, source.show_all_types)? {
                if entry.is_dir {
                    subdirs.push(entry.rel_path.clone());
                } else {
                    found.push(Found::new(entry, &sidecars));
                }
            }
            // This folder's own details, and forget vanished subfolders'.
            let info = folder_info::read(&source.root.join(rel_dir));
            self.index.set_folder(&source.id, rel_dir, info.as_ref())?;
            for known in self.index.folders_under(&source.id, rel_dir)? {
                let top = known
                    .strip_prefix(rel_dir)
                    .unwrap_or(&known)
                    .trim_start_matches('/')
                    .split('/')
                    .next()
                    .unwrap_or_default()
                    .to_string();
                let sub = if rel_dir.is_empty() {
                    top
                } else {
                    format!("{rel_dir}/{top}")
                };
                if known != rel_dir && !subdirs.contains(&sub) {
                    self.index.set_folder(&source.id, &known, None)?;
                }
            }
            self.dirty = true;
        }

        let known = self.index.stamps_under(&source.id, rel_dir)?;
        let in_dir = |p: &str| p.rsplit_once('/').map(|(d, _)| d).unwrap_or("") == rel_dir;

        // Vanished files (and, non-recursively, whole vanished subfolders).
        let present: HashSet<&str> = found.iter().map(|f| f.rel_path.as_str()).collect();
        let subdir_set: HashSet<&str> = subdirs.iter().map(String::as_str).collect();
        let gone: Vec<String> = known
            .keys()
            .filter(|p| {
                if recursive || in_dir(p) {
                    !present.contains(p.as_str())
                } else {
                    !subdir_set.iter().any(|d| p.starts_with(&format!("{d}/")))
                }
            })
            .cloned()
            .collect();
        for rel in &gone {
            self.remove_file(source, rel)?;
        }

        // A viewer reads a document again when its catalog entry changed
        // (another computer added its text or vectors, #176).
        let found: Vec<Found> = found
            .into_iter()
            .map(|f| self.with_catalog_ms(source, f))
            .collect();

        // New or changed files.
        let todo: Vec<&Found> = found
            .iter()
            .filter(|f| needs_indexing(known.get(&f.rel_path), f, self.mode))
            .collect();
        self.progress.total += todo.len();
        for f in todo {
            if self.stopped() {
                return Ok(()); // the rest waits for Resume or the next launch
            }
            self.progress.current = Some(f.rel_path.clone());
            let result = catch_unwind(AssertUnwindSafe(|| self.index_file(source, f)));
            match result {
                Ok(Err(e)) => eprintln!("rupert: couldn't index {}: {e}", f.rel_path),
                Err(_) => eprintln!("rupert: indexing {} crashed; skipped", f.rel_path),
                Ok(Ok(())) => {}
            }
            self.progress.done += 1;
            self.report(false);
        }

        // Subfolders we have nothing for may be newly moved in.
        if !recursive {
            for d in &subdirs {
                let prefix = format!("{d}/");
                if !known.keys().any(|p| p.starts_with(&prefix)) && !self.stopped() {
                    self.sync(source, d, true)?;
                }
            }
        }

        // After a complete pass over a cloud source, drop stale catalog entries.
        if recursive && rel_dir.is_empty() && self.writes_catalog(source) {
            let live: HashSet<String> = found.into_iter().map(|f| f.rel_path).collect();
            let _ = catalog::prune(&source.root, &live);
        }
        Ok(())
    }

    fn index_file(&mut self, source: &Source, f: &Found) -> Result<()> {
        self.index_file_with(source, f, false)
    }

    /// `always_catalog`: record the file in the catalog even if it has no
    /// text or details (after downloading it, so it isn't fetched again).
    fn index_file_with(&mut self, source: &Source, f: &Found, always_catalog: bool) -> Result<()> {
        let path = source.root.join(&f.rel_path);
        let e = &f.entry;
        let kind = e.kind.unwrap_or(FileKind::Other);
        // Sidecars are separate small files, safe to read even when the
        // document itself is online-only.
        let side = if f.sidecar_ms.is_some() {
            sidecar::read(&path).ok().flatten()
        } else {
            None
        };
        let side_text = side
            .as_ref()
            .and_then(|s| s.text.clone())
            .filter(|t| !t.trim().is_empty());

        // Vectors another computer made (#114), from the catalog.
        let mut shared: Option<Stored> = None;
        let protected;
        let library;
        let (meta, storage, text_state, body) = if e.cloud == CloudState::CloudOnly {
            // Never read online-only files. Use the catalog if it's current.
            let entry = catalog::read(&source.root, &f.rel_path)?
                .filter(|c| c.matches(e.size, e.modified_ms));
            shared = entry.as_ref().and_then(shared_vectors);
            protected = known_protected(entry.as_ref(), side.as_ref());
            library = entry.as_ref().is_some_and(|c| c.library);
            online_only_details(entry, side.as_ref())
        } else {
            let mut record = meta::read_meta(&path)?;
            // A protected PDF (#183): what's known of it stays here.
            protected = record.protection.is_protected();
            let locked = record.protection == Protection::Locked;
            // Without its password, the catalog may still say whose it is.
            library = record.library
                || (locked
                    && self.reads_catalog(source)
                    && catalog::read(&source.root, &f.rel_path)
                        .ok()
                        .flatten()
                        .is_some_and(|c| c.library));
            let side_text = record.private_text.take().or(side_text);
            let (mut state, mut body) = match self.extractor.extract(&path) {
                Ok(Some(t)) if !t.is_empty() => (TextState::Extracted, Some(t)),
                Err(Error::Locked) => (TextState::Locked, None),
                Ok(None) if locked => (TextState::Locked, None),
                _ if side_text.is_some() => (TextState::Sidecar, side_text),
                Ok(Some(_)) => (TextState::Empty, None),
                Ok(None) => (TextState::Unsupported, None),
                Err(_) => (TextState::Failed, None),
            };
            // This machine can't read the text (no PDFium, e.g. the phone),
            // but another one may have: use its catalog entry, and keep it.
            let mut from_catalog = false;
            if matches!(state, TextState::Unsupported | TextState::Failed)
                && self.reads_catalog(source)
                && let Some(text) = catalog::read(&source.root, &f.rel_path)?
                    .filter(|c| c.matches(e.size, e.modified_ms))
                    .and_then(|c| {
                        if c.protected {
                            c.unseal()?.text
                        } else {
                            c.text
                        }
                    })
                    .filter(|t| !t.is_empty())
            {
                (state, body, from_catalog) = (TextState::Catalog, Some(text), true);
            }
            // Vectors for this text another computer made, if this one
            // has none yet.
            if self.reads_catalog(source)
                && let Some(input) = meaning::input(record.meta.title.as_deref(), body.as_deref())
                && self
                    .index
                    .meaning_of(meaning::MODEL.id, &meaning::text_hash(&input))?
                    .is_none()
            {
                shared = catalog::read(&source.root, &f.rel_path)?
                    .filter(|c| c.matches(e.size, e.modified_ms))
                    .and_then(|c| shared_vectors(&c));
            }
            if self.writes_catalog(source) && protected {
                // Nothing readable, whatever was there before.
                let entry = CatalogEntry::protected(&f.rel_path, e.size, e.modified_ms, library);
                let private = record.library.then(|| catalog::Private {
                    meta: record.meta.clone(),
                    storage: record.storage.into(),
                    text: body.clone(),
                    meaning: None,
                });
                if let Err(err) = catalog::write_protected(&source.root, &entry, private) {
                    eprintln!("rupert: couldn't write catalog for {}: {err}", f.rel_path);
                }
            } else if self.writes_catalog(source) && !from_catalog {
                if always_catalog || body.is_some() || !record.meta.is_empty() {
                    let entry = CatalogEntry::new(
                        &f.rel_path,
                        e.size,
                        e.modified_ms,
                        record.meta.clone(),
                        record.storage,
                        body.clone(),
                    );
                    if let Err(err) = catalog::write(&source.root, &entry) {
                        eprintln!("rupert: couldn't write catalog for {}: {err}", f.rel_path);
                    }
                } else {
                    let _ = catalog::remove(&source.root, &f.rel_path);
                }
            }
            if kind == FileKind::Pdf
                && shares_catalog(source)
                && let Some(thumbs) = &self.pictures.thumbs
                && let Err(err) = thumbs.keep(&self.extractor, &path)
                && !matches!(err, Error::Locked)
            {
                eprintln!("rupert: no kept picture of {}: {err}", f.rel_path);
            }
            (record.meta, record.storage, state, body)
        };

        let title = meta.title.clone();
        self.index.upsert(
            &DocRow {
                source_id: source.id.clone(),
                rel_path: f.rel_path.clone(),
                name: e.name.clone(),
                kind,
                size: e.size,
                modified_ms: e.modified_ms,
                cloud: e.cloud,
                meta,
                storage,
                text_state,
                sidecar_ms: f.sidecar_ms,
                catalog_ms: f.catalog_ms,
                protected,
                library,
            },
            body.as_deref(),
        )?;
        if let Some(stored) = shared {
            self.adopt_vectors(title.as_deref(), body.as_deref(), &stored)?;
        }
        self.dirty = true;
        Ok(())
    }

    /// Keeps vectors from the catalog if they were made from this text.
    fn adopt_vectors(
        &self,
        title: Option<&str>,
        body: Option<&str>,
        stored: &Stored,
    ) -> Result<()> {
        let Some(input) = meaning::input(title, body) else {
            return Ok(());
        };
        let hash = meaning::text_hash(&input);
        if let Some(v) = stored.vectors_for(meaning::MODEL.id, &hash) {
            self.index.put_meaning(meaning::MODEL.id, &hash, &v)?;
        }
        Ok(())
    }

    // MARK: Downloading online-only files

    /// Queues the source's online-only documents whose text is unknown, and
    /// PDFs without a kept picture, if the source has downloading turned on.
    fn queue_downloads(&mut self, source: &Source) -> Result<()> {
        if self.mode == Mode::Viewer {
            return Ok(());
        }
        self.downloads
            .sources
            .insert(source.id.clone(), source.clone());
        if !source.download_online_only || !source.is_available() {
            return Ok(());
        }
        let mut candidates = self
            .index
            .download_candidates(&source.id, MAX_DOWNLOAD_BYTES)?;
        // PDFs whose text is known (catalog, sidecar) but that have no kept
        // picture on this computer yet (#62): fetched once to make one.
        if let Some(thumbs) = &self.pictures.thumbs {
            candidates.extend(
                self.index
                    .online_pdfs(&source.id, MAX_DOWNLOAD_BYTES)?
                    .into_iter()
                    .filter(|rel| !thumbs.has_kept(&source.root.join(rel))),
            );
        }
        for rel in candidates {
            let key = (source.id.clone(), rel);
            if self.downloads.attempted.contains(&key) || !self.downloads.queued.insert(key.clone())
            {
                continue;
            }
            self.downloads.queue.push_back(key);
            self.progress.download_total += 1;
        }
        Ok(())
    }

    /// Downloads a few queued files in parallel, then indexes each and
    /// frees its space again.
    fn download_batch(&mut self) {
        let mut batch: Vec<(Source, String)> = Vec::new();
        while batch.len() < DOWNLOAD_BATCH
            && let Some(key) = self.downloads.queue.pop_front()
        {
            self.downloads.queued.remove(&key);
            self.downloads.attempted.insert(key.clone());
            let forced = self.downloads.forced.remove(&key);
            let (id, rel) = key;
            match self.downloads.sources.get(&id) {
                Some(s) if (forced || s.download_online_only) && s.is_available() => {
                    batch.push((s.clone(), rel))
                }
                _ => self.progress.download_done += 1, // turned off or removed
            }
        }

        let fetched: Vec<bool> = std::thread::scope(|scope| {
            let handles: Vec<_> = batch
                .iter()
                .map(|(source, rel)| {
                    let path = source.root.join(rel);
                    scope.spawn(move || {
                        // Skip files downloaded meanwhile; regular indexing has them.
                        cloud_state(&path).ok() == Some(CloudState::CloudOnly)
                            && cloud::download(&path).is_ok()
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or(false))
                .collect()
        });

        for ((source, rel), ok) in batch.into_iter().zip(fetched) {
            self.progress.current = Some(rel.clone());
            if ok {
                let result =
                    catch_unwind(AssertUnwindSafe(|| self.index_downloaded(&source, &rel)));
                match result {
                    Ok(Err(e)) => eprintln!("rupert: couldn't index downloaded {rel}: {e}"),
                    Err(_) => eprintln!("rupert: indexing downloaded {rel} crashed; skipped"),
                    Ok(Ok(())) => {}
                }
            }
            self.progress.download_done += 1;
            self.report(false);
        }

        if self.downloads.queue.is_empty() {
            self.progress.download_done = 0;
            self.progress.download_total = 0;
            self.progress.current = None;
            self.flush_changed();
            self.report(true);
        }
    }

    /// Indexes a just-downloaded file, records it in the catalog, and (for
    /// cloud sources, where the catalog keeps the text) frees its space.
    fn index_downloaded(&mut self, source: &Source, rel: &str) -> Result<()> {
        let parent = rel.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
        let Some(entry) = list_dir(&source.root, parent, source.show_all_types)?
            .into_iter()
            .find(|e| !e.is_dir && e.rel_path == rel)
        else {
            return Ok(());
        };
        let sidecars = self.sidecar_mtimes(&source.root.join(parent));
        let mut found = Found::new(entry, &sidecars);
        // Just downloaded: read it, even on a drive that calls every file
        // online-only (Google Drive on Windows).
        if crate::cloud::streams_on_demand(&source.root) {
            found.entry.cloud = CloudState::Local;
        }
        self.index_file_with(source, &found, true)?;

        // If the space can't be freed (e.g. the file is open elsewhere) it
        // simply stays downloaded.
        let evict = || {
            cloud::evict(&source.root.join(rel))
                .inspect_err(|e| eprintln!("rupert: {rel}: {e}"))
                .unwrap_or(false)
        };
        if shares_catalog(source) && found.entry.cloud == CloudState::Local && evict() {
            let evicted = Found {
                entry: Entry {
                    cloud: CloudState::CloudOnly,
                    ..found.entry.clone()
                },
                rel_path: found.rel_path.clone(),
                sidecar_ms: found.sidecar_ms,
                catalog_ms: found.catalog_ms,
            };
            self.index_file(source, &evicted)?;
        }
        Ok(())
    }

    // MARK: Index this folder

    /// [`Job::IndexFolder`]: brings the folder in line with disk, re-reads
    /// every document on this computer, and queues the online-only ones to
    /// download (first in line).
    fn index_folder(&mut self, source: &Source, rel_dir: &str) -> Result<()> {
        if !source.is_available() {
            return Ok(());
        }
        let rel_dir = rel_dir.trim_matches('/');
        self.sync(source, rel_dir, true)?;
        let (mut found, mut dirs) = (Vec::new(), Vec::new());
        self.walk(source, rel_dir, &mut found, &mut dirs);

        if self.mode == Mode::Library {
            self.downloads
                .sources
                .insert(source.id.clone(), source.clone());
            let wanted = |f: &Found| {
                f.entry.cloud == CloudState::CloudOnly
                    && matches!(f.entry.kind, Some(FileKind::Pdf | FileKind::Text))
                    && f.entry.size <= MAX_DOWNLOAD_BYTES
            };
            for f in found.iter().filter(|f| wanted(f)).rev() {
                let key = (source.id.clone(), f.rel_path.clone());
                self.downloads.attempted.remove(&key);
                self.downloads.forced.insert(key.clone());
                if self.downloads.queued.insert(key.clone()) {
                    self.downloads.queue.push_front(key);
                    self.progress.download_total += 1;
                }
            }
        }

        let local: Vec<&Found> = found
            .iter()
            .filter(|f| f.entry.cloud != CloudState::CloudOnly)
            .collect();
        self.progress.total += local.len();
        for f in local {
            if self.stopped() {
                return Ok(());
            }
            self.progress.current = Some(f.rel_path.clone());
            match catch_unwind(AssertUnwindSafe(|| self.index_file(source, f))) {
                Ok(Err(e)) => eprintln!("rupert: couldn't index {}: {e}", f.rel_path),
                Err(_) => eprintln!("rupert: indexing {} crashed; skipped", f.rel_path),
                Ok(Ok(())) => {}
            }
            self.progress.done += 1;
            self.report(false);
        }
        Ok(())
    }

    // MARK: Kept pictures

    /// Queues the source's PDFs that are on this computer, so the ones
    /// without a kept picture get one in idle time. Cloud sources only:
    /// elsewhere a file never becomes online-only.
    fn queue_pictures(&mut self, source: &Source) -> Result<()> {
        if self.mode == Mode::Viewer || self.pictures.thumbs.is_none() || !shares_catalog(source) {
            return Ok(());
        }
        let Some(thumbs) = self.pictures.thumbs.clone() else {
            return Ok(());
        };
        for rel in self.index.local_pdfs(&source.id)? {
            let path = source.root.join(rel);
            // Only those still without one, so the count in the status line
            // is the work left.
            if self.pictures.seen.insert(path.clone()) && !thumbs.has_kept(&path) {
                self.pictures.queue.push_back(path);
                self.progress.picture_total += 1;
            }
        }
        Ok(())
    }

    /// Makes a few queued kept pictures (skipping those that exist).
    fn picture_batch(&mut self) {
        let Some(thumbs) = self.pictures.thumbs.clone() else {
            self.pictures.queue.clear();
            return;
        };
        let mut made = 0;
        while made < PICTURE_BATCH
            && let Some(path) = self.pictures.queue.pop_front()
        {
            match catch_unwind(AssertUnwindSafe(|| thumbs.keep(&self.extractor, &path))) {
                Ok(Ok(true)) => made += 1,
                Ok(Ok(false)) => {}
                Ok(Err(e)) => eprintln!("rupert: no kept picture of {}: {e}", path.display()),
                Err(_) => eprintln!(
                    "rupert: kept picture of {} crashed; skipped",
                    path.display()
                ),
            }
            self.progress.picture_done += 1;
        }
        if self.pictures.queue.is_empty() {
            self.progress.picture_done = 0;
            self.progress.picture_total = 0;
        }
        self.report(self.pictures.queue.is_empty());
    }

    // MARK: Search by meaning

    fn meaning_due(&self) -> bool {
        self.meaning.due
            && self.mode == Mode::Library
            && !self.stopped()
            && self.meaning.embedder.as_ref().is_some_and(|e| e.ready())
    }

    /// Embeds a few texts without vectors (#114), and shares them through
    /// the catalog of cloud sources.
    fn meaning_batch(&mut self) {
        let Some(embedder) = self.meaning.embedder.clone() else {
            self.meaning.due = false;
            return;
        };
        let model = embedder.model().to_string();
        let wanted = match self
            .index
            .meaning_wanted(&model, MEANING_BATCH + self.meaning.failed.len())
        {
            Ok(w) => w,
            Err(e) => {
                eprintln!("rupert: search by meaning: {e}");
                self.meaning.due = false;
                return;
            }
        };
        let wanted: Vec<_> = wanted
            .into_iter()
            .filter(|w| !self.meaning.failed.contains(&w.text_hash))
            .take(MEANING_BATCH)
            .collect();
        if wanted.is_empty() {
            self.meaning.due = false;
            self.progress.meaning_done = 0;
            self.progress.meaning_total = 0;
            self.progress.current = None;
            self.report(true);
            return;
        }
        for w in wanted {
            if self.stopped() {
                break;
            }
            self.progress.current = Some(w.rel_path.clone());
            let made = catch_unwind(AssertUnwindSafe(|| embedder.embed_document(&w.input)));
            match made {
                Ok(Ok(pieces)) if !pieces.is_empty() => {
                    let vectors = Vectors::pack(&pieces);
                    if let Err(e) = self.index.put_meaning(&model, &w.text_hash, &vectors) {
                        eprintln!("rupert: search by meaning: {e}");
                        self.meaning.due = false;
                        return;
                    }
                    self.share_vectors(&model, &w.text_hash, &vectors);
                }
                Ok(Ok(_)) => {
                    self.meaning.failed.insert(w.text_hash);
                }
                Ok(Err(e)) => {
                    // The model itself failing (missing, damaged): stop
                    // until it's turned on again.
                    eprintln!("rupert: search by meaning: {e}");
                    self.meaning.due = false;
                    self.progress.current = None;
                    self.report(true);
                    return;
                }
                Err(_) => {
                    eprintln!(
                        "rupert: search by meaning crashed on {}; skipped",
                        w.rel_path
                    );
                    self.meaning.failed.insert(w.text_hash);
                }
            }
        }
        if let Ok((done, total)) = self.index.meaning_progress(&model) {
            (self.progress.meaning_done, self.progress.meaning_total) = (done, total);
        }
        self.dirty = true;
        self.report(false);
    }

    /// Puts new vectors in the catalog entries of the cloud documents with
    /// this text, unless another computer got there first.
    fn share_vectors(&self, model: &str, hash: &str, vectors: &Vectors) {
        let Ok(docs) = self.index.docs_with_text(hash) else {
            return;
        };
        for (source_id, rel_path) in docs {
            let Some(source) = self.downloads.sources.get(&source_id) else {
                continue;
            };
            if !self.writes_catalog(source) {
                continue;
            }
            let Ok(Some(mut entry)) = catalog::read(&source.root, &rel_path) else {
                continue;
            };
            if entry.protected {
                let Some(mut private) = entry.unseal() else {
                    continue;
                };
                if private.text_hash().as_deref() != Some(hash)
                    || private
                        .meaning
                        .as_ref()
                        .is_some_and(|m| m.vectors_for(model, hash).is_some())
                {
                    continue;
                }
                private.meaning = Some(Stored::new(model, hash, vectors));
                if let Err(e) = catalog::write_protected(&source.root, &entry, Some(private)) {
                    eprintln!("rupert: couldn't write catalog for {rel_path}: {e}");
                }
                continue;
            }
            if entry.text_hash().as_deref() != Some(hash) || entry.vectors(model).is_some() {
                continue;
            }
            entry.meaning = Some(Stored::new(model, hash, vectors));
            if let Err(e) = catalog::write(&source.root, &entry) {
                eprintln!("rupert: couldn't write catalog for {rel_path}: {e}");
            }
        }
    }

    fn remove_file(&mut self, source: &Source, rel_path: &str) -> Result<()> {
        self.index.remove(&source.id, rel_path)?;
        if self.writes_catalog(source) {
            let _ = catalog::remove(&source.root, rel_path);
        }
        self.dirty = true;
        Ok(())
    }

    // MARK: Shared files

    fn writes_catalog(&self, source: &Source) -> bool {
        self.mode == Mode::Library && shares_catalog(source)
    }

    fn reads_catalog(&self, source: &Source) -> bool {
        self.mode == Mode::Viewer || shares_catalog(source)
    }

    /// A viewer notes when the document's catalog entry was last changed,
    /// and so does a computer for what it can't read itself.
    fn with_catalog_ms(&self, source: &Source, mut f: Found) -> Found {
        if self.mode == Mode::Viewer
            || (f.entry.cloud == CloudState::CloudOnly && shares_catalog(source))
        {
            f.catalog_ms = catalog::modified_ms(&source.root, &f.rel_path);
        }
        f
    }

    /// Lets the viewer fetch a hidden folder before it's read.
    fn prepare(&self, hidden_dir: &Path) {
        if let Some(prepare) = &self.prepare_hidden
            && hidden_dir.is_dir()
        {
            prepare(hidden_dir);
        }
    }

    fn sidecar_mtimes(&self, dir: &Path) -> HashMap<String, i64> {
        let hidden = dir.join(sidecar::DIR_NAME);
        self.prepare(&hidden);
        // Created elsewhere (e.g. by the phone): make sure Windows hides it
        // too, where a leading dot doesn't.
        if self.mode == Mode::Library && cfg!(windows) && hidden.is_dir() {
            sidecar::hide(&hidden);
        }
        sidecar::mtimes(dir)
    }

    /// Every document file at or below `rel_dir`, using the same filtering
    /// as the folder view (no file contents are read).
    fn walk(&self, source: &Source, rel_dir: &str, out: &mut Vec<Found>, dirs: &mut Vec<String>) {
        let Ok(entries) = list_dir(&source.root, rel_dir, source.show_all_types) else {
            return;
        };
        dirs.push(rel_dir.to_string());
        let sidecars = self.sidecar_mtimes(&source.root.join(rel_dir));
        for entry in entries {
            if entry.is_dir {
                self.walk(source, &entry.rel_path, out, dirs);
            } else {
                out.push(Found::new(entry, &sidecars));
            }
        }
    }

    /// Reports progress at most ~4×/s (or immediately if `force`), and lets
    /// the UI refresh results about once a second while indexing.
    fn report(&mut self, force: bool) {
        self.progress.stopped = self.stopped();
        if force || self.last_report.elapsed() >= Duration::from_millis(250) {
            (self.on_progress)(self.progress.clone());
            if self.last_report.elapsed() >= Duration::from_secs(1) {
                self.flush_changed();
            }
            self.last_report = Instant::now();
        }
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    /// After Stop: sets the downloads still to do aside (Resume carries on
    /// with them, including "Index this folder" ones) and forgets the
    /// pictures (a resume's sync queues those again).
    fn pause_queues(&mut self) {
        let had_work = !self.downloads.queue.is_empty() || !self.pictures.queue.is_empty();
        let waiting: Vec<_> = self.downloads.queue.drain(..).collect();
        self.downloads.paused.extend(waiting);
        self.progress.download_done = 0;
        self.progress.download_total = 0;
        self.progress.current = None;
        self.pictures.queue.clear();
        self.pictures.seen.clear();
        self.progress.picture_done = 0;
        self.progress.picture_total = 0;
        if had_work {
            self.flush_changed();
            self.report(true);
        }
    }

    /// After Resume: the downloads set aside go first.
    fn unpause_queues(&mut self) {
        let paused: Vec<_> = self.downloads.paused.drain(..).collect();
        self.progress.download_total += paused.len();
        for key in paused.into_iter().rev() {
            self.downloads.queue.push_front(key);
        }
    }

    fn flush_changed(&mut self) {
        if self.dirty {
            self.dirty = false;
            (self.on_changed)();
        }
    }
}

// MARK: - Helpers

/// What is known about a document without reading it: its current catalog
/// entry (an entry without text means a machine read the file and found
/// none) and its sidecar, whose details and text win.
///
/// A protected PDF's catalog entry says nothing readable (#183); what's
/// sealed in it or beside the PDF counts if the password is known.
pub(crate) fn online_only_details(
    entry: Option<CatalogEntry>,
    side: Option<&Sidecar>,
) -> (DocMeta, Storage, TextState, Option<String>) {
    let (mut meta, mut storage, mut state, mut body) = match entry {
        Some(c) if c.protected => {
            let beside = side.and_then(Sidecar::unseal).unwrap_or_default();
            let shared = c.unseal();
            let read = shared.is_some();
            let (meta, storage, text) = match shared {
                Some(p) => (p.meta, p.storage.into(), p.text),
                None => (DocMeta::default(), Storage::None, None),
            };
            let text = beside.text.or(text).filter(|t| !t.is_empty());
            let state = match (&text, read) {
                (Some(_), _) => TextState::Catalog,
                (None, true) => TextState::Empty,
                (None, false) => TextState::Locked,
            };
            match beside.meta {
                Some(m) => (m, Storage::Sidecar, state, text),
                None => (meta, storage, state, text),
            }
        }
        Some(c) => {
            let state = if c.text.as_deref().is_some_and(|t| !t.is_empty()) {
                TextState::Catalog
            } else {
                TextState::Empty
            };
            (c.meta, c.storage.into(), state, c.text)
        }
        None => (
            DocMeta::default(),
            Storage::None,
            TextState::CloudOnly,
            None,
        ),
    };
    if let Some(s) = side
        && let Some(m) = &s.meta
    {
        meta = if s.pending {
            PartialMeta::merge(m.clone(), meta)
        } else {
            m.clone()
        };
        storage = Storage::Sidecar;
    }
    let side_text = side
        .and_then(|s| s.text.clone())
        .filter(|t| !t.trim().is_empty());
    if state != TextState::Catalog && side_text.is_some() {
        (state, body) = (TextState::Sidecar, side_text);
    }
    (meta, storage, state, body)
}

/// The vectors in a catalog entry, also an encrypted document's.
pub(crate) fn shared_vectors(entry: &CatalogEntry) -> Option<Stored> {
    if entry.protected {
        entry.unseal()?.meaning
    } else {
        entry.meaning.clone()
    }
}

/// Whether an online-only document is known to be a protected PDF (#183).
pub(crate) fn known_protected(entry: Option<&CatalogEntry>, side: Option<&Sidecar>) -> bool {
    entry.is_some_and(|c| c.protected) || side.is_some_and(|s| s.sealed.is_some())
}

/// Cloud sources share a catalog so other machines can search online-only
/// files; a purely local folder has no one to share with.
fn shares_catalog(source: &Source) -> bool {
    source.shares_catalog()
}

fn needs_indexing(known: Option<&Stamp>, f: &Found, mode: Mode) -> bool {
    let e = &f.entry;
    match known {
        None => true,
        Some(k) => {
            k.size != e.size
                || k.modified_ms != e.modified_ms
                || k.cloud != e.cloud
                || k.sidecar_ms != f.sidecar_ms
                || (mode == Mode::Viewer && k.catalog_ms != f.catalog_ms)
                // The catalog entry of something unread arrived after it.
                || (e.cloud == CloudState::CloudOnly
                    && matches!(k.text_state, TextState::CloudOnly | TextState::Locked)
                    && k.catalog_ms != f.catalog_ms)
                // Downloaded since we last saw it, or text failed before.
                // (A viewer can't read text itself, so retrying won't help.)
                || (mode == Mode::Library
                    && e.cloud == CloudState::Local
                    && matches!(
                        k.text_state,
                        TextState::CloudOnly | TextState::Catalog | TextState::Sidecar
                    ))
        }
    }
}

/// Collapses a burst of jobs: a full sync makes earlier folder syncs
/// redundant, and repeated folder or file jobs are de-duplicated.
fn coalesce(jobs: Vec<Job>) -> Vec<Job> {
    let mut out: Vec<Job> = Vec::new();
    let mut seen_dirs: HashSet<(String, String)> = HashSet::new();
    let mut seen_files: HashSet<(String, String)> = HashSet::new();
    let last_full = jobs.iter().rposition(|j| matches!(j, Job::SyncAll(_)));
    for (i, job) in jobs.into_iter().enumerate() {
        let skip = match &job {
            Job::SyncAll(_) => Some(i) != last_full,
            Job::SyncDir { source, rel_dir } => {
                last_full.is_some_and(|f| f > i)
                    || !seen_dirs.insert((source.id.clone(), rel_dir.clone()))
            }
            Job::File { source, rel_path } => {
                !seen_files.insert((source.id.clone(), rel_path.clone()))
            }
            Job::SyncSource(_) => last_full.is_some_and(|f| f > i),
            Job::RemoveSource(_) | Job::IndexFolder { .. } => false,
            Job::Meaning => out.iter().any(|j| matches!(j, Job::Meaning)),
        };
        if !skip {
            out.push(job);
        }
    }
    out
}

// MARK: - Tests

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::index::SearchQuery;
    use crate::meta::DocMeta;
    use crate::source::Provider;
    use std::fs;
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    fn source(root: &Path, provider: Provider) -> Source {
        Source {
            id: "src".into(),
            name: "Test".into(),
            root: root.to_path_buf(),
            provider,
            show_all_types: false,
            download_online_only: false,
            offline: false,
            bookmark: None,
        }
    }

    fn worker(index: Index) -> Worker {
        Worker {
            index,
            extractor: TextExtractor::new(None),
            on_progress: Box::new(|_| {}),
            on_changed: Box::new(|| {}),
            progress: Progress::default(),
            last_report: Instant::now(),
            dirty: false,
            downloads: Downloads::default(),
            mode: Mode::Library,
            prepare_hidden: None,
            pictures: Pictures::default(),
            meaning: MeaningWork {
                embedder: None,
                due: true,
                failed: HashSet::new(),
            },
            stop: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Indexes `root` as a computer would for a cloud source, writing its
    /// catalog (for tests of readers elsewhere).
    pub(crate) fn index_as_cloud(root: &Path) {
        let mut w = worker(Index::open_in_memory().unwrap());
        w.sync(&source(root, Provider::OneDrive), "", true).unwrap();
    }

    /// Indexes a source into a fresh in-memory index (no PDF text).
    pub(crate) fn index_as_local(_root: &Path, source: &Source) -> Index {
        let mut w = worker(Index::open_in_memory().unwrap());
        w.sync(source, "", true).unwrap();
        w.index
    }

    fn search(w: &Worker, text: &str) -> Vec<String> {
        w.index
            .search(&SearchQuery {
                text: text.into(),
                ..Default::default()
            })
            .unwrap()
            .into_iter()
            .map(|h| h.rel_path)
            .collect()
    }

    #[test]
    fn full_and_folder_sync() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("Boat/Engine")).unwrap();
        fs::write(
            root.join("Boat/Engine/impeller.md"),
            "Replace the raw water impeller",
        )
        .unwrap();
        fs::write(root.join("notes.txt"), "Marina fees due").unwrap();
        fs::write(root.join("setup.exe"), "binary").unwrap();

        let src = source(root, Provider::Local);
        let mut w = worker(Index::open_in_memory().unwrap());
        w.sync(&src, "", true).unwrap();
        assert_eq!(search(&w, "impeller"), ["Boat/Engine/impeller.md"]);
        assert_eq!(search(&w, "marina"), ["notes.txt"]);
        assert!(search(&w, "binary").is_empty(), "non-documents not indexed");
        assert_eq!(w.progress.total, 2);

        // Unchanged files aren't re-read.
        w.progress = Progress::default();
        w.sync(&src, "", true).unwrap();
        assert_eq!(w.progress.total, 0);

        // A folder sync picks up new files and removed subfolders.
        fs::write(root.join("fuel.txt"), "Diesel receipt").unwrap();
        fs::remove_dir_all(root.join("Boat")).unwrap();
        w.sync(&src, "", false).unwrap();
        assert_eq!(search(&w, "diesel"), ["fuel.txt"]);
        assert!(search(&w, "impeller").is_empty());

        // A folder moved in is indexed recursively.
        fs::create_dir_all(root.join("Taxes/2025")).unwrap();
        fs::write(root.join("Taxes/2025/w2.txt"), "Wages and tips").unwrap();
        w.sync(&src, "", false).unwrap();
        assert_eq!(search(&w, "wages"), ["Taxes/2025/w2.txt"]);
    }

    #[test]
    fn stopping_halts_until_resumed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("notes.txt"), "Marina fees due").unwrap();
        fs::write(root.join("fuel.txt"), "Diesel receipt").unwrap();
        let src = source(root, Provider::Local);
        let mut w = worker(Index::open_in_memory().unwrap());

        w.stop.store(true, Ordering::SeqCst);
        w.sync(&src, "", true).unwrap();
        assert!(search(&w, "marina").is_empty(), "stopped: nothing indexed");
        w.report(true);
        assert!(w.progress.stopped);

        // Queued downloads wait; pictures are dropped (a sync re-queues them).
        w.downloads.queue.push_back(("src".into(), "a.pdf".into()));
        w.pictures.queue.push_back(root.join("b.pdf"));
        w.pause_queues();
        assert!(w.downloads.queue.is_empty() && w.pictures.queue.is_empty());
        assert_eq!(w.downloads.paused.len(), 1);

        w.stop.store(false, Ordering::SeqCst);
        w.unpause_queues();
        assert_eq!(w.downloads.queue.len(), 1);
        assert_eq!(w.progress.download_total, 1);
        w.sync(&src, "", true).unwrap();
        assert_eq!(search(&w, "marina"), ["notes.txt"]);
        w.report(true);
        assert!(!w.progress.stopped);
    }

    #[test]
    fn index_folder_rereads_everything_in_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("Boat/Engine")).unwrap();
        fs::write(root.join("Boat/Engine/impeller.md"), "Impeller").unwrap();
        fs::write(root.join("Boat/fuel.txt"), "Diesel receipt").unwrap();
        fs::write(root.join("notes.txt"), "Marina fees due").unwrap();
        let src = source(root, Provider::Local);
        let mut w = worker(Index::open_in_memory().unwrap());
        w.sync(&src, "", true).unwrap();

        // Nothing changed: a sync reads nothing, "Index this folder" reads
        // the folder's two documents (and only those).
        w.progress = Progress::default();
        w.sync(&src, "", true).unwrap();
        assert_eq!(w.progress.total, 0);
        w.index_folder(&src, "Boat").unwrap();
        assert_eq!((w.progress.total, w.progress.done), (2, 2));
        assert_eq!(search(&w, "diesel"), ["Boat/fuel.txt"]);
        assert!(w.downloads.queue.is_empty(), "nothing online-only here");
    }

    #[test]
    fn idle_pictures_are_counted() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("lib");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("bill.pdf"), b"%PDF-1.7 not really").unwrap();
        let src = source(&root, Provider::OneDrive);
        let mut w = worker(Index::open_in_memory().unwrap());
        w.pictures.thumbs = Some(Thumbnails::new(dir.path().join("cache")));
        w.sync(&src, "", true).unwrap();

        w.queue_pictures(&src).unwrap();
        assert_eq!((w.progress.picture_done, w.progress.picture_total), (0, 1));
        w.picture_batch();
        assert_eq!(
            (w.progress.picture_done, w.progress.picture_total),
            (0, 0),
            "done: reset"
        );
        assert!(w.pictures.queue.is_empty());
        // Not queued twice in a session.
        w.queue_pictures(&src).unwrap();
        assert_eq!(w.progress.picture_total, 0);
    }

    #[test]
    fn favorite_folders_are_indexed_and_follow_changes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("Boat/Engine")).unwrap();
        fs::create_dir_all(root.join("Taxes")).unwrap();
        fs::write(root.join("Boat/Engine/impeller.md"), "Impeller").unwrap();
        let fav = FolderInfo {
            favorite: true,
            ..Default::default()
        };
        folder_info::write(&root.join("Boat/Engine"), &fav).unwrap();
        folder_info::write(&root.join("Taxes"), &fav).unwrap();

        let src = source(root, Provider::Local);
        let mut w = worker(Index::open_in_memory().unwrap());
        w.sync(&src, "", true).unwrap();
        let favs = |w: &Worker| -> Vec<String> {
            w.index
                .favorite_folders()
                .unwrap()
                .into_iter()
                .map(|(_, p)| p)
                .collect()
        };
        assert_eq!(favs(&w), ["Boat/Engine", "Taxes"]);
        // The favorite file isn't mistaken for a document's sidecar.
        assert_eq!(w.index.stats().unwrap().documents, 1);

        // Renamed elsewhere: the favorite moves with the folder.
        fs::rename(root.join("Boat"), root.join("Boating")).unwrap();
        w.sync(&src, "", false).unwrap();
        assert_eq!(favs(&w), ["Boating/Engine", "Taxes"]);

        // Unfavorited on another machine: a folder pass notices.
        folder_info::write(&root.join("Taxes"), &FolderInfo::default()).unwrap();
        w.sync(&src, "Taxes", false).unwrap();
        assert_eq!(favs(&w), ["Boating/Engine"]);
    }

    #[test]
    fn cloud_sources_write_and_use_the_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("lease.md"), "The tenant agrees to pay rent").unwrap();
        let src = source(root, Provider::OneDrive);

        // Machine A indexes the local file and writes the catalog.
        let mut a = worker(Index::open_in_memory().unwrap());
        a.sync(&src, "", true).unwrap();
        let entry = catalog::read(root, "lease.md")
            .unwrap()
            .expect("catalog written");
        assert!(entry.text.unwrap().contains("tenant"));

        // Machine B sees the same file as online-only: it must not read the
        // file, and finds the text through the catalog instead.
        let listed = list_dir(root, "", false).unwrap().remove(0);
        let found = Found {
            rel_path: "lease.md".into(),
            entry: Entry {
                cloud: CloudState::CloudOnly,
                ..listed
            },
            sidecar_ms: None,
            catalog_ms: None,
        };
        let mut b = worker(Index::open_in_memory().unwrap());
        b.index_file(&src, &found).unwrap();
        assert_eq!(search(&b, "tenant"), ["lease.md"]);
    }

    // MARK: Search by meaning

    /// A stand-in for the model: words of a kind ("car", "Kfz", "motor")
    /// point the same way, so texts about the same thing are close.
    #[derive(Default)]
    struct WordEmbedder {
        calls: std::sync::atomic::AtomicUsize,
    }

    impl WordEmbedder {
        fn vector(text: &str) -> Vec<f32> {
            const KINDS: &[&[&str]] = &[
                &["car", "auto", "kfz", "motor", "vehicle"],
                &["insurance", "policy", "versicherung", "seguro", "premium"],
                &["recipe", "cake", "flour", "oven"],
            ];
            let mut v = vec![0f32; meaning::DIMS];
            for word in text
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
            {
                let w = word.to_lowercase();
                let slot = KINDS
                    .iter()
                    .position(|k| k.iter().any(|x| w.starts_with(x)))
                    .unwrap_or_else(|| {
                        3 + w.bytes().map(usize::from).sum::<usize>() % (meaning::DIMS - 3)
                    });
                v[slot] += 1.0;
            }
            let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
            v.into_iter().map(|x| x / n).collect()
        }
    }

    impl Embedder for WordEmbedder {
        fn model(&self) -> &str {
            meaning::MODEL.id
        }
        fn ready(&self) -> bool {
            true
        }
        fn embed_document(&self, input: &str) -> Result<Vec<Vec<f32>>> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(vec![Self::vector(input)])
        }
        fn embed_query(&self, query: &str) -> Result<Vec<f32>> {
            Ok(Self::vector(query))
        }
    }

    /// A library of unrelated notes, plus three about car insurance.
    fn meaning_library(root: &Path) {
        for i in 0..24 {
            fs::write(
                root.join(format!("note{i}.md")),
                format!("Note {i} about item{i} and thing{} only", i * 7),
            )
            .unwrap();
        }
        fs::write(root.join("renewal.md"), "Car insurance renewal").unwrap();
        fs::write(root.join("kfz.md"), "Kfz-Versicherung Beitragsrechnung").unwrap();
        fs::write(root.join("pie.md"), "Recipe: apple cake, flour and oven").unwrap();
    }

    fn work_through_meaning(w: &mut Worker) {
        for _ in 0..100 {
            if !w.meaning_due() {
                return;
            }
            w.meaning_batch();
        }
        panic!("vectors never finished");
    }

    fn related(w: &Worker, query: &str, exclude: &[&str]) -> Vec<String> {
        let exclude = exclude
            .iter()
            .map(|p| ("src".to_string(), p.to_string()))
            .collect();
        w.index
            .related(
                &SearchQuery::default(),
                meaning::MODEL.id,
                &WordEmbedder::vector(query),
                &exclude,
                meaning::RELATED_LIMIT,
            )
            .unwrap()
            .into_iter()
            .map(|h| h.rel_path)
            .collect()
    }

    #[test]
    fn vectors_are_made_in_idle_time_and_find_related_documents() {
        let dir = tempfile::tempdir().unwrap();
        meaning_library(dir.path());
        let embedder = Arc::new(WordEmbedder::default());
        let mut w = worker(Index::open_in_memory().unwrap());
        w.meaning.embedder = Some(embedder.clone());
        w.handle(Job::SyncSource(source(dir.path(), Provider::Local)))
            .unwrap();
        work_through_meaning(&mut w);
        assert_eq!(embedder.calls.load(Ordering::SeqCst), 27);
        assert_eq!(
            w.index.meaning_progress(meaning::MODEL.id).unwrap(),
            (27, 27)
        );
        assert_eq!(w.progress.meaning_total, 0, "done: nothing shown");

        // "motor policy" has no word in common with either document.
        assert_eq!(search(&w, "motor policy"), Vec::<String>::new());
        let mut found = related(&w, "motor policy", &[]);
        found.sort();
        assert_eq!(found, ["kfz.md", "renewal.md"]);
        // What the words found already isn't repeated.
        assert_eq!(related(&w, "car insurance", &["renewal.md"]), ["kfz.md"]);
        // Nothing stands out: nothing is related.
        assert_eq!(related(&w, "unrelated words", &[]), Vec::<String>::new());

        // Changing a text makes new vectors for it alone.
        fs::write(dir.path().join("pie.md"), "Recipe: plum cake").unwrap();
        w.handle(Job::SyncSource(source(dir.path(), Provider::Local)))
            .unwrap();
        w.meaning.due = true;
        work_through_meaning(&mut w);
        assert_eq!(embedder.calls.load(Ordering::SeqCst), 28);
        // The old text's vectors go with the next full pass.
        w.handle(Job::SyncAll(vec![source(dir.path(), Provider::Local)]))
            .unwrap();
        assert_eq!(
            w.index.meaning_progress(meaning::MODEL.id).unwrap(),
            (27, 27)
        );
    }

    #[test]
    fn a_viewer_picks_up_vectors_added_later() {
        let dir = tempfile::tempdir().unwrap();
        meaning_library(dir.path());
        let src = source(dir.path(), Provider::OneDrive);
        // The phone indexes the folder before any computer made vectors.
        index_as_cloud(dir.path());
        let mut phone = worker(Index::open_in_memory().unwrap());
        phone.mode = Mode::Viewer;
        phone.handle(Job::SyncSource(src.clone())).unwrap();
        assert_eq!(
            phone.index.meaning_progress(meaning::MODEL.id).unwrap(),
            (0, 27)
        );

        // A computer turns search by meaning on (#176).
        std::thread::sleep(std::time::Duration::from_millis(20));
        let mut computer = worker(Index::open_in_memory().unwrap());
        computer.meaning.embedder = Some(Arc::new(WordEmbedder::default()));
        computer.handle(Job::SyncSource(src.clone())).unwrap();
        work_through_meaning(&mut computer);

        phone.handle(Job::SyncSource(src)).unwrap();
        assert_eq!(
            phone.index.meaning_progress(meaning::MODEL.id).unwrap(),
            (27, 27)
        );
        let mut found = related(&phone, "motor policy", &[]);
        found.sort();
        assert_eq!(found, ["kfz.md", "renewal.md"]);
    }

    #[test]
    fn vectors_travel_through_the_catalog() {
        let dir = tempfile::tempdir().unwrap();
        meaning_library(dir.path());
        let src = source(dir.path(), Provider::OneDrive);

        // Computer A makes the vectors and shares them.
        let mut a = worker(Index::open_in_memory().unwrap());
        a.meaning.embedder = Some(Arc::new(WordEmbedder::default()));
        a.handle(Job::SyncSource(src.clone())).unwrap();
        work_through_meaning(&mut a);
        let entry = catalog::read(dir.path(), "kfz.md").unwrap().unwrap();
        assert!(entry.vectors(meaning::MODEL.id).is_some());

        // Computer B, search by meaning on as well, needn't make any.
        let embedder = Arc::new(WordEmbedder::default());
        let mut b = worker(Index::open_in_memory().unwrap());
        b.meaning.embedder = Some(embedder.clone());
        b.handle(Job::SyncSource(src.clone())).unwrap();
        assert_eq!(
            b.index.meaning_progress(meaning::MODEL.id).unwrap(),
            (27, 27)
        );
        work_through_meaning(&mut b);
        assert_eq!(embedder.calls.load(Ordering::SeqCst), 0);
        let mut found = related(&b, "motor policy", &[]);
        found.sort();
        assert_eq!(found, ["kfz.md", "renewal.md"]);

        // Computer C has it off and rewrites an entry (a new tag): the
        // vectors stay in the catalog.
        let mut c = worker(Index::open_in_memory().unwrap());
        let path = dir.path().join("kfz.md");
        let mut entry = catalog::read(dir.path(), "kfz.md").unwrap().unwrap();
        entry.meaning = None;
        entry.meta.tags = vec!["car".into()];
        catalog::write(dir.path(), &entry).unwrap();
        c.handle(Job::SyncSource(src)).unwrap();
        assert!(path.exists());
        assert!(
            catalog::read(dir.path(), "kfz.md")
                .unwrap()
                .unwrap()
                .vectors(meaning::MODEL.id)
                .is_some()
        );
    }

    /// Writes a catalog entry with text for a PDF, as a machine with PDFium would.
    fn catalog_text_for(root: &Path, rel: &str, text: &str) {
        let listed = list_dir(root, "", false)
            .unwrap()
            .into_iter()
            .find(|e| e.rel_path == rel)
            .unwrap();
        let entry = CatalogEntry::new(
            rel,
            listed.size,
            listed.modified_ms,
            DocMeta::default(),
            Storage::None,
            Some(text.into()),
        );
        catalog::write(root, &entry).unwrap();
    }

    #[test]
    fn machines_without_pdf_text_keep_the_catalog_text() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        crate::pdf_meta::tests::make_pdf(&root.join("deed.pdf"), None);
        catalog_text_for(root, "deed.pdf", "Grant deed for the slip");

        // No PDFium here: the other machine's text is used, not erased.
        let src = source(root, Provider::OneDrive);
        let mut w = worker(Index::open_in_memory().unwrap());
        w.sync(&src, "", true).unwrap();
        assert_eq!(search(&w, "slip"), ["deed.pdf"]);
        let kept = catalog::read(root, "deed.pdf").unwrap().unwrap();
        assert_eq!(kept.text.as_deref(), Some("Grant deed for the slip"));
    }

    #[test]
    fn viewer_reads_but_never_writes_shared_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("Boat")).unwrap();
        fs::write(root.join("Boat/survey.md"), "Hull survey").unwrap();
        crate::pdf_meta::tests::make_pdf(&root.join("deed.pdf"), None);
        catalog_text_for(root, "deed.pdf", "Grant deed for the slip");
        // An entry for a file this machine can't see (e.g. not synced yet).
        let ghost = CatalogEntry::new(
            "Boat/ghost.pdf",
            1,
            Some(0),
            DocMeta::default(),
            Storage::None,
            Some("ghost".into()),
        );
        catalog::write(root, &ghost).unwrap();
        fs::create_dir_all(root.join("Boat/.rupert")).unwrap();
        let before = catalog_files(root);

        // Even a source that looks local is read like a cloud one.
        let src = source(root, Provider::Local);
        let prepared = Arc::new(Mutex::new(Vec::new()));
        let seen = prepared.clone();
        let top = root.to_path_buf();
        let mut w = worker(Index::open_in_memory().unwrap());
        w.mode = Mode::Viewer;
        w.prepare_hidden = Some(Box::new(move |p: &Path| {
            seen.lock()
                .unwrap()
                .push(p.strip_prefix(&top).unwrap().to_path_buf())
        }));
        w.sync(&src, "", true).unwrap();
        assert_eq!(search(&w, "slip"), ["deed.pdf"]);
        assert_eq!(search(&w, "hull"), ["Boat/survey.md"]);
        assert_eq!(catalog_files(root), before, "nothing written or pruned");

        // Removing a file doesn't touch the catalog either.
        fs::remove_file(root.join("deed.pdf")).unwrap();
        w.sync(&src, "", true).unwrap();
        assert!(search(&w, "slip").is_empty());
        assert_eq!(catalog_files(root), before);

        let prepared = prepared.lock().unwrap();
        assert!(prepared.iter().any(|p| p.ends_with(".rupert/catalog")));
        assert!(prepared.iter().any(|p| p.ends_with("Boat/.rupert")));
        assert!(
            prepared
                .iter()
                .all(|p| p.to_string_lossy().contains(".rupert"))
        );
    }

    fn catalog_files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut out = Vec::new();
        let mut stack = vec![catalog::dir(root)];
        while let Some(d) = stack.pop() {
            for e in fs::read_dir(&d).into_iter().flatten().flatten() {
                if e.path().is_dir() {
                    stack.push(e.path());
                } else {
                    out.push((e.path(), fs::read(e.path()).unwrap()));
                }
            }
        }
        out.sort();
        out
    }

    #[test]
    fn sidecar_text_and_pending_details_are_indexed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("scan.md"), "").unwrap(); // no text of its own
        let src = source(root, Provider::Local);
        let mut w = worker(Index::open_in_memory().unwrap());
        w.sync(&src, "", true).unwrap();
        assert!(search(&w, "harbor").is_empty());

        // Imported OCR text in the sidecar is noticed by the next pass.
        let file = root.join("scan.md");
        sidecar::write_text(&file, "harbor master invoice", "ScanSnap Home", true).unwrap();
        w.sync(&src, "", true).unwrap();
        assert_eq!(search(&w, "harbor"), ["scan.md"]);

        // Online-only: never read, but the sidecar's text and details count.
        meta::write_meta_beside(
            &file,
            DocMeta {
                title: Some("Harbor invoice".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let listed = list_dir(root, "", false).unwrap().remove(0);
        let sidecars = sidecar::mtimes(root);
        let found = Found::new(
            Entry {
                cloud: CloudState::CloudOnly,
                ..listed
            },
            &sidecars,
        );
        assert!(found.sidecar_ms.is_some());
        w.index_file(&src, &found).unwrap();
        let hit = &w
            .index
            .search(&SearchQuery {
                text: "master".into(),
                ..Default::default()
            })
            .unwrap()[0];
        assert_eq!(hit.title.as_deref(), Some("Harbor invoice"));
        assert_eq!(
            w.index.text_state("src", "scan.md").unwrap(),
            Some(TextState::Sidecar)
        );
    }

    #[test]
    fn downloaded_files_are_recorded_even_without_text() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("blank.md"), "").unwrap();
        fs::write(root.join("memo.md"), "anchor chain").unwrap();
        let src = Source {
            download_online_only: true,
            offline: false,
            bookmark: None,
            ..source(root, Provider::OneDrive)
        };
        let mut w = worker(Index::open_in_memory().unwrap());

        // Both seen as online-only first: candidates for downloading.
        for name in ["blank.md", "memo.md"] {
            let listed = list_dir(root, "", false)
                .unwrap()
                .into_iter()
                .find(|e| e.name == name)
                .unwrap();
            let found = Found::new(
                Entry {
                    cloud: CloudState::CloudOnly,
                    ..listed
                },
                &HashMap::new(),
            );
            w.index_file(&src, &found).unwrap();
        }
        assert_eq!(
            w.index
                .download_candidates("src", MAX_DOWNLOAD_BYTES)
                .unwrap(),
            ["blank.md", "memo.md"]
        );
        w.queue_downloads(&src).unwrap();
        assert_eq!(w.progress.download_total, 2);
        w.queue_downloads(&src).unwrap();
        assert_eq!(w.progress.download_total, 2, "not queued twice");

        // "Downloaded" (these files are local already): indexed, and both
        // recorded in the catalog, the blank one too.
        w.index_downloaded(&src, "blank.md").unwrap();
        w.index_downloaded(&src, "memo.md").unwrap();
        assert!(catalog::read(root, "blank.md").unwrap().is_some());
        assert_eq!(search(&w, "anchor"), ["memo.md"]);

        // Online-only again (evicted, or on another machine): the catalog
        // answers, and nothing is a candidate any more.
        for name in ["blank.md", "memo.md"] {
            let listed = list_dir(root, "", false)
                .unwrap()
                .into_iter()
                .find(|e| e.name == name)
                .unwrap();
            let found = Found::new(
                Entry {
                    cloud: CloudState::CloudOnly,
                    ..listed
                },
                &HashMap::new(),
            );
            w.index_file(&src, &found).unwrap();
        }
        assert_eq!(
            w.index.text_state("src", "blank.md").unwrap(),
            Some(TextState::Empty)
        );
        assert_eq!(
            w.index.text_state("src", "memo.md").unwrap(),
            Some(TextState::Catalog)
        );
        assert!(
            w.index
                .download_candidates("src", MAX_DOWNLOAD_BYTES)
                .unwrap()
                .is_empty()
        );

        // Turning the setting off drops what's still queued.
        let off = Source {
            download_online_only: false,
            offline: false,
            bookmark: None,
            ..src.clone()
        };
        w.queue_downloads(&off).unwrap();
        w.download_batch();
        assert_eq!(w.progress.download_total, 0, "queue drained");
    }

    #[test]
    fn protected_pdfs_stay_out_of_the_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let pdf = root.join("pass.pdf");
        crate::pdf_meta::tests::make_pdf(&pdf, None);
        crate::pdf_meta::tests::protect(&pdf, "indexer-pw", "indexer-owner", false);
        // What an older Rupert left: readable details, also in the catalog.
        sidecar::write_text(&pdf, "reisepass harbor", "test", true).unwrap();
        let modified = list_dir(root, "", false).unwrap().remove(0);
        let mut old = CatalogEntry::new(
            "pass.pdf",
            modified.size,
            modified.modified_ms,
            DocMeta::default(),
            Storage::None,
            Some("reisepass harbor".into()),
        );
        old.meta.title = Some("Ausweis".into());
        catalog::write(root, &old).unwrap();

        let src = source(root, Provider::OneDrive);
        let mut a = worker(Index::open_in_memory().unwrap());
        a.extractor = crate::text::tests::shared_pdfium()
            .cloned()
            .unwrap_or_else(|| TextExtractor::new(None));
        a.sync(&src, "", true).unwrap();
        let locked = a.index.locked_docs().unwrap();
        assert_eq!(locked, [(src.id.clone(), "pass.pdf".to_string())]);
        let entry = catalog::read(root, "pass.pdf").unwrap().unwrap();
        assert!(entry.protected && entry.text.is_none() && entry.meta.is_empty());

        // With its password: secured beside it, searchable here, and still
        // nothing in the catalog.
        crate::passwords::add("indexer-pw");
        assert!(meta::secure_beside(&pdf).unwrap());
        a.handle(Job::File {
            source: src.clone(),
            rel_path: "pass.pdf".into(),
        })
        .unwrap();
        assert_eq!(search(&a, "harbor"), ["pass.pdf"]);
        assert!(a.index.locked_docs().unwrap().is_empty());
        let entry = catalog::read(root, "pass.pdf").unwrap().unwrap();
        assert!(entry.protected && entry.text.is_none() && entry.meta.is_empty());

        // A cloud model's connection doesn't see it; nor is it downloaded
        // to read its text.
        assert_eq!(a.index.protected_docs().unwrap().len(), 1);
        a.index.hide_protected().unwrap();
        assert!(search(&a, "harbor").is_empty());
        assert_eq!(a.index.protected_docs().unwrap().len(), 1);
    }

    #[test]
    fn the_library_password_shows_in_the_index_and_the_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let pdf = root.join("pass.pdf");
        crate::pdf_meta::tests::make_pdf(&pdf, None);
        crate::pdf_meta::tests::protect(&pdf, "indexer-library", "x", true);
        let src = source(root, Provider::OneDrive);
        let mut w = worker(Index::open_in_memory().unwrap());
        let of = |w: &Worker| w.index.document(&src.id, "pass.pdf").unwrap().unwrap().hit;
        // Without the password it's just a protected PDF.
        w.sync(&src, "", true).unwrap();
        assert!(of(&w).protected && !of(&w).library);
        {
            let _library = crate::passwords::TestLibrary::set("indexer-library");
            w.handle(Job::IndexFolder {
                source: src.clone(),
                rel_dir: String::new(),
            })
            .unwrap();
            assert!(of(&w).protected && of(&w).library);
            assert!(catalog::read(root, "pass.pdf").unwrap().unwrap().library);
        }
        // A computer without it learns it from the catalog, and keeps that.
        let mut other = worker(Index::open_in_memory().unwrap());
        other.sync(&src, "", true).unwrap();
        assert!(of(&other).library);
        assert!(catalog::read(root, "pass.pdf").unwrap().unwrap().library);
    }

    #[test]
    fn encrypted_documents_travel_sealed_in_the_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let pdf = root.join("pass.pdf");
        crate::pdf_meta::tests::make_pdf(&pdf, None);
        crate::pdf_meta::tests::protect(&pdf, "indexer-sealed", "x", true);
        let src = source(root, Provider::OneDrive);
        let entry_file = root.join(catalog::entry_rel_path("pass.pdf"));
        let online = || {
            let mut listed = list_dir(root, "", false).unwrap().remove(0);
            listed.cloud = CloudState::CloudOnly;
            Found::new(listed, &HashMap::new())
        };
        let state = |w: &Worker| w.index.text_state("src", "pass.pdf").unwrap().unwrap();
        let mut b = worker(Index::open_in_memory().unwrap());

        {
            let _library = crate::passwords::TestLibrary::set("indexer-sealed");
            let meta = DocMeta {
                title: Some("Reisepass".into()),
                ..Default::default()
            };
            meta::write_meta(&pdf, meta, true).unwrap();
            // Computer B sees the document before its entry arrives.
            let f = b.with_catalog_ms(&src, online());
            b.index_file(&src, &f).unwrap();
            assert_eq!(state(&b), TextState::CloudOnly);

            // Computer A can read it.
            let mut a = worker(Index::open_in_memory().unwrap());
            a.sync(&src, "", true).unwrap();
            let entry = catalog::read(root, "pass.pdf").unwrap().unwrap();
            assert!(entry.sealed.is_some() && entry.meta.is_empty() && entry.text.is_none());
            assert_eq!(
                entry.unseal().unwrap().meta.title.as_deref(),
                Some("Reisepass")
            );
            // Looking again changes nothing, so nothing is uploaded again.
            let before = fs::read(&entry_file).unwrap();
            a.handle(Job::IndexFolder {
                source: src.clone(),
                rel_dir: String::new(),
            })
            .unwrap();
            assert_eq!(fs::read(&entry_file).unwrap(), before);

            // Computer B notices the entry, and finds the document.
            let f = b.with_catalog_ms(&src, online());
            let known = b.index.stamps_under("src", "").unwrap();
            assert!(needs_indexing(known.get("pass.pdf"), &f, b.mode));
            b.index_file(&src, &f).unwrap();
            let known = b.index.stamps_under("src", "").unwrap();
            assert!(!needs_indexing(known.get("pass.pdf"), &f, b.mode));
            assert_eq!(search(&b, "reisepass"), ["pass.pdf"]);
        }

        // Without the password: its name only, and what's sealed stays.
        let before = fs::read(&entry_file).unwrap();
        let mut c = worker(Index::open_in_memory().unwrap());
        c.index_file(&src, &online()).unwrap();
        assert_eq!(state(&c), TextState::Locked);
        assert!(search(&c, "reisepass").is_empty());
        c.sync(&src, "", true).unwrap();
        assert_eq!(fs::read(&entry_file).unwrap(), before);
    }

    #[test]
    fn vectors_of_encrypted_documents_are_sealed_too() {
        let _library = crate::passwords::TestLibrary::set("indexer-vectors");
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let pdf = root.join("kfz.pdf");
        crate::pdf_meta::tests::make_pdf(&pdf, None);
        sidecar::write_text(&pdf, "Motor policy renewal, premium due", "test", true).unwrap();
        crate::pdf_meta::tests::protect(&pdf, "indexer-vectors", "x", true);
        meta::secure_beside(&pdf).unwrap();
        let src = source(root, Provider::OneDrive);
        let mut a = worker(Index::open_in_memory().unwrap());
        a.meaning.embedder = Some(Arc::new(WordEmbedder::default()));
        a.handle(Job::SyncSource(src.clone())).unwrap();
        work_through_meaning(&mut a);
        let entry = catalog::read(root, "kfz.pdf").unwrap().unwrap();
        assert!(entry.meaning.is_none() && entry.unseal().unwrap().meaning.is_some());

        // Another computer needn't make them, and keeps them.
        let embedder = Arc::new(WordEmbedder::default());
        let mut b = worker(Index::open_in_memory().unwrap());
        b.meaning.embedder = Some(embedder.clone());
        b.handle(Job::SyncSource(src)).unwrap();
        work_through_meaning(&mut b);
        assert_eq!(embedder.calls.load(Ordering::SeqCst), 0);
        assert_eq!(catalog::read(root, "kfz.pdf").unwrap(), Some(entry));
    }

    #[test]
    fn online_only_protected_pdfs_arent_downloaded() {
        let side = Sidecar::default();
        let entry = CatalogEntry::protected("a.pdf", 1, Some(1), false);
        let (meta, storage, state, body) = online_only_details(Some(entry.clone()), Some(&side));
        assert_eq!(
            (meta.is_empty(), storage, state, body),
            (true, Storage::None, TextState::Locked, None)
        );
        assert!(known_protected(Some(&entry), None));
        assert!(!known_protected(None, Some(&side)));
    }

    #[test]
    fn local_sources_write_no_catalog() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), "hello").unwrap();
        let mut w = worker(Index::open_in_memory().unwrap());
        w.sync(&source(dir.path(), Provider::Local), "", true)
            .unwrap();
        assert!(!catalog::dir(dir.path()).exists());
    }

    #[test]
    fn spawned_indexer_reports_progress() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), "hello").unwrap();
        let reports = Arc::new(Mutex::new(Vec::new()));
        let changed = Arc::new(Mutex::new(0));
        let (r, c) = (Arc::clone(&reports), Arc::clone(&changed));
        let handle = spawn(
            dir.path().join("index.sqlite"),
            TextExtractor::new(None),
            move |p| r.lock().unwrap().push(p),
            move || *c.lock().unwrap() += 1,
        )
        .unwrap();
        handle.send(Job::SyncAll(vec![source(dir.path(), Provider::Local)]));

        let deadline = Instant::now() + Duration::from_secs(10);
        while *changed.lock().unwrap() == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(*changed.lock().unwrap() > 0, "on_changed called");
        let index = Index::open(&dir.path().join("index.sqlite")).unwrap();
        assert_eq!(index.stats().unwrap().documents, 1);
    }

    #[test]
    fn coalesces_bursts() {
        let s = Source {
            id: "a".into(),
            name: "a".into(),
            root: "/x".into(),
            provider: Provider::Local,
            show_all_types: false,
            download_online_only: false,
            offline: false,
            bookmark: None,
        };
        let dir = |d: &str| Job::SyncDir {
            source: s.clone(),
            rel_dir: d.into(),
        };
        let jobs = coalesce(vec![
            dir("x"),
            dir("x"),
            dir("y"),
            Job::SyncAll(vec![]),
            dir("z"),
        ]);
        assert_eq!(jobs.len(), 2, "{jobs:?}"); // SyncAll, then z
        assert!(matches!(jobs[0], Job::SyncAll(_)));
    }

    #[test]
    fn unchanged_meta_kept_for_catalog_entry_type() {
        // DocMeta round-trips through the catalog unchanged.
        let m = DocMeta {
            title: Some("t".into()),
            ..Default::default()
        };
        let e = CatalogEntry::new("a", 1, Some(1), m.clone(), Storage::Embedded, None);
        assert_eq!(e.meta, m);
    }
}
