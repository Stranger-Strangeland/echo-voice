// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/settings_flow.rs
//! Works out the settings in force after the organisation policy, saves the person's settings and watches for policy changes.

use crate::app::events::{emit_notice, emit_settings, emit_status};
use crate::app::state::{self, AppState};
use crate::app::tray::set_pause_tick;
use crate::dictionary::store::load_organisation_words;
use crate::hotkeys::parse::hotkey_problems;
use crate::hotkeys::register::register_hotkeys;
use crate::mcp::servers::apply_mcp;
use crate::models::install::installed_ids;
use crate::policy::reader::read_policy;
use crate::settings::effective::{apply_policy, keep_locked};
use crate::settings::limits::clamp_settings;
use crate::settings::store::save_settings;
use crate::store::sweeper::sweep;
use crate::types::settings::{Effective, Settings};
use crate::types::status::NoticeKind;
use std::path::Path;
use std::sync::atomic::{AtomicI8, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Manager};

// 2026-12-13 (maintainer's test on macOS 26: ticking a box showed a spinning wheel).
// Tauri runs a plain (synchronous) command on the main thread, so a settings save that registers
// shortcuts, writes files and starts or stops servers froze the window while it worked. The
// settings commands are now `async`, and `off_main` runs the save on a blocking worker thread.
//
// Checked in tauri-plugin-global-shortcut 2.4.1 (src/lib.rs, `run_main_thread!`): `register`,
// `unregister` and `unregister_all` hand the real work to the app's main thread themselves
// (`run_on_main_thread`) and wait for the answer, because macOS wants the hotkey manager there.
// So `register_hotkeys` may be called from any thread, and must not be wrapped in another hop.
// Checked in tauri-runtime-wry: `run_on_main_thread` on the main thread runs the task at once,
// so the same call from a plain command (main thread) did not deadlock either; it only froze.

/// Runs settings work on a blocking worker thread, so the window stays responsive while it saves.
pub async fn off_main<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    match tauri::async_runtime::spawn_blocking(work).await {
        Ok(result) => result,
        Err(_) => Err("The settings could not be saved. Try again.".to_string()),
    }
}

/// What start at login was last set to on this system: -1 not yet, 0 off, 1 on.
static AUTOSTART_APPLIED: AtomicI8 = AtomicI8::new(-1);

/// True when start at login must be written to the system: at start-up (nothing set yet), or when the wish changed.
pub fn autostart_needs_change(applied: i8, wanted: bool) -> bool {
    applied != i8::from(wanted)
}

/// Works out the settings in force from the person's settings and the policy, stores them, and tells the window and the tray.
pub fn recompute(app: &AppHandle) -> Effective {
    let state = app.state::<Arc<AppState>>();
    let effective = {
        // 2026-12-12: model_places takes the policy lock itself, so it is called before
        // that lock is held here (std's Mutex is not re-entrant; the app froze in setup).
        let places = state::model_places(&state);
        let settings = state::lock(&state.settings);
        let policy = state::lock(&state.policy);
        apply_policy(&settings, &policy.policy, &installed_ids(&places))
    };
    *state::lock(&state.effective) = effective.clone();
    if let Err(message) = apply_mcp(&state) {
        emit_notice(app, NoticeKind::Problem, &message, None);
    }
    apply_autostart(app, effective.settings.start_at_login);
    set_pause_tick(app, effective.settings.learning_paused);
    emit_settings(app, &effective);
    emit_status(app);
    effective
}

/// Saves the person's settings: keeps locked fields, holds values to their ranges, refuses clashing hotkeys, saves the file and applies the result.
pub fn save_person_settings(app: &AppHandle, new: Settings) -> Result<Effective, String> {
    let state = app.state::<Arc<AppState>>();
    let (kept, old_retention, old_keys) = {
        let settings = state::lock(&state.settings);
        let effective = state::lock(&state.effective);
        let kept = keep_locked(&settings, &new, &effective.locked);
        (kept, settings.retention_minutes, settings.hotkeys.clone())
    };
    let clamped = clamp_settings(&kept);
    let problems = hotkey_problems(&clamped.hotkeys);
    if let Some(first) = problems.first() {
        return Err(first.message.clone());
    }
    if clamped.hotkeys != old_keys {
        // Runs on whatever thread this is: the plugin goes to the main thread itself (see the note at the top).
        register_hotkeys(app, &clamped.hotkeys)?;
    }
    let paths = state.paths.clone();
    save_settings(&paths.settings_file, &clamped)?;
    *state::lock(&state.settings) = clamped.clone();
    let effective = recompute(app);
    // The window has already asked the person, so a shorter retention sweeps at once.
    if effective.settings.retention_minutes < old_retention {
        sweep_now(&state, effective.settings.retention_minutes);
        emit_status(app);
    }
    Ok(effective)
}

/// Reads the policy again; when it has changed, stores it, reloads the organisation words and recomputes. True when it changed.
pub fn reload_policy(app: &AppHandle) -> bool {
    let state = app.state::<Arc<AppState>>();
    let fresh = read_policy();
    let changed = {
        let policy = state::lock(&state.policy);
        *policy != fresh
    };
    if !changed {
        return false;
    }
    let dictionary_file = fresh.policy.dictionary_file.clone();
    *state::lock(&state.policy) = fresh;
    let (words, problem) = load_organisation_words(dictionary_file.as_deref().map(Path::new));
    *state::lock(&state.organisation_words) = words;
    if let Some(problem) = problem {
        emit_notice(app, NoticeKind::Problem, &problem, None);
    }
    recompute(app);
    true
}

// CHOICE: the autostart plugin's manager extension is used by its documented name.
// 2026-12-13: it touches the system's login items (a LaunchAgent on macOS), so it runs
// only at start-up and when the wish changes, not on every save.
fn apply_autostart(app: &AppHandle, on: bool) {
    use tauri_plugin_autostart::ManagerExt;
    if !autostart_needs_change(AUTOSTART_APPLIED.load(Ordering::SeqCst), on) {
        return;
    }
    let launch = app.autolaunch();
    let result = if on { launch.enable() } else { launch.disable() };
    if result.is_err() {
        // Checked at compile, 2026-12-12 (builds against tauri 2.13 and its plugins): the plugin's error type is not certain; a failure is only noted to the person.
        // A failed write is not remembered, so the next save tries again.
        emit_notice(app, NoticeKind::Problem, "Start at login could not be set. Try again in Settings.", None);
    } else {
        AUTOSTART_APPLIED.store(i8::from(on), Ordering::SeqCst);
    }
}

// CHOICE: the sweep here stores the new index and pairs and drops an expired latest, as the background sweep does.
fn sweep_now(state: &Arc<AppState>, retention_minutes: u32) {
    let now_ms = crate::util::time::now_ms();
    let result = {
        let index = state::lock(&state.index);
        let pairs = state::lock(&state.pairs);
        sweep(&state.paths, &index, &pairs, retention_minutes, now_ms)
    };
    if let Ok(result) = result {
        *state::lock(&state.index) = result.index;
        *state::lock(&state.pairs) = result.pairs;
        let limit_ms = now_ms - (retention_minutes as i64) * 60_000;
        let expired_latest = {
            let latest = state::lock(&state.latest);
            latest.as_ref().map(|t| t.meta.created_ms <= limit_ms).unwrap_or(false)
        };
        if expired_latest {
            *state::lock(&state.latest) = None;
        }
    }
}

// Checked at compile, 2026-12-12 (builds against tauri 2.13 and its plugins): `tauri_plugin_autostart::ManagerExt::autolaunch` and its `enable`/`disable` names follow the plugin's notes.
// Checked at compile, 2026-12-12: `sweep` returns `Result<SweepResult, String>`; the expired-latest drop here mirrors app/background.rs.
