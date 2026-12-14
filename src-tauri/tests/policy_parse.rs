// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/policy_parse.rs
// Tests organisation policy JSON parsing, strict fallbacks, problem reports and key order.

use echo_voice_lib::policy::parse::{allow_text, parse_policy_json, POLICY_KEYS};
use echo_voice_lib::types::policy::{Allow, Policy};

#[test]
fn valid_values_and_entries() {
    let report = parse_policy_json(r#"{"mcp": "off", "max_retention": 1440}"#, "test.json");

    assert_eq!(report.policy.mcp, Some(Allow::Off));
    assert_eq!(report.policy.max_retention, Some(1440));
    assert!(report.problems.is_empty());
    assert_eq!(report.entries.len(), 2);
    assert_eq!(report.entries[0].key, "mcp");
    assert_eq!(report.entries[1].key, "max_retention");
    assert!(report.entries.iter().all(|entry| entry.source == "test.json"));
}

#[test]
fn bad_allow_becomes_off_and_reports_problem() {
    let report = parse_policy_json(r#"{"mcp": "maybe"}"#, "test.json");

    assert_eq!(report.policy.mcp, Some(Allow::Off));
    assert_eq!(report.problems.len(), 1);
    assert!(report.problems[0].contains("mcp"));
    assert!(report.problems[0].contains("test.json"));
}

#[test]
fn bad_retention_becomes_one_and_reports_problem() {
    for text in [r#"{"max_retention": 0}"#, r#"{"max_retention": "a week"}"#] {
        let report = parse_policy_json(text, "test.json");

        assert_eq!(report.policy.max_retention, Some(1));
        assert_eq!(report.problems.len(), 1);
        assert!(report.problems[0].contains("max_retention"));
        assert!(report.problems[0].contains("test.json"));
    }
}

#[test]
fn bad_models_allowed_becomes_default_and_reports_problem() {
    let report = parse_policy_json(r#"{"models_allowed": "all"}"#, "test.json");

    assert_eq!(
        report.policy.models_allowed,
        Some(vec!["whisper-large-v3-turbo".to_string()])
    );
    assert_eq!(report.problems.len(), 1);
    assert!(report.problems[0].contains("models_allowed"));
    assert!(report.problems[0].contains("test.json"));
}

#[test]
fn unknown_key_is_ignored_and_reported() {
    let report = parse_policy_json(r#"{"colour": "red"}"#, "test.json");

    assert_eq!(report.policy, Policy::default());
    assert!(report.entries.is_empty());
    assert_eq!(report.problems.len(), 1);
    assert!(report.problems[0].contains("colour"));
}

#[test]
fn non_object_json_is_empty_and_reported() {
    for text in ["[1, 2]", "not json"] {
        let report = parse_policy_json(text, "test.json");

        assert_eq!(report.policy, Policy::default());
        assert!(report.entries.is_empty());
        assert_eq!(report.problems.len(), 1);
    }
}

#[test]
fn policy_keys_match_spec_order() {
    assert_eq!(
        POLICY_KEYS,
        [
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
        ]
    );
}

#[test]
fn allow_text_names_each_state() {
    assert_eq!(allow_text(Some(Allow::Off)), "off");
    assert_eq!(allow_text(Some(Allow::Allowed)), "allowed");
    assert_eq!(allow_text(None), "not set");
}
