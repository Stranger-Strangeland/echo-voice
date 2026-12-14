// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/settings/store.rs
//! Reads and writes the settings file `settings.json`, holding every value to its range.

use std::path::Path;

use crate::settings::limits::clamp_settings;
use crate::types::settings::Settings;
use crate::util::atomic::{read_text, write_atomic};

/// Loads the settings from `path`; a missing or unreadable file gives the defaults, and every value is held to its range.
pub fn load_settings(path: &Path) -> Settings {
    let parsed = match read_text(path) {
        Ok(Some(text)) => serde_json::from_str::<Settings>(&text).ok(),
        _ => None,
    };
    clamp_settings(&parsed.unwrap_or_default())
}

/// Saves the settings to `path` as pretty JSON, after holding every value to its range.
pub fn save_settings(path: &Path, settings: &Settings) -> Result<(), String> {
    let held = clamp_settings(settings);
    let text = serde_json::to_string_pretty(&held)
        .map_err(|_| "Settings could not be prepared for saving. Try again.".to_string())?;
    write_atomic(path, text.as_bytes())
}
