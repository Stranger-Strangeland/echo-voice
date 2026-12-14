// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/settings_limits.rs
// Checks the retention steps and labels, the retention and hold-time clamps, and the settings ranges in `settings::limits`.

use echo_voice_lib::settings::limits::{
    clamp_hold_ms, clamp_retention, clamp_settings, retention_choices, retention_label,
    MAX_RETENTION_MINUTES, RETENTION_STEPS,
};
use echo_voice_lib::types::settings::Settings;

#[test]
fn retention_steps_are_the_sixteen_s4_values_in_order() {
    assert_eq!(
        RETENTION_STEPS,
        [1, 5, 15, 30, 60, 120, 240, 480, 720, 1440, 2880, 4320, 10080, 20160, 30240, 43200]
    );
    assert_eq!(MAX_RETENTION_MINUTES, 43_200);
}

#[test]
fn clamp_retention_holds_to_the_steps_and_the_maximum() {
    // 0 becomes 1; a value between steps becomes the step at or below it.
    assert_eq!(clamp_retention(0), 1);
    assert_eq!(clamp_retention(100), 60);
    assert_eq!(clamp_retention(4320), 4320);
    // A value above 43,200 becomes 43,200.
    assert_eq!(clamp_retention(86_400), 43_200);
}

#[test]
fn retention_label_names_the_step() {
    // The labels for the steps.
    assert_eq!(retention_label(1), "1 minute");
    assert_eq!(retention_label(60), "1 hour");
    assert_eq!(retention_label(4320), "3 days");
    assert_eq!(retention_label(43_200), "30 days");
    // 100 is not a step; its label is that of the step at or below it, 60.
    assert_eq!(retention_label(100), "1 hour");
}

#[test]
fn retention_choices_follow_the_cap() {
    // No cap: all sixteen steps.
    assert_eq!(retention_choices(None).len(), 16);

    // Cap 1440 (one day): the steps 1 to 1440, which is ten steps.
    let capped = retention_choices(Some(1440));
    assert_eq!(capped.len(), 10);
    assert_eq!(capped.last().copied(), Some(1440));

    // A cap of 0 is held to 1 minute, so only the first step is left.
    assert_eq!(retention_choices(Some(0)), vec![1_u32]);
}

#[test]
fn clamp_hold_ms_holds_to_200_to_1000_in_steps_of_100() {
    // 200 to 1,000 ms, rounded to the nearest 100.
    assert_eq!(clamp_hold_ms(50), 200);
    assert_eq!(clamp_hold_ms(449), 400);
    assert_eq!(clamp_hold_ms(450), 500);
    assert_eq!(clamp_hold_ms(5_000), 1_000);
}

#[test]
fn clamp_settings_holds_the_ranges() {
    // The ranges of each value, applied to the defaults.
    let mut settings = Settings::default();
    settings.max_recording_minutes = 0;
    settings.toast_seconds = 3;
    settings.learn_after = 9;

    let clamped = clamp_settings(&settings);
    assert_eq!(clamped.max_recording_minutes, 1);
    assert_eq!(clamped.toast_seconds, 5);
    assert_eq!(clamped.learn_after, 5);
}

#[test]
fn clamp_settings_keeps_toast_seconds_zero() {
    // 0 means stay until the person chooses, so it is kept.
    let mut settings = Settings::default();
    settings.toast_seconds = 0;
    assert_eq!(clamp_settings(&settings).toast_seconds, 0);
}
