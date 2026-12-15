// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/state.rs
//! The shared state of the whole app: one `AppState` held in an `Arc`, with a mutex per field.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use crate::app::recorder::RecorderHandle;
use crate::engine::loader::LoadedEngine;
use crate::hotkeys::press::PressTracker;
use crate::mcp::servers::McpRunning;
use crate::models::catalogue::find_model;
use crate::models::install::{installed_ids, ModelPlaces};
use crate::settings::effective::apply_policy;
use crate::types::dictionary::{DictEntry, DictionaryFile, PairsFile};
use crate::types::mcp::McpCall;
use crate::types::models::DownloadProgress;
use crate::types::policy::PolicyReport;
use crate::types::settings::{Effective, Settings};
use crate::types::status::{Phase, Status, ToastData};
use crate::types::tidy::TidyRule;
use crate::types::transcript::{Transcript, TranscriptMeta};
use crate::util::ids::transcript_id;
use crate::util::paths::DataPaths;
use crate::util::time::compact_utc;

/// Everything the app holds between calls: settings, policy, dictionary, index, the engine and more.
pub struct AppState {
    /// The app's data folder and the files in it.
    pub paths: DataPaths,
    /// Tauri's resource folder, when it is known.
    pub resource_dir: Option<PathBuf>,
    /// The person's own settings, exactly as saved in `settings.json`.
    pub settings: Mutex<Settings>,
    /// The settings in force after the organisation policy.
    pub effective: Mutex<Effective>,
    /// The organisation policy as read.
    pub policy: Mutex<PolicyReport>,
    /// The person's dictionary file.
    pub dictionary: Mutex<DictionaryFile>,
    /// The organisation's word list, read only.
    pub organisation_words: Mutex<Vec<DictEntry>>,
    /// The correction pairs waiting to be learned.
    pub pairs: Mutex<PairsFile>,
    /// The transcript index, newest first.
    pub index: Mutex<Vec<TranscriptMeta>>,
    /// The latest transcript held, for paste last and MCP.
    pub latest: Mutex<Option<Transcript>>,
    /// A transcript just discarded, with the time it was discarded, for Undo.
    pub discarded: Mutex<Option<(Transcript, i64)>>,
    /// What the app is doing now.
    pub phase: Mutex<Phase>,
    /// One sentence when the phase is NeedsAttention.
    pub attention: Mutex<Option<String>>,
    /// The loaded speech engine, with the model id it belongs to.
    pub engine: Mutex<Option<LoadedEngine>>,
    /// The tidy rules, in the order they apply (`tidy-rules.json`).
    pub tidy_rules: Mutex<Vec<TidyRule>>,
    /// The app's handle, set once at start-up, so code that holds only the state (the MCP side) can send events.
    pub app_handle: Mutex<Option<tauri::AppHandle>>,
    /// The running recording, when there is one.
    pub recorder: Mutex<Option<RecorderHandle>>,
    /// The hotkey press tracker for tap and hold.
    pub press: Mutex<PressTracker>,
    /// True while a watch window is running.
    pub watch_running: AtomicBool,
    /// The toast now showing, if any.
    pub toast: Mutex<Option<ToastData>>,
    /// The last MCP tool calls, newest first, at most 50.
    pub mcp_calls: Mutex<Vec<McpCall>>,
    /// The running MCP servers, when they are on.
    pub mcp_running: Mutex<Option<McpRunning>>,
    /// The model downloads in progress.
    pub downloads: Mutex<Vec<DownloadProgress>>,
    /// One pause flag per model being downloaded.
    pub pause_flags: Mutex<HashMap<String, Arc<AtomicBool>>>,
    /// How many transcripts have been finished, for MCP's wait.
    pub done_count: Mutex<u64>,
    /// Woken each time `done_count` rises.
    pub done_signal: Condvar,
    /// The sequence number for the next transcript id.
    pub seq: AtomicU32,
    /// 2026-12-13 (maintainer): set by the hotkey that is about to start a recording, true for the
    /// "Type it out" key. `start_recording` takes it, so the recording hands over by typing.
    pub type_out_request: AtomicBool,
    /// True while the needs-attention sentence is about a speech model that would not load.
    pub model_problem: AtomicBool,
}

/// Makes the app state: everything empty or default, the settings in force worked out, phase Ready.
pub fn new_state(
    paths: DataPaths,
    resource_dir: Option<PathBuf>,
    settings: Settings,
    policy: PolicyReport,
) -> AppState {
    // CHOICE: the places are built here so the installed ids can be found before the state exists.
    let org_folder = policy.policy.model_folder.clone().map(PathBuf::from);
    let places = ModelPlaces {
        data_models: paths.models.clone(),
        org_folder,
        resources: resource_dir.clone(),
    };
    let installed = installed_ids(&places);
    let effective = apply_policy(&settings, &policy.policy, &installed);
    AppState {
        paths,
        resource_dir,
        settings: Mutex::new(settings),
        effective: Mutex::new(effective),
        policy: Mutex::new(policy),
        dictionary: Mutex::new(DictionaryFile::default()),
        organisation_words: Mutex::new(Vec::new()),
        pairs: Mutex::new(PairsFile::default()),
        index: Mutex::new(Vec::new()),
        latest: Mutex::new(None),
        discarded: Mutex::new(None),
        phase: Mutex::new(Phase::Ready),
        attention: Mutex::new(None),
        engine: Mutex::new(None),
        tidy_rules: Mutex::new(Vec::new()),
        app_handle: Mutex::new(None),
        recorder: Mutex::new(None),
        press: Mutex::new(PressTracker::new()),
        watch_running: AtomicBool::new(false),
        toast: Mutex::new(None),
        mcp_calls: Mutex::new(Vec::new()),
        mcp_running: Mutex::new(None),
        downloads: Mutex::new(Vec::new()),
        pause_flags: Mutex::new(HashMap::new()),
        done_count: Mutex::new(0),
        done_signal: Condvar::new(),
        seq: AtomicU32::new(0),
        type_out_request: AtomicBool::new(false),
        model_problem: AtomicBool::new(false),
    }
}

/// Locks a mutex, recovering a poisoned lock instead of failing.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Where a model's files are looked for: the data folder, the organisation's folder, the resources.
pub fn model_places(state: &AppState) -> ModelPlaces {
    let org_folder = lock(&state.policy).policy.model_folder.clone().map(PathBuf::from);
    ModelPlaces {
        data_models: state.paths.models.clone(),
        org_folder,
        resources: state.resource_dir.clone(),
    }
}

/// The status sent to the window and to MCP, from the phase, the settings in force and the index.
pub fn status_of(state: &AppState) -> Status {
    let phase = *lock(&state.phase);
    let attention = lock(&state.attention).clone();
    let effective = in_force(state);
    let model_id = effective.model_id.clone();
    let model_name = find_model(&model_id)
        .map(|info| info.name.clone())
        .unwrap_or_else(|| model_id.clone());
    let held = lock(&state.index).len() as u32;
    Status {
        phase,
        model_id,
        model_name,
        retention_minutes: effective.retention_minutes,
        held,
        attention,
        mcp_on: effective.mcp_on,
        learning_paused: effective.learning_paused,
    }
}

/// A copy of the settings in force after the organisation policy.
pub fn in_force(state: &AppState) -> Settings {
    lock(&state.effective).settings.clone()
}

/// The id for the next transcript: the UTC time and a sequence number that counts up.
pub fn next_transcript_id(state: &AppState, now_ms: i64) -> String {
    // CHOICE: the first transcript of a run is sequence 1, so the count starts at one.
    let seq = state.seq.fetch_add(1, Ordering::SeqCst) + 1;
    transcript_id(&compact_utc(now_ms), seq)
}
