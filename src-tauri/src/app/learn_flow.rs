// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/learn_flow.rs
//! Learns dictionary words from the person's corrections, in the window and after a paste into another app.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::app::events::emit_notice;
use crate::app::state::{in_force, lock, AppState};
use crate::dictionary::store::save_dictionary;
use crate::focus::kind::FocusProbe;
use crate::focus::probe::system_probe;
use crate::focus::watch::{start_watch as open_watch, watch_step, WatchStep};
use crate::learn::learner::{learn_from_edit, LearnResult};
use crate::learn::store::save_pairs;
use crate::types::dictionary::LearnedNote;
use crate::types::status::NoticeKind;
use crate::util::time::{iso_utc, now_ms};

/// The time after a paste before the field is first read, in milliseconds.
const FIRST_READ_MS: u64 = 300;
/// The time between later reads of the field, in milliseconds.
const EVERY_READ_MS: u64 = 500;

/// Whether learning from corrections is on for the person right now.
pub fn learning_allowed(state: &AppState) -> bool {
    let settings = in_force(state);
    settings.learning_on && !settings.learning_paused
}

/// Learns from one correction: `original` is what was handed over, `edited` is what the person made of it.
/// Returns the words learned, each with the id for Undo. Returns nothing when learning is not allowed.
pub fn learn_edit(app: &AppHandle, original: &str, edited: &str) -> Vec<LearnedNote> {
    let shared = app.state::<Arc<AppState>>();
    let state: &AppState = shared.inner();
    if !learning_allowed(state) {
        return Vec::new();
    }
    let learn_after = in_force(state).learn_after;
    // CHOICE: the dictionary and pairs are read, worked out and stored in turn, with no lock held
    // across the work, so a change made in between is not merged.
    let dictionary = lock(&state.dictionary).clone();
    let pairs = lock(&state.pairs).clone();
    let now = now_ms();
    let LearnResult {
        dictionary: new_dictionary,
        pairs: new_pairs,
        learned,
    } = learn_from_edit(
        &dictionary,
        &pairs,
        original,
        edited,
        learn_after,
        now,
        &iso_utc(now),
    );
    {
        *lock(&state.dictionary) = new_dictionary.clone();
        *lock(&state.pairs) = new_pairs.clone();
    }
    let dictionary_saved = save_dictionary(&state.paths.dictionary_file, &new_dictionary);
    let pairs_saved = save_pairs(&state.paths.pairs_file, &new_pairs);
    if let Err(message) = dictionary_saved.and(pairs_saved) {
        emit_notice(app, NoticeKind::Problem, &message, None);
    }
    for note in &learned {
        emit_notice(
            app,
            NoticeKind::Learned,
            &format!("Learned: {}", note.word),
            Some(note.entry_id.clone()),
        );
    }
    learned
}

/// After a paste into an editable field in another app, watches that field for a minute and learns from any edit.
pub fn start_watch(app: &AppHandle, pasted: String) {
    let shared = app.state::<Arc<AppState>>();
    let state: &AppState = shared.inner();
    if !(learning_allowed(state) && in_force(state).watch_other_apps) {
        return;
    }
    if state
        .watch_running
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    let handle = app.clone();
    let spawned = std::thread::Builder::new().spawn(move || {
        let edited = run_watch(&pasted);
        let shared = handle.state::<Arc<AppState>>();
        shared.watch_running.store(false, Ordering::SeqCst);
        if let Some(text) = edited {
            if text != pasted {
                learn_edit(&handle, &pasted, &text);
            }
        }
    });
    if spawned.is_err() {
        state.watch_running.store(false, Ordering::SeqCst);
    }
}

/// Reads the focused field's id and text, as the probe reports them now.
fn read_field(probe: &dyn FocusProbe) -> (Option<String>, Option<String>) {
    (probe.field_id(), probe.field_text())
}

/// Runs the watch window and returns the edited text when the window ends with one.
// CHOICE: the edited text comes from the watch step's `Done` value, which is the text between the
// pasted text's prefix and suffix in the last text read.
fn run_watch(pasted: &str) -> Option<String> {
    let probe = system_probe();
    std::thread::sleep(Duration::from_millis(FIRST_READ_MS));
    let (field_id, field_text) = read_field(&*probe);
    let first_id = field_id?;
    let first_text = field_text?;
    let mut watch = open_watch(&first_id, pasted, &first_text, now_ms())?;
    loop {
        std::thread::sleep(Duration::from_millis(EVERY_READ_MS));
        let (field_id, field_text) = read_field(&*probe);
        match watch_step(&watch, now_ms(), field_id.as_deref(), field_text.as_deref()) {
            WatchStep::Continue(next) => watch = next,
            WatchStep::Done(edited) => return edited,
        }
    }
}
