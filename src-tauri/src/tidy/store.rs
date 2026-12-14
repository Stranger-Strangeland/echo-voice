// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/tidy/store.rs
//! Reading and writing the tidy rules file `tidy-rules.json`.

use std::path::Path;

use crate::tidy::builtin::{builtin_rules, upgrade_layout_phrases, upgrade_repeat_exceptions, with_missing_builtins};
use crate::types::tidy::{TidyFile, TidyRule};
use crate::util::atomic::{read_text, write_atomic};

/// The version written to the file. Version 1 held four starting rules; version 2 (2026-12-14) has the layout
/// rules and the longer list of words that may repeat; version 3 (2026-12-14) has "point number" and "dot point"
/// in the numbered and bullet rules and the spoken-punctuation rule. An older file is upgraded once when it is
/// loaded.
pub const TIDY_FILE_VERSION: u32 = 3;

/// The rules in the file, with any missing starting rule added in its place (layout rules before Spacing),
/// a version 1 file's repeated-words list upgraded if it is still the old default, and a file older than
/// version 3 given the new bullet and numbered phrases when it still holds the old ones. A missing file gives
/// the starting rules. A file that cannot be read as rules is put aside as `tidy-rules.json.bad` (so the
/// person's rules are not lost when the next save writes a new file) and the starting rules are used.
pub fn load_tidy_rules(path: &Path) -> Vec<TidyRule> {
    let text = match read_text(path) {
        Ok(Some(text)) => text,
        Ok(None) | Err(_) => return builtin_rules(),
    };
    match serde_json::from_str::<TidyFile>(&text) {
        Ok(file) => {
            let mut rules = file.rules;
            if file.version < 2 {
                upgrade_repeat_exceptions(&mut rules);
            }
            if file.version < 3 {
                upgrade_layout_phrases(&mut rules);
            }
            with_missing_builtins(rules)
        }
        Err(_) => {
            let mut aside = path.as_os_str().to_os_string();
            aside.push(".bad");
            // CHOICE: a failure to set the file aside is ignored; the starting rules are used either way.
            let _ = std::fs::rename(path, aside);
            builtin_rules()
        }
    }
}

/// Writes the rules as pretty JSON, replacing the file atomically.
pub fn save_tidy_rules(path: &Path, rules: &[TidyRule]) -> Result<(), String> {
    let file = TidyFile { version: TIDY_FILE_VERSION, rules: rules.to_vec() };
    let bytes = serde_json::to_string_pretty(&file)
        .map_err(|error| format!("The tidy rules could not be written: {error}."))?;
    write_atomic(path, bytes.as_bytes())
}
