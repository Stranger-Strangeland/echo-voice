// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/calls.rs
//! The in-memory log of MCP tool calls, newest first and at most 50.

use crate::types::mcp::McpCall;

/// The most tool calls kept in memory.
pub const MAX_CALLS: usize = 50;

/// Adds one call to the log: the new call first, then the others, at most `MAX_CALLS`.
pub fn push_call(calls: &[McpCall], call: McpCall) -> Vec<McpCall> {
    let mut next = Vec::with_capacity(calls.len() + 1);
    next.push(call);
    next.extend_from_slice(calls);
    // CHOICE: the cut keeps the newest 50, dropping the oldest from the end.
    next.truncate(MAX_CALLS);
    next
}
