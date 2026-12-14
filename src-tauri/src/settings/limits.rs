// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/settings/limits.rs
//! Holds retention steps and every settings range to their limits, with no files or clock.

use crate::types::settings::Settings;

/// The longest time a transcript may be kept, in minutes (30 days).
pub const MAX_RETENTION_MINUTES: u32 = 43_200;

/// The retention steps in minutes, smallest first.
pub const RETENTION_STEPS: [u32; 16] = [
    1, 5, 15, 30, 60, 120, 240, 480, 720, 1440, 2880, 4320, 10080, 20160, 30240, 43200,
];

/// The label shown for each step, in the same order as `RETENTION_STEPS`.
const RETENTION_LABELS: [&str; 16] = [
    "1 minute",
    "5 minutes",
    "15 minutes",
    "30 minutes",
    "1 hour",
    "2 hours",
    "4 hours",
    "8 hours",
    "12 hours",
    "1 day",
    "2 days",
    "3 days",
    "7 days",
    "14 days",
    "21 days",
    "30 days",
];

/// Turns any value into the largest step at or below it (0 becomes 1; above 43,200 becomes 43,200).
pub fn clamp_retention(minutes: u32) -> u32 {
    let mut best = RETENTION_STEPS[0];
    for step in RETENTION_STEPS.iter() {
        if *step <= minutes {
            best = *step;
        }
    }
    best
}

/// The label of a retention step; any other value gets the label of `clamp_retention(minutes)`.
pub fn retention_label(minutes: u32) -> String {
    let step = clamp_retention(minutes);
    for (i, s) in RETENTION_STEPS.iter().enumerate() {
        if *s == step {
            return RETENTION_LABELS[i].to_string();
        }
    }
    RETENTION_LABELS[0].to_string()
}

/// The steps at or below the cap (all steps when None), and at least `[1]`.
pub fn retention_choices(cap: Option<u32>) -> Vec<u32> {
    let limit = match cap {
        Some(c) => clamp_retention(c),
        None => MAX_RETENTION_MINUTES,
    };
    let choices: Vec<u32> = RETENTION_STEPS.iter().copied().filter(|s| *s <= limit).collect();
    if choices.is_empty() {
        vec![1]
    } else {
        choices
    }
}

/// Holds the hotkey hold time to 200 to 1,000 milliseconds, rounded to the nearest 100.
pub fn clamp_hold_ms(ms: u32) -> u32 {
    let rounded = ms.saturating_add(50) / 100 * 100;
    rounded.clamp(200, 1000)
}

/// Returns a copy of the settings with every value held to its range.
pub fn clamp_settings(settings: &Settings) -> Settings {
    let mut s = settings.clone();
    s.max_recording_minutes = s.max_recording_minutes.clamp(1, 60);
    // CHOICE: a toast time of 1 to 4 seconds is raised to 5, since only 0 or 5 to 60 are allowed.
    s.toast_seconds = if s.toast_seconds == 0 { 0 } else { s.toast_seconds.clamp(5, 60) };
    s.learn_after = s.learn_after.clamp(2, 5);
    s.hotkeys.hold_ms = clamp_hold_ms(s.hotkeys.hold_ms);
    s.retention_minutes = clamp_retention(s.retention_minutes);
    s
}
