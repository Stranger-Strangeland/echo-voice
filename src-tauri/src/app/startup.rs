// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/startup.rs
//! Starts the Echo Voice core: folders, settings, policy, state, windows, tray, hotkeys, background work and the engine.

use std::sync::Arc;

use tauri::{AppHandle, Manager};

use crate::app::background::start_background;
use crate::app::events::set_phase;
use crate::app::recorder::ensure_engine;
use crate::app::settings_flow::recompute;
use crate::app::state::{in_force, lock, new_state, AppState};
use crate::app::tray::build_tray;
use crate::app::windows::create_windows;
use crate::dictionary::store::{load_dictionary, load_organisation_words};
use crate::hotkeys::register::register_hotkeys;
use crate::learn::store::load_pairs;
use crate::policy::reader::read_policy;
use crate::settings::store::load_settings;
use crate::store::index::read_index;
use crate::tidy::store::load_tidy_rules;
use crate::types::status::Phase;
use crate::util::paths::{data_paths, ensure_dirs};

/// Sets the app up in order: data folders, settings and policy, the shared state, the windows and tray, the hotkeys, the background sweep and the engine load.
pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // 2026-12-14: no App Nap, so the first hotkey press after an idle spell is not missed.
    crate::app::app_nap::keep_out_of_app_nap();
    let paths = data_paths()?;
    ensure_dirs(&paths)?;

    // Checked against tauri 2.13: Manager::path() gives PathResolver, whose resource_dir() returns a Result.
    let resource_dir = app.path().resource_dir().ok();

    let settings = load_settings(&paths.settings_file);
    let policy_report = read_policy();
    let show_main = !settings.first_run_done;

    let state = new_state(paths, resource_dir, settings, policy_report);

    *lock(&state.dictionary) = load_dictionary(&state.paths.dictionary_file);
    let org_file = lock(&state.policy).policy.dictionary_file.clone();
    let (organisation_words, _problem) =
        load_organisation_words(org_file.as_deref().map(std::path::Path::new));
    *lock(&state.organisation_words) = organisation_words;
    *lock(&state.pairs) = load_pairs(&state.paths.pairs_file);
    *lock(&state.tidy_rules) = load_tidy_rules(&state.paths.tidy_rules_file);
    let mut index = read_index(&state.paths.index_file);
    // The state keeps the index newest first, ties broken by id.
    index.sort_by(|a, b| b.created_ms.cmp(&a.created_ms).then_with(|| a.id.cmp(&b.id)));
    *lock(&state.index) = index;

    let state: Arc<AppState> = Arc::new(state);
    app.manage(state.clone());
    let handle: AppHandle = app.handle().clone();
    *lock(&state.app_handle) = Some(handle.clone());

    // 2026-12-13: keystrokes run on the main thread on macOS (output/keys.rs).
    let runner_handle = handle.clone();
    crate::output::keys::set_main_runner(Box::new(move |job| runner_handle.run_on_main_thread(job).is_ok()));

    create_windows(&handle, show_main)?;
    build_tray(&handle)?;

    let hotkeys = in_force(&state).hotkeys;
    if let Err(message) = register_hotkeys(&handle, &hotkeys) {
        set_phase(&handle, Phase::NeedsAttention, Some(message));
    }

    recompute(&handle);
    start_background(handle.clone());

    let engine_state = Arc::clone(&state);
    let engine_handle = handle.clone();
    std::thread::spawn(move || {
        if let Err(message) = ensure_engine(&engine_state) {
            set_phase(&engine_handle, Phase::NeedsAttention, Some(message));
        }
    });

    #[cfg(target_os = "macos")]
    {
        let activation = if in_force(&state).always_in_dock {
            tauri::ActivationPolicy::Regular
        } else {
            tauri::ActivationPolicy::Accessory
        };
        // Checked against tauri 2.13: App::set_activation_policy(&mut self, policy) exists on macOS only and returns nothing.
        app.set_activation_policy(activation);
    }

    Ok(())
}
