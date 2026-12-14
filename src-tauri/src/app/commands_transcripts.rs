// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/commands_transcripts.rs
//! The Tauri commands the windows call for status, the transcript list, copying, discarding, editing and listening.

use std::sync::Arc;

use tauri::{AppHandle, Manager};

use crate::app::events::{emit_status, emit_toast_hide};
use crate::app::handover_flow::paste_latest;
use crate::app::learn_flow::learn_edit;
use crate::app::recorder::{cancel_recording, toggle};
use crate::app::state::{lock, AppState, status_of};
use crate::app::windows::hide_toast;
use crate::output::clipboard::write_private_text;
use crate::output::decide::handover_text;
use crate::store::files::{delete_all_files, delete_transcript_files, read_transcript, search_transcripts, write_transcript};
use crate::store::index::{append_index, rewrite_index};
use crate::types::dictionary::LearnedNote;
use crate::types::status::Status;
use crate::types::transcript::{Transcript, TranscriptMeta};
use crate::util::time::now_ms;

fn state_of(app: &AppHandle) -> Arc<AppState> {
    app.state::<Arc<AppState>>().inner().clone()
}

/// Reports the current phase, model, retention and how many transcripts are held.
#[tauri::command]
pub fn get_status(app: AppHandle) -> Status {
    status_of(&state_of(&app))
}

/// Lists the transcripts still held, newest first, or the search results for a query.
#[tauri::command]
pub fn list_transcripts(app: AppHandle, query: Option<String>) -> Vec<TranscriptMeta> {
    let state = state_of(&app);
    let metas = lock(&state.index).clone();
    let asked = match query {
        Some(text) => text.trim().to_string(),
        None => String::new(),
    };
    if asked.is_empty() {
        return metas;
    }
    // CHOICE: an empty query after trimming is treated as no query.
    search_transcripts(&state.paths.transcripts, &metas, &asked)
}

fn find_meta(state: &AppState, id: &str) -> Result<TranscriptMeta, String> {
    lock(&state.index)
        .iter()
        .find(|meta| meta.id == id)
        .cloned()
        .ok_or_else(|| "Transcript not found. It may have been deleted.".to_string())
}

/// Reads one transcript in full by its id.
#[tauri::command]
pub fn get_transcript(app: AppHandle, id: String) -> Result<Transcript, String> {
    let state = state_of(&app);
    let meta = find_meta(&state, &id)?;
    read_transcript(&state.paths.transcripts, &meta)
}

/// Copies one transcript to the private clipboard: the tidied text when asked for and there is one.
#[tauri::command]
pub fn copy_transcript(app: AppHandle, id: String, tidy: bool) -> Result<(), String> {
    let state = state_of(&app);
    let meta = find_meta(&state, &id)?;
    let transcript = read_transcript(&state.paths.transcripts, &meta)?;
    let text = if tidy { handover_text(&transcript) } else { transcript.text };
    write_private_text(&text)
}

/// Copies text the window already has straight to the private clipboard.
#[tauri::command]
pub fn copy_text(app: AppHandle, text: String) -> Result<(), String> {
    write_private_text(&text)
}

/// Deletes one transcript at once, keeps it in memory for five seconds so Undo can write it back.
#[tauri::command]
pub fn discard_transcript(app: AppHandle, id: String) -> Result<(), String> {
    let state = state_of(&app);
    let meta = find_meta(&state, &id)?;
    let transcript = read_transcript(&state.paths.transcripts, &meta)?;
    delete_transcript_files(&state.paths.transcripts, &id)?;
    {
        let mut index = lock(&state.index);
        index.retain(|meta| meta.id != id);
        rewrite_index(&state.paths.index_file, &index)?;
    }
    {
        let mut latest = lock(&state.latest);
        if latest.as_ref().map(|held| held.meta.id == id).unwrap_or(false) {
            *latest = None;
        }
    }
    {
        let mut discarded = lock(&state.discarded);
        *discarded = Some((transcript, now_ms()));
    }
    {
        let mut toast = lock(&state.toast);
        let shows_it = toast.as_ref().map(|data| data.transcript_id == id).unwrap_or(false);
        if shows_it {
            *toast = None;
        }
        if shows_it {
            drop(toast);
            hide_toast(&app);
            emit_toast_hide(&app);
        }
    }
    emit_status(&app);
    Ok(())
}

/// Writes a discarded transcript back within five seconds of the discard.
#[tauri::command]
pub fn undo_discard(app: AppHandle, id: String) -> Result<(), String> {
    let state = state_of(&app);
    let held = {
        let mut discarded = lock(&state.discarded);
        match discarded.take() {
            Some((transcript, at_ms)) if transcript.meta.id == id && now_ms() - at_ms <= 5_000 => Some(transcript),
            other => {
                *discarded = other;
                None
            }
        }
    };
    let transcript = match held {
        Some(transcript) => transcript,
        None => return Err("Too late to undo.".to_string()),
    };
    write_transcript(&state.paths.transcripts, &transcript)?;
    append_index(&state.paths.index_file, &transcript.meta)?;
    {
        let mut index = lock(&state.index);
        index.push(transcript.meta.clone());
        index.sort_by(|a, b| b.created_ms.cmp(&a.created_ms).then(b.id.cmp(&a.id)));
    }
    *lock(&state.latest) = Some(transcript);
    emit_status(&app);
    Ok(())
}

/// Records the person's edit of a transcript and learns from it against the original text.
#[tauri::command]
pub fn edit_transcript(app: AppHandle, id: String, edited: String) -> Result<Vec<LearnedNote>, String> {
    let state = state_of(&app);
    let meta = find_meta(&state, &id)?;
    let transcript = read_transcript(&state.paths.transcripts, &meta)?;
    Ok(learn_edit(&app, &transcript.text, &edited))
}

/// Starts or stops listening, as the person's hotkey, tray item or button does.
#[tauri::command]
pub fn toggle_listening(app: AppHandle) -> Result<(), String> {
    toggle(&app);
    Ok(())
}

/// Cancels the recording under way and drops everything it held.
#[tauri::command]
pub fn cancel_listening(app: AppHandle) -> Result<(), String> {
    cancel_recording(&app);
    Ok(())
}

/// Pastes the latest transcript held, with no focus check.
#[tauri::command]
pub fn paste_last(app: AppHandle) -> Result<(), String> {
    paste_latest(&app)
}

/// Deletes every transcript file, empties the index and drops the latest held; returns how many were deleted.
#[tauri::command]
pub fn delete_all_transcripts(app: AppHandle) -> Result<u32, String> {
    let state = state_of(&app);
    let deleted = delete_all_files(&state.paths.transcripts)?;
    rewrite_index(&state.paths.index_file, &[])?;
    *lock(&state.index) = Vec::new();
    *lock(&state.latest) = None;
    emit_status(&app);
    Ok(deleted)
}
