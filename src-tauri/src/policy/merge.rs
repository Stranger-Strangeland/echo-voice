// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/policy/merge.rs
//! Combines the policy reports of two sources into one, keeping the strictest value of each key.

use crate::types::policy::{Allow, Policy, PolicyEntry, PolicyReport};

/// The stricter of two on-off values: "off" beats "allowed", and a value beats not set.
pub fn stricter_allow(a: Option<Allow>, b: Option<Allow>) -> Option<Allow> {
    match (a, b) {
        (Some(Allow::Off), _) | (_, Some(Allow::Off)) => Some(Allow::Off),
        (Some(Allow::Allowed), _) | (_, Some(Allow::Allowed)) => Some(Allow::Allowed),
        (None, None) => None,
    }
}

fn smaller(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, None) => x,
        (None, y) => y,
    }
}

fn both_lists(a: &Option<Vec<String>>, b: &Option<Vec<String>>) -> Option<Vec<String>> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.iter().filter(|id| y.contains(id)).cloned().collect()),
        (Some(x), None) => Some(x.clone()),
        (None, y) => y.clone(),
    }
}

fn merge_policies(first: &Policy, second: &Policy) -> Policy {
    Policy {
        mcp: stricter_allow(first.mcp, second.mcp),
        mcp_http: stricter_allow(first.mcp_http, second.mcp_http),
        mcp_dictionary_add: stricter_allow(first.mcp_dictionary_add, second.mcp_dictionary_add),
        mcp_tidy_edit: stricter_allow(first.mcp_tidy_edit, second.mcp_tidy_edit),
        max_retention: smaller(first.max_retention, second.max_retention),
        default_retention: smaller(first.default_retention, second.default_retention),
        auto_paste: stricter_allow(first.auto_paste, second.auto_paste),
        learn_from_other_apps: stricter_allow(first.learn_from_other_apps, second.learn_from_other_apps),
        learning: stricter_allow(first.learning, second.learning),
        model_download: stricter_allow(first.model_download, second.model_download),
        models_allowed: both_lists(&first.models_allowed, &second.models_allowed),
        cleanup_model: stricter_allow(first.cleanup_model, second.cleanup_model),
        // For a path the first source's value is kept.
        model_folder: first.model_folder.clone().or_else(|| second.model_folder.clone()),
        dictionary_file: first.dictionary_file.clone().or_else(|| second.dictionary_file.clone()),
    }
}

fn allow_word(value: Option<Allow>) -> Option<String> {
    value.map(|v| if v == Allow::Off { "off" } else { "allowed" }.to_string())
}

/// The value in force for a key, written as text.
fn value_in_force(policy: &Policy, key: &str) -> Option<String> {
    match key {
        "mcp" => allow_word(policy.mcp),
        "mcp_http" => allow_word(policy.mcp_http),
        "mcp_dictionary_add" => allow_word(policy.mcp_dictionary_add),
        "mcp_tidy_edit" => allow_word(policy.mcp_tidy_edit),
        "max_retention" => policy.max_retention.map(|n| n.to_string()),
        "default_retention" => policy.default_retention.map(|n| n.to_string()),
        "auto_paste" => allow_word(policy.auto_paste),
        "learn_from_other_apps" => allow_word(policy.learn_from_other_apps),
        "learning" => allow_word(policy.learning),
        "model_download" => allow_word(policy.model_download),
        // CHOICE: a list is shown as its ids joined by ", ".
        "models_allowed" => policy.models_allowed.as_ref().map(|l| l.join(", ")),
        "cleanup_model" => allow_word(policy.cleanup_model),
        "model_folder" => policy.model_folder.clone(),
        "dictionary_file" => policy.dictionary_file.clone(),
        _ => None,
    }
}

fn source_of<'a>(report: &'a PolicyReport, key: &str) -> Option<&'a str> {
    report.entries.iter().find(|e| e.key == key).map(|e| e.source.as_str())
}

fn merge_entries(first: &PolicyReport, second: &PolicyReport, merged: &Policy) -> Vec<PolicyEntry> {
    // CHOICE: the first source's entries keep their order, then the second's own keys follow.
    let mut entries: Vec<PolicyEntry> = Vec::new();
    for entry in &first.entries {
        match second.entries.iter().find(|e| e.key == entry.key) {
            Some(other) => {
                let value = value_in_force(merged, &entry.key).unwrap_or_else(|| entry.value.clone());
                let source = if other.source == entry.source {
                    entry.source.clone()
                } else {
                    format!("{} and {}", entry.source, other.source)
                };
                entries.push(PolicyEntry { key: entry.key.clone(), value, source });
            }
            None => entries.push(entry.clone()),
        }
    }
    for entry in &second.entries {
        if !first.entries.iter().any(|e| e.key == entry.key) {
            entries.push(entry.clone());
        }
    }
    entries
}

fn path_note(
    key: &str,
    a: &Option<String>,
    b: &Option<String>,
    first: &PolicyReport,
    second: &PolicyReport,
) -> Option<String> {
    match (a, b) {
        (Some(x), Some(y)) if x != y => {
            let from_first = source_of(first, key).unwrap_or("the first source");
            let from_second = source_of(second, key).unwrap_or("the second source");
            Some(format!(
                "{key} is set in {from_first} and in {from_second}; the value {x} from {from_first} is used and {y} from {from_second} is ignored."
            ))
        }
        _ => None,
    }
}

/// Merges two reports: strictest value per key, one entry per key with both sources joined by " and ", and the problems of both plus a note for each path set twice.
pub fn merge_reports(first: &PolicyReport, second: &PolicyReport) -> PolicyReport {
    let policy = merge_policies(&first.policy, &second.policy);
    let entries = merge_entries(first, second, &policy);
    let mut problems: Vec<String> = first.problems.clone();
    problems.extend(second.problems.iter().cloned());
    let notes = [
        path_note("model_folder", &first.policy.model_folder, &second.policy.model_folder, first, second),
        path_note("dictionary_file", &first.policy.dictionary_file, &second.policy.dictionary_file, first, second),
    ];
    problems.extend(notes.into_iter().flatten());
    PolicyReport { policy, entries, problems }
}
