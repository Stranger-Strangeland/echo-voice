// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/learn_learner.rs
// Tests the learning-from-edits path: changed runs, correction pairs, and the learner.

use echo_voice_lib::learn::diff::changed_runs;
use echo_voice_lib::learn::pairs::{record_pairs, ready_pairs, expire_pairs};
use echo_voice_lib::learn::learner::{learn_from_edit, undo_learned};
use echo_voice_lib::types::dictionary::{CorrectionPair, DictEntry, DictionaryFile, EntrySource, PairsFile};

// CHOICE: shared constants for the fixed test time given by the block.
const NOW_MS: i64 = 1_796_981_415_000;
const NOW_UTC: &str = "2026-12-11T09:30:15Z";

#[test]
fn changed_runs_color_tron_to_colortron() {
    let runs = changed_runs("open color tron now", "open Colortron now");
    assert_eq!(
        runs,
        vec![("color tron".to_string(), "Colortron".to_string())]
    );
}

#[test]
fn changed_runs_added_words_only() {
    let runs = changed_runs("a b c", "a b c d");
    assert!(runs.is_empty());
}

#[test]
fn changed_runs_report_to_findings() {
    let runs = changed_runs("send the report.", "send our findings.");
    assert_eq!(
        runs,
        vec![("the report".to_string(), "our findings".to_string())]
    );
}

#[test]
fn record_pairs_same_pair_twice_count_2() {
    let file = PairsFile::default();
    let pairs = [("color tron".to_string(), "Colortron".to_string())];
    let once = record_pairs(&file, &pairs, NOW_MS);
    let twice = record_pairs(&once, &pairs, NOW_MS);
    assert_eq!(twice.pairs.len(), 1);
    assert_eq!(twice.pairs[0].count, 2);
}

#[test]
fn ready_pairs_lists_when_count_reached_not_when_blocked() {
    let file = PairsFile {
        version: 1,
        pairs: vec![CorrectionPair {
            heard: "color tron".to_string(),
            word: "Colortron".to_string(),
            count: 2,
            last_ms: NOW_MS,
        }],
    };
    let ready = ready_pairs(&file, 2, &[]);
    assert_eq!(ready.len(), 1);
    assert_eq!(ready[0].heard, "color tron");
    // The blocked key format is "<heard>-><word lower case>" (dictionary::entries::blocked_key).
    let blocked = ready_pairs(&file, 2, &["color tron->colortron".to_string()]);
    assert!(blocked.is_empty());
}

#[test]
fn expire_pairs_drops_older_than_retention() {
    let file = PairsFile {
        version: 1,
        pairs: vec![
            CorrectionPair {
                heard: "old".to_string(),
                word: "older".to_string(),
                count: 1,
                last_ms: NOW_MS - 61 * 60 * 1000,
            },
            CorrectionPair {
                heard: "new".to_string(),
                word: "newer".to_string(),
                count: 1,
                last_ms: NOW_MS - 59 * 60 * 1000,
            },
        ],
    };
    let kept = expire_pairs(&file, NOW_MS, 60);
    assert_eq!(kept.pairs.len(), 1);
    assert_eq!(kept.pairs[0].heard, "new");
}

#[test]
fn learn_from_edit_once_nothing_learned_one_pair() {
    let dictionary = DictionaryFile::default();
    let pairs = PairsFile::default();
    let result = learn_from_edit(
        &dictionary,
        &pairs,
        "open color tron now",
        "open Colortron now",
        2,
        NOW_MS,
        NOW_UTC,
    );
    assert!(result.learned.is_empty());
    assert_eq!(result.pairs.pairs.len(), 1);
    assert_eq!(result.pairs.pairs[0].count, 1);
}

#[test]
fn learn_from_edit_twice_learns_colortron() {
    let dictionary = DictionaryFile::default();
    let pairs = PairsFile::default();
    let first = learn_from_edit(
        &dictionary,
        &pairs,
        "open color tron now",
        "open Colortron now",
        2,
        NOW_MS,
        NOW_UTC,
    );
    let second = learn_from_edit(
        &first.dictionary,
        &first.pairs,
        "open color tron now",
        "open Colortron now",
        2,
        NOW_MS,
        NOW_UTC,
    );
    assert_eq!(second.learned.len(), 1);
    assert_eq!(second.learned[0].word, "Colortron");
    assert_eq!(second.learned[0].heard, "color tron");
    assert!(second.pairs.pairs.is_empty());
}

#[test]
fn learn_from_edit_rewrite_never_counted() {
    let dictionary = DictionaryFile::default();
    let pairs = PairsFile::default();
    let result = learn_from_edit(
        &dictionary,
        &pairs,
        "the big dog",
        "the large dog",
        2,
        NOW_MS,
        NOW_UTC,
    );
    assert!(result.learned.is_empty());
    assert!(result.pairs.pairs.is_empty());
}

#[test]
fn undo_learned_removes_entry_and_blocks_key() {
    let dictionary = DictionaryFile {
        version: 1,
        entries: vec![DictEntry {
            id: "w-1".to_string(),
            word: "Colortron".to_string(),
            heard_as: vec!["color tron".to_string()],
            source: EntrySource::Learned,
            uses: 1,
            added_utc: NOW_UTC.to_string(),
        }],
        blocked: Vec::new(),
    };
    let undone = undo_learned(&dictionary, "w-1").unwrap();
    assert!(undone.entries.is_empty());
    // The blocked key format is "<heard>-><word lower case>" (dictionary::entries::blocked_key).
    assert_eq!(undone.blocked, vec!["color tron->colortron".to_string()]);
}
