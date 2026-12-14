// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/commands_dictionary.rs
//! The window's commands for the dictionary: list, add, change, delete, undo, import, export and the starter list.

use tauri::{AppHandle, Manager};

use crate::types::dictionary::{DictEntry, DictionaryFile, EntrySource};
use crate::app::state::{lock, AppState};
use crate::dictionary::entries::{
    add_word as add_entry_word, blocked_key, delete_entry, is_organisation_id, merged_entries,
    update_entry,
};
use crate::dictionary::io_text::{export_text, import_lines, import_text, ImportFormat, ImportResult};
use crate::dictionary::starter::starter_lines;
use crate::dictionary::store::save_dictionary;
use crate::learn::learner::undo_learned as learner_undo_learned;
use crate::util::time::{iso_utc, now_ms};

/// The word the person may not change or remove.
const ORGANISATION_REFUSAL: &str = "This word is set by your organisation.";

/// The state of the running app.
fn state(app: &AppHandle) -> std::sync::Arc<AppState> {
    // 2026-12-12: startup manages an `Arc<AppState>`, and tauri 2.13's Manager::state
    // panics when asked for a type that is not managed; this asked for `AppState`, so every dictionary
    // command would have crashed the app.
    app.state::<std::sync::Arc<AppState>>().inner().clone()
}

/// A copy of the dictionary file held in the state.
fn dictionary_copy(state: &AppState) -> DictionaryFile {
    lock(&state.dictionary).clone()
}

/// Writes the dictionary back to the state and to `dictionary.json`.
fn store_dictionary(state: &AppState, file: &DictionaryFile) -> Result<(), String> {
    *lock(&state.dictionary) = file.clone();
    save_dictionary(&state.paths.dictionary_file, file)
}

/// Lists the dictionary's words: the person's, learned, starter and organisation entries.
#[tauri::command]
pub fn list_dictionary(app: AppHandle) -> Vec<DictEntry> {
    let state = state(&app);
    let file = dictionary_copy(&state);
    let organisation = lock(&state.organisation_words).clone();
    merged_entries(&file, &organisation)
}

/// Adds a word the person typed, with an optional heard-as text.
#[tauri::command]
pub fn add_word(app: AppHandle, word: String, heard: Option<String>) -> Result<DictEntry, String> {
    let state = state(&app);
    let file = dictionary_copy(&state);
    let now = iso_utc(now_ms());
    let (file, entry) = add_entry_word(&file, &word, heard.as_deref(), EntrySource::You, &now)?;
    store_dictionary(&state, &file)?;
    Ok(entry)
}

/// Changes a word's spelling and its heard-as texts; refused for an organisation entry.
#[tauri::command]
pub fn update_word(
    app: AppHandle,
    id: String,
    word: String,
    heard_as: Vec<String>,
) -> Result<DictEntry, String> {
    let state = state(&app);
    let file = dictionary_copy(&state);
    if is_organisation_id(&id) {
        return Err(ORGANISATION_REFUSAL.to_string());
    }
    let (file, entry) = update_entry(&file, &id, &word, &heard_as)?;
    store_dictionary(&state, &file)?;
    Ok(entry)
}

/// Deletes a word; refused for an organisation entry, and a learned entry's pairs are blocked.
#[tauri::command]
pub fn delete_word(app: AppHandle, id: String) -> Result<(), String> {
    let state = state(&app);
    let mut file = dictionary_copy(&state);
    if is_organisation_id(&id) {
        return Err(ORGANISATION_REFUSAL.to_string());
    }
    // CHOICE: the blocked keys are added here, before the entry goes, so the pair is never learned again.
    let learned = file
        .entries
        .iter()
        .find(|entry| entry.id == id)
        .map(|entry| (entry.source == EntrySource::Learned, entry.word.clone(), entry.heard_as.clone()));
    if let Some((true, word, heard_as)) = learned {
        for heard in heard_as {
            let key = blocked_key(&heard, &word);
            if !file.blocked.contains(&key) {
                file.blocked.push(key);
            }
        }
    }
    let file = delete_entry(&file, &id)?;
    store_dictionary(&state, &file)?;
    Ok(())
}

/// Undoes a word that was learned from corrections, deleting it and blocking its pairs.
#[tauri::command]
pub fn undo_learned(app: AppHandle, id: String) -> Result<(), String> {
    let state = state(&app);
    let file = dictionary_copy(&state);
    let file = learner_undo_learned(&file, &id)?;
    store_dictionary(&state, &file)?;
    Ok(())
}

/// Imports words from a .txt, .md or .csv file's text, as the person's own entries, and answers with how many
/// were added and how many lines were skipped. `format` is "txt", "md" or "csv", or a file name or extension
/// ("words.csv", ".md"); left out or not understood, it is txt, as before.
#[tauri::command]
pub fn import_dictionary(app: AppHandle, text: String, format: Option<String>) -> Result<ImportResult, String> {
    let state = state(&app);
    let file = dictionary_copy(&state);
    let now = iso_utc(now_ms());
    let (file, result) = import_text(&file, &text, ImportFormat::from_name(format.as_deref()), EntrySource::You, &now);
    store_dictionary(&state, &file)?;
    Ok(result)
}

/// Exports the person's, learned and starter entries in the word-list text format, sorted by word.
#[tauri::command]
pub fn export_dictionary(app: AppHandle) -> String {
    let state = state(&app);
    let file = dictionary_copy(&state);
    let organisation = lock(&state.organisation_words).clone();
    let mut entries: Vec<DictEntry> = merged_entries(&file, &organisation)
        .into_iter()
        .filter(|entry| !is_organisation_id(&entry.id))
        .collect();
    entries.sort_by(|a, b| a.word.to_lowercase().cmp(&b.word.to_lowercase()).then(a.word.cmp(&b.word)));
    export_text(&entries)
}

/// Empties the person's dictionary: their own, learned and starter words go; the organisation's words stay
/// (they are not in this file), and so do the blocked pairs, so an undone word is not learned again.
/// The file as it was is copied beside it first, as `dictionary.json.before-reset`. Answers with how many went.
// 2026-12-14 (maintainer): "a Reset List option that pops an 'Are you sure?' confirmation".
#[tauri::command]
pub fn reset_dictionary(app: AppHandle) -> Result<u32, String> {
    let state = state(&app);
    let file = dictionary_copy(&state);
    let path = &state.paths.dictionary_file;
    if path.exists() {
        let mut backup = path.as_os_str().to_owned();
        backup.push(".before-reset");
        std::fs::copy(path, std::path::PathBuf::from(backup))
            .map_err(|e| format!("The dictionary could not be copied before the reset, so nothing was removed: {e}"))?;
    }
    let removed = u32::try_from(file.entries.len()).unwrap_or(u32::MAX);
    let mut emptied = file.clone();
    emptied.entries.clear();
    store_dictionary(&state, &emptied)?;
    Ok(removed)
}

/// Adds the starter word list that comes with Echo Voice, as Starter entries, and answers with how many were added.
#[tauri::command]
pub fn add_starter_list(app: AppHandle) -> Result<u32, String> {
    let state = state(&app);
    let file = dictionary_copy(&state);
    let lines = starter_lines();
    let now = iso_utc(now_ms());
    let (file, added) = import_lines(&file, &lines, EntrySource::Starter, &now);
    store_dictionary(&state, &file)?;
    Ok(added)
}
