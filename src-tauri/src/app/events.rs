// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/events.rs
//! Sends events from the Rust core to the app's windows, and records the phase.

use tauri::{AppHandle, Emitter, Manager};

use crate::app::state::{lock, status_of, AppState};
use crate::app::tray::set_tray_state;
use crate::types::models::DownloadProgress;
use crate::types::settings::Effective;
use crate::types::tidy::TidyRule;
use crate::types::status::{Notice, NoticeKind, Phase, PillUpdate, Status, ToastData};
use crate::types::transcript::TranscriptMeta;

/// The `ev-status` event, carrying a `Status`.
pub const EV_STATUS: &str = "ev-status";
/// The `ev-pill` event, carrying a `PillUpdate`.
pub const EV_PILL: &str = "ev-pill";
/// The `ev-toast` event, carrying a `ToastData`.
pub const EV_TOAST: &str = "ev-toast";
/// The `ev-toast-hide` event, with no payload.
pub const EV_TOAST_HIDE: &str = "ev-toast-hide";
/// The `ev-notice` event, carrying a `Notice`.
pub const EV_NOTICE: &str = "ev-notice";
/// The `ev-transcript` event, carrying a `TranscriptMeta`.
pub const EV_TRANSCRIPT: &str = "ev-transcript";
/// The `ev-download` event, carrying a `DownloadProgress`.
pub const EV_DOWNLOAD: &str = "ev-download";
/// The `ev-settings` event, carrying an `Effective`.
pub const EV_SETTINGS: &str = "ev-settings";
/// The `tidy-rules` event (named without the `ev-` prefix), carrying the whole list of `TidyRule`.
pub const EV_TIDY_RULES: &str = "tidy-rules";

/// The managed state as an `Arc`, as `startup.rs` manages it.
// CHOICE: the state is managed as `Arc<AppState>`; every emitter reaches it this way.
fn state_of(app: &AppHandle) -> Option<std::sync::Arc<AppState>> {
    app.try_state::<std::sync::Arc<AppState>>().map(|s| s.inner().clone())
}

/// Sends the current status to the main window.
pub fn emit_status(app: &AppHandle) {
    let Some(state) = state_of(app) else { return };
    let status: Status = status_of(&state);
    // CHOICE: emit errors are ignored, as the block says: an event with no window open is normal.
    let _ = app.emit(EV_STATUS, &status);
}

/// Sends a pill update to the pill window.
pub fn emit_pill(app: &AppHandle, update: &PillUpdate) {
    let _ = app.emit(EV_PILL, update);
}

/// Sends toast data to the toast window.
pub fn emit_toast(app: &AppHandle, data: &ToastData) {
    let _ = app.emit(EV_TOAST, data);
}

/// Tells the toast window to hide.
pub fn emit_toast_hide(app: &AppHandle) {
    let _ = app.emit(EV_TOAST_HIDE, ());
}

/// Sends a notice to the main window, with an undo id for a learned word.
pub fn emit_notice(app: &AppHandle, kind: NoticeKind, text: &str, undo_id: Option<String>) {
    let notice = Notice { kind, text: text.to_string(), undo_id };
    let _ = app.emit(EV_NOTICE, &notice);
}

/// Tells the main window a transcript was added.
pub fn emit_transcript(app: &AppHandle, meta: &TranscriptMeta) {
    let _ = app.emit(EV_TRANSCRIPT, meta);
}

/// Tells the main window a model download moved on.
pub fn emit_download(app: &AppHandle, progress: &DownloadProgress) {
    let _ = app.emit(EV_DOWNLOAD, progress);
}

/// Tells the main window the settings in force changed.
pub fn emit_settings(app: &AppHandle, effective: &Effective) {
    let _ = app.emit(EV_SETTINGS, effective);
}

/// Tells every window the tidy rules changed, with the whole list in the order they apply.
pub fn emit_tidy_rules(app: &AppHandle, rules: &[TidyRule]) {
    let _ = app.emit(EV_TIDY_RULES, rules);
}

/// Stores the phase and the attention sentence, updates the tray, and sends the status.
pub fn set_phase(app: &AppHandle, phase: Phase, attention: Option<String>) {
    let Some(state) = state_of(app) else { return };
    {
        let mut stored = lock(&state.phase);
        *stored = phase;
    }
    {
        let mut stored = lock(&state.attention);
        *stored = attention;
    }
    set_tray_state(app, phase);
    emit_status(app);
}
