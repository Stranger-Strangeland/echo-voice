// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/dictionary/starter.rs
//! The optional Australian starter list, read from the resource file and parsed into word lines.

use crate::dictionary::io_text::parse_word_lines;

/// The starter list as written in `src-tauri/resources/starter-words.txt`, in the word-list text format.
pub const STARTER_TEXT: &str = include_str!("../../resources/starter-words.txt");

/// The starter list as (word, heard-as) lines, in file order, ready for `import_lines`.
pub fn starter_lines() -> Vec<(String, Option<String>)> {
    parse_word_lines(STARTER_TEXT)
}
