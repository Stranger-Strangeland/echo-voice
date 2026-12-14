// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/store_files.rs
// Integration tests for the transcript files and the index of Echo Voice's store.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use echo_voice_lib::store::files::{
    delete_all_files, delete_transcript_files, read_transcript, search_transcripts,
    write_transcript,
};
use echo_voice_lib::store::index::{append_index, make_meta, read_index, rewrite_index};
use echo_voice_lib::types::transcript::{Transcript, TranscriptMeta};

/// The time used across these tests: 2026-12-11T09:30:15Z.
const NOW_MS: i64 = 1_796_981_415_000;

/// A temporary folder for one test, removed when the guard is dropped.
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(test_name: &str) -> TempDir {
        let path = std::env::temp_dir().join(format!(
            "echo-voice-store-files-{}-{}",
            test_name,
            process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("make temp folder");
        TempDir { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// A transcript with its meta, ready to write.
fn sample(id: &str, created_ms: i64, text: &str, tidy: Option<&str>) -> Transcript {
    let meta = make_meta(id, created_ms, 12.0, "whisper-large-v3-turbo", text, tidy);
    Transcript {
        meta,
        text: text.to_string(),
        tidy_text: tidy.map(|t| t.to_string()),
    }
}

/// The path of a file inside the transcripts folder.
fn file_in(dir: &Path, name: &str) -> PathBuf {
    dir.join(name)
}

/// One test's metas, oldest first.
fn metas_of(transcripts: &[Transcript]) -> Vec<TranscriptMeta> {
    transcripts.iter().map(|t| t.meta.clone()).collect()
}

#[test]
fn write_then_read_gives_same_text_and_tidy_file_only_with_tidy() {
    let dir = TempDir::new("write_then_read");
    let with_tidy = sample("t-20261211T093015Z-01", NOW_MS, "hello there", Some("Hello there."));
    let without_tidy = sample("t-20261211T093015Z-02", NOW_MS + 1_000, "second one", None);

    write_transcript(&dir.path, &with_tidy).expect("write first transcript");
    write_transcript(&dir.path, &without_tidy).expect("write second transcript");

    assert!(file_in(&dir.path, "t-20261211T093015Z-01.txt").exists());
    assert!(file_in(&dir.path, "t-20261211T093015Z-01.tidy.txt").exists());
    assert!(file_in(&dir.path, "t-20261211T093015Z-02.txt").exists());
    // CHOICE: the tidy file exists only when there is tidy text.
    assert!(!file_in(&dir.path, "t-20261211T093015Z-02.tidy.txt").exists());

    let read_back = read_transcript(&dir.path, &with_tidy.meta).expect("read first back");
    assert_eq!(read_back.text, "hello there");
    assert_eq!(read_back.tidy_text.as_deref(), Some("Hello there."));

    let read_plain = read_transcript(&dir.path, &without_tidy.meta).expect("read second back");
    assert_eq!(read_plain.text, "second one");
    assert_eq!(read_plain.tidy_text, None);
}

#[test]
fn read_after_delete_is_err_deleted() {
    let dir = TempDir::new("read_after_delete");
    let transcript = sample("t-20261211T093015Z-01", NOW_MS, "hello there", None);
    write_transcript(&dir.path, &transcript).expect("write transcript");

    delete_transcript_files(&dir.path, "t-20261211T093015Z-01").expect("delete files");

    let err = read_transcript(&dir.path, &transcript.meta).expect_err("should be deleted");
    assert_eq!(err, "This transcript has been deleted.");
}

#[test]
fn append_three_metas_read_index_newest_first() {
    let dir = TempDir::new("append_read_newest");
    let index_path = file_in(&dir.path, "index.jsonl");
    let first = sample("t-20261211T093015Z-01", NOW_MS, "oldest words", None);
    let second = sample("t-20261211T093015Z-02", NOW_MS + 60_000, "middle words", None);
    let third = sample("t-20261211T093015Z-03", NOW_MS + 120_000, "newest words", None);

    for transcript in [&first, &second, &third] {
        append_index(&index_path, &transcript.meta).expect("append index line");
    }

    let metas = read_index(&index_path);
    let ids: Vec<&str> = metas.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(
        ids,
        vec!["t-20261211T093015Z-03", "t-20261211T093015Z-02", "t-20261211T093015Z-01"]
    );
}

#[test]
fn bad_line_in_index_is_skipped() {
    let dir = TempDir::new("bad_line_skipped");
    let index_path = file_in(&dir.path, "index.jsonl");
    let first = sample("t-20261211T093015Z-01", NOW_MS, "first words", None);
    let second = sample("t-20261211T093015Z-02", NOW_MS + 60_000, "second words", None);
    append_index(&index_path, &first.meta).expect("append first");
    append_index(&index_path, &second.meta).expect("append second");

    // CHOICE: a bad line is written by hand with the standard library.
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(&index_path)
        .expect("open index for appending");
    writeln!(file, "not a transcript meta").expect("append bad line");
    drop(file);

    let metas = read_index(&index_path);
    assert_eq!(metas.len(), 2);
    assert_eq!(metas[0].id, "t-20261211T093015Z-02");
    assert_eq!(metas[1].id, "t-20261211T093015Z-01");
}

#[test]
fn rewrite_index_keeps_oldest_first_in_file() {
    let dir = TempDir::new("rewrite_oldest_first");
    let index_path = file_in(&dir.path, "index.jsonl");
    let oldest = sample("t-20261211T093015Z-01", NOW_MS, "oldest words", None);
    let middle = sample("t-20261211T093015Z-02", NOW_MS + 60_000, "middle words", None);
    let newest = sample("t-20261211T093015Z-03", NOW_MS + 120_000, "newest words", None);

    // CHOICE: the list is given oldest first, as the file should hold it.
    rewrite_index(&index_path, &metas_of(&[oldest, middle, newest])).expect("rewrite index");

    let raw = fs::read_to_string(&index_path).expect("read index file");
    let lines: Vec<&str> = raw.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].contains("t-20261211T093015Z-01"), "oldest first line");
    assert!(lines[1].contains("t-20261211T093015Z-02"), "middle second line");
    assert!(lines[2].contains("t-20261211T093015Z-03"), "newest third line");
}

#[test]
fn search_is_case_ignored_finds_tidy_only_newest_first() {
    let dir = TempDir::new("search_case_tidy");
    let index_path = file_in(&dir.path, "index.jsonl");
    // Older transcript: the word is in the tidy text only.
    let older = sample("t-20261211T093015Z-01", NOW_MS, "plain words", Some("a quiet Zebra here"));
    // Newer transcript: the word is in the text itself.
    let newer = sample("t-20261211T093015Z-02", NOW_MS + 60_000, "Zebra runs fast", None);
    // Another transcript without the word at all.
    let other = sample("t-20261211T093015Z-03", NOW_MS + 120_000, "nothing matching", None);

    for transcript in [&older, &newer, &other] {
        write_transcript(&dir.path, transcript).expect("write transcript");
        append_index(&index_path, &transcript.meta).expect("append index line");
    }

    let metas = read_index(&index_path);
    let found = search_transcripts(&dir.path, &metas, "zebra");
    let ids: Vec<&str> = found.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, vec!["t-20261211T093015Z-02", "t-20261211T093015Z-01"]);
}

#[test]
fn delete_all_counts_transcripts_not_tidy_files() {
    let dir = TempDir::new("delete_all_counts");
    let with_tidy = sample("t-20261211T093015Z-01", NOW_MS, "first words", Some("First words."));
    let without_tidy = sample("t-20261211T093015Z-02", NOW_MS + 60_000, "second words", None);
    write_transcript(&dir.path, &with_tidy).expect("write first");
    write_transcript(&dir.path, &without_tidy).expect("write second");

    let count = delete_all_files(&dir.path).expect("delete all files");
    assert_eq!(count, 2);

    // CHOICE: no .txt file of any kind is left in the folder.
    let left: Vec<PathBuf> = fs::read_dir(&dir.path)
        .expect("read folder")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension().map(|ext| ext == "txt").unwrap_or(false)
        })
        .collect();
    assert!(left.is_empty(), "files left behind: {:?}", left);
}
