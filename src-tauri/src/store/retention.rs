// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/store/retention.rs
//! Works out which stored transcripts have passed the retention time the person set, and how often to sweep for them.

use crate::settings::limits::clamp_retention;
use crate::types::transcript::TranscriptMeta;

/// One minute in milliseconds.
const MINUTE_MS: i64 = 60_000;

/// Whether one transcript has passed its retention time: its `created_ms` plus the retention is at or before `now_ms`.
/// The retention is held to the steps and the 30-day cap by `clamp_retention`.
pub fn is_expired(meta: &TranscriptMeta, now_ms: i64, retention_minutes: u32) -> bool {
    let keep_ms = clamp_retention(retention_minutes) as i64 * MINUTE_MS;
    // CHOICE: saturating_add, so a wild `created_ms` in a hand-edited index cannot overflow.
    meta.created_ms.saturating_add(keep_ms) <= now_ms
}

/// The ids of the transcripts whose retention time has passed.
pub fn expired_ids(metas: &[TranscriptMeta], now_ms: i64, retention_minutes: u32) -> Vec<String> {
    // CHOICE: the order of the list given is kept, which the index reads newest first.
    metas
        .iter()
        .filter(|meta| is_expired(meta, now_ms, retention_minutes))
        .map(|meta| meta.id.clone())
        .collect()
}

/// How many of the transcripts a retention of `minutes` would delete.
pub fn count_older_than(metas: &[TranscriptMeta], now_ms: i64, minutes: u32) -> u32 {
    // CHOICE: the minutes go through `is_expired`, so they are held by the same rule and the count matches what a sweep would delete.
    let count = metas.iter().filter(|meta| is_expired(meta, now_ms, minutes)).count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// How often the sweep runs: every 30 seconds while the retention is under 60 minutes, otherwise every 5 minutes.
pub fn sweep_interval_ms(retention_minutes: u32) -> u64 {
    // CHOICE: held through `clamp_retention` like every retention here; it cannot move this branch.
    if clamp_retention(retention_minutes) < 60 {
        30_000
    } else {
        300_000
    }
}
