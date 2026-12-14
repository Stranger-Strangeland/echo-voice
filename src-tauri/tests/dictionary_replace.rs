// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/dictionary_replace.rs
// This file tests how the dictionary replaces misheard words and fixes word forms.

use echo_voice_lib::dictionary::replace::{apply_dictionary, fix_word_forms, replace_heard, words_present};
use echo_voice_lib::types::dictionary::{DictEntry, EntrySource};

// CHOICE: a small helper keeps each test short; the added date is a fixed text.
fn entry(id: &str, word: &str, heard: &[&str]) -> DictEntry {
    DictEntry {
        id: id.to_string(),
        word: word.to_string(),
        heard_as: heard.iter().map(|h| h.to_string()).collect(),
        source: EntrySource::You,
        uses: 0,
        added_utc: "2026-12-11T09:30:15Z".to_string(),
    }
}

#[test]
fn heard_as_is_replaced_and_the_id_is_returned() {
    let entries = vec![entry("w-1", "Colortron", &["color tron"])];
    let (text, ids) = replace_heard("the color tron app", &entries);
    assert_eq!(text, "the Colortron app");
    assert_eq!(ids, vec!["w-1".to_string()]);
}

#[test]
fn case_is_ignored_and_white_space_runs_match() {
    let entries = vec![entry("w-1", "Colortron", &["color tron"])];
    let (text, _) = replace_heard("The COLOR   TRON app", &entries);
    assert_eq!(text, "The Colortron app");
}

#[test]
fn only_whole_words_are_replaced() {
    let entries = vec![entry("w-1", "Feline", &["cat"])];
    let (text, ids) = replace_heard("concatenate", &entries);
    assert_eq!(text, "concatenate");
    assert!(ids.is_empty());
}

#[test]
fn the_longest_heard_as_goes_first() {
    let entries = vec![
        entry("w-1", "NSW", &["new south"]),
        entry("w-2", "New South Wales", &["new south wales"]),
    ];
    let (text, _) = replace_heard("in new south wales", &entries);
    assert_eq!(text, "in New South Wales");
}

#[test]
fn word_forms_are_written_as_the_word() {
    let entries = vec![entry("w-1", "Walkie-Talkie", &[])];
    for heard in ["walkie talkie", "Walkie talkie", "walkietalkie"] {
        let (text, ids) = fix_word_forms(heard, &entries);
        assert_eq!(text, "Walkie-Talkie", "form: {heard}");
        assert_eq!(ids, vec!["w-1".to_string()], "form: {heard}");
    }
}

#[test]
fn apply_dictionary_returns_each_id_once_sorted() {
    // The entry w-2 comes first in the list and both entries are used twice.
    let entries = vec![
        entry("w-2", "Colortron", &["color tron"]),
        entry("w-1", "Wagga", &["wogga"]),
    ];
    let (text, ids) = apply_dictionary("wogga and color tron and wogga and color tron", &entries);
    assert_eq!(text, "Wagga and Colortron and Wagga and Colortron");
    assert_eq!(ids, vec!["w-1".to_string(), "w-2".to_string()]);
}

#[test]
fn words_present_names_whole_words_only() {
    let entries = vec![entry("w-1", "Nev", &[])];
    assert_eq!(words_present("We use Nev daily", &entries), vec!["w-1".to_string()]);
    assert!(words_present("We use Nevins daily", &entries).is_empty());
}
