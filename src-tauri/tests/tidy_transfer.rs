// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/tidy_transfer.rs
// Export and import of the tidy rules (2026-12-14). Pure functions first, then the import
// through `tidy::ops` against a state in a temp folder (never the real data folder).

use std::path::PathBuf;

use echo_voice_lib::app::state::{lock, new_state, AppState};
use echo_voice_lib::tidy::builtin::{builtin_rules, BUILTIN_FILLERS, BUILTIN_SPACING};
use echo_voice_lib::tidy::ops;
use echo_voice_lib::tidy::store::{load_tidy_rules, save_tidy_rules};
use echo_voice_lib::tidy::transfer::{export_text, parse_import};
use echo_voice_lib::types::policy::PolicyReport;
use echo_voice_lib::types::settings::Settings;
use echo_voice_lib::types::tidy::{TidyKind, TidyRule, TidySource};
use echo_voice_lib::util::paths::paths_in;
use serde_json::{json, Value};

const NOW: i64 = 1_797_300_000_000;

fn own_rule(id: &str, find: &str, replace: &str) -> TidyRule {
    let mut rule = builtin_rules()[0].clone();
    rule.id = id.to_string();
    rule.kind = TidyKind::Replace;
    rule.find = find.to_string();
    rule.replace = replace.to_string();
    rule.note = "mine".to_string();
    rule.source = TidySource::Person;
    rule.hits = 7;
    rule
}

fn table() -> Vec<TidyRule> {
    let mut rules = builtin_rules();
    rules[0].enabled = false;
    rules[0].hits = 12;
    rules.push(own_rule("r-1", "NCP", "MCP"));
    rules
}

#[test]
fn export_then_import_gives_the_same_table_with_hits_at_zero() {
    let text = export_text(&table(), NOW).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(file["format"], "echo-voice-tidy-rules");
    assert!(file["exportedUtc"].as_str().unwrap().ends_with('Z'));
    let back = parse_import(&text, NOW).unwrap();
    assert_eq!(back.len(), table().len());
    assert!(back.iter().all(|r| r.hits == 0));
    let fillers = back.iter().find(|r| r.id == BUILTIN_FILLERS).unwrap();
    assert!(!fillers.enabled, "the file's switch is kept");
    let mine = back.iter().find(|r| r.id == "r-1").unwrap();
    assert_eq!((mine.find.as_str(), mine.replace.as_str(), mine.note.as_str()), ("NCP", "MCP", "mine"));
    assert_eq!(mine.source, TidySource::Person);
}

#[test]
fn a_file_of_another_kind_is_refused() {
    assert!(parse_import("not json", NOW).unwrap_err().contains("not readable JSON"));
    let other = json!({ "format": "something-else", "version": 3, "rules": [] }).to_string();
    assert!(parse_import(&other, NOW).unwrap_err().contains("not an Echo Voice tidy rules file"));
    let newer = json!({ "format": "echo-voice-tidy-rules", "version": 99, "rules": [] }).to_string();
    assert!(parse_import(&newer, NOW).unwrap_err().contains("newer Echo Voice"));
}

#[test]
fn a_bad_pattern_is_refused_and_named() {
    let mut bad = own_rule("r-9", "(unclosed", "");
    bad.kind = TidyKind::Pattern;
    let mut rules = builtin_rules();
    rules.push(bad);
    let text = export_text(&rules, NOW).unwrap();
    let reason = parse_import(&text, NOW).unwrap_err();
    assert!(reason.contains("(unclosed"), "{reason}");
}

#[test]
fn starting_rules_left_out_of_the_file_are_put_back_in_place() {
    let text = json!({
        "format": "echo-voice-tidy-rules", "version": 3,
        "rules": [ { "id": "r-1", "kind": "replace", "find": "NCP", "replace": "MCP", "source": "person" } ]
    })
    .to_string();
    let back = parse_import(&text, NOW).unwrap();
    for start in builtin_rules() {
        assert!(back.iter().any(|r| r.id == start.id), "{} is back", start.id);
    }
    assert!(back.iter().any(|r| r.id == "r-1"));
}

#[test]
fn a_starting_rules_kind_cannot_change_and_unknown_starting_ids_are_refused() {
    let mut rules = builtin_rules();
    let spacing = rules.iter_mut().find(|r| r.id == BUILTIN_SPACING).unwrap();
    spacing.kind = TidyKind::Remove;
    spacing.find = "x".into();
    let reason = parse_import(&export_text(&rules, NOW).unwrap(), NOW).unwrap_err();
    assert!(reason.contains("kind of a starting rule"), "{reason}");

    let mut rules = builtin_rules();
    rules[0].id = "builtin-from-the-future".into();
    let reason = parse_import(&export_text(&rules, NOW).unwrap(), NOW).unwrap_err();
    assert!(reason.contains("does not know"), "{reason}");
}

#[test]
fn clashing_ids_get_new_ones_and_a_built_in_source_on_an_own_rule_becomes_person() {
    let mut a = own_rule("r-1", "one", "1");
    a.source = TidySource::BuiltIn;
    let b = own_rule("r-1", "two", "2");
    let mut rules = builtin_rules();
    rules.push(a);
    rules.push(b);
    let back = parse_import(&export_text(&rules, NOW).unwrap(), NOW).unwrap();
    let own: Vec<&TidyRule> = back.iter().filter(|r| !r.id.starts_with("builtin-")).collect();
    assert_eq!(own.len(), 2);
    assert_ne!(own[0].id, own[1].id);
    assert!(own.iter().all(|r| r.source == TidySource::Person));
}

fn temp_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("echo-voice-tidy-transfer-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn state_in(folder: &PathBuf) -> AppState {
    let state = new_state(paths_in(folder.clone()), None, Settings::default(), PolicyReport::default());
    *lock(&state.tidy_rules) = builtin_rules();
    state
}

#[test]
fn import_keeps_a_copy_of_the_old_rules_and_writes_the_new_ones() {
    let folder = temp_folder("backup");
    let state = state_in(&folder);
    let path = state.paths.tidy_rules_file.clone();
    save_tidy_rules(&path, &builtin_rules()).unwrap();

    let text = export_text(&table(), NOW).unwrap();
    let rules = ops::import_rules(&state, &text).unwrap();
    assert!(rules.iter().any(|r| r.id == "r-1"));
    assert_eq!(*lock(&state.tidy_rules), rules);
    assert_eq!(load_tidy_rules(&path), rules);

    let mut backup = path.as_os_str().to_os_string();
    backup.push(".before-import");
    let before = load_tidy_rules(&PathBuf::from(backup));
    assert!(!before.iter().any(|r| r.id == "r-1"), "the copy is the table from before the import");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_refused_import_changes_nothing() {
    let folder = temp_folder("refused");
    let state = state_in(&folder);
    let before = lock(&state.tidy_rules).clone();
    assert!(ops::import_rules(&state, "{}").is_err());
    assert_eq!(*lock(&state.tidy_rules), before);
    assert!(!state.paths.tidy_rules_file.exists());
    let _ = std::fs::remove_dir_all(&folder);
}
