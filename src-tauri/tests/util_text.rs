// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/util_text.rs
// Tests the text counting, comparison, edit distance and whole-word helpers.

use echo_voice_lib::util::text::{
    compare_form, compare_words, first_line, is_whole_word_at, lcs_len, letters_alike,
    levenshtein, word_count,
};

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

#[test]
fn word_count_splits_on_white_space() {
    assert_eq!(word_count("  one two\nthree "), 3);
    assert_eq!(word_count(""), 0);
}

#[test]
fn first_line_flattens_and_truncates() {
    assert_eq!(first_line("a\nb   c", 80), "a b c");
    assert_eq!(first_line("abcdefghij", 4), "abcd...");
}

#[test]
fn compare_form_lowercases_and_trims_punctuation() {
    assert_eq!(compare_form("\"Hello,"), "hello");
    assert_eq!(compare_form("don't"), "don't");
}

#[test]
fn compare_words_keeps_order_and_drops_punctuation() {
    assert_eq!(
        compare_words("The cat, the HAT."),
        strings(&["the", "cat", "the", "hat"])
    );
}

#[test]
fn lcs_len_counts_longest_common_subsequence() {
    let a = strings(&["a", "b", "c", "d"]);
    let b = strings(&["a", "c", "d", "e"]);
    assert_eq!(lcs_len(&a, &b), 3);
    assert_eq!(lcs_len(&a, &[]), 0);
}

#[test]
fn levenshtein_counts_character_edits() {
    assert_eq!(levenshtein("kitten", "sitting"), 3);
    assert_eq!(levenshtein("", "abc"), 3);
}

#[test]
fn letters_alike_compares_letters_and_digits() {
    assert_eq!(letters_alike("ridge lines", "Ridgelines"), 1.0);
    assert_eq!(letters_alike("", ""), 1.0);
    assert!(letters_alike("big", "large") < 0.5);
}

#[test]
fn is_whole_word_at_checks_boundaries() {
    assert!(is_whole_word_at("a cat sat", 2, 5));
    assert!(!is_whole_word_at("concat", 3, 6));
}
