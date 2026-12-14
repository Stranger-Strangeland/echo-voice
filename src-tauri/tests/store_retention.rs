// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/store_retention.rs
// Tests the retention rules of src-tauri/src/store/retention.rs and the meta builder of src-tauri/src/store/index.rs.

use echo_voice_lib::store::index::make_meta;
use echo_voice_lib::store::retention::{
    count_older_than, expired_ids, is_expired, sweep_interval_ms,
};
use echo_voice_lib::types::transcript::TranscriptMeta;

// The time the block fixes: 2026-12-11T09:30:15Z.
const NOW_MS: i64 = 1_796_981_415_000;
const MINUTE_MS: i64 = 60_000;

/// A meta made `minutes_ago` minutes before NOW_MS.
fn meta_minutes_ago(id: &str, minutes_ago: i64) -> TranscriptMeta {
    make_meta(
        id,
        NOW_MS - minutes_ago * MINUTE_MS,
        5.0,
        "whisper-large-v3-turbo",
        "hello there",
        None,
    )
}

// Case 1: a transcript made exactly 60 minutes ago with retention 60 is expired; 59 minutes ago it is not.
#[test]
fn expiry_at_exactly_sixty_minutes() {
    let at_limit = meta_minutes_ago("t-a", 60);
    let just_inside = meta_minutes_ago("t-b", 59);
    assert!(
        is_expired(&at_limit, NOW_MS, 60),
        "a transcript exactly 60 minutes old is expired (created_ms plus the retention time is at or before now)"
    );
    assert!(
        !is_expired(&just_inside, NOW_MS, 60),
        "a transcript 59 minutes old is kept"
    );
}

// Case 2: retention 86,400 is held to 43,200: 31 days ago expired, 29 days not.
#[test]
fn retention_held_to_thirty_days() {
    let old = meta_minutes_ago("t-old", 31 * 24 * 60);
    let kept = meta_minutes_ago("t-kept", 29 * 24 * 60);
    assert!(
        is_expired(&old, NOW_MS, 86_400),
        "31 days old is expired even when the retention asked for is 86,400 minutes"
    );
    assert!(
        !is_expired(&kept, NOW_MS, 86_400),
        "29 days old is kept when the retention is held to 43,200 minutes"
    );
}

// Case 3: expired_ids lists only the expired, in the order given.
#[test]
fn expired_ids_keep_the_order_given() {
    let metas = vec![
        meta_minutes_ago("t-keep", 10),
        meta_minutes_ago("t-gone-1", 120),
        meta_minutes_ago("t-gone-2", 61),
        meta_minutes_ago("t-keep-2", 30),
    ];
    let ids = expired_ids(&metas, NOW_MS, 60);
    assert_eq!(ids, vec!["t-gone-1".to_string(), "t-gone-2".to_string()]);
}

// Case 4: count_older_than with 15 minutes on transcripts 10, 20 and 30 minutes old is 2.
#[test]
fn count_older_than_fifteen_minutes() {
    let metas = vec![
        meta_minutes_ago("t-10", 10),
        meta_minutes_ago("t-20", 20),
        meta_minutes_ago("t-30", 30),
    ];
    assert_eq!(count_older_than(&metas, NOW_MS, 15), 2);
}

// Case 5: sweep_interval_ms: 30 gives 30,000; 60 gives 300,000.
#[test]
fn sweep_interval_follows_the_retention() {
    assert_eq!(sweep_interval_ms(30), 30_000);
    assert_eq!(sweep_interval_ms(60), 300_000);
}

// Case 6: make_meta with a tidy text takes words and first_line from the tidy text; created_utc is "2026-12-11T09:30:15Z".
#[test]
fn make_meta_uses_the_text_the_person_sees() {
    let meta = make_meta(
        "t-20261211T093015Z-01",
        NOW_MS,
        12.5,
        "whisper-large-v3-turbo",
        "um so the long original text that nobody sees after the tidy run",
        Some("Tidy text here"),
    );
    assert_eq!(meta.created_utc, "2026-12-11T09:30:15Z");
    assert_eq!(meta.created_ms, NOW_MS);
    assert_eq!(meta.id, "t-20261211T093015Z-01");
    assert_eq!(meta.seconds, 12.5);
    assert_eq!(meta.model_id, "whisper-large-v3-turbo");
    assert!(meta.tidied);
    // The tidy text has three words.
    assert_eq!(meta.words, 3);
    assert_eq!(meta.first_line, "Tidy text here");
}
