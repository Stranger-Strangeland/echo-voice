// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/tools_run.rs
//! Runs the MCP tools and shapes their values, results and failures.

use crate::mcp::protocol::ToolHost;
use crate::types::dictionary::{DictEntry, EntrySource};
use crate::types::tidy::{TidyKind, TidyRule, TidySource};
use crate::types::transcript::Transcript;
use crate::util::time::parse_iso_utc;
use serde_json::{json, Map, Value};

/// Runs one named tool, returning protocol errors for bad names or arguments.
pub fn run_tool(
    host: &dyn ToolHost,
    name: &str,
    arguments: &Value,
) -> Result<Value, (i64, String)> {
    match name {
        "status" => {
            arguments_object(arguments, &[])?;
            // CHOICE: A serialisation failure is reported as the tool's own failure.
            match serde_json::to_value(host.status()) {
                Ok(value) => Ok(tool_result(value)),
                Err(_) => Ok(tool_error("Echo Voice's status could not be read.")),
            }
        }
        "last_transcript" => {
            arguments_object(arguments, &[])?;
            match host.latest() {
                Some(transcript) => Ok(tool_result(transcript_value(&transcript))),
                None => Ok(tool_error("No transcript is held.")),
            }
        }
        "list_transcripts" => {
            let object = arguments_object(arguments, &["limit", "since"])?;
            let limit = match field(object, "limit") {
                None => 20,
                Some(value) => whole_in_range(value, 1, 100).ok_or_else(|| {
                    bad_arguments("The limit must be a whole number from 1 to 100.")
                })?,
            };
            let since_ms = match field(object, "since") {
                None => None,
                Some(Value::String(text)) => Some(parse_iso_utc(text).ok_or_else(|| {
                    bad_arguments("The since value must be a UTC time such as 2026-12-11T09:30:15Z.")
                })?),
                Some(_) => {
                    return Err(bad_arguments("The since value must be a UTC time string."));
                }
            };
            let transcripts: Vec<Value> = host
                .list(limit, since_ms)
                .iter()
                .map(|meta| {
                    json!({
                        "id": meta.id,
                        "createdUtc": meta.created_utc,
                        "firstLine": meta.first_line,
                    })
                })
                .collect();
            Ok(tool_result(json!({ "transcripts": transcripts })))
        }
        "get_transcript" => {
            let object = arguments_object(arguments, &["id"])?;
            let id = match field(object, "id") {
                Some(Value::String(id)) => id,
                _ => return Err(bad_arguments("A transcript id is required.")),
            };
            match host.get(id) {
                Some(transcript) => Ok(tool_result(transcript_value(&transcript))),
                // CHOICE: The design gives no sentence for an id that is not held.
                None => Ok(tool_error("No transcript with that id is held.")),
            }
        }
        "wait_for_transcript" => {
            let object = arguments_object(arguments, &["timeout_seconds"])?;
            let timeout_seconds = match field(object, "timeout_seconds") {
                None => 120,
                Some(value) => whole_in_range(value, 1, 600).ok_or_else(|| {
                    bad_arguments("The timeout_seconds value must be a whole number from 1 to 600.")
                })?,
            };
            match host.wait_next(timeout_seconds) {
                Some(transcript) => Ok(tool_result(transcript_value(&transcript))),
                None => Ok(tool_result(json!({
                    "timedOut": true,
                    "message": format!(
                        "No transcript in {timeout_seconds} seconds. Ask the person to press their hotkey and speak."
                    ),
                }))),
            }
        }
        "dictionary_list" => {
            arguments_object(arguments, &[])?;
            let entries: Vec<Value> = host.dictionary().iter().map(entry_value).collect();
            Ok(tool_result(json!({ "entries": entries })))
        }
        "dictionary_add" => {
            if !host.dictionary_add_allowed() {
                return Ok(tool_error(
                    "Adding dictionary words over MCP is turned off in Echo Voice's Settings.",
                ));
            }
            let object = arguments_object(arguments, &["word", "heard_as"])?;
            let word = match field(object, "word") {
                Some(Value::String(word)) => word,
                _ => return Err(bad_arguments("A dictionary word is required.")),
            };
            let heard = match field(object, "heard_as") {
                None => None,
                Some(Value::String(heard)) => Some(heard.as_str()),
                Some(_) => {
                    return Err(bad_arguments("The heard_as value must be a string."));
                }
            };
            match host.add_word(word, heard) {
                Ok(entry) => Ok(tool_result(entry_value(&entry))),
                Err(message) => Ok(tool_error(&message)),
            }
        }
        "tidy_rules_list" => {
            arguments_object(arguments, &[])?;
            Ok(tool_result(json!({ "rules": host.tidy_rules() })))
        }
        "tidy_preview" => {
            let object = arguments_object(arguments, &["text"])?;
            let text = match field(object, "text") {
                Some(Value::String(text)) => text,
                _ => return Err(bad_arguments("The text to tidy is required, as a string.")),
            };
            match serde_json::to_value(host.tidy_preview(text)) {
                Ok(value) => Ok(tool_result(value)),
                Err(_) => Ok(tool_error("The preview could not be read.")),
            }
        }
        "tidy_rule_add" | "tidy_rule_update" | "tidy_rule_move" | "tidy_rule_remove" => {
            run_tidy_edit(host, name, arguments)
        }
        // CHOICE: The design gives no sentence for an unknown tool name.
        _ => Err(bad_arguments(&format!("Unknown tool: {name}."))),
    }
}

/// Makes the MCP transcript value, preferring tidied text and keeping the original.
pub fn transcript_value(transcript: &Transcript) -> Value {
    match &transcript.tidy_text {
        Some(tidy) => json!({
            "id": transcript.meta.id,
            "createdUtc": transcript.meta.created_utc,
            "text": tidy,
            "original": transcript.text,
        }),
        None => json!({
            "id": transcript.meta.id,
            "createdUtc": transcript.meta.created_utc,
            "text": transcript.text,
        }),
    }
}

/// Wraps a tool value in the MCP success result shape.
pub fn tool_result(value: Value) -> Value {
    let text = serde_json::to_string_pretty(&value).unwrap_or_else(|_| "null".to_string());
    json!({
        "content": [{ "type": "text", "text": text }],
        "structuredContent": value,
        "isError": false,
    })
}

/// Wraps a tool's own failure sentence in the MCP failure result shape.
pub fn tool_error(message: &str) -> Value {
    json!({
        "content": [{ "type": "text", "text": message }],
        "isError": true,
    })
}

fn bad_arguments(message: &str) -> (i64, String) {
    (-32602, message.to_string())
}

fn arguments_object<'a>(
    arguments: &'a Value,
    allowed: &[&str],
) -> Result<Option<&'a Map<String, Value>>, (i64, String)> {
    match arguments {
        Value::Null => Ok(None),
        Value::Object(object) => {
            for key in object.keys() {
                if !allowed.contains(&key.as_str()) {
                    return Err(bad_arguments(&format!("Unknown argument: {key}.")));
                }
            }
            Ok(Some(object))
        }
        _ => Err(bad_arguments("Tool arguments must be a JSON object.")),
    }
}

fn field<'a>(object: Option<&'a Map<String, Value>>, name: &str) -> Option<&'a Value> {
    object.and_then(|values| values.get(name))
}

fn whole_in_range(value: &Value, lowest: u32, highest: u32) -> Option<u32> {
    value
        .as_u64()
        .and_then(|number| u32::try_from(number).ok())
        .filter(|number| (*number >= lowest) && (*number <= highest))
}

fn entry_value(entry: &DictEntry) -> Value {
    json!({
        "word": entry.word,
        "heardAs": entry.heard_as,
        "source": source_name(entry.source),
    })
}

fn source_name(source: EntrySource) -> &'static str {
    match source {
        EntrySource::You => "you",
        EntrySource::Learned => "learned",
        EntrySource::Organisation => "organisation",
        EntrySource::Starter => "starter",
    }
}

/// The sentence for a tidy edit tool called while the switch is off.
const TIDY_EDIT_OFF: &str = "Changing tidy rules over MCP is turned off in Echo Voice's Settings.";

/// Said when a connected app tries to change a starting rule's text or options.
const STARTING_RULE_CHANGE: &str =
    "That is a starting rule. A connected app can switch it on or off and move it, but not change it.";

/// Said when a connected app tries to remove a starting rule.
const STARTING_RULE_REMOVE: &str =
    "That is a starting rule. A connected app can switch it on or off and move it, but not remove it.";

/// The rule kinds a connected app may add or change a rule to: the two fixed kinds exist only as starting rules.
fn addable_kind(value: &Value) -> Result<TidyKind, (i64, String)> {
    match value.as_str() {
        Some("remove") => Ok(TidyKind::Remove),
        Some("replace") => Ok(TidyKind::Replace),
        Some("pattern") => Ok(TidyKind::Pattern),
        Some("repeatedWords") => Ok(TidyKind::RepeatedWords),
        Some("layout") => Ok(TidyKind::Layout),
        Some("punctuation") => Ok(TidyKind::Punctuation),
        _ => Err(bad_arguments("The kind must be one of: remove, replace, pattern, repeatedWords, layout, punctuation.")),
    }
}

fn string_field(object: Option<&Map<String, Value>>, name: &str) -> Result<Option<String>, (i64, String)> {
    match field(object, name) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(bad_arguments(&format!("The {name} value must be a string."))),
    }
}

fn bool_field(object: Option<&Map<String, Value>>, name: &str) -> Result<Option<bool>, (i64, String)> {
    match field(object, name) {
        None => Ok(None),
        Some(Value::Bool(flag)) => Ok(Some(*flag)),
        Some(_) => Err(bad_arguments(&format!("The {name} value must be true or false."))),
    }
}

fn place_field(object: Option<&Map<String, Value>>, name: &str) -> Result<Option<usize>, (i64, String)> {
    match field(object, name) {
        None => Ok(None),
        Some(value) => match value.as_u64().and_then(|n| usize::try_from(n).ok()) {
            Some(place) => Ok(Some(place)),
            None => Err(bad_arguments(&format!("The {name} value must be a whole number, 0 or more."))),
        },
    }
}

fn id_field(object: Option<&Map<String, Value>>) -> Result<String, (i64, String)> {
    match field(object, "id") {
        Some(Value::String(id)) if !id.trim().is_empty() => Ok(id.clone()),
        _ => Err(bad_arguments("A rule id is required. Get it from tidy_rules_list.")),
    }
}

/// The fields that change a rule's text or options: a starting rule refuses a call that names any of them.
const RULE_CONTENT_FIELDS: [&str; 6] = ["kind", "find", "replace", "wholeWords", "matchCase", "note"];

/// Runs the four tools that change tidy rules. Checks the switch, then the argument shapes, then who made
/// the rule; every refusal that is not a bad argument is a tool error in plain words.
fn run_tidy_edit(host: &dyn ToolHost, name: &str, arguments: &Value) -> Result<Value, (i64, String)> {
    if !host.tidy_edit_allowed() {
        return Ok(tool_error(TIDY_EDIT_OFF));
    }
    match name {
        "tidy_rule_add" => {
            let object = arguments_object(
                arguments,
                &["kind", "find", "replace", "wholeWords", "matchCase", "note", "enabled", "position"],
            )?;
            let kind = match field(object, "kind") {
                Some(value) => addable_kind(value)?,
                None => return Err(bad_arguments("A kind is required: remove, replace, pattern, repeatedWords or layout.")),
            };
            let defaults = TidyRule::default();
            let rule = TidyRule {
                kind,
                find: string_field(object, "find")?.unwrap_or(defaults.find),
                replace: string_field(object, "replace")?.unwrap_or(defaults.replace),
                whole_words: bool_field(object, "wholeWords")?.unwrap_or(defaults.whole_words),
                match_case: bool_field(object, "matchCase")?.unwrap_or(defaults.match_case),
                note: string_field(object, "note")?.unwrap_or(defaults.note),
                enabled: bool_field(object, "enabled")?.unwrap_or(true),
                source: TidySource::Mcp,
                ..TidyRule::default()
            };
            let position = place_field(object, "position")?;
            let saved = match host.tidy_save(rule) {
                Ok((_, saved)) => saved,
                Err(message) => return Ok(tool_error(&message)),
            };
            if let Some(place) = position {
                if let Err(message) = host.tidy_move(&saved.id, place) {
                    return Ok(tool_error(&format!("The rule was added, but it could not be moved: {message}")));
                }
            }
            Ok(tool_result(rule_value(&saved)))
        }
        "tidy_rule_update" => {
            let object = arguments_object(
                arguments,
                &["id", "kind", "find", "replace", "wholeWords", "matchCase", "note", "enabled"],
            )?;
            let id = id_field(object)?;
            let kind = match field(object, "kind") {
                Some(value) => Some(addable_kind(value)?),
                None => None,
            };
            let find = string_field(object, "find")?;
            let replace = string_field(object, "replace")?;
            let whole_words = bool_field(object, "wholeWords")?;
            let match_case = bool_field(object, "matchCase")?;
            let note = string_field(object, "note")?;
            let enabled = bool_field(object, "enabled")?;
            let Some(mut rule) = host.tidy_rule(&id) else {
                return Ok(tool_error("There is no rule with that id."));
            };
            if rule.source == TidySource::BuiltIn
                && RULE_CONTENT_FIELDS.iter().any(|key| field(object, key).is_some())
            {
                return Ok(tool_error(STARTING_RULE_CHANGE));
            }
            if let Some(kind) = kind {
                rule.kind = kind;
            }
            if let Some(find) = find {
                rule.find = find;
            }
            if let Some(replace) = replace {
                rule.replace = replace;
            }
            if let Some(flag) = whole_words {
                rule.whole_words = flag;
            }
            if let Some(flag) = match_case {
                rule.match_case = flag;
            }
            if let Some(note) = note {
                rule.note = note;
            }
            if let Some(flag) = enabled {
                rule.enabled = flag;
            }
            match host.tidy_save(rule) {
                Ok((_, saved)) => Ok(tool_result(rule_value(&saved))),
                Err(message) => Ok(tool_error(&message)),
            }
        }
        "tidy_rule_move" => {
            let object = arguments_object(arguments, &["id", "toIndex"])?;
            let id = id_field(object)?;
            let to_index = match place_field(object, "toIndex")? {
                Some(place) => place,
                None => return Err(bad_arguments("The toIndex value is required: 0 is the top.")),
            };
            if host.tidy_rule(&id).is_none() {
                return Ok(tool_error("There is no rule with that id."));
            }
            match host.tidy_move(&id, to_index) {
                Ok(rules) => Ok(tool_result(json!({ "rules": rules }))),
                Err(message) => Ok(tool_error(&message)),
            }
        }
        _ => {
            let object = arguments_object(arguments, &["id"])?;
            let id = id_field(object)?;
            let Some(rule) = host.tidy_rule(&id) else {
                return Ok(tool_error("There is no rule with that id."));
            };
            if rule.source == TidySource::BuiltIn {
                return Ok(tool_error(STARTING_RULE_REMOVE));
            }
            match host.tidy_delete(&id) {
                Ok(rules) => Ok(tool_result(json!({ "removed": id, "rules": rules }))),
                Err(message) => Ok(tool_error(&message)),
            }
        }
    }
}

fn rule_value(rule: &TidyRule) -> Value {
    serde_json::to_value(rule).unwrap_or(Value::Null)
}
