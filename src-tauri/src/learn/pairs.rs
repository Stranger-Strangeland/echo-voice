// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/learn/pairs.rs
//! The correction pairs file in memory: counting pairs, choosing the ready ones, removing and expiring them.

use crate::dictionary::entries::blocked_key;
use crate::settings::limits::MAX_RETENTION_MINUTES;
use crate::types::dictionary::{CorrectionPair, PairsFile};

/// Adds each heard and word pair to the file: an existing pair gains one count and a new `last_ms`, a new pair starts at one count.
///
/// The heard side is held lower case, in its compared form; the word side is kept as written.
pub fn record_pairs(file: &PairsFile, pairs: &[(String, String)], now_ms: i64) -> PairsFile {
    let mut out = file.clone();
    for (heard, word) in pairs {
        let heard = heard.to_lowercase();
        if let Some(slot) = out
            .pairs
            .iter_mut()
            .find(|p| p.heard == heard && p.word == *word)
        {
            slot.count += 1;
            slot.last_ms = now_ms;
        } else {
            out.pairs.push(CorrectionPair {
                heard,
                word: word.clone(),
                count: 1,
                last_ms: now_ms,
            });
        }
    }
    out
}

/// The pairs whose count has reached `learn_after` and whose blocked key is not in `blocked`, sorted by heard then word.
pub fn ready_pairs(file: &PairsFile, learn_after: u32, blocked: &[String]) -> Vec<CorrectionPair> {
    let mut ready: Vec<CorrectionPair> = file
        .pairs
        .iter()
        .filter(|p| p.count >= learn_after && !blocked.contains(&blocked_key(&p.heard, &p.word)))
        .cloned()
        .collect();
    // CHOICE: ties on heard are broken by word, so the order is stable.
    ready.sort_by(|a, b| a.heard.cmp(&b.heard).then(a.word.cmp(&b.word)));
    ready
}

/// The file without the pair with this heard text and word, when it is there.
pub fn remove_pair(file: &PairsFile, heard: &str, word: &str) -> PairsFile {
    let heard = heard.to_lowercase();
    let mut out = file.clone();
    out.pairs
        .retain(|p| !(p.heard == heard && p.word == word));
    out
}

/// The file without pairs whose `last_ms` is older than the retention time, held to at most 43,200 minutes.
pub fn expire_pairs(file: &PairsFile, now_ms: i64, retention_minutes: u32) -> PairsFile {
    let minutes = retention_minutes.min(MAX_RETENTION_MINUTES);
    let span_ms = i64::from(minutes) * 60_000;
    let mut out = file.clone();
    out.pairs.retain(|p| p.last_ms + span_ms > now_ms);
    out
}
