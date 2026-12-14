// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/protocol.rs
//! The MCP server's message handling: the tool host trait, one client session, and the JSON-RPC methods.

use crate::types::dictionary::DictEntry;
use crate::types::status::Status;
use crate::types::tidy::{TidyResult, TidyRule};
use crate::types::transcript::{Transcript, TranscriptMeta};
use crate::mcp::rpc::{error_response, result_response, to_request};
use crate::mcp::tools_def::{choose_version, tool_list, INSTRUCTIONS, SERVER_NAME, SERVER_TITLE};
use crate::mcp::tools_run::run_tool;
use serde_json::json;

/// What the MCP servers need from the running app, so the protocol code stays pure.
pub trait ToolHost: Send + Sync {
    /// The app's status as the `status` tool returns it.
    fn status(&self) -> Status;
    /// The latest transcript held in memory, when there is one.
    fn latest(&self) -> Option<Transcript>;
    /// Transcripts still held, newest first, filtered by `since_ms` then cut to `limit`.
    fn list(&self, limit: u32, since_ms: Option<i64>) -> Vec<TranscriptMeta>;
    /// One transcript in full by its id.
    fn get(&self, id: &str) -> Option<Transcript>;
    /// Waits for the person's next finished transcript, or None when the timeout passes.
    fn wait_next(&self, timeout_seconds: u32) -> Option<Transcript>;
    /// The dictionary's entries, the organisation's included.
    fn dictionary(&self) -> Vec<DictEntry>;
    /// Whether `dictionary_add` is allowed by Settings and the policy.
    fn dictionary_add_allowed(&self) -> bool;
    /// Adds a word to the person's dictionary, or a sentence saying why not.
    fn add_word(&self, word: &str, heard: Option<&str>) -> Result<DictEntry, String>;
    /// Whether the tools that change tidy rules are allowed by Settings and the policy.
    fn tidy_edit_allowed(&self) -> bool;
    /// The tidy rules, in the order they apply.
    fn tidy_rules(&self) -> Vec<TidyRule>;
    /// One tidy rule by id.
    fn tidy_rule(&self, id: &str) -> Option<TidyRule>;
    /// Applies the tidy rules to a text. Saves and counts nothing.
    fn tidy_preview(&self, text: &str) -> TidyResult;
    /// Adds a rule (when its id is not in the table; the source is "mcp") or changes the rule with that id.
    /// Gives the new table and the rule as saved, or the back end's sentence for a refusal.
    fn tidy_save(&self, rule: TidyRule) -> Result<(Vec<TidyRule>, TidyRule), String>;
    /// Deletes a rule; the back end refuses a starting rule.
    fn tidy_delete(&self, id: &str) -> Result<Vec<TidyRule>, String>;
    /// Moves a rule to a place in the table; 0 is the top.
    fn tidy_move(&self, id: &str, to_index: usize) -> Result<Vec<TidyRule>, String>;
    /// Records one tool call in the in-memory log.
    fn record_call(&self, client: &str, tool: &str);
    /// The app's version, for `serverInfo`.
    fn version(&self) -> String;
}

/// One client's session: its name, the protocol version agreed at `initialize`, and whether it has initialised.
#[derive(Debug, Clone, PartialEq)]
pub struct McpSession {
    /// The client's name from `params.clientInfo.name`, or "unknown client".
    pub client: String,
    /// The protocol version agreed, empty before `initialize`.
    pub protocol_version: String,
    /// True once `initialize` has been answered.
    pub initialised: bool,
}

impl McpSession {
    /// A new session for a client that has not said who it is.
    pub fn new() -> McpSession {
        McpSession { client: "unknown client".to_string(), protocol_version: String::new(), initialised: false }
    }
}

/// Handles one JSON-RPC message for one session. Notifications (no id) get None.
pub fn handle_message(host: &dyn ToolHost, session: &mut McpSession, message: &serde_json::Value) -> Option<serde_json::Value> {
    let request = match to_request(message) {
        Ok(request) => request,
        Err(error) => return Some(error),
    };
    // A notification carries no id and gets no reply, whatever its method.
    let id = match request.id {
        Some(id) => id,
        None => return None,
    };
    match request.method.as_str() {
        "initialize" => {
            // CHOICE: the session counts as initialised once initialize is answered.
            session.initialised = true;
            session.protocol_version = choose_version(request.params.get("protocolVersion").and_then(|v| v.as_str()));
            if let Some(name) = request.params.get("clientInfo").and_then(|c| c.get("name")).and_then(|n| n.as_str()) {
                if !name.is_empty() {
                    session.client = name.to_string();
                }
            }
            Some(result_response(&id, json!({
                "protocolVersion": session.protocol_version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": SERVER_NAME, "title": SERVER_TITLE, "version": host.version() },
                "instructions": INSTRUCTIONS,
            })))
        }
        "ping" => Some(result_response(&id, json!({}))),
        "tools/list" => Some(result_response(&id, tool_list(host.dictionary_add_allowed(), host.tidy_edit_allowed()))),
        "tools/call" => {
            let name = request.params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            host.record_call(&session.client, name);
            let arguments = request.params.get("arguments").cloned().unwrap_or(json!({}));
            match run_tool(host, name, &arguments) {
                Ok(result) => Some(result_response(&id, result)),
                Err((code, message)) => Some(error_response(&id, code, &message)),
            }
        }
        _ => Some(error_response(&id, -32601, "Method not found.")),
    }
}

/// Parses one line of text as JSON-RPC and handles it; the reply as one line of JSON, or None.
pub fn handle_line(host: &dyn ToolHost, session: &mut McpSession, line: &str) -> Option<String> {
    let message = match crate::mcp::rpc::parse_text(line) {
        Ok(message) => message,
        Err(error) => return Some(error.to_string()),
    };
    handle_message(host, session, &message).map(|reply| reply.to_string())
}
