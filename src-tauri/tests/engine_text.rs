// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/engine_text.rs
// Tests the speech engine's silence list, piece joining, live tail and hint building.

use echo_voice_lib::engine::hint::{build_hint, language_for, PROMPT_MAX_CHARS, VOCABULARY_MAX};
use echo_voice_lib::engine::join::{is_silence_text, join_pieces, live_tail, SILENCE_TEXTS};
use echo_voice_lib::types::dictionary::{DictEntry, EntrySource};
use echo_voice_lib::types::models::HintKind;

/// Makes a dictionary entry for the tests. CHOICE: source `You` stands for the block's "User".
fn entry(id: &str, word: &str, uses: u32) -> DictEntry {
    DictEntry {
        id: id.to_string(),
        word: word.to_string(),
        heard_as: Vec::new(),
        source: EntrySource::You,
        uses,
        added_utc: "2026-12-11T09:30:15Z".to_string(),
    }
}

#[test]
fn silence_texts_are_the_eight_in_order() {
    assert_eq!(
        SILENCE_TEXTS,
        [
            "",
            "[BLANK_AUDIO]",
            "[ Silence ]",
            "(silence)",
            "[MUSIC]",
            "you",
            "Thank you.",
            "Thanks for watching!",
        ]
    );
}

#[test]
fn is_silence_text_trims_and_ignores_case() {
    assert!(is_silence_text(" [blank_audio] "));
    assert!(is_silence_text("Thank you."));
    assert!(!is_silence_text("Thank you very much."));
}

#[test]
fn join_pieces_drops_silence_and_joins_with_single_spaces() {
    let texts = vec![
        "Hello there".to_string(),
        "[BLANK_AUDIO]".to_string(),
        "  how are   you ".to_string(),
    ];
    assert_eq!(join_pieces(&texts), "Hello there how are you");
}

#[test]
fn join_pieces_writes_a_repeated_word_once() {
    // "the" ends the first piece and starts the second, so it is written once.
    let texts = vec!["We went to the".to_string(), "the shops".to_string()];
    assert_eq!(join_pieces(&texts), "We went to the shops");
}

#[test]
fn join_pieces_of_nothing_is_empty() {
    let texts: Vec<String> = Vec::new();
    assert_eq!(join_pieces(&texts), "");
}

#[test]
fn live_tail_starts_at_a_word_and_keeps_short_text_whole() {
    // The last nine characters of "one two three four" are "hree four", which starts
    // inside a word, so the tail starts at the next word.
    // CHOICE: "three four" is ten characters and so is over the nine-character limit; only "four" fits.
    let tail = live_tail("one two three four", 9);
    assert_eq!(tail, "four");
    assert!(tail.chars().count() <= 9);

    assert_eq!(live_tail("short text", 80), "short text");
}

#[test]
fn build_hint_prompt_names_the_words_and_stays_under_the_limit() {
    let entries = vec![
        entry("w-1", "Nev", 1),
        entry("w-2", "Colortron", 3),
        entry("w-3", "Wagga", 2),
    ];
    let hint = build_hint(&entries, HintKind::Prompt, None);

    // Most uses first, joined with ", ".
    assert_eq!(hint.prompt.as_deref(), Some("Colortron, Wagga, Nev"));
    assert!(hint.vocabulary.is_empty());

    // A long list is cut to the limit.
    let many: Vec<DictEntry> = (0..60)
        .map(|i| entry(&format!("w-{}", i + 1), &format!("long-word-number-{i:03}-xxxxxxxxxx"), 0))
        .collect();
    let long = build_hint(&many, HintKind::Prompt, None);
    let text = long.prompt.as_deref().unwrap_or("");
    assert!(!text.is_empty());
    assert!(text.chars().count() <= PROMPT_MAX_CHARS);
}

#[test]
fn build_hint_vocabulary_is_capped_at_one_hundred() {
    let many: Vec<DictEntry> = (0..150)
        .map(|i| entry(&format!("w-{}", i + 1), &format!("term{i:03}"), 0))
        .collect();
    let hint = build_hint(&many, HintKind::Vocabulary, None);
    assert_eq!(hint.vocabulary.len(), 100);
    assert_eq!(VOCABULARY_MAX, 100);
}

#[test]
fn language_for_only_asks_nordlyd_for_english() {
    assert_eq!(language_for("whisper-large-v3-turbo", Some("nb-en")), None);
    // Bokmål is left to the model: transcribe.cpp 0.6 has no code that asks Qwen3-ASR for it.
    assert_eq!(language_for("nordlyd-asr-qwen-1.7b", None), None);
    assert_eq!(language_for("nordlyd-asr-qwen-1.7b", Some("nb")), None);
    assert_eq!(language_for("nordlyd-asr-qwen-1.7b", Some("nb-en")), Some("en".to_string()));
}
