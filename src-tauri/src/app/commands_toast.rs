// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/commands_toast.rs
//! The window's commands for the paste toast: read it, copy or discard its transcript, hide it and size its panel and fit its height.

use std::sync::Arc;

use tauri::{AppHandle, Manager};

use crate::app::commands_transcripts::{discard_transcript, get_transcript};
use crate::app::events::emit_toast_hide;
use crate::app::state::{lock, AppState};
use crate::app::windows::{fit_toast, hide_toast, size_toast};
use crate::output::clipboard::write_private_text;
use crate::output::decide::handover_text;
use crate::types::status::ToastData;

/// The toast now showing, if any, so the toast window can draw it when it opens.
#[tauri::command]
pub fn get_toast(app: AppHandle) -> Option<ToastData> {
    // Checked at compile, 2026-12-12 (builds against tauri 2.13 and its plugins): `Manager::state` returns a `State` that derefs to the managed `Arc<AppState>`.
    let state = app.state::<Arc<AppState>>();
    let toast = lock(&state.toast).clone();
    toast
}

/// Copies the toast's transcript as its hand-over text, marked for clipboard history tools to leave out.
#[tauri::command]
pub fn toast_copy(app: AppHandle, id: String) -> Result<(), String> {
    // CHOICE: the toast is not cleared here; the toast window hides itself after its "Copied" note.
    let transcript = get_transcript(app, id)?;
    write_private_text(&handover_text(&transcript))
}

/// Discards the toast's transcript, the same as Discard in the main window, with Undo for 5 seconds.
#[tauri::command]
pub fn toast_discard(app: AppHandle, id: String) -> Result<(), String> {
    discard_transcript(app, id)
}

/// Clears the stored toast, hides its window and tells the toast window to hide.
#[tauri::command]
pub fn toast_hide(app: AppHandle) -> Result<(), String> {
    // Checked at compile, 2026-12-12 (builds against tauri 2.13 and its plugins): `Manager::state` returns a `State` that derefs to the managed `Arc<AppState>`.
    let state = app.state::<Arc<AppState>>();
    *lock(&state.toast) = None;
    hide_toast(&app);
    emit_toast_hide(&app);
    Ok(())
}

/// Opens the toast into its full panel when open is true, or closes it back to the small card.
#[tauri::command]
pub fn toast_panel(app: AppHandle, open: bool) -> Result<(), String> {
    size_toast(&app, open);
    Ok(())
}

/// Makes the toast window as tall as its page's card, in logical pixels, so nothing is clipped and no scroll bar shows.
#[tauri::command]
pub fn toast_fit(app: AppHandle, height: f64) -> Result<(), String> {
    // CHOICE: the page measures, the core clamps (96 to 520 logical pixels) and keeps the corner; a bad number is ignored.
    fit_toast(&app, height);
    Ok(())
}
