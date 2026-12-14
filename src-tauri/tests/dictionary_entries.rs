// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/dictionary_entries.rs
// Integration tests for adding, changing, deleting, importing and exporting dictionary words, and the starter list.

use echo_voice_lib::dictionary::entries::{add_word, delete_entry, update_entry};
use echo_voice_lib::dictionary::io_text::{export_text, organisation_entries, parse_word_lines};
use echo_voice_lib::dictionary::starter::starter_lines;
use echo_voice_lib::types::dictionary::{DictEntry, DictionaryFile, EntrySource};

const NOW: &str = "2026-12-11T09:30:15Z";
const BAD_WORD: &str = "Type a word of 1 to 60 characters.";

fn entry(id: &str, word: &str, heard: &[&str], source: EntrySource) -> DictEntry {
    DictEntry {
        id: id.to_string(),
        word: word.to_string(),
        heard_as: heard.iter().map(|h| h.to_string()).collect(),
        source,
        uses: 0,
        added_utc: NOW.to_string(),
    }
}

#[test]
fn add_word_to_an_empty_file_makes_w1() {
    let (file, made) = add_word(&DictionaryFile::default(), "Nev", None, EntrySource::You, NOW).unwrap();
    assert_eq!(made.id, "w-1");
    assert_eq!(made.word, "Nev");
    assert_eq!(made.source, EntrySource::You); // CHOICE: a word the person adds is `EntrySource::You`
    assert!(made.heard_as.is_empty());
    assert_eq!(file.entries.len(), 1);
}

#[test]
fn add_word_again_with_heard_adds_to_the_same_entry() {
    let (first, _) = add_word(&DictionaryFile::default(), "Nev", None, EntrySource::You, NOW).unwrap();
    let (second, made) = add_word(&first, "Nev", Some("Neff"), EntrySource::You, NOW).unwrap();
    assert_eq!(second.entries.len(), 1);
    assert_eq!(made.heard_as, vec!["neff".to_string()]);
    let (third, _) = add_word(&second, "Nev", Some("Neff"), EntrySource::You, NOW).unwrap();
    assert_eq!(third.entries.len(), 1);
    assert_eq!(third.entries[0].heard_as, vec!["neff".to_string()]);
}

#[test]
fn add_word_refuses_empty_and_too_long() {
    let empty = DictionaryFile::default();
    let err = add_word(&empty, "", None, EntrySource::You, NOW).unwrap_err();
    assert_eq!(err, BAD_WORD);
    let long = "a".repeat(61);
    let err = add_word(&empty, &long, None, EntrySource::You, NOW).unwrap_err();
    assert_eq!(err, BAD_WORD);
}

#[test]
fn update_entry_of_an_organisation_id_is_refused() {
    let mut file = DictionaryFile::default();
    file.entries.push(entry("org-1", "Alpha", &[], EntrySource::Organisation));
    let err = update_entry(&file, "org-1", "Alpha", &[]).unwrap_err();
    assert_eq!(err, "This word is set by your organisation.");
}

#[test]
fn delete_entry_of_a_learned_entry_blocks_its_pair() {
    let mut file = DictionaryFile::default();
    file.entries.push(entry("w-1", "Nev", &["neff"], EntrySource::Learned));
    let after = delete_entry(&file, "w-1").unwrap();
    assert!(after.entries.iter().all(|e| e.id != "w-1"));
    assert!(after.blocked.contains(&"neff->nev".to_string()));
}

#[test]
fn parse_word_lines_reads_words_and_pairs() {
    let lines = parse_word_lines("# note\n\nNev\ncolor tron -> Colortron\nwogga \u{2192} Wagga");
    assert_eq!(
        lines,
        vec![
            ("Nev".to_string(), None),
            ("Colortron".to_string(), Some("color tron".to_string())),
            ("Wagga".to_string(), Some("wogga".to_string())),
        ]
    );
}

#[test]
fn export_text_never_lists_organisation_entries_and_ends_with_a_newline() {
    let entries = vec![
        entry("org-1", "Alpha", &[], EntrySource::Organisation),
        entry("w-1", "Nev", &[], EntrySource::You),
    ];
    let text = export_text(&entries);
    assert!(text.contains("Nev"));
    assert!(!text.contains("Alpha"));
    assert!(text.ends_with('\n'));
}

#[test]
fn organisation_entries_get_org_ids() {
    let made = organisation_entries("Alpha\nbeta -> Beta");
    assert_eq!(made.len(), 2);
    assert_eq!(made[0].id, "org-1");
    assert_eq!(made[1].id, "org-2");
    for e in &made {
        assert_eq!(e.source, EntrySource::Organisation);
        assert_eq!(e.uses, 0);
    }
    assert_eq!(made[0].word, "Alpha");
    assert_eq!(made[1].word, "Beta");
    assert_eq!(made[1].heard_as, vec!["beta".to_string()]);
}

#[test]
fn starter_lines_start_with_the_first_starter_word() {
    let lines = starter_lines();
    assert!(!lines.is_empty());
    // The first word in the starter list (the "#" line is skipped).
    assert_eq!(lines[0].0, "Woolloomooloo");
}
