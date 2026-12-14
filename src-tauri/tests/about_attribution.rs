// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/about_attribution.rs
// Holds the About screen's first licence line to the attribution that NOTICE's section 7(b) term requires,
// word for word, so it cannot drift. The expected text is written out here on purpose, not taken from the code.

use echo_voice_lib::app::commands_settings::about_licences;

const REQUIRED: &str = "Echo Voice by Ridgelines Research (https://ridgelines.au)";

#[test]
fn first_licence_line_is_the_attribution() {
    let licences = about_licences();
    let first = licences.first().expect("the About panel lists at least one licence");
    assert_eq!(first.name, REQUIRED);
    assert_eq!(first.licence, "GPL-3.0-only");
}

#[test]
fn notice_carries_the_same_attribution() {
    let notice = include_str!("../../NOTICE");
    assert!(notice.contains(REQUIRED), "NOTICE no longer carries the attribution line");
}
