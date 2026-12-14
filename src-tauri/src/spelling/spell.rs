// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/spelling/spell.rs
//! Turns the model's US spellings into Australian or British ones, word by word, keeping each word's case pattern.

use crate::spelling::words::{australian_for, IZE_KEPT};
use crate::types::settings::Spelling;

/// Endings of "program" that become "programme" endings in the British mode.
// CHOICE: the design says "program" with its endings without listing them.
const PROGRAM_ENDINGS: [&str; 8] = ["", "s", "ed", "ing", "er", "ers", "me", "mes"];

/// Writes `word` with the case pattern of `pattern`: all capitals, first capital, or as `word`.
#[allow(non_snake_case)]
pub fn match_case(pattern: &str, word: &str) -> String {
    let letters: Vec<char> = pattern.chars().filter(|c| c.is_alphabetic()).collect();
    if !letters.is_empty() && letters.iter().all(|c| c.is_uppercase()) {
        return word.to_uppercase();
    }
    let mut chars = pattern.chars();
    if let Some(first) = chars.next() {
        if first.is_uppercase() {
            let mut out: String = word.chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default();
            out.push_str(&word.chars().skip(1).collect::<String>());
            return out;
        }
    }
    word.to_string()
}

/// The Australian form of a word ending in "ize", "yze" and their friends, unless it is a kept word.
fn z_to_s(lower_word: &str) -> Option<String> {
    if IZE_KEPT.contains(&lower_word) {
        return None;
    }
    for ending in ["izations", "ization", "izing", "ized", "izes", "ize", "yzing", "yzed", "yzes", "yze"] {
        if let Some(stem) = lower_word.strip_suffix(ending) {
            if stem.is_empty() {
                continue;
            }
            let swapped = ending.replacen('z', "s", 1);
            return Some(format!("{}{}", stem, swapped));
        }
    }
    None
}

/// The British form of a word: the Australian form, else "program" and its endings as "programme".
fn british_for(lower_word: &str) -> Option<String> {
    if let Some(au) = australian_for(lower_word) {
        return Some(au);
    }
    for ending in PROGRAM_ENDINGS {
        if let Some(stem) = lower_word.strip_suffix(ending) {
            if stem == "program" {
                return Some(format!("programme{}", ending));
            }
        }
    }
    None
}

/// One word of the text: a run of letters and apostrophes.
fn is_word_char(c: char) -> bool {
    c.is_alphabetic() || c == '\''
}

/// Applies the spelling mode to each word of the text, leaving the words in `keep` (case ignored) alone.
pub fn apply_spelling(text: &str, mode: Spelling, keep: &[String]) -> String {
    if mode == Spelling::AsModel {
        return text.to_string();
    }
    let keep_lower: Vec<String> = keep.iter().map(|w| w.to_lowercase()).collect();
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    for c in text.chars() {
        if is_word_char(c) {
            word.push(c);
        } else {
            if !word.is_empty() {
                out.push_str(&spell_word(&word, mode, &keep_lower));
                word.clear();
            }
            out.push(c);
        }
    }
    if !word.is_empty() {
        out.push_str(&spell_word(&word, mode, &keep_lower));
    }
    out
}

/// The spelling of one word, or the word itself when there is nothing to change.
fn spell_word(word: &str, mode: Spelling, keep_lower: &[String]) -> String {
    let lower = word.to_lowercase();
    if keep_lower.iter().any(|k| *k == lower) {
        return word.to_string();
    }
    let replacement = match mode {
        Spelling::Australian => australian_for(&lower).or_else(|| z_to_s(&lower)),
        Spelling::British => british_for(&lower).or_else(|| z_to_s(&lower)),
        Spelling::AsModel => None,
    };
    match replacement {
        Some(au) => match_case(word, &au),
        None => word.to_string(),
    }
}
