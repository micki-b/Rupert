//! Search by meaning on the phone (#176). The documents' vectors come from
//! the computer through the catalog (the indexer adopts them); the phone only
//! understands what's typed, with the same model, downloaded once into the
//! app's cache and loaded only while searching. The phone never prepares
//! documents itself.
//!
//! Off at first. Turning it on downloads the model on Wi-Fi, or over
//! cellular once the person agrees; "Wait for Wi-Fi" downloads it the next
//! time the phone is on Wi-Fi (checked when Rupert comes to the front).
//! Not on 32-bit Android (armv7), where the model can't be built.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rupert_core::Hit;
use rupert_core::meaning::MODEL;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::{AppState, CmdResult, SearchArgs, blocking, device};

#[cfg(not(target_arch = "arm"))]
use crate::err;
#[cfg(not(target_arch = "arm"))]
use rupert_core::index::SearchQuery;
#[cfg(not(target_arch = "arm"))]
use rupert_core::meaning::{self, Embedder, model};

/// Sent with [`MeaningStatus`] whenever it changes.
const MEANING_STATUS: &str = "meaning-status";

// MARK: - State

pub(crate) struct MeaningState {
    #[cfg(not(target_arch = "arm"))]
    pub(crate) service: model::Service,
    download: Mutex<Option<Download>>,
    error: Mutex<Option<String>>,
}

struct Download {
    cancel: Arc<AtomicBool>,
    done: u64,
}

impl MeaningState {
    /// `cache_dir`: the app's cache folder; the model goes below it.
    #[allow(unused_variables)]
    pub(crate) fn new(cache_dir: &std::path::Path, enabled: bool) -> Self {
        Self {
            #[cfg(not(target_arch = "arm"))]
            service: model::Service::new(model::dir(cache_dir), enabled),
            download: Mutex::new(None),
            error: Mutex::new(None),
        }
    }

    fn installed(&self) -> bool {
        #[cfg(not(target_arch = "arm"))]
        {
            model::installed(self.service.dir())
        }
        #[cfg(target_arch = "arm")]
        {
            false
        }
    }

    fn set_enabled(&self, on: bool) {
        #[cfg(not(target_arch = "arm"))]
        self.service.set_enabled(on);
        #[cfg(target_arch = "arm")]
        let _ = on;
    }
}

/// What the phone's search and Settings show.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MeaningStatus {
    /// This phone can search by meaning (not 32-bit Android).
    available: bool,
    /// The setting.
    enabled: bool,
    /// The search results' offer was answered.
    offered: bool,
    /// The model is on the phone.
    installed: bool,
    downloading: bool,
    /// Bytes downloaded, of `size`.
    done: u64,
    size: u64,
    error: Option<String>,
    /// Waiting for Wi-Fi to download the model.
    waiting_for_wifi: bool,
    /// Turning it on found the phone on cellular: ask first.
    ask_cellular: bool,
    /// Texts with vectors from a computer, of all texts.
    ready: usize,
    total: usize,
}

fn status(app: &AppHandle) -> MeaningStatus {
    let meaning = app.state::<MeaningState>();
    let state = app.state::<AppState>();
    let saved = state.saved.lock().unwrap();
    let (ready, total) = state
        .index
        .lock()
        .unwrap()
        .meaning_progress(MODEL.id)
        .unwrap_or((0, 0));
    let download = meaning.download.lock().unwrap();
    MeaningStatus {
        available: cfg!(not(target_arch = "arm")),
        enabled: saved.saved.meaning_search,
        offered: saved.saved.meaning_offered,
        installed: meaning.installed(),
        downloading: download.is_some(),
        done: download.as_ref().map_or(0, |d| d.done),
        size: MODEL.size(),
        error: meaning.error.lock().unwrap().clone(),
        waiting_for_wifi: saved.saved.meaning_wait_wifi,
        ask_cellular: false,
        ready,
        total,
    }
}

#[cfg_attr(target_arch = "arm", allow(dead_code))]
fn emit_status(app: &AppHandle) {
    let _ = app.emit(MEANING_STATUS, status(app));
}

// MARK: - Downloading the model

/// Starts the download if it's turned on, missing and the network allows:
/// any network once cellular was agreed to, Wi-Fi while waiting for it.
/// Returns whether the phone is on cellular and wasn't allowed to use it.
fn download_if_allowed(app: &AppHandle, allow_cellular: bool) -> bool {
    let meaning = app.state::<MeaningState>();
    let (enabled, waiting) = {
        let state = app.state::<AppState>();
        let saved = state.saved.lock().unwrap();
        (saved.saved.meaning_search, saved.saved.meaning_wait_wifi)
    };
    if !enabled || !cfg!(not(target_arch = "arm")) || meaning.installed() {
        return false;
    }
    if meaning.download.lock().unwrap().is_some() {
        return false;
    }
    let network = device(app).network().ok();
    if network.is_some_and(|n| !n.online) {
        return false;
    }
    let expensive = network.is_some_and(|n| n.expensive);
    if expensive && (waiting || !allow_cellular) {
        return !waiting;
    }
    start_download(app);
    false
}

#[cfg(not(target_arch = "arm"))]
fn start_download(app: &AppHandle) {
    let meaning = app.state::<MeaningState>();
    let cancel = Arc::new(AtomicBool::new(false));
    *meaning.download.lock().unwrap() = Some(Download {
        cancel: cancel.clone(),
        done: 0,
    });
    *meaning.error.lock().unwrap() = None;
    let app = app.clone();
    std::thread::spawn(move || {
        let meaning = app.state::<MeaningState>();
        let mut last = std::time::Instant::now();
        let result = meaning::download::download(meaning.service.dir(), &cancel, |done, _| {
            if let Some(d) = meaning.download.lock().unwrap().as_mut() {
                d.done = done;
            }
            if last.elapsed().as_millis() >= 250 {
                last = std::time::Instant::now();
                emit_status(&app);
            }
        });
        {
            let mut download = meaning.download.lock().unwrap();
            if download
                .as_ref()
                .is_some_and(|d| Arc::ptr_eq(&d.cancel, &cancel))
            {
                *download = None;
            }
        }
        match result {
            Ok(()) => {
                let state = app.state::<AppState>();
                let mut saved = state.saved.lock().unwrap();
                if saved.saved.meaning_wait_wifi {
                    saved.saved.meaning_wait_wifi = false;
                    saved.save();
                }
            }
            Err(rupert_core::Error::Cancelled) => {}
            Err(e) => *meaning.error.lock().unwrap() = Some(e.to_string()),
        }
        emit_status(&app);
    });
}

#[cfg(target_arch = "arm")]
fn start_download(_app: &AppHandle) {}

// MARK: - Commands

#[tauri::command]
pub(crate) async fn meaning_status(app: AppHandle) -> CmdResult<MeaningStatus> {
    blocking(move || Ok(status(&app))).await
}

/// Settings ▸ Search by meaning, or the offer's Turn on. On cellular
/// (without `allow_cellular`) nothing downloads yet and the answer says to
/// ask: Download (`allow_cellular`) or Wait for Wi-Fi ([`meaning_wait_wifi`]).
#[tauri::command]
pub(crate) async fn set_meaning(
    on: bool,
    allow_cellular: bool,
    app: AppHandle,
) -> CmdResult<MeaningStatus> {
    blocking(move || {
        {
            let state = app.state::<AppState>();
            let mut saved = state.saved.lock().unwrap();
            saved.saved.meaning_search = on;
            saved.saved.meaning_offered = true;
            if !on || allow_cellular {
                saved.saved.meaning_wait_wifi = false;
            }
            saved.save();
        }
        let meaning = app.state::<MeaningState>();
        meaning.set_enabled(on);
        if !on && let Some(d) = meaning.download.lock().unwrap().take() {
            d.cancel.store(true, Ordering::SeqCst);
        }
        let ask = on && download_if_allowed(&app, allow_cellular);
        let mut s = status(&app);
        s.ask_cellular = ask;
        let _ = app.emit(MEANING_STATUS, &s);
        Ok(s)
    })
    .await
}

/// "Wait for Wi-Fi": stays on, and downloads the model on Wi-Fi.
#[tauri::command]
pub(crate) async fn meaning_wait_wifi(app: AppHandle) -> CmdResult<MeaningStatus> {
    blocking(move || {
        {
            let state = app.state::<AppState>();
            let mut saved = state.saved.lock().unwrap();
            saved.saved.meaning_wait_wifi = true;
            saved.save();
        }
        let s = status(&app);
        let _ = app.emit(MEANING_STATUS, &s);
        Ok(s)
    })
    .await
}

/// Rupert came to the front (or Settings opened): download the model now
/// if it's waiting for Wi-Fi and the phone is on Wi-Fi, or an earlier
/// download stopped.
#[tauri::command]
pub(crate) async fn meaning_resume(app: AppHandle) -> CmdResult<()> {
    blocking(move || {
        let was_waiting = app
            .state::<AppState>()
            .saved
            .lock()
            .unwrap()
            .saved
            .meaning_wait_wifi;
        // Not waiting: cellular was agreed to (or it's on Wi-Fi).
        download_if_allowed(&app, !was_waiting);
        Ok(())
    })
    .await
}

/// The search results' offer: No thanks.
#[tauri::command]
pub(crate) fn dismiss_meaning_offer(app: AppHandle) {
    let state = app.state::<AppState>();
    let mut saved = state.saved.lock().unwrap();
    saved.saved.meaning_offered = true;
    saved.save();
}

/// A document shown already, by source and path.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(target_arch = "arm", allow(dead_code))]
pub(crate) struct Shown {
    source_id: String,
    rel_path: String,
}

/// Documents close in meaning to a search that its words didn't find,
/// within its filters. Empty while it's off or the model isn't here.
#[tauri::command]
pub(crate) async fn search_related(
    query: SearchArgs,
    shown: Vec<Shown>,
    app: AppHandle,
) -> CmdResult<Vec<Hit>> {
    blocking(move || {
        #[cfg(not(target_arch = "arm"))]
        {
            let meaning = app.state::<MeaningState>();
            if !meaning.service.ready() || query.text.trim().is_empty() {
                return Ok(Vec::new());
            }
            let vector = meaning.service.embed_query(&query.text).map_err(err)?;
            let q = SearchQuery {
                text: query.text,
                tags: query.tags,
                tag_mode: query.tag_mode,
                favorites_only: query.favorites_only,
                ..Default::default()
            };
            let shown = shown
                .into_iter()
                .map(|s| (s.source_id, s.rel_path))
                .collect();
            let state = app.state::<AppState>();
            let index = state.index.lock().unwrap();
            index
                .related(&q, MODEL.id, &vector, &shown, meaning::RELATED_LIMIT)
                .map_err(err)
        }
        #[cfg(target_arch = "arm")]
        {
            let _ = (query, shown, &app);
            Ok(Vec::new())
        }
    })
    .await
}
