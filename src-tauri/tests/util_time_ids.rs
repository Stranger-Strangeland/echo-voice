// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/util_time_ids.rs
// These integration tests cover UTC time formatting and parsing, the system clock, and transcript and dictionary identifiers.

use echo_voice_lib::util::ids::{next_entry_id, transcript_id};
use echo_voice_lib::util::time::{compact_utc, iso_utc, now_ms, parse_iso_utc};

const SAMPLE_MS: i64 = 1_796_981_415_000;

#[test]
fn iso_utc_at_the_unix_epoch() {
    assert_eq!(iso_utc(0), "1970-01-01T00:00:00Z");
}

#[test]
fn iso_utc_and_compact_utc_format_the_sample_time() {
    assert_eq!(iso_utc(SAMPLE_MS), "2026-12-11T09:30:15Z");
    assert_eq!(compact_utc(SAMPLE_MS), "20261211T093015Z");
}

#[test]
fn iso_utc_formats_a_leap_day() {
    assert_eq!(iso_utc(1_709_210_096_000), "2024-02-29T12:34:56Z");
}

#[test]
fn parse_iso_utc_accepts_whole_seconds_and_drops_a_fraction() {
    assert_eq!(parse_iso_utc("2026-12-11T09:30:15Z"), Some(SAMPLE_MS));
    assert_eq!(parse_iso_utc("2026-12-11T09:30:15.250Z"), Some(SAMPLE_MS));
}

#[test]
fn parse_iso_utc_rejects_other_forms_and_invalid_dates() {
    assert_eq!(parse_iso_utc("2026-12-11 09:30:15"), None);
    assert_eq!(parse_iso_utc(""), None);
    assert_eq!(parse_iso_utc("2026-13-01T00:00:00Z"), None);
}

#[test]
fn now_ms_is_within_one_year_of_the_sample_time() {
    let one_year_ms: i64 = 365 * 24 * 60 * 60 * 1_000;
    assert!(now_ms() > SAMPLE_MS - one_year_ms);
}

#[test]
fn transcript_id_uses_two_digits_and_wraps_at_one_hundred() {
    assert_eq!(
        transcript_id("20261211T093015Z", 7),
        "t-20261211T093015Z-07"
    );
    assert_eq!(
        transcript_id("20261211T093015Z", 107),
        "t-20261211T093015Z-07"
    );
}

#[test]
fn next_entry_id_follows_the_largest_number_for_its_prefix() {
    assert_eq!(next_entry_id("w", &[]), "w-1");
    let existing = vec![
        "w-2".to_string(),
        "w-10".to_string(),
        "org-40".to_string(),
    ];
    assert_eq!(next_entry_id("w", &existing), "w-11");
}
