// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/learn/alike.rs
//! The alike test: whether a correction pair is a mishearing rather than a rewrite.

use crate::learn::soundkey::sound_key;
use crate::util::text::{compare_form, letters_alike};

/// The most words a side of a pair may have for the alike test.
pub const MAX_WORDS: usize = 3;

/// The least value of `letters_alike` that counts as letters being alike.
pub const LETTERS_ALIKE_MIN: f32 = 0.5;

/// The sound-key test: the two sides' sound keys share their first two characters,
/// or are equal when either is shorter than two characters, or their letters are alike.
pub fn sounds_alike(a: &str, b: &str) -> bool {
    let key_a = sound_key(a);
    let key_b = sound_key(b);
    let short = key_a.chars().count() < 2 || key_b.chars().count() < 2;
    if short {
        if key_a == key_b {
            return true;
        }
    } else {
        let head_a: String = key_a.chars().take(2).collect();
        let head_b: String = key_b.chars().take(2).collect();
        if head_a == head_b {
            return true;
        }
    }
    letters_alike(a, b) >= LETTERS_ALIKE_MIN
}

/// A pair is a mishearing, not a rewrite, when each side has 1 to 3 words,
/// the sides differ in more than case and punctuation, and `sounds_alike` accepts them.
pub fn is_mishearing(heard: &str, word: &str) -> bool {
    let heard_words = heard.split_whitespace().count();
    let word_words = word.split_whitespace().count();
    if heard_words == 0 || heard_words > MAX_WORDS || word_words == 0 || word_words > MAX_WORDS {
        return false;
    }
    // CHOICE: the compared form (lower case, leading and trailing punctuation removed)
    // is the test for "differ in more than case and punctuation".
    if compare_form(heard) == compare_form(word) {
        return false;
    }
    sounds_alike(heard, word)
}
