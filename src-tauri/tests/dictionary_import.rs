// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/dictionary_import.rs
// Tests the dictionary import formats: .txt, Markdown and CSV (2026-12-14, maintainer).

use echo_voice_lib::dictionary::io_text::{
    csv_records, import_text, parse_csv_lines, parse_import, parse_markdown_lines, parse_word_lines, ImportFormat,
};
use echo_voice_lib::types::dictionary::{DictionaryFile, EntrySource};

fn pair(word: &str, heard: Option<&str>) -> (String, Option<String>) {
    (word.to_string(), heard.map(str::to_string))
}

#[test]
fn the_format_comes_from_a_name_an_extension_or_a_mime_type() {
    assert_eq!(ImportFormat::from_name(None), ImportFormat::Txt);
    assert_eq!(ImportFormat::from_name(Some("")), ImportFormat::Txt);
    assert_eq!(ImportFormat::from_name(Some("txt")), ImportFormat::Txt);
    assert_eq!(ImportFormat::from_name(Some("csv")), ImportFormat::Csv);
    assert_eq!(ImportFormat::from_name(Some(".CSV")), ImportFormat::Csv);
    assert_eq!(ImportFormat::from_name(Some("my words.csv")), ImportFormat::Csv);
    assert_eq!(ImportFormat::from_name(Some("text/csv")), ImportFormat::Csv);
    assert_eq!(ImportFormat::from_name(Some("notes.md")), ImportFormat::Md);
    assert_eq!(ImportFormat::from_name(Some("markdown")), ImportFormat::Md);
    assert_eq!(ImportFormat::from_name(Some("text/markdown")), ImportFormat::Md);
    assert_eq!(ImportFormat::from_name(Some("text/plain")), ImportFormat::Txt);
    assert_eq!(ImportFormat::from_name(Some("words.docx")), ImportFormat::Txt);
}

#[test]
fn txt_is_unchanged_and_counts_lines_with_no_word() {
    let text = "# note\n\nNev\ncolor tron -> Colortron\nwogga \u{2192} Wagga\nlost ->\n";
    let parsed = parse_import(text, ImportFormat::Txt);
    assert_eq!(parsed.lines, parse_word_lines(text));
    assert_eq!(parsed.lines.len(), 3);
    assert_eq!(parsed.skipped, 1);
    // A byte order mark at the start is dropped.
    let with_mark = parse_import("\u{FEFF}Nev\n", ImportFormat::Txt);
    assert_eq!(with_mark.lines, vec![pair("Nev", None)]);
}

#[test]
fn csv_records_handle_quotes_commas_and_line_breaks() {
    let records = csv_records("a,\"b, c\",\"say \"\"hi\"\"\"\r\n\"two\nlines\",x\n\n,,\nlast");
    assert_eq!(
        records,
        vec![
            vec!["a", "b, c", "say \"hi\""],
            vec!["two\nlines", "x"],
            vec!["last"],
        ]
    );
    // A quote that never closes runs to the end.
    assert_eq!(csv_records("a,\"open, still"), vec![vec!["a", "open, still"]]);
}

#[test]
fn csv_with_one_column_is_a_list_of_words() {
    let parsed = parse_csv_lines("Nev\nColortron\n\"Smith, Jones & Co\"\n# a comment\ncolor tron -> Colortron\n");
    assert_eq!(
        parsed.lines,
        vec![
            pair("Nev", None),
            pair("Colortron", None),
            pair("Smith, Jones & Co", None),
            pair("Colortron", Some("color tron")),
        ]
    );
    assert_eq!(parsed.skipped, 0);
}

#[test]
fn csv_with_a_word_header_is_a_list_with_the_header_left_out() {
    let parsed = parse_csv_lines("Word\nNev\nWagga\n");
    assert_eq!(parsed.lines, vec![pair("Nev", None), pair("Wagga", None)]);
}

#[test]
fn csv_with_two_columns_and_no_header_is_word_then_heard_as() {
    let parsed = parse_csv_lines("Colortron,color tron\nNev,nev\nWagga,\n,orphan\n");
    assert_eq!(
        parsed.lines,
        vec![pair("Colortron", Some("color tron")), pair("Nev", None), pair("Wagga", None)]
    );
    // The row with a heard-as and no word has nothing to add.
    assert_eq!(parsed.skipped, 1);
}

#[test]
fn csv_header_names_the_columns_in_either_order() {
    let heard_first = parse_csv_lines("heard_as,word\ncolor tron,Colortron\n");
    assert_eq!(heard_first.lines, vec![pair("Colortron", Some("color tron"))]);
    let word_first = parse_csv_lines("\"Word\",\"Heard as\",Notes\nColortron,color tron,a brand\n");
    // "Notes" is a label of a column to ignore.
    assert_eq!(word_first.lines, vec![pair("Colortron", Some("color tron"))]);
    // With no column that holds the word, the first row is data.
    let no_word_column = parse_csv_lines("Heard,Notes\nwogga,x\n");
    assert_eq!(no_word_column.lines[0], pair("Heard", Some("Notes")));
    let named = parse_csv_lines("Spoken,Written,Count\nwogga,Wagga,3\n");
    assert_eq!(named.lines[0], pair("Wagga", Some("wogga")));
}

#[test]
fn a_wispr_style_csv_reads_phrase_and_replacement() {
    let text = "phrase,replacement\ncolor tron,Colortron\n\"Nev\",\n\"smith, jones\",\"Smith-Jones, Pty\"\nsame,Same\n";
    let parsed = parse_csv_lines(text);
    assert_eq!(
        parsed.lines,
        vec![
            pair("Colortron", Some("color tron")),
            // An empty replacement means the phrase is the word.
            pair("Nev", None),
            pair("Smith-Jones, Pty", Some("smith, jones")),
            // A heard-as that is the word again (case ignored) is dropped.
            pair("Same", None),
        ]
    );
    assert_eq!(parsed.skipped, 0);
    // Other columns are ignored, and the column order does not matter.
    let wide = parse_csv_lines("id,Replacement,Phrase,created_at\n1,Wagga,wogga,2026-01-01\n");
    assert_eq!(wide.lines, vec![pair("Wagga", Some("wogga"))]);
}

#[test]
fn a_csv_with_only_a_phrase_column_is_a_list_of_words() {
    let parsed = parse_csv_lines("Phrase\nNev\nWagga\n");
    assert_eq!(parsed.lines, vec![pair("Nev", None), pair("Wagga", None)]);
}

#[test]
fn csv_ignores_a_byte_order_mark_and_windows_line_ends() {
    let parsed = parse_import("\u{FEFF}phrase,replacement\r\nwogga,Wagga\r\n", ImportFormat::Csv);
    assert_eq!(parsed.lines, vec![pair("Wagga", Some("wogga"))]);
}

#[test]
fn markdown_lists_lose_markers_checkboxes_and_emphasis() {
    let text = "# My words\n\n- Nev\n* **Colortron**\n+ `Wagga`\n1. _Nordlyd_\n2) [ ] Ridgelines\n- [x] **Sol**\n- color tron -> Colortron\n  \n```\ncode\n```\n---\nPlain line\n";
    let parsed = parse_markdown_lines(text);
    assert_eq!(
        parsed.lines,
        vec![
            pair("Nev", None),
            pair("Colortron", None),
            pair("Wagga", None),
            pair("Nordlyd", None),
            pair("Ridgelines", None),
            pair("Sol", None),
            pair("Colortron", Some("color tron")),
            pair("Plain line", None),
        ]
    );
    assert_eq!(parsed.skipped, 0);
}

#[test]
fn a_markdown_table_with_a_header_reads_the_columns_by_name() {
    let text = "| heard | word |\n|---|---|\n| color tron | Colortron |\n| wogga | **Wagga** |\n| | Nev |\n| Solo | |\n";
    let parsed = parse_markdown_lines(text);
    assert_eq!(
        parsed.lines,
        vec![
            pair("Colortron", Some("color tron")),
            pair("Wagga", Some("wogga")),
            pair("Nev", None),
            // Nothing in the word column and a heard-as: the phrase is the word.
            pair("Solo", None),
        ]
    );
    assert_eq!(parsed.skipped, 0);
    // A header with the word first is read the other way round.
    let reversed = parse_markdown_lines("| Word | Heard as |\n|:--|--:|\n| Colortron | color tron |\n");
    assert_eq!(reversed.lines, vec![pair("Colortron", Some("color tron"))]);
}

#[test]
fn a_markdown_table_with_no_header_takes_the_last_cell_as_the_word_and_the_first_as_heard_as() {
    let text = "| color tron | Colortron |\n| wogga | x | Wagga |\n| Nev |\n| same | Same |\nNev again |\n";
    let parsed = parse_markdown_lines(text);
    assert_eq!(
        parsed.lines,
        vec![
            pair("Colortron", Some("color tron")),
            pair("Wagga", Some("wogga")),
            pair("Nev", None),
            pair("Same", None),
            // Ends with a pipe, so it is a row of one cell.
            pair("Nev again", None),
        ]
    );
}

#[test]
fn a_wispr_style_markdown_table_works() {
    let text = "| Phrase | Replacement |\n| --- | --- |\n| color tron | Colortron |\n| Nev | |\n";
    let parsed = parse_markdown_lines(text);
    assert_eq!(parsed.lines, vec![pair("Colortron", Some("color tron")), pair("Nev", None)]);
}

#[test]
fn import_text_counts_added_and_skipped_lines() {
    let long = "x".repeat(70);
    let text = format!("Nev\nColortron\nlost ->\n{long}\n");
    let (file, result) = import_text(
        &DictionaryFile::default(),
        &text,
        ImportFormat::Txt,
        EntrySource::You,
        "2026-12-14T00:00:00Z",
    );
    assert_eq!(result.added, 2);
    // One line has no word, and one word is over 60 characters.
    assert_eq!(result.skipped, 2);
    assert_eq!(file.entries.len(), 2);
}

#[test]
fn import_text_adds_a_csv_with_heard_as() {
    let (file, result) = import_text(
        &DictionaryFile::default(),
        "phrase,replacement\ncolor tron,Colortron\nNev,\n",
        ImportFormat::Csv,
        EntrySource::You,
        "2026-12-14T00:00:00Z",
    );
    assert_eq!(result.added, 2);
    assert_eq!(result.skipped, 0);
    let colortron = file.entries.iter().find(|e| e.word == "Colortron").unwrap();
    assert_eq!(colortron.heard_as, vec!["color tron".to_string()]);
}
