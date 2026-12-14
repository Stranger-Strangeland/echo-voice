// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/spelling.rs
// Tests Australian, British and model spelling, including case and kept words.

use echo_voice_lib::spelling::spell::{apply_spelling, match_case};
use echo_voice_lib::spelling::words::{australian_for, IZE_KEPT, US_TO_AU};
use echo_voice_lib::types::settings::Spelling;

#[test]
fn australian_changes_us_forms() {
    assert_eq!(
        apply_spelling("The color of the center", Spelling::Australian, &[]),
        "The colour of the centre"
    );
}

#[test]
fn case_is_kept() {
    assert_eq!(apply_spelling("COLOR", Spelling::Australian, &[]), "COLOUR");
    assert_eq!(apply_spelling("Color", Spelling::Australian, &[]), "Colour");
}

#[test]
fn ize_and_yze_become_ise_and_yse() {
    assert_eq!(apply_spelling("organize", Spelling::Australian, &[]), "organise");
    assert_eq!(apply_spelling("realized", Spelling::Australian, &[]), "realised");
    assert_eq!(apply_spelling("analyzing", Spelling::Australian, &[]), "analysing");
}

#[test]
fn a_kept_ize_word_is_not_changed() {
    let kept = IZE_KEPT[0];
    assert_eq!(apply_spelling(kept, Spelling::Australian, &[]), kept);
}

#[test]
fn british_changes_program_but_australian_does_not() {
    assert_eq!(apply_spelling("program", Spelling::British, &[]), "programme");
    assert_eq!(apply_spelling("program", Spelling::Australian, &[]), "program");
}

#[test]
fn as_model_makes_no_change() {
    let text = "The color of the center is organized";
    assert_eq!(apply_spelling(text, Spelling::AsModel, &[]), text);
}

#[test]
fn kept_dictionary_words_are_left_alone() {
    let keep = vec!["color".to_string()];
    assert_eq!(apply_spelling("color", Spelling::Australian, &keep), "color");
}

#[test]
fn match_case_follows_the_pattern() {
    assert_eq!(match_case("HELLO", "world"), "WORLD");
    assert_eq!(match_case("Hello", "world"), "World");
}

#[test]
fn spelling_table_has_every_row_and_looks_up_colour() {
    assert_eq!(US_TO_AU.len(), 80);
    assert_eq!(australian_for("color"), Some("colour".to_string()));
}
