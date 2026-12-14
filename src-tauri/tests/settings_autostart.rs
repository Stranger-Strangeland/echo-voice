// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/settings_autostart.rs
// Tests when start at login is written to the system: at start-up and when the wish changes, not on every save.

use echo_voice_lib::app::settings_flow::autostart_needs_change;

#[test]
fn nothing_applied_yet_writes_either_wish() {
    assert!(autostart_needs_change(-1, true));
    assert!(autostart_needs_change(-1, false));
}

#[test]
fn an_unchanged_wish_is_not_written_again() {
    assert!(!autostart_needs_change(1, true));
    assert!(!autostart_needs_change(0, false));
}

#[test]
fn a_changed_wish_is_written() {
    assert!(autostart_needs_change(1, false));
    assert!(autostart_needs_change(0, true));
}
