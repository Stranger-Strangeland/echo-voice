// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/policy_merge.rs
// Tests merging organisation policy reports and choosing the stricter on-off value.

use echo_voice_lib::policy::merge::{merge_reports, stricter_allow};
use echo_voice_lib::policy::parse::parse_policy_json;
use echo_voice_lib::types::policy::Allow;

#[test]
fn stricter_allow_off_beats_allowed_and_none_keeps_the_other_value() {
    assert_eq!(stricter_allow(Some(Allow::Off), Some(Allow::Allowed)), Some(Allow::Off));
    assert_eq!(stricter_allow(None, Some(Allow::Allowed)), Some(Allow::Allowed));
    assert_eq!(stricter_allow(None, None), None);
}

#[test]
fn max_retention_uses_the_smaller_number_and_joins_sources() {
    let registry = parse_policy_json("{\"max_retention\": 4320}", "registry");
    let file = parse_policy_json("{\"max_retention\": 1440}", "file");

    let merged = merge_reports(&registry, &file);

    assert_eq!(merged.policy.max_retention, Some(1440));
    let entries: Vec<_> = merged.entries.iter().filter(|entry| entry.key == "max_retention").collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].value, "1440");
    assert_eq!(entries[0].source, "registry and file");
}

#[test]
fn models_allowed_keeps_only_ids_in_both_lists() {
    let registry = parse_policy_json("{\"models_allowed\": [\"a\", \"b\"]}", "registry");
    let file = parse_policy_json("{\"models_allowed\": [\"b\", \"c\"]}", "file");

    let merged = merge_reports(&registry, &file);

    assert_eq!(merged.policy.models_allowed, Some(vec!["b".to_string()]));
}

#[test]
fn dictionary_file_keeps_the_first_path_and_notes_the_other() {
    let registry = parse_policy_json("{\"dictionary_file\": \"x.txt\"}", "registry");
    let file = parse_policy_json("{\"dictionary_file\": \"y.txt\"}", "file");

    let merged = merge_reports(&registry, &file);

    assert_eq!(merged.policy.dictionary_file, Some("x.txt".to_string()));
    assert!(merged.problems.iter().any(|problem| problem.contains("y.txt")));
}

#[test]
fn a_key_in_one_source_only_keeps_its_value_and_source() {
    let registry = parse_policy_json("{\"mcp\": \"off\"}", "registry");
    let file = parse_policy_json("{\"auto_paste\": \"allowed\"}", "file");

    let merged = merge_reports(&registry, &file);

    assert_eq!(merged.policy.mcp, Some(Allow::Off));
    let entry = merged.entries.iter().find(|entry| entry.key == "mcp").unwrap();
    assert_eq!(entry.value, "off");
    assert_eq!(entry.source, "registry");
}

#[test]
fn problems_of_both_reports_are_kept() {
    let registry = parse_policy_json("{\"colour\": \"red\"}", "registry");
    let file = parse_policy_json("{\"shape\": \"round\"}", "file");
    let registry_problem = registry.problems[0].clone();
    let file_problem = file.problems[0].clone();

    let merged = merge_reports(&registry, &file);

    assert_eq!(merged.problems.len(), 2);
    assert!(merged.problems.contains(&registry_problem));
    assert!(merged.problems.contains(&file_problem));
}
