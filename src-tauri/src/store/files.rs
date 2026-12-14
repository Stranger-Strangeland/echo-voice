// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/store/files.rs
//! Reading, writing, searching and deleting the transcript text files of the transcripts folder.

use std::path::Path;

use crate::types::transcript::{Transcript, TranscriptMeta};
use crate::util::atomic::{read_text, remove_if_present, write_atomic};

/// The text file of one transcript: `<id>.txt`.
fn text_path(dir: &Path, id: &str) -> std::path::PathBuf {
    dir.join(format!("{}.txt", id))
}

/// The tidied text file of one transcript: `<id>.tidy.txt`.
fn tidy_path(dir: &Path, id: &str) -> std::path::PathBuf {
    dir.join(format!("{}.tidy.txt", id))
}

/// Writes a transcript's text file, and its tidied text file when there is one, through `write_atomic`.
pub fn write_transcript(dir: &Path, transcript: &Transcript) -> Result<(), String> {
    let id = &transcript.meta.id;
    write_atomic(&text_path(dir, id), transcript.text.as_bytes())?;
    if let Some(tidy) = &transcript.tidy_text {
        write_atomic(&tidy_path(dir, id), tidy.as_bytes())?;
    }
    Ok(())
}

/// Reads a transcript's text, and its tidied text when that file is there.
pub fn read_transcript(dir: &Path, meta: &TranscriptMeta) -> Result<Transcript, String> {
    let text = read_text(&text_path(dir, &meta.id))?;
    let Some(text) = text else {
        return Err("This transcript has been deleted.".to_string());
    };
    let tidy_text = read_text(&tidy_path(dir, &meta.id))?;
    Ok(Transcript { meta: meta.clone(), text, tidy_text })
}

/// Deletes a transcript's text file and its tidied text file, when they are there.
pub fn delete_transcript_files(dir: &Path, id: &str) -> Result<(), String> {
    remove_if_present(&text_path(dir, id))?;
    remove_if_present(&tidy_path(dir, id))?;
    Ok(())
}

/// The text of a transcript as one lower-case string, for a search; None when the file is gone or unreadable.
// CHOICE: a file that cannot be read is left out of the search rather than failing the whole search.
fn search_text(dir: &Path, meta: &TranscriptMeta) -> Option<String> {
    let text = read_text(&text_path(dir, &meta.id)).ok()??;
    let tidy = read_text(&tidy_path(dir, &meta.id)).ok().flatten();
    let mut joined = text.to_lowercase();
    if let Some(tidy) = tidy {
        joined.push('\n');
        joined.push_str(&tidy.to_lowercase());
    }
    Some(joined)
}

/// Searches the transcripts' text and tidied text, case ignored, newest first, at most 200 results.
pub fn search_transcripts(dir: &Path, metas: &[TranscriptMeta], query: &str) -> Vec<TranscriptMeta> {
    // CHOICE: an empty query matches every transcript still held.
    let query = query.trim().to_lowercase();
    let mut sorted: Vec<&TranscriptMeta> = metas.iter().collect();
    sorted.sort_by(|a, b| b.created_ms.cmp(&a.created_ms).then_with(|| b.id.cmp(&a.id)));
    let mut found: Vec<TranscriptMeta> = Vec::new();
    for meta in sorted {
        if found.len() >= 200 {
            break;
        }
        let Some(text) = search_text(dir, meta) else { continue };
        if query.is_empty() || text.contains(&query) {
            found.push(meta.clone());
        }
    }
    found
}

/// Deletes every `.txt` file in the folder and returns how many transcripts that was.
pub fn delete_all_files(dir: &Path) -> Result<u32, String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("The transcripts folder could not be read: {}. Nothing was deleted.", e))?;
    let mut count: u32 = 0;
    for entry in entries {
        let entry = entry.map_err(|e| format!("A file in the transcripts folder could not be read: {}.", e))?;
        let path = entry.path();
        let is_file = path.is_file();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        if !is_file || !name.ends_with(".txt") {
            continue;
        }
        std::fs::remove_file(&path)
            .map_err(|e| format!("The file {} could not be deleted: {}.", name, e))?;
        // The count is of transcripts: `.txt` files that are not `.tidy.txt`.
        if !name.ends_with(".tidy.txt") {
            count += 1;
        }
    }
    Ok(count)
}
