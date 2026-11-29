//! Search by meaning (#114) in the app: the setting, the model's one-time
//! download, and the related documents shown under a search's results.
//! The work itself is in `rupert_core::meaning`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rupert_core::meaning::model::{self, Service};
use rupert_core::meaning::{self, Embedder, MODEL};
use rupert_core::{Hit, Job};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::{AppState, CmdResult, SearchArgs, err};

/// Sent with [`MeaningStatus`] whenever it changes.
const MEANING_STATUS: &str = "meaning-status";

// MARK: - State

pub struct MeaningState {
    pub service: Service,
    download: Mutex<Option<Download>>,
    /// Why the last download failed, until the next try.
    error: Mutex<Option<String>>,
}

struct Download {
    cancel: Arc<AtomicBool>,
    done: u64,
}

impl MeaningState {
    pub fn new(service: Service) -> Self {
        Self {
            service,
            download: Mutex::new(None),
            error: Mutex::new(None),
        }
    }

    fn status(&self) -> MeaningStatus {
        let download = self.download.lock().unwrap();
        MeaningStatus {
            enabled: self.service.enabled(),
            installed: model::installed(self.service.dir()),
            downloading: download.is_some(),
            done: download.as_ref().map_or(0, |d| d.done),
            size: MODEL.size(),
            error: self.error.lock().unwrap().clone(),
        }
    }
}

/// What Settings ▸ Search shows.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeaningStatus {
    /// The setting.
    pub enabled: bool,
    /// The model is on this computer.
    pub installed: bool,
    pub downloading: bool,
    /// Bytes downloaded, of `size`.
    pub done: u64,
    pub size: u64,
    pub error: Option<String>,
}

fn emit_status(app: &AppHandle) {
    let _ = app.emit(MEANING_STATUS, app.state::<MeaningState>().status());
}

// MARK: - Turning it on and off

/// Follows the setting: on, it gets the model if needed and has the
/// indexer work through the library; off, it stops and lets the model go
/// (its files stay, so turning it on again is quick).
pub fn apply(app: &AppHandle, on: bool) {
    let state = app.state::<MeaningState>();
    state.service.set_enabled(on);
    if !on {
        if let Some(d) = state.download.lock().unwrap().take() {
            d.cancel.store(true, Ordering::SeqCst);
        }
    } else if model::installed(state.service.dir()) {
        app.state::<AppState>().indexer.send(Job::Meaning);
    } else {
        start_download(app);
    }
    emit_status(app);
}

fn start_download(app: &AppHandle) {
    let state = app.state::<MeaningState>();
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut download = state.download.lock().unwrap();
        if download.is_some() {
            return;
        }
        *download = Some(Download {
            cancel: cancel.clone(),
            done: 0,
        });
    }
    *state.error.lock().unwrap() = None;
    let app = app.clone();
    std::thread::spawn(move || {
        let state = app.state::<MeaningState>();
        let mut last = std::time::Instant::now();
        let result = meaning::download::download(state.service.dir(), &cancel, |done, _| {
            if let Some(d) = state.download.lock().unwrap().as_mut() {
                d.done = done;
            }
            if last.elapsed().as_millis() >= 250 {
                last = std::time::Instant::now();
                emit_status(&app);
            }
        });
        {
            let mut download = state.download.lock().unwrap();
            // Only the download still current clears it (not one turned off
            // and on again meanwhile).
            if download
                .as_ref()
                .is_some_and(|d| Arc::ptr_eq(&d.cancel, &cancel))
            {
                *download = None;
            }
        }
        match result {
            Ok(()) if state.service.enabled() => {
                app.state::<AppState>().indexer.send(Job::Meaning);
            }
            Ok(()) | Err(rupert_core::Error::Cancelled) => {}
            Err(e) => {
                eprintln!("rupert: {e}");
                *state.error.lock().unwrap() = Some(e.to_string());
            }
        }
        emit_status(&app);
    });
}

// MARK: - Commands

#[tauri::command]
pub fn meaning_status(app: AppHandle) -> MeaningStatus {
    app.state::<MeaningState>().status()
}

/// Tries the download again after it failed.
#[tauri::command]
pub fn retry_meaning_download(app: AppHandle) {
    if app.state::<MeaningState>().service.enabled() {
        start_download(&app);
        emit_status(&app);
    }
}

/// A document, by source and path.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocKey {
    pub source_id: String,
    pub rel_path: String,
}

/// Documents close in meaning to a search that its words didn't find
/// (`shown`), within its filters. Empty while search by meaning is off,
/// or its model isn't here yet.
#[tauri::command]
pub async fn search_related(
    query: SearchArgs,
    shown: Vec<DocKey>,
    app: AppHandle,
) -> CmdResult<Vec<Hit>> {
    tauri::async_runtime::spawn_blocking(move || {
        let meaning = app.state::<MeaningState>();
        if !meaning.service.ready() || query.text.trim().is_empty() {
            return Ok(Vec::new());
        }
        let q = query.query(0);
        let vector = meaning.service.embed_query(&q.text).map_err(err)?;
        let shown = shown
            .into_iter()
            .map(|k| (k.source_id, k.rel_path))
            .collect();
        let state = app.state::<AppState>();
        let index = state.index.lock().unwrap();
        index
            .related(&q, MODEL.id, &vector, &shown, meaning::RELATED_LIMIT)
            .map_err(err)
    })
    .await
    .map_err(err)?
}
