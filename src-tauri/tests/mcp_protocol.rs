// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/mcp_protocol.rs
// Tests the MCP JSON-RPC session, tool results and bounded call log with a fake host.
use echo_voice_lib::mcp::calls::{push_call, MAX_CALLS};
use echo_voice_lib::mcp::protocol::{handle_line, handle_message, McpSession, ToolHost};
use echo_voice_lib::mcp::tools_def::{tool_list, tool_names};
use echo_voice_lib::types::dictionary::DictEntry;
use echo_voice_lib::types::mcp::McpCall;
use echo_voice_lib::tidy::builtin::builtin_rules;
use echo_voice_lib::types::status::{Phase, Status};
use echo_voice_lib::types::tidy::{TidyResult, TidyRule};
use echo_voice_lib::types::transcript::{Transcript, TranscriptMeta};
use serde_json::{json, Value};
use std::sync::Mutex;

struct FakeHost {
    transcript: Transcript,
    calls: Mutex<Vec<(String, String)>>,
    /// Whether the fake allows tidy rule edits (the list shows the four edit tools when it does).
    tidy_edit: bool,
}

impl FakeHost {
    fn new() -> Self {
        let meta = TranscriptMeta {
            id: "t-1".to_string(),
            created_utc: "2026-12-11T09:30:15Z".to_string(),
            created_ms: 1_796_981_415_000,
            seconds: 1.0,
            words: 1,
            model_id: "whisper-large-v3-turbo".to_string(),
            tidied: true,
            first_line: "Hello.".to_string(),
        };
        Self {
            transcript: Transcript {
                meta,
                text: "hello".to_string(),
                tidy_text: Some("Hello.".to_string()),
            },
            calls: Mutex::new(Vec::new()),
            tidy_edit: false,
        }
    }

    fn with_tidy_edit() -> Self {
        let mut host = Self::new();
        host.tidy_edit = true;
        host
    }
}

impl ToolHost for FakeHost {
    fn status(&self) -> Status {
        Status {
            phase: Phase::Ready,
            model_id: "whisper-large-v3-turbo".to_string(),
            model_name: "Whisper Large".to_string(),
            retention_minutes: 4320,
            held: 1,
            attention: None,
            mcp_on: true,
            learning_paused: false,
        }
    }

    fn latest(&self) -> Option<Transcript> {
        Some(self.transcript.clone())
    }

    fn list(&self, limit: u32, since_ms: Option<i64>) -> Vec<TranscriptMeta> {
        let keep = since_ms.map_or(true, |since| self.transcript.meta.created_ms >= since);
        if limit > 0 && keep { vec![self.transcript.meta.clone()] } else { Vec::new() }
    }

    fn get(&self, id: &str) -> Option<Transcript> {
        (id == self.transcript.meta.id).then(|| self.transcript.clone())
    }

    fn wait_next(&self, _timeout_seconds: u32) -> Option<Transcript> {
        None
    }

    fn dictionary(&self) -> Vec<DictEntry> {
        Vec::new()
    }

    fn dictionary_add_allowed(&self) -> bool {
        false
    }

    fn add_word(&self, _word: &str, _heard: Option<&str>) -> Result<DictEntry, String> {
        Err("Adding dictionary words is off.".to_string())
    }

    fn tidy_edit_allowed(&self) -> bool {
        self.tidy_edit
    }

    fn tidy_rules(&self) -> Vec<TidyRule> {
        builtin_rules()
    }

    fn tidy_rule(&self, id: &str) -> Option<TidyRule> {
        builtin_rules().into_iter().find(|rule| rule.id == id)
    }

    fn tidy_preview(&self, text: &str) -> TidyResult {
        TidyResult { text: text.to_string(), fired: Vec::new() }
    }

    fn tidy_save(&self, _rule: TidyRule) -> Result<(Vec<TidyRule>, TidyRule), String> {
        Err("The fake host saves nothing.".to_string())
    }

    fn tidy_delete(&self, _id: &str) -> Result<Vec<TidyRule>, String> {
        Err("The fake host deletes nothing.".to_string())
    }

    fn tidy_move(&self, _id: &str, _to_index: usize) -> Result<Vec<TidyRule>, String> {
        Err("The fake host moves nothing.".to_string())
    }

    fn record_call(&self, client: &str, tool: &str) {
        self.calls.lock().unwrap().push((client.to_string(), tool.to_string()));
    }

    fn version(&self) -> String {
        "1.2.3".to_string() // CHOICE: a fixed fake version keeps this host deterministic.
    }
}

fn request(method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })
}

fn call_tool(host: &FakeHost, name: &str, arguments: Value) -> Value {
    let mut session = McpSession::new();
    session.client = "Test Client".to_string();
    let message = request("tools/call", json!({ "name": name, "arguments": arguments }));
    handle_message(host, &mut session, &message).expect("a tool call has a reply")
}

#[test]
fn initialize_uses_requested_version_server_name_and_client() {
    let host = FakeHost::new();
    let mut session = McpSession::new();
    let message = request("initialize", json!({
        "protocolVersion": "2025-06-18", "clientInfo": { "name": "Claude Code" }
    }));
    let reply = handle_message(&host, &mut session, &message).unwrap();
    assert_eq!(reply["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(reply["result"]["serverInfo"]["name"], "echo-voice");
    assert_eq!(session.client, "Claude Code");
}

#[test]
fn initialize_with_unknown_protocol_uses_newest_version() {
    let host = FakeHost::new();
    let mut session = McpSession::new();
    let message = request("initialize", json!({ "protocolVersion": "1999-01-01" }));
    let reply = handle_message(&host, &mut session, &message).unwrap();
    assert_eq!(reply["result"]["protocolVersion"], "2025-11-25");
}

#[test]
fn notifications_initialized_gets_no_reply() {
    let host = FakeHost::new();
    let mut session = McpSession::new();
    let message = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    assert_eq!(handle_message(&host, &mut session, &message), None);
}

#[test]
fn ping_returns_empty_object_and_unknown_method_is_an_error() {
    let host = FakeHost::new();
    let mut session = McpSession::new();
    let ping = handle_message(&host, &mut session, &request("ping", json!({}))).unwrap();
    assert_eq!(ping["result"], json!({}));
    let unknown = handle_message(&host, &mut session, &request("nope/nothing", json!({}))).unwrap();
    assert_eq!(unknown["error"]["code"], -32601);
}

#[test]
fn handle_line_refuses_bad_json_and_batches() {
    let host = FakeHost::new();
    let mut session = McpSession::new();
    let bad: Value = serde_json::from_str(&handle_line(&host, &mut session, "{not json").unwrap()).unwrap();
    assert_eq!(bad["error"]["code"], -32700);
    let batch: Value = serde_json::from_str(&handle_line(&host, &mut session, "[]").unwrap()).unwrap();
    assert_eq!(batch["error"]["code"], -32600);
    assert_eq!(batch["error"]["message"], "Batches are not supported.");
}

#[test]
fn tools_list_hides_dictionary_add_unless_allowed() {
    let host = FakeHost::new();
    let mut session = McpSession::new();
    let reply = handle_message(&host, &mut session, &request("tools/list", json!({}))).unwrap();
    let names: Vec<&str> = reply["result"]["tools"].as_array().unwrap().iter()
        .map(|tool| tool["name"].as_str().unwrap()).collect();
    assert!(!names.contains(&"dictionary_add"));
    let allowed = tool_list(true, false);
    assert!(allowed["tools"].as_array().unwrap().iter()
        .any(|tool| tool["name"] == "dictionary_add"));
}

const TIDY_READ: [&str; 2] = ["tidy_rules_list", "tidy_preview"];
const TIDY_WRITE: [&str; 4] = ["tidy_rule_add", "tidy_rule_update", "tidy_rule_move", "tidy_rule_remove"];

fn listed(host: &FakeHost) -> Vec<String> {
    let mut session = McpSession::new();
    let reply = handle_message(host, &mut session, &request("tools/list", json!({}))).unwrap();
    reply["result"]["tools"].as_array().unwrap().iter()
        .map(|tool| tool["name"].as_str().unwrap().to_string()).collect()
}

#[test]
fn tools_list_shows_tidy_read_tools_always_and_write_tools_only_when_allowed() {
    let off = listed(&FakeHost::new());
    for name in TIDY_READ {
        assert!(off.iter().any(|n| n == name), "{name} should be listed with the switch off");
    }
    for name in TIDY_WRITE {
        assert!(!off.iter().any(|n| n == name), "{name} must be hidden with the switch off");
    }
    let on = listed(&FakeHost::with_tidy_edit());
    for name in TIDY_READ.iter().chain(TIDY_WRITE.iter()) {
        assert!(on.iter().any(|n| n == name), "{name} should be listed with the switch on");
    }
}

#[test]
fn tool_names_match_tool_list_for_every_combination() {
    for dictionary in [false, true] {
        for tidy in [false, true] {
            let from_list: Vec<String> = tool_list(dictionary, tidy)["tools"].as_array().unwrap().iter()
                .map(|tool| tool["name"].as_str().unwrap().to_string()).collect();
            let names: Vec<String> = tool_names(dictionary, tidy).iter().map(|n| n.to_string()).collect();
            assert_eq!(from_list, names, "dictionary {dictionary}, tidy {tidy}");
        }
    }
}

#[test]
fn every_listed_tool_has_a_description_and_an_object_schema() {
    for tool in tool_list(true, true)["tools"].as_array().unwrap() {
        assert!(!tool["description"].as_str().unwrap_or("").is_empty(), "{} has no description", tool["name"]);
        assert_eq!(tool["inputSchema"]["type"], "object", "{} has no object schema", tool["name"]);
    }
}

#[test]
fn tidy_edit_tools_called_with_the_switch_off_are_tool_errors() {
    let host = FakeHost::new();
    for name in TIDY_WRITE {
        let reply = call_tool(&host, name, json!({ "id": "x", "kind": "remove", "toIndex": 0 }));
        assert_eq!(reply["result"]["isError"], true, "{name}");
        assert_eq!(reply["result"]["content"][0]["text"],
            "Changing tidy rules over MCP is turned off in Echo Voice's Settings.");
    }
}

#[test]
fn the_instructions_explain_tidy() {
    let host = FakeHost::new();
    let mut session = McpSession::new();
    let reply = handle_message(&host, &mut session, &request("initialize", json!({}))).unwrap();
    let text = reply["result"]["instructions"].as_str().unwrap();
    assert!(text.contains("tidy_preview") && text.contains("tidy_rule_add"));
}

#[test]
fn last_transcript_returns_tidied_text_and_records_the_call() {
    let host = FakeHost::new();
    let reply = call_tool(&host, "last_transcript", json!({}));
    assert_eq!(reply["result"]["structuredContent"]["text"], "Hello.");
    assert_eq!(reply["result"]["structuredContent"]["original"], "hello");
    assert_eq!(reply["result"]["isError"], false);
    assert_eq!(host.calls.lock().unwrap().as_slice(),
        &[("Test Client".to_string(), "last_transcript".to_string())]);
}

#[test]
fn wait_for_transcript_times_out_with_the_requested_seconds() {
    let host = FakeHost::new();
    let reply = call_tool(&host, "wait_for_transcript", json!({ "timeout_seconds": 1 }));
    let value = &reply["result"]["structuredContent"];
    assert_eq!(value["timedOut"], true);
    assert_eq!(value["message"],
        "No transcript in 1 seconds. Ask the person to press their hotkey and speak.");
}

#[test]
fn dictionary_add_when_not_allowed_is_a_tool_error() {
    let host = FakeHost::new();
    let reply = call_tool(&host, "dictionary_add", json!({ "word": "Nev" }));
    assert_eq!(reply["result"]["isError"], true);
    assert_eq!(reply["result"]["content"][0]["text"],
        "Adding dictionary words over MCP is turned off in Echo Voice's Settings.");
}

#[test]
fn unknown_tool_and_zero_limit_are_invalid_params_errors() {
    let host = FakeHost::new();
    let unknown = call_tool(&host, "no_such_tool", json!({}));
    assert_eq!(unknown["error"]["code"], -32602);
    let zero = call_tool(&host, "list_transcripts", json!({ "limit": 0 }));
    assert_eq!(zero["error"]["code"], -32602);
}

#[test]
fn no_tool_name_can_start_record_or_listen() {
    for name in tool_names(true, true) {
        assert!(!name.contains("start"), "unsafe tool name: {name}");
        assert!(!name.contains("record"), "unsafe tool name: {name}");
        assert!(!name.contains("listen"), "unsafe tool name: {name}");
    }
}

#[test]
fn push_call_keeps_at_most_fifty_newest_first() {
    assert_eq!(MAX_CALLS, 50);
    let mut calls = Vec::new();
    for number in 0..60 {
        let call = McpCall {
            utc: "2026-12-11T09:30:15Z".to_string(),
            client: "Test Client".to_string(),
            tool: format!("tool-{number}"),
        };
        calls = push_call(&calls, call);
    }
    assert_eq!(calls.len(), 50);
    assert_eq!(calls.first().unwrap().tool, "tool-59");
    assert_eq!(calls.last().unwrap().tool, "tool-10");
}
