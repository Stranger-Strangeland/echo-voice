// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/learn/store.rs
//! Reading and writing `pairs.json`, the file of correction pairs waiting to be learned.

use crate::types::dictionary::PairsFile;
use crate::util::atomic::{read_text, write_atomic};
use std::path::Path;

/// Reads `pairs.json`; the default (empty) file when it is missing or not readable.
pub fn load_pairs(path: &Path) -> PairsFile {
    match read_text(path) {
        Ok(Some(text)) => match serde_json::from_str::<PairsFile>(&text) {
            Ok(file) => file,
            Err(_) => PairsFile::default(),
        },
        _ => PairsFile::default(),
    }
}

/// Writes `pairs.json` as pretty JSON through `write_atomic`.
pub fn save_pairs(path: &Path, file: &PairsFile) -> Result<(), String> {
    // CHOICE: pretty JSON, two spaces, to match the other data files.
    let bytes = serde_json::to_vec_pretty(file)
        .map_err(|e| format!("The correction pairs could not be written: {e}."))?;
    write_atomic(path, &bytes)
}
