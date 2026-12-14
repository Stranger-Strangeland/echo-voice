// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/commands_settings.rs
//! The Tauri commands for the Settings tabs: settings, hotkeys, microphones, retention, About, first run, learning pause and accessibility.

use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::types::settings::{Effective, HotkeyProblem, Hotkeys, Settings};
use crate::types::status::{About, LicenceLine, MicInfo};
use crate::app::state::{lock, AppState};
use crate::app::settings_flow::{off_main, save_person_settings};
use crate::audio::devices;
use crate::focus::probe::system_probe;
use crate::hotkeys::parse::hotkey_problems;
use crate::models::catalogue::catalogue;
use crate::models::netlog::read_netlog;
use crate::store::retention::count_older_than;
use crate::util::time::now_ms;

/// Returns the settings in force, with the locked names and the retention choices.
#[tauri::command]
pub fn get_settings(app: AppHandle) -> Effective {
    let state = app_state(&app);
    let effective = lock(&state.effective).clone();
    effective
}

/// Saves the person's settings through the settings flow, which keeps locked fields and refuses bad hotkeys.
///
/// Async, so the window is not frozen while it saves (Tauri runs a plain command on the main thread).
#[tauri::command]
pub async fn save_settings(app: AppHandle, settings: Settings) -> Result<Effective, String> {
    off_main(move || save_person_settings(&app, settings)).await
}

/// Checks a set of hotkeys for clashes and reserved keys, without saving anything.
#[tauri::command]
pub fn check_hotkeys(app: AppHandle, hotkeys: Hotkeys) -> Vec<HotkeyProblem> {
    let _ = &app;
    hotkey_problems(&hotkeys)
}

/// Lists the microphones the system offers, default first.
#[tauri::command]
pub fn list_microphones(app: AppHandle) -> Vec<MicInfo> {
    let _ = &app;
    devices::list_microphones()
}

/// Counts the transcripts that shortening the retention to `minutes` would delete, so the window can ask first.
#[tauri::command]
pub fn retention_change_count(app: AppHandle, minutes: u32) -> u32 {
    let state = app_state(&app);
    let metas = lock(&state.index).clone();
    count_older_than(&metas, now_ms(), minutes)
}

/// The attribution that section 7(b) of the licence terms in NOTICE requires on the About screen.
/// Do not change it: `tests/about_attribution.rs` holds it to the exact wording.
pub const ATTRIBUTION: &str = "Echo Voice by Ridgelines Research (https://ridgelines.au)";

/// The About panel's licence lines, Echo Voice's own first.
pub fn about_licences() -> Vec<LicenceLine> {
    let mut licences = Vec::new();
    licences.push(LicenceLine { name: ATTRIBUTION.to_string(), licence: "GPL-3.0-only".to_string() });
    for info in catalogue() {
        licences.push(LicenceLine { name: info.name.clone(), licence: info.licence.clone() });
    }
    licences.push(LicenceLine { name: "transcribe.cpp".to_string(), licence: "MIT".to_string() });
    licences.push(LicenceLine { name: "Tauri".to_string(), licence: "MIT or Apache 2.0".to_string() });
    licences.push(LicenceLine {
        name: "Inter".to_string(),
        licence: "SIL Open Font Licence".to_string(),
    });
    licences
}

/// Builds the About panel: version, network use, the policy report, the data folder and the licences.
#[tauri::command]
pub fn get_about(app: AppHandle) -> About {
    let state = app_state(&app);
    let paths = state.paths.clone();
    let network = read_netlog(&paths.network_file);
    let policy = lock(&state.policy).clone();
    let licences = about_licences();
    About {
        // Checked at compile, 2026-12-12 (builds against tauri 2.13 and its plugins): the exact way to read the package version from an AppHandle.
        version: app.package_info().version.to_string(),
        network,
        policy,
        data_folder: paths.root.to_string_lossy().to_string(),
        licences,
    }
}

/// Opens the data folder in the system's file manager.
#[tauri::command]
pub fn open_data_folder(app: AppHandle) -> Result<(), String> {
    let state = app_state(&app);
    let path = state.paths.root.clone();
    // Checked at compile, 2026-12-12 (builds against tauri 2.13 and its plugins): the opener plugin's method name and signature.
    app.opener()
        .open_path(path.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| format!("The data folder could not be opened: {e}."))
}

/// Marks the first run as done and saves the settings.
#[tauri::command]
pub async fn finish_first_run(app: AppHandle) -> Result<(), String> {
    off_main(move || {
        let state = app_state(&app);
        let mut new = lock(&state.settings).clone();
        new.first_run_done = true;
        save_person_settings(&app, new).map(|_| ())
    })
    .await
}

/// Pauses or resumes learning from corrections, and saves the settings.
#[tauri::command]
pub async fn set_learning_paused(app: AppHandle, paused: bool) -> Result<(), String> {
    off_main(move || {
        let state = app_state(&app);
        let mut new = lock(&state.settings).clone();
        new.learning_paused = paused;
        save_person_settings(&app, new).map(|_| ())
    })
    .await
}

/// True when the system's accessibility permission is granted, so paste and the watch window can work.
#[tauri::command]
pub fn accessibility_status(app: AppHandle) -> bool {
    let _ = &app;
    system_probe().permitted()
}

/// Asks the system for the accessibility permission; true when it is already granted or the ask succeeded.
#[tauri::command]
pub fn request_accessibility(app: AppHandle) -> bool {
    let _ = &app;
    system_probe().ask_permission()
}

/// A copy of the managed state, the way every command in this file reaches it.
fn app_state(app: &AppHandle) -> std::sync::Arc<AppState> {
    app.state::<std::sync::Arc<AppState>>().inner().clone()
}

// CHOICE: the licence lines keep the catalogue's order, then the fixed four, as the block lists them.
