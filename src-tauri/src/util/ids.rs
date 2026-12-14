// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/util/ids.rs
//! Builds transcript ids and the numbered ids of dictionary entries.

/// Returns "t-", the compact UTC time, "-" and `seq` as two digits (wraps at 100).
pub fn transcript_id(compact_utc: &str, seq: u32) -> String {
    // CHOICE: the sequence number wraps with a remainder, so 100 becomes "00".
    format!("t-{}-{:02}", compact_utc, seq % 100)
}

/// Returns `prefix` and "-" followed by one more than the largest number after "<prefix>-" in `existing` ("<prefix>-1" when none).
pub fn next_entry_id(prefix: &str, existing: &[String]) -> String {
    let lead = format!("{}-", prefix);
    let mut largest: u64 = 0;
    for id in existing {
        if let Some(rest) = id.strip_prefix(lead.as_str()) {
            // Only a run of digits counts as a number; anything else is skipped.
            if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
                if let Ok(n) = rest.parse::<u64>() {
                    if n > largest {
                        largest = n;
                    }
                }
            }
        }
    }
    // CHOICE: at the very top of the number range the id stays at the largest value instead of overflowing.
    format!("{}{}", lead, largest.saturating_add(1))
}
