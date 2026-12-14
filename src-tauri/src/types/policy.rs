// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/types/policy.rs
//! The types for the organisation policy: its switches, its keys, and the report of what was read.
use serde::{Deserialize, Serialize};

/// A switch in the organisation policy: off or allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Allow {
    Off,
    Allowed,
}

/// The organisation policy. Keys as written in a policy file. None means not set.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Policy {
    /// Whether MCP may be turned on.
    pub mcp: Option<Allow>,
    /// Whether the MCP HTTP address may be turned on.
    pub mcp_http: Option<Allow>,
    /// Whether MCP may add dictionary words.
    pub mcp_dictionary_add: Option<Allow>,
    /// Whether MCP may add, change, move and remove tidy rules.
    pub mcp_tidy_edit: Option<Allow>,
    /// Minutes, 1 to 43,200.
    pub max_retention: Option<u32>,
    /// Minutes.
    pub default_retention: Option<u32>,
    /// Whether automatic paste may be used.
    pub auto_paste: Option<Allow>,
    /// Whether learning from other apps may be used.
    pub learn_from_other_apps: Option<Allow>,
    /// Whether learning from corrections may be used.
    pub learning: Option<Allow>,
    /// Whether models may be downloaded.
    pub model_download: Option<Allow>,
    /// The model ids the person may use.
    pub models_allowed: Option<Vec<String>>,
    /// Whether the tidy rules may be used (the key keeps the name of the removed clean-up model).
    pub cleanup_model: Option<Allow>,
    /// The folder models are read from.
    pub model_folder: Option<String>,
    /// The organisation's dictionary file.
    pub dictionary_file: Option<String>,
}

/// One key in force: its value as text and where it came from ("registry", "managed preferences", or a file path).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyEntry {
    /// The policy key, as written in the file.
    pub key: String,
    /// The value, as text.
    pub value: String,
    /// Where the value came from.
    pub source: String,
}

/// The policy as read from every source, with the entries in force and any problems found.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyReport {
    /// The policy in force.
    pub policy: Policy,
    /// Each key in force, with its value and source.
    pub entries: Vec<PolicyEntry>,
    /// One sentence for each source that could not be read and each bad value.
    pub problems: Vec<String>,
}
