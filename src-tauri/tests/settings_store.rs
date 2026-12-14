// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/settings_store.rs
// Tests settings loading, clamping and saving, plus atomic text file helpers.

use echo_voice_lib::settings::store::{load_settings, save_settings};
use echo_voice_lib::types::settings::Settings;
use echo_voice_lib::util::atomic::{append_line, read_text};
use std::path::PathBuf;

fn temp_folder(test_name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!(
        "echo-voice-{test_name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn load_settings_of_missing_file_is_default() {
    let folder = temp_folder("load_settings_of_missing_file_is_default");
    let path = folder.join("settings.json");

    assert_eq!(load_settings(&path), Settings::default());

    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn load_settings_of_invalid_json_is_default() {
    let folder = temp_folder("load_settings_of_invalid_json_is_default");
    let path = folder.join("settings.json");
    std::fs::write(&path, "not json").unwrap();

    assert_eq!(load_settings(&path), Settings::default());

    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn save_then_load_gives_same_settings() {
    let folder = temp_folder("save_then_load_gives_same_settings");
    let path = folder.join("settings.json");
    let mut settings = Settings::default();
    settings.retention_minutes = 60;
    settings.hotkeys.toggle = "Control+Shift+D".to_string();

    save_settings(&path, &settings).unwrap();
    assert_eq!(load_settings(&path), settings);

    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn hand_written_values_are_clamped() {
    let folder = temp_folder("hand_written_values_are_clamped");
    let path = folder.join("settings.json");
    std::fs::write(
        &path,
        r#"{"retentionMinutes":86400,"hotkeys":{"holdMs":450}}"#,
    )
    .unwrap();

    let settings = load_settings(&path);
    assert_eq!(settings.retention_minutes, 43_200);
    assert_eq!(settings.hotkeys.hold_ms, 500);

    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn saving_leaves_no_tmp_file() {
    let folder = temp_folder("saving_leaves_no_tmp_file");
    let path = folder.join("settings.json");

    save_settings(&path, &Settings::default()).unwrap();

    assert!(path.exists());
    assert!(!folder.join("settings.json.tmp").exists());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn read_text_missing_and_append_line_twice() {
    let folder = temp_folder("read_text_missing_and_append_line_twice");
    let path = folder.join("notes.txt");

    assert_eq!(read_text(&path).unwrap(), None);
    append_line(&path, "one").unwrap();
    append_line(&path, "two").unwrap();
    assert_eq!(read_text(&path).unwrap(), Some("one\ntwo\n".to_string()));

    std::fs::remove_dir_all(folder).unwrap();
}
