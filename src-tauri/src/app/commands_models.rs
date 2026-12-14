// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/commands_models.rs
//! The window's commands about models: the list, download, pause, import, delete and use.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::thread;

use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::app::events::{emit_download, emit_notice};
use crate::app::recorder::ensure_engine;
use crate::app::settings_flow::{recompute, save_person_settings};
use crate::app::state::{self, AppState};
use crate::models::cards::{build_cards, models_view};
use crate::models::catalogue::find_model;
use crate::models::download::download_model as run_download;
use crate::models::fit::disk_ok;
use crate::models::install::{delete_model as install_delete_model, import_model as install_import_model, installed_ids, is_installed};
use crate::models::sysinfo::{free_disk_bytes, total_memory_bytes};
use crate::settings::effective::model_allowed;
use crate::types::models::{DownloadProgress, DownloadState, ModelInfo, ModelsView};
use crate::types::settings::Effective;
use crate::types::status::NoticeKind;

/// The state the window's commands work on, managed by Tauri as an `Arc`.
fn state_of(app: &AppHandle) -> Arc<AppState> {
    app.state::<Arc<AppState>>().inner().clone()
}

/// Stores one download's progress (one entry per model) and sends it to the window.
fn store_progress(state: &Arc<AppState>, app: &AppHandle, progress: DownloadProgress) {
    {
        let mut downloads = state::lock(&state.downloads);
        downloads.retain(|p| p.model_id != progress.model_id);
        downloads.push(progress.clone());
    }
    emit_download(app, &progress);
}

/// Removes a model's pause flag when its download has finished or failed.
fn drop_flag(state: &Arc<AppState>, id: &str) {
    state::lock(&state.pause_flags).remove(id);
}

/// The model cards and the note about models looked at and not offered.
#[tauri::command]
pub fn get_models(app: AppHandle) -> ModelsView {
    let state = state_of(&app);
    let places = state::model_places(&state);
    let installed = installed_ids(&places);
    let in_use = state::in_force(&state).model_id;
    let total = total_memory_bytes();
    let free = free_disk_bytes(&state.paths.root);
    let policy = state::lock(&state.policy).policy.clone();
    let downloads = state::lock(&state.downloads).clone();
    let cards = build_cards(&installed, &in_use, total, free, &policy, &downloads);
    models_view(cards, total)
}

/// Starts a download on its own thread, after the policy, allowed and disk checks.
#[tauri::command]
pub fn download_model(app: AppHandle, id: String) -> Result<(), String> {
    let state = state_of(&app);
    if !state::lock(&state.effective).download_allowed {
        return Err("Downloads are turned off by your organisation.".to_string());
    }
    let info = find_model(&id).ok_or_else(|| "No model with that name.".to_string())?;
    let places = state::model_places(&state);
    let installed = installed_ids(&places);
    let policy = state::lock(&state.policy).policy.clone();
    if !model_allowed(&policy, &id, &installed) {
        return Err("Your organisation does not allow this model.".to_string());
    }
    if info.files.iter().any(|f| f.sha256 == "CHECK") {
        return Err("This model's download is not ready yet.".to_string());
    }
    let free = free_disk_bytes(&state.paths.root);
    if !disk_ok(info.download_bytes, free) {
        return Err("Not enough free space: keep at least 2 GB free after the download.".to_string());
    }
    {
        let mut flags = state::lock(&state.pause_flags);
        if flags.contains_key(&id) {
            return Err("A download for this model is already running.".to_string());
        }
        // CHOICE: a fresh flag set to false, so the download runs at once.
        flags.insert(id.clone(), Arc::new(AtomicBool::new(false)));
    }
    let flag = state::lock(&state.pause_flags).get(&id).cloned();
    let flag = match flag {
        Some(flag) => flag,
        None => return Err("The download could not be started. Try again.".to_string()),
    };
    let network_file = state.paths.network_file.clone();
    thread::spawn(move || {
        let progress = |p: DownloadProgress| store_progress(&state, &app, p);
        let result = run_download(&places, &info, &network_file, &flag, &progress);
        match result {
            Ok(()) => {
                let done = DownloadProgress {
                    model_id: info.id.clone(),
                    done_bytes: info.download_bytes,
                    total_bytes: info.download_bytes,
                    state: DownloadState::Done,
                    message: String::new(),
                };
                store_progress(&state, &app, done);
                drop_flag(&state, &info.id);
                recompute(&app);
            }
            Err(message) => {
                let failed = DownloadProgress {
                    model_id: info.id.clone(),
                    done_bytes: 0,
                    total_bytes: info.download_bytes,
                    state: DownloadState::Failed,
                    message: message.clone(),
                };
                store_progress(&state, &app, failed);
                drop_flag(&state, &info.id);
                emit_notice(&app, NoticeKind::Problem, &message, None);
            }
        }
    });
    Ok(())
}

/// Sets the pause flag of a running download; the downloader stops between reads.
#[tauri::command]
pub fn pause_download(app: AppHandle, id: String) -> Result<(), String> {
    let state = state_of(&app);
    let flag = state::lock(&state.pause_flags).get(&id).cloned();
    match flag {
        Some(flag) => {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        }
        None => Err("No download is running for this model.".to_string()),
    }
}

/// The person picks a model file, its name and sum are checked, and it is copied in.
#[tauri::command]
pub fn import_model(app: AppHandle, id: String) -> Result<(), String> {
    let state = state_of(&app);
    let info: ModelInfo = find_model(&id).ok_or_else(|| "No model with that name.".to_string())?;
    let places = state::model_places(&state);
    // CHOICE: the picker and the copy run on a thread, so the window stays free; errors become a notice.
    thread::spawn(move || {
        // Checked at compile, 2026-12-12 (builds against tauri 2.13 and its plugins): the dialog plugin's blocking picker and its FilePath type.
        let picked = app
            .dialog()
            .file()
            .add_filter("Model files", &["bin", "gguf"])
            .blocking_pick_file();
        let from = match picked {
            Some(path) => match path.into_path() {
                Ok(path) => path,
                Err(_) => return,
            },
            None => return,
        };
        match install_import_model(&places, &info, &from) {
            Ok(()) => {
                recompute(&app);
            }
            Err(message) => {
                emit_notice(&app, NoticeKind::Problem, &message, None);
            }
        }
    });
    Ok(())
}

/// Deletes a model's files from the data folder; its refusals are in the installer.
#[tauri::command]
pub fn delete_model(app: AppHandle, id: String) -> Result<(), String> {
    let state = state_of(&app);
    let info = find_model(&id).ok_or_else(|| "No model with that name.".to_string())?;
    let places = state::model_places(&state);
    let in_use = state::in_force(&state).model_id;
    install_delete_model(&places, &info, &in_use)
}

/// Makes a model the speech model in force.
#[tauri::command]
pub fn use_model(app: AppHandle, id: String, language: Option<String>) -> Result<Effective, String> {
    let state = state_of(&app);
    let info = find_model(&id).ok_or_else(|| "No model with that name.".to_string())?;
    let places = state::model_places(&state);
    if !is_installed(&places, &info) {
        return Err("Choose a model that is installed first.".to_string());
    }
    let installed = installed_ids(&places);
    let policy = state::lock(&state.policy).policy.clone();
    if !model_allowed(&policy, &id, &installed) {
        return Err("Your organisation does not allow this model.".to_string());
    }
    let mut new = state::lock(&state.settings).clone();
    new.model_id = id.clone();
    new.model_language = language;
    let effective = save_person_settings(&app, new)?;
    // CHOICE: the engine is loaded in the background, as at start.
    thread::spawn(move || {
        let _ = ensure_engine(&state);
    });
    Ok(effective)
}
