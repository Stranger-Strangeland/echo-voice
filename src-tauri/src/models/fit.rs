// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/models/fit.rs
//! Describes whether a model fits the computer and formats its size for people.

use crate::types::models::Fit;

/// Free disk space that must remain after a model download.
pub const DISK_MARGIN_BYTES: u64 = 2_000_000_000;

/// Judges a model's working memory against the computer's total memory.
pub fn fit_for(memory_bytes: u64, total_memory_bytes: u64) -> Fit {
    if total_memory_bytes == 0 {
        return Fit::Easy;
    }
    let memory = u128::from(memory_bytes);
    let total = u128::from(total_memory_bytes);
    if memory * 100 > total * 60 {
        Fit::TooBig
    } else if memory * 100 > total * 35 {
        Fit::Close
    } else {
        Fit::Easy
    }
}

/// Gives the short explanation shown beside a model's fit.
pub fn fit_words(fit: Fit) -> &'static str {
    match fit {
        Fit::Easy => "Fits easily",
        Fit::Close => "Fits, but close other big apps",
        Fit::TooBig => "Too big for this computer",
    }
}

/// Checks that a download leaves the required free disk margin.
pub fn disk_ok(download_bytes: u64, free_bytes: u64) -> bool {
    free_bytes >= download_bytes.saturating_add(DISK_MARGIN_BYTES)
}

/// Formats bytes in decimal megabytes or gigabytes for display.
pub fn size_words(bytes: u64) -> String {
    if bytes < 1_000_000_000 {
        return format!("{} MB", bytes / 1_000_000);
    }
    let gigabytes = bytes as f64 / 1_000_000_000.0;
    let number = format!("{gigabytes:.2}");
    let trimmed = number.trim_end_matches('0').trim_end_matches('.');
    format!("{trimmed} GB")
}
