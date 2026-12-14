// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/settings_effective.rs
// Tests the effective settings after the organisation policy is applied.

use echo_voice_lib::settings::effective::{apply_policy, keep_locked, model_allowed, LOCK_NAMES};
use echo_voice_lib::types::policy::{Allow, Policy};
use echo_voice_lib::types::settings::Settings;

#[test]
fn empty_policy_locks_nothing() {
    let settings = Settings::default();
    let policy = Policy::default();
    let installed = vec!["whisper-large-v3-turbo".to_string()];
    let effective = apply_policy(&settings, &policy, &installed);
    assert!(effective.locked.is_empty());
    assert_eq!(effective.settings, settings);
    assert!(effective.download_allowed);
    assert!(effective.tidy_allowed);
}

#[test]
fn mcp_off_locks_mcp_fields() {
    let mut settings = Settings::default();
    settings.mcp_on = true;
    let mut policy = Policy::default();
    policy.mcp = Some(Allow::Off);
    let installed = vec!["whisper-large-v3-turbo".to_string()];
    let effective = apply_policy(&settings, &policy, &installed);
    assert!(!effective.settings.mcp_on);
    assert!(!effective.settings.mcp_http_on);
    assert!(!effective.settings.mcp_dictionary_add);
    assert!(effective.locked.contains(&"mcpOn".to_string()));
    assert!(effective.locked.contains(&"mcpHttpOn".to_string()));
    assert!(effective.locked.contains(&"mcpDictionaryAdd".to_string()));
    assert!(!effective.settings.mcp_tidy_edit);
    assert!(effective.locked.contains(&"mcpTidyEdit".to_string()));
}

#[test]
fn mcp_tidy_edit_off_locks_that_switch_alone() {
    let mut settings = Settings::default();
    settings.mcp_on = true;
    settings.mcp_tidy_edit = true;
    settings.mcp_dictionary_add = true;
    let mut policy = Policy::default();
    policy.mcp_tidy_edit = Some(Allow::Off);
    let installed = vec!["whisper-large-v3-turbo".to_string()];
    let effective = apply_policy(&settings, &policy, &installed);
    assert!(effective.settings.mcp_on);
    assert!(effective.settings.mcp_dictionary_add);
    assert!(!effective.settings.mcp_tidy_edit);
    assert_eq!(effective.locked, vec!["mcpTidyEdit".to_string()]);
    // A locked field keeps its old value when the window tries to change it.
    let mut wanted = settings.clone();
    wanted.mcp_tidy_edit = true;
    let mut old = settings.clone();
    old.mcp_tidy_edit = false;
    assert!(!keep_locked(&old, &wanted, &effective.locked).mcp_tidy_edit);
}

#[test]
fn max_retention_1440_gives_ten_choices() {
    let mut settings = Settings::default();
    settings.retention_minutes = 4320;
    let mut policy = Policy::default();
    policy.max_retention = Some(1440);
    let installed = vec!["whisper-large-v3-turbo".to_string()];
    let effective = apply_policy(&settings, &policy, &installed);
    assert_eq!(effective.settings.retention_minutes, 1440);
    assert_eq!(effective.retention_choices.len(), 10);
    assert!(!effective.locked.contains(&"retentionMinutes".to_string()));
}

#[test]
fn max_retention_1_locks_retention() {
    let mut settings = Settings::default();
    settings.retention_minutes = 4320;
    let mut policy = Policy::default();
    policy.max_retention = Some(1);
    let installed = vec!["whisper-large-v3-turbo".to_string()];
    let effective = apply_policy(&settings, &policy, &installed);
    assert_eq!(effective.settings.retention_minutes, 1);
    assert_eq!(effective.retention_choices.len(), 1);
    assert!(effective.locked.contains(&"retentionMinutes".to_string()));
}

#[test]
fn learning_off_locks_learning_and_watch() {
    let settings = Settings::default();
    let mut policy = Policy::default();
    policy.learning = Some(Allow::Off);
    let installed = vec!["whisper-large-v3-turbo".to_string()];
    let effective = apply_policy(&settings, &policy, &installed);
    assert!(!effective.settings.learning_on);
    assert!(!effective.settings.watch_other_apps);
    assert!(effective.locked.contains(&"learningOn".to_string()));
    assert!(effective.locked.contains(&"watchOtherApps".to_string()));
}

#[test]
fn auto_paste_and_tidy_off_lock() {
    let settings = Settings::default();
    let mut policy = Policy::default();
    policy.auto_paste = Some(Allow::Off);
    policy.cleanup_model = Some(Allow::Off);
    let installed = vec!["whisper-large-v3-turbo".to_string()];
    let effective = apply_policy(&settings, &policy, &installed);
    assert!(!effective.settings.auto_paste);
    assert!(effective.locked.contains(&"autoPaste".to_string()));
    // The policy key keeps the name `cleanup_model`; "off" now locks the tidy switch off.
    assert!(!effective.tidy_allowed);
    assert!(!effective.settings.tidy_on);
    assert!(effective.locked.contains(&"tidyOn".to_string()));
}

#[test]
fn models_allowed_switches_model_id() {
    let mut settings = Settings::default();
    settings.model_id = "whisper-large-v3-turbo".to_string();
    let mut policy = Policy::default();
    policy.models_allowed = Some(vec!["kb-whisper-large".to_string()]);
    let installed = vec![
        "whisper-large-v3-turbo".to_string(),
        "kb-whisper-large".to_string(),
    ];
    let effective = apply_policy(&settings, &policy, &installed);
    assert_eq!(effective.settings.model_id, "kb-whisper-large");
    assert!(!model_allowed(&policy, "whisper-large-v3-turbo", &installed));
}

#[test]
fn models_allowed_keeps_whisper_large_when_no_allowed_installed() {
    let settings = Settings::default();
    let mut policy = Policy::default();
    policy.models_allowed = Some(vec!["kb-whisper-large".to_string()]);
    let installed = vec!["whisper-large-v3-turbo".to_string()];
    assert!(model_allowed(&policy, "whisper-large-v3-turbo", &installed));
}

#[test]
fn keep_locked_keeps_old_value() {
    let mut old = Settings::default();
    old.auto_paste = false;
    let mut new = Settings::default();
    new.auto_paste = true;
    new.max_recording_minutes = 45;
    let locked = vec!["autoPaste".to_string()];
    let result = keep_locked(&old, &new, &locked);
    assert!(!result.auto_paste);
    assert_eq!(result.max_recording_minutes, 45);
}

#[test]
fn lock_names_are_y5s_eight_and_the_tidy_edit_lock() {
    assert_eq!(
        LOCK_NAMES,
        [
            "mcpOn",
            "mcpHttpOn",
            "mcpDictionaryAdd",
            "mcpTidyEdit",
            "retentionMinutes",
            "autoPaste",
            "watchOtherApps",
            "learningOn",
            "tidyOn",
        ]
    );
}
