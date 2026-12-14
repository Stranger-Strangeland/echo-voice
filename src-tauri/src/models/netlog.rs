// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/models/netlog.rs
//! This file appends and reads the network.jsonl log of model downloads shown in Settings > About.

use std::path::Path;

use crate::types::status::NetworkUse;
use crate::util::atomic::{append_line, read_text};

/// Record one model download as a single JSON line in the network log.
pub fn record_download(path: &Path, entry: &NetworkUse) -> Result<(), String> {
    let line = serde_json::to_string(entry)
        .map_err(|error| format!("The download could not be recorded: {error}."))?;
    append_line(path, &line)
}

/// Read every recorded download, oldest first, skipping lines that cannot be parsed.
pub fn read_netlog(path: &Path) -> Vec<NetworkUse> {
    match read_text(path) {
        Ok(Some(text)) => text
            .lines()
            .filter_map(|line| serde_json::from_str::<NetworkUse>(line).ok())
            .collect(),
        // A missing or unreadable log is shown as no recorded network use.
        _ => Vec::new(),
    }
}
