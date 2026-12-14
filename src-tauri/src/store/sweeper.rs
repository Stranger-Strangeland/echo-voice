// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/store/sweeper.rs
//! Periodic sweep that deletes expired transcripts and correction pairs.

use crate::learn::pairs::expire_pairs;
use crate::learn::store::save_pairs;
use crate::store::files::delete_transcript_files;
use crate::store::index::rewrite_index;
use crate::store::retention::{expired_ids, is_expired};
use crate::types::dictionary::PairsFile;
use crate::types::transcript::TranscriptMeta;
use crate::util::paths::DataPaths;

/// The updated index, correction pairs and deletion count returned by a sweep.
#[derive(Debug, Clone)]
pub struct SweepResult {
    /// Transcript metadata still within the retention period.
    pub index: Vec<TranscriptMeta>,
    /// Correction pairs still within the retention period.
    pub pairs: PairsFile,
    /// Number of expired transcripts deleted during this sweep.
    pub deleted: u32,
}

/// Delete expired transcripts and correction pairs, saving updated files when anything changed.
pub fn sweep(
    paths: &DataPaths,
    index: &[TranscriptMeta],
    pairs: &PairsFile,
    retention_minutes: u32,
    now_ms: i64,
) -> Result<SweepResult, String> {
    let expired = expired_ids(index, now_ms, retention_minutes);
    for id in &expired {
        delete_transcript_files(&paths.transcripts, id)?;
    }

    let kept: Vec<TranscriptMeta> = index
        .iter()
        .filter(|meta| !is_expired(meta, now_ms, retention_minutes))
        .cloned()
        .collect();

    let deleted = u32::try_from(expired.len()).unwrap_or(u32::MAX);
    if deleted > 0 {
        rewrite_index(&paths.index_file, &kept)?;
    }

    let new_pairs = expire_pairs(pairs, now_ms, retention_minutes);
    if new_pairs.pairs.len() != pairs.pairs.len() {
        save_pairs(&paths.pairs_file, &new_pairs)?;
    }

    Ok(SweepResult {
        index: kept,
        pairs: new_pairs,
        deleted,
    })
}
