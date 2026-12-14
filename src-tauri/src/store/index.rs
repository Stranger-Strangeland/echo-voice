// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/store/index.rs
//! The transcript index file `index.jsonl`: reading it, adding a line, rewriting it, and making a new entry.

use crate::types::transcript::TranscriptMeta;
use crate::util::atomic::{append_line, read_text, write_atomic};
use crate::util::text::{first_line, word_count};
use crate::util::time::iso_utc;

/// Reads `index.jsonl` and returns its entries newest first.
///
/// A line that is not a `TranscriptMeta` is skipped. A missing or unreadable
/// file gives an empty list, so a broken index never stops the app.
pub fn read_index(path: &std::path::Path) -> Vec<TranscriptMeta> {
    let text = match read_text(path) {
        Ok(Some(text)) => text,
        _ => return Vec::new(),
    };
    let mut metas: Vec<TranscriptMeta> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        // CHOICE: a line that is not a TranscriptMeta is skipped silently.
        if let Ok(meta) = serde_json::from_str::<TranscriptMeta>(line) {
            metas.push(meta);
        }
    }
    sort_newest_first(&mut metas);
    metas
}

/// Appends one entry as one line at the end of `index.jsonl`.
pub fn append_index(path: &std::path::Path, meta: &TranscriptMeta) -> Result<(), String> {
    let line = serde_json::to_string(meta)
        .map_err(|_| "The transcript's details could not be written. Try again.".to_string())?;
    append_line(path, &line)
}

/// Rewrites `index.jsonl` with the entries given, oldest first in the file, through `write_atomic`.
pub fn rewrite_index(path: &std::path::Path, metas: &[TranscriptMeta]) -> Result<(), String> {
    let mut lines: Vec<String> = Vec::with_capacity(metas.len());
    for meta in metas {
        let line = serde_json::to_string(meta)
            .map_err(|_| "The transcript's details could not be written. Try again.".to_string())?;
        lines.push(line);
    }
    // CHOICE: the file holds one JSON object per line, joined with newlines, with a trailing newline.
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    write_atomic(path, text.as_bytes())
}

/// Makes a `TranscriptMeta` for a finished transcript.
///
/// `created_utc` comes from `iso_utc`; `words` and `first_line` (80 characters)
/// come from the text the person sees: the tidied text when there is one, else the text.
pub fn make_meta(
    id: &str,
    created_ms: i64,
    seconds: f32,
    model_id: &str,
    text: &str,
    tidy_text: Option<&str>,
) -> TranscriptMeta {
    let seen = tidy_text.unwrap_or(text);
    // A tidied text that is empty (only fillers were said) would give the history a blank row, so the row
    // shows what was said instead. The word count is of what the person sees: none.
    let line_source = if seen.trim().is_empty() { text } else { seen };
    TranscriptMeta {
        id: id.to_string(),
        created_utc: iso_utc(created_ms),
        created_ms,
        seconds,
        words: word_count(seen),
        model_id: model_id.to_string(),
        tidied: tidy_text.is_some(),
        first_line: first_line(line_source, 80),
    }
}

/// Sorts the entries newest first: by `created_ms` descending, ties by id descending.
// CHOICE: a tie in time is broken by the larger id first, so the entry made later in
// the same second (a bigger sequence number) comes first.
fn sort_newest_first(metas: &mut [TranscriptMeta]) {
    metas.sort_by(|a, b| {
        b.created_ms
            .cmp(&a.created_ms)
            .then_with(|| b.id.cmp(&a.id))
    });
}
