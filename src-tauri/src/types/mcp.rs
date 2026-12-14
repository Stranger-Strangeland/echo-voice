// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/types/mcp.rs
//! The shared types for the MCP servers: one logged tool call, and what the window shows about the servers.

use serde::{Deserialize, Serialize};

/// One MCP tool call, kept in memory only (the last 50).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpCall {
    /// UTC with a trailing Z: "2026-12-11T09:30:15Z".
    pub utc: String,
    /// The name the client gave when it started.
    pub client: String,
    /// The name of the tool that was called.
    pub tool: String,
}

/// What the window shows about the MCP servers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpInfo {
    /// True when the MCP servers are on.
    pub on: bool,
    /// True when the HTTP address is on.
    pub http_on: bool,
    /// True when the tools may add words to the dictionary.
    pub dictionary_add: bool,
    /// True when the tools may add, change, move and remove tidy rules.
    pub tidy_edit: bool,
    /// The HTTP port, 47833.
    pub port: u16,
    /// The bearer token for the HTTP address; empty unless http_on.
    pub token: String,
    /// The full path of the echo-voice-mcp program on this machine.
    pub bridge_path: String,
    /// Newest first.
    pub calls: Vec<McpCall>,
    /// "mcpOn", "mcpHttpOn", "mcpDictionaryAdd", "mcpTidyEdit" when the policy locks them.
    pub locked: Vec<String>,
}
