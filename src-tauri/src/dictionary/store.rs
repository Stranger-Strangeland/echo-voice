// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/dictionary/store.rs

//! Reading and writing the dictionary file and the organisation word list.

use std::path::Path;

use crate::types::dictionary::{DictEntry, DictionaryFile, EntrySource};
use crate::dictionary::io_text::organisation_entries;
use crate::util::atomic::{read_text, write_atomic};
use serde_json;

/// The dictionary file, or the default when it is missing or cannot be read.
pub fn load_dictionary(path: &Path) -> DictionaryFile {
    // CHOICE: a missing file and a file that does not parse both give the default.
    let text = match read_text(path) {
        Ok(None) => return DictionaryFile::default(),
        Ok(Some(text)) => text,
        Err(_) => return DictionaryFile::default(),
    };
    match serde_json::from_str(&text) {
        Ok(file) => file,
        Err(_) => DictionaryFile::default(),
    }
}

/// Write the dictionary as pretty JSON, replacing the file atomically.
pub fn save_dictionary(path: &Path, file: &DictionaryFile) -> Result<(), String> {
    let bytes = serde_json::to_string_pretty(file).map_err(|error| {
        format!("The dictionary could not be written: {error}.")
    })?;
    write_atomic(path, bytes.as_bytes())
}

/// The organisation word list, and a problem sentence when it cannot be read.
pub fn load_organisation_words(path: Option<&Path>) -> (Vec<DictEntry>, Option<String>) {
    let Some(path) = path else {
        return (Vec::new(), None);
    };
    let text = match read_text(path) {
        Ok(None) => return (Vec::new(), None),
        Ok(Some(text)) => text,
        Err(error) => {
            return (Vec::new(), Some(format!("The organisation word list could not be read: {error}.")))
        }
    };
    let mut entries = organisation_entries(&text);
    for (index, entry) in entries.iter_mut().enumerate() {
        entry.id = format!("org-{}", index + 1);
        entry.source = EntrySource::Organisation;
        entry.uses = 0;
    }
    (entries, None)
}
