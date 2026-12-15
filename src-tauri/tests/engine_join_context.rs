// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/engine_join_context.rs
// Tests the join rule for a pause that is not a sentence end, and the context handed to the engine for later pieces.

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use echo_voice_lib::engine::engine::{HintInput, SpeechEngine};
use echo_voice_lib::engine::join::{
    context_tail, continues_sentence, join_pieces, prompt_with_context, CONTEXT_MAX_CHARS, PROMPT_TOTAL_CHARS,
};
use echo_voice_lib::engine::worker::start_worker;

fn pieces(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_lower_case_continuation_drops_the_full_stop() {
    let texts = pieces(&["a lot of times I can't.", "remember because Whisper doesn't do that."]);
    assert_eq!(join_pieces(&texts), "a lot of times I can't remember because Whisper doesn't do that.");
}

#[test]
fn a_capital_keeps_the_full_stop() {
    let texts = pieces(&["That was it today.", "Kim said so."]);
    assert_eq!(join_pieces(&texts), "That was it today. Kim said so.");
}

#[test]
fn question_exclamation_and_ellipsis_are_kept() {
    assert_eq!(join_pieces(&pieces(&["Really?", "yes"])), "Really? yes");
    assert_eq!(join_pieces(&pieces(&["Stop!", "then go"])), "Stop! then go");
    assert_eq!(join_pieces(&pieces(&["Well\u{2026}", "maybe"])), "Well\u{2026} maybe");
    assert_eq!(join_pieces(&pieces(&["Well...", "maybe"])), "Well... maybe");
}

#[test]
fn abbreviations_initialisms_and_numbers_keep_the_full_stop() {
    assert_eq!(join_pieces(&pieces(&["Bring tea, coffee etc.", "and milk"])), "Bring tea, coffee etc. and milk");
    assert_eq!(join_pieces(&pieces(&["Ask Dr.", "smith"])), "Ask Dr. smith");
    assert_eq!(join_pieces(&pieces(&["Mr.", "jones"])), "Mr. jones");
    assert_eq!(join_pieces(&pieces(&["Use it, e.g.", "tomorrow"])), "Use it, e.g. tomorrow");
    assert_eq!(join_pieces(&pieces(&["Cats vs.", "dogs"])), "Cats vs. dogs");
    assert_eq!(join_pieces(&pieces(&["We came at 5 p.m.", "and left"])), "We came at 5 p.m. and left");
    assert_eq!(join_pieces(&pieces(&["Item 3.", "and more"])), "Item 3. and more");
}

#[test]
fn a_lone_i_is_left_for_sentence_case() {
    assert_eq!(join_pieces(&pieces(&["That is all.", "i think so"])), "That is all. i think so");
    assert_eq!(join_pieces(&pieces(&["That is all.", "i'm sure"])), "That is all. i'm sure");
    // A word that merely starts with i is a continuation.
    assert_eq!(join_pieces(&pieces(&["We went.", "into town"])), "We went into town");
}

#[test]
fn silence_pieces_between_are_skipped() {
    let texts = pieces(&["I can't.", "[BLANK_AUDIO]", "Thank you.", "remember it"]);
    assert_eq!(join_pieces(&texts), "I can't remember it");
}

#[test]
fn three_pieces_chain() {
    let texts = pieces(&["one thing.", "and another.", "then the last one."]);
    assert_eq!(join_pieces(&texts), "one thing and another then the last one.");
}

#[test]
fn continues_sentence_looks_only_at_the_two_words() {
    assert!(continues_sentence("can't.", "remember"));
    assert!(!continues_sentence("can't.", "Remember"));
    assert!(!continues_sentence("can't", "remember"));
    assert!(!continues_sentence("3.", "and"));
    assert!(!continues_sentence(".", "and"));
    assert!(!continues_sentence("done.", "4"));
}

#[test]
fn context_starts_on_a_word_and_loses_one_full_stop() {
    assert_eq!(context_tail("I can't.", 200), "I can't");
    assert_eq!(context_tail("Is it?", 200), "Is it?");
    assert_eq!(context_tail("Go now!", 200), "Go now!");
    assert_eq!(context_tail("Wait...", 200), "Wait...");
    assert_eq!(context_tail("Bring tea etc.", 200), "Bring tea etc.");
    // Only one full stop goes; an earlier sentence's stays.
    assert_eq!(context_tail("It ended. We left.", 200), "It ended. We left");

    // Cut to 9 of 18 characters: "hree four" would start inside a word, so it starts at the next one.
    let tail = context_tail("one two three four", 9);
    assert_eq!(tail, "four");
    assert!(tail.chars().count() <= 9);
}

#[test]
fn context_follows_the_hint_and_is_capped() {
    let long = "word ".repeat(100);
    let prompt = prompt_with_context(Some("Colortron, Wagga"), &long).unwrap();
    assert!(prompt.starts_with("Colortron, Wagga. word"));
    let context = &prompt["Colortron, Wagga. ".len()..];
    assert!(context.chars().count() <= CONTEXT_MAX_CHARS);
    assert!(context.chars().count() > CONTEXT_MAX_CHARS - 10);

    // No hint: the context alone. No context: the hint alone. Neither: nothing.
    assert_eq!(prompt_with_context(None, "I can't.").as_deref(), Some("I can't"));
    assert_eq!(prompt_with_context(Some("Nev"), "").as_deref(), Some("Nev"));
    assert_eq!(prompt_with_context(None, ""), None);
    assert_eq!(prompt_with_context(Some("  "), "  "), None);
}

#[test]
fn a_long_hint_shrinks_the_context_first_and_the_total_stays_within_the_limit() {
    // A 600-character hint (the dictionary limit) leaves about 58 characters for the context.
    let hint: String = (0..60).map(|i| format!("Word{i:03}xx")).collect::<Vec<_>>().join(", ");
    assert!(hint.chars().count() > 590);
    let hint = &hint[..hint.rfind(", ").map(|_| 600.min(hint.len())).unwrap_or(hint.len())];
    let earlier = "the quick brown fox jumps over the lazy dog and keeps on running";
    let prompt = prompt_with_context(Some(hint), earlier).unwrap();
    assert!(prompt.chars().count() <= PROMPT_TOTAL_CHARS);
    assert!(prompt.starts_with(hint.trim()));
    assert!(prompt.ends_with("running"));

    // With no room at all the hint stays whole and the context goes.
    let full = "a".repeat(PROMPT_TOTAL_CHARS - 5);
    assert_eq!(prompt_with_context(Some(&full), earlier).as_deref(), Some(full.as_str()));

    // A hint over the total is cut at a comma boundary, and no context is added.
    let huge = vec!["alpha"; 200].join(", ");
    let cut = prompt_with_context(Some(&huge), earlier).unwrap();
    assert!(cut.chars().count() <= PROMPT_TOTAL_CHARS);
    assert!(cut.ends_with("alpha"));
}

/// An engine that answers from a script and records each hint it was given.
struct Recording {
    script: Vec<&'static str>,
    seen: Arc<Mutex<Vec<HintInput>>>,
}

impl SpeechEngine for Recording {
    fn transcribe(&mut self, _pcm: &[f32], hint: &HintInput) -> Result<String, String> {
        let mut seen = self.seen.lock().unwrap();
        let text = self.script[seen.len()].to_string();
        seen.push(hint.clone());
        Ok(text)
    }
    fn streams(&self) -> bool {
        false
    }
    fn stream_start(&mut self, _hint: &HintInput) -> Result<(), String> {
        Ok(())
    }
    fn stream_feed(&mut self, _pcm: &[f32]) -> Result<String, String> {
        Ok(String::new())
    }
    fn stream_finish(&mut self) -> Result<String, String> {
        Ok(String::new())
    }
}

fn run_script(script: Vec<&'static str>, prompt: Option<&str>) -> Vec<HintInput> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let engine = Recording { script: script.clone(), seen: Arc::clone(&seen) };
    let hint = HintInput { prompt: prompt.map(str::to_string), vocabulary: vec!["V".to_string()], language: Some("P".to_string()) };
    let (events, _inbox) = channel();
    let worker = start_worker(Box::new(engine), hint, events);
    for index in 0..script.len() {
        worker.submit_piece(index as u32, vec![0.0; 16_000]);
    }
    let (texts, _engine) = worker.finish();
    assert_eq!(texts.len(), script.len());
    let recorded = seen.lock().unwrap().clone();
    recorded
}

#[test]
fn piece_two_gets_piece_one_as_context_after_the_hint() {
    let seen = run_script(vec!["a lot of times I can't.", "remember because Whisper doesn't do that."], Some("Whisper, Nev"));
    assert_eq!(seen.len(), 2);
    // The first piece has nothing before it: the hint as it was.
    assert_eq!(seen[0].prompt.as_deref(), Some("Whisper, Nev"));
    // The second: hint first, then piece one without its full stop.
    assert_eq!(seen[1].prompt.as_deref(), Some("Whisper, Nev. a lot of times I can't"));
    // The rest of the hint is untouched.
    assert_eq!(seen[1].vocabulary, vec!["V".to_string()]);
    assert_eq!(seen[1].language.as_deref(), Some("P"));
}

#[test]
fn context_grows_with_the_pieces_and_skips_silence_and_works_with_no_hint() {
    let seen = run_script(vec!["First part.", "[BLANK_AUDIO]", "second part.", "third"], None);
    assert_eq!(seen[0].prompt, None);
    // The first piece's text; the silence piece is not context.
    assert_eq!(seen[1].prompt.as_deref(), Some("First part"));
    assert_eq!(seen[2].prompt.as_deref(), Some("First part"));
    // The earlier pieces joined by the same rule as the final text: "First part second part".
    assert_eq!(seen[3].prompt.as_deref(), Some("First part second part"));
}
