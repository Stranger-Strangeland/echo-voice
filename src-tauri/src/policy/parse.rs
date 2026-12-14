// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/policy/parse.rs
//! Reads the organisation policy keys from JSON text or key and value pairs, reading bad values as their strictest.

use crate::settings::limits::MAX_RETENTION_MINUTES;
use crate::types::policy::{Allow, Policy, PolicyEntry, PolicyReport};
use serde_json::Value;

/// The fourteen policy keys, in the order of the specification (`mcp_tidy_edit` added 2026-12-14).
pub const POLICY_KEYS: [&str; 14] = [
    "mcp",
    "mcp_http",
    "mcp_dictionary_add",
    "mcp_tidy_edit",
    "max_retention",
    "default_retention",
    "auto_paste",
    "learn_from_other_apps",
    "learning",
    "model_download",
    "models_allowed",
    "cleanup_model",
    "model_folder",
    "dictionary_file",
];

/// The model read when `models_allowed` is not a list of strings.
const STRICT_MODEL: &str = "whisper-large-v3-turbo";

/// Reads a JSON object key by key; any other text gives an empty policy and one problem line.
pub fn parse_policy_json(text: &str, source: &str) -> PolicyReport {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(map)) => {
            let pairs: Vec<(String, Value)> =
                map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            policy_from_pairs(&pairs, source)
        }
        Ok(_) => PolicyReport {
            problems: vec![format!(
                "{source} could not be read: it is not a JSON object. Ask your IT team to check the file."
            )],
            ..PolicyReport::default()
        },
        Err(e) => PolicyReport {
            problems: vec![format!(
                "{source} could not be read: {e}. Ask your IT team to check the file."
            )],
            ..PolicyReport::default()
        },
    }
}

/// The same reading from key and value pairs, used by the registry and managed-preference readers.
pub fn policy_from_pairs(pairs: &[(String, Value)], source: &str) -> PolicyReport {
    let mut report = PolicyReport::default();
    for (key, _) in pairs {
        if !POLICY_KEYS.contains(&key.as_str()) {
            report.problems.push(format!(
                "The key {key} in {source} is not a policy key, so it is ignored."
            ));
        }
    }
    for key in POLICY_KEYS {
        // CHOICE: when a key appears twice, the last one is used; null means not set.
        let value = match pairs.iter().rev().find(|(k, _)| k == key) {
            Some((_, v)) if !v.is_null() => v,
            _ => continue,
        };
        let shown = read_key(&mut report.policy, key, value, source, &mut report.problems);
        if let Some(text) = shown {
            report.entries.push(PolicyEntry {
                key: key.to_string(),
                value: text,
                source: source.to_string(),
            });
        }
    }
    report
}

/// "off", "allowed" or "not set".
pub fn allow_text(value: Option<Allow>) -> &'static str {
    match value {
        Some(Allow::Off) => "off",
        Some(Allow::Allowed) => "allowed",
        None => "not set",
    }
}

fn bad(problems: &mut Vec<String>, key: &str, source: &str, strictest: &str) {
    problems.push(format!(
        "The value of {key} in {source} is not valid, so it is read as {strictest}."
    ));
}

fn read_allow(value: &Value, key: &str, source: &str, problems: &mut Vec<String>) -> Allow {
    match value.as_str() {
        Some("off") => Allow::Off,
        Some("allowed") => Allow::Allowed,
        _ => {
            bad(problems, key, source, "off");
            Allow::Off
        }
    }
}

fn read_minutes(value: &Value, key: &str, source: &str, problems: &mut Vec<String>) -> u32 {
    match value.as_u64() {
        Some(n) if n >= 1 && n <= u64::from(MAX_RETENTION_MINUTES) => n as u32,
        _ => {
            bad(problems, key, source, "1");
            1
        }
    }
}

fn read_key(
    policy: &mut Policy,
    key: &str,
    value: &Value,
    source: &str,
    problems: &mut Vec<String>,
) -> Option<String> {
    match key {
        "mcp" | "mcp_http" | "mcp_dictionary_add" | "mcp_tidy_edit" | "auto_paste" | "learn_from_other_apps"
        | "learning" | "model_download" | "cleanup_model" => {
            let a = Some(read_allow(value, key, source, problems));
            match key {
                "mcp" => policy.mcp = a,
                "mcp_http" => policy.mcp_http = a,
                "mcp_dictionary_add" => policy.mcp_dictionary_add = a,
                "mcp_tidy_edit" => policy.mcp_tidy_edit = a,
                "auto_paste" => policy.auto_paste = a,
                "learn_from_other_apps" => policy.learn_from_other_apps = a,
                "learning" => policy.learning = a,
                "model_download" => policy.model_download = a,
                _ => policy.cleanup_model = a,
            }
            Some(allow_text(a).to_string())
        }
        "max_retention" => {
            let n = read_minutes(value, key, source, problems);
            policy.max_retention = Some(n);
            Some(n.to_string())
        }
        "default_retention" => {
            let n = read_minutes(value, key, source, problems);
            policy.default_retention = Some(n);
            Some(n.to_string())
        }
        "models_allowed" => {
            let list: Option<Vec<String>> = value.as_array().and_then(|items| {
                items.iter().map(|v| v.as_str().map(str::to_string)).collect()
            });
            let list = list.unwrap_or_else(|| {
                bad(problems, key, source, STRICT_MODEL);
                vec![STRICT_MODEL.to_string()]
            });
            let shown = list.join(", ");
            policy.models_allowed = Some(list);
            Some(shown)
        }
        "model_folder" | "dictionary_file" => match value.as_str() {
            Some(path) => {
                if key == "model_folder" {
                    policy.model_folder = Some(path.to_string());
                } else {
                    policy.dictionary_file = Some(path.to_string());
                }
                Some(path.to_string())
            }
            None => {
                problems.push(format!(
                    "The value of {key} in {source} is not a path, so it is ignored."
                ));
                None
            }
        },
        _ => None,
    }
}
