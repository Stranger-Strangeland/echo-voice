// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/dictionary/entries.rs
//! Dictionary entries: adding, updating, deleting, merging and counting uses.

use crate::types::dictionary::{DictEntry, DictionaryFile, EntrySource};
use crate::util::ids::next_entry_id;

/// Add a word to the dictionary, or add a heard-as to an existing entry with the same word.
pub fn add_word(
    file: &DictionaryFile,
    word: &str,
    heard: Option<&str>,
    source: EntrySource,
    now_utc: &str,
) -> Result<(DictionaryFile, DictEntry), String> {
    let trimmed = word.trim();
    if trimmed.is_empty() || trimmed.len() > 60 || trimmed.contains('\n') || trimmed.contains('\r') {
        return Err("Type a word of 1 to 60 characters.".to_string());
    }
    let mut entries = file.entries.clone();
    if let Some(pos) = entries.iter().position(|e| e.word == trimmed) {
        let entry = &mut entries[pos];
        if let Some(h) = heard {
            let h = h.trim().to_lowercase();
            if !h.is_empty() && !entry.heard_as.contains(&h) {
                entry.heard_as.push(h);
            }
        }
        let entry = entry.clone();
        return Ok((DictionaryFile { entries, ..file.clone() }, entry));
    }
    let id = next_entry_id("w", &file.entries.iter().map(|e| e.id.clone()).collect::<Vec<_>>());
    let heard_as = heard.map(|h| h.trim().to_lowercase()).filter(|h| !h.is_empty()).unwrap_or_default();
    let entry = DictEntry {
        id,
        word: trimmed.to_string(),
        heard_as: if heard_as.is_empty() { Vec::new() } else { vec![heard_as] },
        source,
        uses: 0,
        added_utc: now_utc.to_string(),
    };
    entries.push(entry.clone());
    Ok((DictionaryFile { entries, ..file.clone() }, entry))
}

/// Update an entry's word and heard-as texts.
pub fn update_entry(
    file: &DictionaryFile,
    id: &str,
    word: &str,
    heard_as: &[String],
) -> Result<(DictionaryFile, DictEntry), String> {
    let trimmed = word.trim();
    if trimmed.is_empty() || trimmed.len() > 60 || trimmed.contains('\n') || trimmed.contains('\r') {
        return Err("Type a word of 1 to 60 characters.".to_string());
    }
    if is_organisation_id(id) {
        return Err("This word is set by your organisation.".to_string());
    }
    let mut entries = file.entries.clone();
    let pos = entries.iter().position(|e| e.id == id).ok_or_else(|| "That word is no longer in the dictionary.".to_string())?;
    let mut heard = Vec::new();
    for h in heard_as {
        let h = h.trim().to_lowercase();
        if !h.is_empty() && !heard.contains(&h) {
            heard.push(h);
        }
    }
    let entry = DictEntry {
        id: id.to_string(),
        word: trimmed.to_string(),
        heard_as: heard,
        source: entries[pos].source,
        uses: entries[pos].uses,
        added_utc: entries[pos].added_utc.clone(),
    };
    entries[pos] = entry.clone();
    Ok((DictionaryFile { entries, ..file.clone() }, entry))
}

/// Delete an entry. A learned entry's heard-as texts become blocked keys.
pub fn delete_entry(file: &DictionaryFile, id: &str) -> Result<DictionaryFile, String> {
    if is_organisation_id(id) {
        return Err("This word is set by your organisation.".to_string());
    }
    let pos = file.entries.iter().position(|e| e.id == id).ok_or_else(|| "That word is no longer in the dictionary.".to_string())?;
    let entry = &file.entries[pos];
    let mut blocked = file.blocked.clone();
    for h in &entry.heard_as {
        let key = blocked_key(h, &entry.word);
        if !blocked.contains(&key) {
            blocked.push(key);
        }
    }
    let mut entries = file.entries.clone();
    entries.remove(pos);
    Ok(DictionaryFile { entries, blocked, ..file.clone() })
}

/// The blocked key for a heard-as and its word: "heard->word" in lower case.
pub fn blocked_key(heard: &str, word: &str) -> String {
    format!("{}->{}", heard.trim().to_lowercase(), word.trim().to_lowercase())
}

/// True when an id starts with "org-", meaning it belongs to the organisation list.
pub fn is_organisation_id(id: &str) -> bool {
    id.starts_with("org-")
}

/// Organisation entries first, then the file's, each group sorted by word (case ignored), ties by id.
pub fn merged_entries(file: &DictionaryFile, organisation: &[DictEntry]) -> Vec<DictEntry> {
    let mut org: Vec<DictEntry> = organisation.to_vec();
    let mut file_entries: Vec<DictEntry> = file.entries.clone();
    org.sort_by(|a, b| a.word.to_lowercase().cmp(&b.word.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
    file_entries.sort_by(|a, b| a.word.to_lowercase().cmp(&b.word.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
    let mut out = org;
    out.extend(file_entries);
    out
}

/// Add one use to each entry whose id is in used_ids. Unknown ids are skipped.
pub fn add_uses(file: &DictionaryFile, used_ids: &[String]) -> DictionaryFile {
    let mut entries = file.entries.clone();
    for entry in entries.iter_mut() {
        if used_ids.contains(&entry.id) {
            entry.uses += 1;
        }
    }
    DictionaryFile { entries, ..file.clone() }
}
