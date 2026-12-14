// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/finish.rs
//! Turns the pieces of a finished recording into a saved transcript and hands it over.

use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::app::events::{emit_notice, emit_pill, emit_transcript, set_phase};
use crate::app::handover_flow::{hand_over, hand_over_as};
use crate::app::state::{in_force, lock, next_transcript_id, AppState};
use crate::app::windows::hide_pill;
use crate::dictionary::entries::{add_uses, merged_entries};
use crate::dictionary::replace::{apply_dictionary, words_present};
use crate::dictionary::store::save_dictionary;
use crate::engine::join::join_pieces;
use crate::models::catalogue::is_english;
use crate::spelling::spell::apply_spelling;
use crate::store::files::write_transcript;
use crate::store::index::{append_index, make_meta};
use crate::tidy::engine::apply_rules;
use crate::tidy::ops::{list_rules, record_hits};
use crate::types::settings::{PasteMethod, Spelling};
use crate::types::status::{NoticeKind, Phase, PillUpdate};
use crate::types::transcript::Transcript;
use crate::util::time::now_ms;

/// Sends a one-line note to the pill with no live text.
fn pill_note(app: &AppHandle, seconds: f32, note: &str) {
    let update = PillUpdate {
        live_text: String::new(),
        level: 0.0,
        seconds,
        note: Some(note.to_string()),
    };
    emit_pill(app, &update);
}

/// Hides the pill after a pause, on its own thread so the caller is not held up.
fn hide_pill_after(app: &AppHandle, millis: u64) {
    let handle = app.clone();
    // CHOICE: a short-lived thread for the delay, so the hide does not block the caller.
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(millis));
        hide_pill(&handle);
    });
}

/// Puts the app back to Ready and hides the pill after the given delay.
fn back_to_ready(app: &AppHandle, millis: u64) {
    set_phase(app, Phase::Ready, None);
    hide_pill_after(app, millis);
}

/// Finishes a recording: joins, tidies, saves, counts dictionary uses and hands the text over.
/// `type_out` is true when the "Type it out" key started the recording; the text is then typed, not pasted.
/// Returns `Ok(None)` when nothing was heard (the recording is not saved), and the saved transcript otherwise.
/// A recording that tidy emptied is saved, but is not handed over, and the pill says "Nothing heard".
pub fn finish_transcript(
    app: &AppHandle,
    texts: Vec<String>,
    seconds: f32,
    heard_speech: bool,
    model_id: &str,
    type_out: bool,
) -> Result<Option<Transcript>, String> {
    match run_steps(app, texts, seconds, heard_speech, model_id, type_out) {
        Ok(result) => Ok(result),
        Err(message) => {
            emit_notice(app, NoticeKind::Problem, &message, None);
            back_to_ready(app, 1000);
            Err(message)
        }
    }
}

/// Runs the finishing steps in order.
fn run_steps(
    app: &AppHandle,
    texts: Vec<String>,
    seconds: f32,
    heard_speech: bool,
    model_id: &str,
    type_out: bool,
) -> Result<Option<Transcript>, String> {
    // Checked at compile, 2026-12-12 (startup.rs manages it): the managed state is an `Arc<AppState>` put there by startup.
    let state: Arc<AppState> = app.state::<Arc<AppState>>().inner().clone();
    // 1. Join the pieces' texts.
    let joined = join_pieces(&texts);
    // 2. Nothing heard.
    if !heard_speech || joined.trim().is_empty() {
        pill_note(app, seconds, "Nothing heard");
        back_to_ready(app, 2000);
        return Ok(None);
    }
    let settings = in_force(&state);
    let entries = {
        let dictionary = lock(&state.dictionary);
        let organisation = lock(&state.organisation_words);
        merged_entries(&dictionary, &organisation)
    };
    // 3. The dictionary. CHECK: the second value is the ids of the entries used.
    let (mut text, mut used) = apply_dictionary(joined.trim(), &entries);
    // 4. Spelling, only for an English model, keeping the dictionary's words.
    if is_english(model_id) && settings.spelling != Spelling::AsModel {
        let keep: Vec<String> = entries.iter().map(|e| e.word.clone()).collect();
        text = apply_spelling(&text, settings.spelling, &keep);
    }
    // 5. The tidy rules, when on and allowed; then the dictionary again.
    let mut tidy_text: Option<String> = None;
    let allowed = lock(&state.effective).tidy_allowed;
    if settings.tidy_on && allowed {
        tidy_text = tidy(app, &state, &text);
    }
    if let Some(tidied) = tidy_text.take() {
        let (again, more) = apply_dictionary(&tidied, &entries);
        used.extend(more);
        tidy_text = Some(again);
    }
    // 6. Write, index, hold as the latest, announce.
    let created = now_ms();
    let id = next_transcript_id(&state, created);
    let meta = make_meta(&id, created, seconds, model_id, &text, tidy_text.as_deref());
    let transcript = Transcript { meta: meta.clone(), text, tidy_text };
    write_transcript(&state.paths.transcripts, &transcript)?;
    append_index(&state.paths.index_file, &meta)?;
    lock(&state.index).insert(0, meta.clone());
    *lock(&state.latest) = Some(transcript.clone());
    *lock(&state.done_count) += 1;
    state.done_signal.notify_all();
    emit_transcript(app, &meta);
    // 7. Count dictionary uses and save the dictionary.
    let shown = transcript.tidy_text.as_deref().unwrap_or(&transcript.text);
    // Checked at compile, 2026-12-12 (dictionary/replace.rs): `words_present` returns the ids of the entries whose word is in the text.
    used.extend(words_present(shown, &entries));
    let updated = {
        let mut dictionary = lock(&state.dictionary);
        let next = add_uses(&dictionary, &used);
        *dictionary = next.clone();
        next
    };
    if let Err(message) = save_dictionary(&state.paths.dictionary_file, &updated) {
        emit_notice(app, NoticeKind::Problem, &message, None);
    }
    // 8. Nothing left after tidy (only fillers were said): the same as a recording in which nothing was heard.
    // The transcript is kept in the history with what was said; nothing is pasted or typed.
    // 2026-12-14 (maintainer: no minimum for how much tidy may remove).
    if transcript.tidy_text.as_deref().is_some_and(|tidied| tidied.trim().is_empty()) {
        pill_note(app, seconds, "Nothing heard");
        back_to_ready(app, 2000);
        return Ok(Some(transcript));
    }
    // Hand over, then Ready and hide the pill after 1 s.
    // 2026-12-13 (maintainer): a recording started with the "Type it out" key is typed, whatever Settings says.
    if type_out {
        hand_over_as(app, &transcript, Some(PasteMethod::Type));
    } else {
        hand_over(app, &transcript);
    }
    back_to_ready(app, 1000);
    Ok(Some(transcript))
}

/// Applies the tidy rules to the text. Gives the tidied text when it differs from the original; it may be
/// empty (a recording of only fillers), and then the caller treats the recording as one in which nothing
/// was heard. The rules that changed the text have their hit counts added and saved.
fn tidy(app: &AppHandle, state: &AppState, text: &str) -> Option<String> {
    let result = apply_rules(text, &list_rules(state));
    if result.text == text {
        return None;
    }
    if let Err(message) = record_hits(state, &result.fired) {
        emit_notice(app, NoticeKind::Problem, &message, None);
    }
    // A result of only spaces or line breaks is empty too.
    if result.text.trim().is_empty() {
        return Some(String::new());
    }
    Some(result.text)
}
