// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/dictionary/io_text.rs
//! The word-list text format for the dictionary: parsing, export, import and the organisation word list.

use crate::dictionary::entries::{add_word, is_organisation_id};
use crate::types::dictionary::{DictEntry, DictionaryFile, EntrySource};

/// The heard-as to word separator in the word-list text format.
const ARROW: &str = "->";
/// The other arrow the word-list format accepts.
const ARROW_LONG: &str = "\u{2192}";

/// Reads the word-list text format: each line as (word, heard-as), trimmed, in order.
///
/// Blank lines and lines starting with "#" are skipped. A line of the form
/// `heard as -> word` (also with the long arrow) gives a heard-as and its word;
/// any other line is a word on its own. Lines whose word is empty after
/// trimming are skipped.
// CHOICE: a line whose word side is empty after trimming is skipped, since adding it
// would be refused anyway.
pub fn parse_word_lines(text: &str) -> Vec<(String, Option<String>)> {
    let mut lines = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (word, heard) = match split_arrow(line) {
            Some((heard, word)) => (word.trim().to_string(), Some(heard.trim().to_string())),
            None => (line.to_string(), None),
        };
        if word.is_empty() {
            continue;
        }
        lines.push((word, heard));
    }
    lines
}

/// Splits a line at its first arrow, returning (heard, word).
fn split_arrow(line: &str) -> Option<(&str, &str)> {
    let at = line.find(ARROW).map(|i| (i, ARROW.len()));
    let at = match at {
        Some(found) => Some(found),
        None => line.find(ARROW_LONG).map(|i| (i, ARROW_LONG.len())),
    };
    at.map(|(i, len)| (&line[..i], &line[i + len..]))
}

// ---- Import formats: .txt, .md and .csv (2026-12-14, maintainer) ----

/// The file formats the dictionary can import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportFormat {
    /// The word-list text format (`parse_word_lines`).
    Txt,
    /// A Markdown list or table.
    Md,
    /// Comma-separated values.
    Csv,
}

impl ImportFormat {
    /// Picks the format from what the window sends: "csv", ".csv", "words.CSV", "text/csv", "md", "markdown",
    /// "notes.md", "text/markdown". Anything else, and nothing, is Txt.
    pub fn from_name(name: Option<&str>) -> ImportFormat {
        let lower = name.unwrap_or("").trim().to_lowercase();
        let ending = lower.rsplit(['.', '/']).next().unwrap_or("");
        match ending {
            "csv" => ImportFormat::Csv,
            "md" | "markdown" | "mdown" => ImportFormat::Md,
            _ => ImportFormat::Txt,
        }
    }
}

/// What an import reads from a file: the lines to add, and how many lines of the file had no usable word.
/// Blank lines, comments and headings, table separators, header rows and code fences are not counted.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedImport {
    /// Each (word, heard-as), in file order.
    pub lines: Vec<(String, Option<String>)>,
    /// Lines that held something but no word to add.
    pub skipped: u32,
}

/// What the window is told after an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct ImportResult {
    /// Lines added to the dictionary or merged into a word it already had.
    pub added: u32,
    /// Lines left out: no word, or a word the dictionary refuses (empty, over 60 characters).
    pub skipped: u32,
}

/// Reads a file's text in one of the three formats. A leading byte order mark is dropped.
pub fn parse_import(text: &str, format: ImportFormat) -> ParsedImport {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    match format {
        ImportFormat::Txt => parse_txt(text),
        ImportFormat::Md => parse_markdown_lines(text),
        ImportFormat::Csv => parse_csv_lines(text),
    }
}

/// The word-list text format, with the count of lines that held something but no word (`-> word` with nothing before
/// it is fine; `heard ->` with no word is skipped).
fn parse_txt(text: &str) -> ParsedImport {
    let lines = parse_word_lines(text);
    let content = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .count();
    ParsedImport { skipped: content.saturating_sub(lines.len()) as u32, lines }
}

/// A line that is a word on its own, or `heard -> word`, as the txt format reads it.
fn word_or_arrow(text: &str) -> Option<(String, Option<String>)> {
    let text = text.trim();
    let (word, heard) = match split_arrow(text) {
        Some((heard, word)) => (word.trim().to_string(), Some(heard.trim().to_string())),
        None => (text.to_string(), None),
    };
    if word.is_empty() {
        None
    } else {
        Some((word, heard.filter(|h| !h.is_empty())))
    }
}

/// Drops a heard-as that is the word itself (case ignored) or empty.
fn heard_if_different(word: &str, heard: &str) -> Option<String> {
    let heard = heard.trim();
    if heard.is_empty() || heard.to_lowercase() == word.to_lowercase() {
        None
    } else {
        Some(heard.to_string())
    }
}

/// The names a column or a table heading may carry, lower case with spaces and hyphens read as "_".
/// The column that holds what is written: the word.
const WRITTEN_NAMES: &[&str] = &[
    "word", "words", "term", "terms", "replacement", "replace_with", "replaced_with", "written", "correct",
    "correction", "corrected", "spelling", "to", "output",
];
/// The column that holds what is said (the heard-as). "phrase" is also the word when there is no column of
/// the first kind (a Wispr Flow dictionary has `phrase` and `replacement`).
const HEARD_NAMES: &[&str] = &[
    "phrase", "phrases", "heard", "heard_as", "heardas", "spoken", "said", "sounds_like", "misheard", "from",
];
/// Headings of a list of words with one column.
const SINGLE_NAMES: &[&str] = &["name", "names", "entry", "entries", "vocabulary", "text", "item", "items"];

fn header_key(cell: &str) -> String {
    cell.trim().to_lowercase().replace([' ', '-'], "_")
}

/// A cell that reads as a column label rather than a word: letters, spaces, hyphens and underscores only, short.
fn is_label_like(cell: &str) -> bool {
    let cell = cell.trim();
    !cell.is_empty()
        && cell.chars().count() <= 30
        && cell.chars().all(|c| c.is_alphabetic() || matches!(c, ' ' | '_' | '-'))
}

/// True when a row is a header: at least one cell names the word column ("word", "term", "replacement",
/// "phrase", "name" and the like), the row has no cell that is plainly not a label, and the other cells are
/// either known names (heard, spoken, said) or other labels (id, count, created_at), which are ignored.
fn is_header_row(cells: &[String]) -> bool {
    let filled: Vec<&String> = cells.iter().filter(|c| !c.trim().is_empty()).collect();
    let names_word = filled.iter().any(|c| {
        let key = header_key(c);
        WRITTEN_NAMES.contains(&key.as_str())
            || SINGLE_NAMES.contains(&key.as_str())
            || key == "phrase"
            || key == "phrases"
    });
    names_word && filled.iter().all(|c| is_label_like(c))
}

/// Which column holds the word and which the heard-as, read from a header row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Columns {
    /// The column of the word, when the header names one.
    written: Option<usize>,
    /// The column of what is said.
    heard: Option<usize>,
}

fn columns_from_header(cells: &[String]) -> Columns {
    let keys: Vec<String> = cells.iter().map(|c| header_key(c)).collect();
    let written = keys.iter().position(|k| WRITTEN_NAMES.contains(&k.as_str()));
    let heard = keys.iter().position(|k| HEARD_NAMES.contains(&k.as_str()));
    // With no word column, one named "phrase" or the like is the word itself, and one named "name" too.
    let (written, heard) = match (written, heard) {
        (None, Some(h)) if keys[h] == "phrase" || keys[h] == "phrases" => (Some(h), None),
        (None, _) => (keys.iter().position(|k| SINGLE_NAMES.contains(&k.as_str())), heard),
        both => both,
    };
    Columns { written, heard }
}

/// One row read by the columns a header named. An empty replacement means the phrase is the word itself
/// (Wispr Flow), when the heard column is "phrase".
fn row_by_columns(cells: &[String], columns: Columns) -> Option<(String, Option<String>)> {
    let cell = |i: Option<usize>| i.and_then(|i| cells.get(i)).map(|c| c.trim()).unwrap_or("");
    let written = cell(columns.written);
    let heard = cell(columns.heard);
    if !written.is_empty() {
        return Some((written.to_string(), heard_if_different(written, heard)));
    }
    // CHOICE: an empty word with a heard-as text is the phrase itself, whatever the column is called.
    // A Wispr Flow row with no replacement means "write the phrase as said".
    if !heard.is_empty() {
        return Some((heard.to_string(), None));
    }
    None
}

/// A row with no header: the first cell is the word and the second its heard-as (when it differs). A single
/// cell may also be `heard -> word`.
fn row_without_header(cells: &[String]) -> Option<(String, Option<String>)> {
    let filled = cells.iter().filter(|c| !c.trim().is_empty()).count();
    if filled == 1 && cells.len() == 1 {
        return word_or_arrow(&cells[0]);
    }
    let word = cells.first().map(|c| c.trim()).unwrap_or("");
    if word.is_empty() {
        return None;
    }
    let heard = cells.get(1).map(|c| heard_if_different(word, c)).unwrap_or(None);
    Some((word.to_string(), heard))
}

/// Splits CSV text into records of cells: commas separate cells, a cell in double quotes may hold commas, line
/// breaks and doubled quotes (`""` is one quote), and a line break ends a record. A record with no cell text at
/// all (a blank line, or only commas) is left out. A quote that never closes runs to the end of the text.
pub fn csv_records(text: &str) -> Vec<Vec<String>> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut cell_was_quoted = false;
    let mut chars = text.chars().peekable();
    let finish_record = |record: &mut Vec<String>, cell: &mut String, records: &mut Vec<Vec<String>>| {
        record.push(std::mem::take(cell));
        let row = std::mem::take(record);
        if row.iter().any(|c| !c.trim().is_empty()) {
            records.push(row);
        }
    };
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cell.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                cell.push(c);
            }
            continue;
        }
        match c {
            '"' if cell.trim().is_empty() && !cell_was_quoted => {
                cell.clear();
                quoted = true;
                cell_was_quoted = true;
            }
            ',' => {
                record.push(std::mem::take(&mut cell));
                cell_was_quoted = false;
            }
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                finish_record(&mut record, &mut cell, &mut records);
                cell_was_quoted = false;
            }
            '\n' => {
                finish_record(&mut record, &mut cell, &mut records);
                cell_was_quoted = false;
            }
            other => cell.push(other),
        }
    }
    finish_record(&mut record, &mut cell, &mut records);
    records
}

/// Reads a CSV file.
///
/// - Records whose first cell starts with "#" are comments and are left out.
/// - A first record is a header when one cell names the word column (word, term, replacement, replace with,
///   written, correct, spelling, phrase, name, entry) and every cell reads as a label. The other names it knows:
///   phrase, heard, heard as, spoken, said, sounds like, misheard, from (what is said). Case, spaces and hyphens
///   do not matter. Other labelled columns (id, count, created_at) are ignored.
/// - With a header: the word column gives the word and the heard column its heard-as. A Wispr Flow dictionary
///   (`phrase,replacement`) is read this way: the replacement is the word, the phrase what is said, and an empty
///   replacement means the phrase is the word. A header with only `phrase` (or `name`, `entry`) is a list of words.
/// - With no header: the first column is the word and the second its heard-as, when the two differ. Further
///   columns are ignored. A one-column record may be `heard -> word`.
pub fn parse_csv_lines(text: &str) -> ParsedImport {
    let mut out = ParsedImport::default();
    let mut columns: Option<Columns> = None;
    let mut first = true;
    for cells in csv_records(text) {
        if cells.first().is_some_and(|c| c.trim_start().starts_with('#')) {
            continue;
        }
        if first {
            first = false;
            if is_header_row(&cells) {
                let named = columns_from_header(&cells);
                if named.written.is_some() {
                    columns = Some(named);
                }
                continue;
            }
        }
        let row = match columns {
            Some(columns) => row_by_columns(&cells, columns),
            None => row_without_header(&cells),
        };
        match row {
            Some(line) => out.lines.push(line),
            None => out.skipped += 1,
        }
    }
    out
}

/// Takes `**bold**`, `__bold__`, `*italic*`, `_italic_`, `~~struck~~` and `` `code` `` marks from around a
/// word, as often as they nest. A mark inside the word is kept, and so is a word with a mark on one end only.
fn strip_emphasis(text: &str) -> String {
    let mut word = text.trim();
    'again: loop {
        for mark in ["**", "__", "~~", "`", "*", "_"] {
            if word.len() > 2 * mark.len() && word.starts_with(mark) && word.ends_with(mark) {
                word = word[mark.len()..word.len() - mark.len()].trim();
                continue 'again;
            }
        }
        return word.to_string();
    }
}

/// Takes a list marker (`- `, `* `, `+ `, `1. `, `1) `) and then a checkbox (`[ ] `, `[x] `) from the start.
fn strip_list_marker(line: &str) -> &str {
    let mut rest = line;
    let bullet = rest.chars().next().is_some_and(|c| matches!(c, '-' | '*' | '+'))
        && rest[1..].starts_with([' ', '\t']);
    if bullet {
        rest = rest[1..].trim_start();
    } else {
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        if digits > 0 && rest[digits..].starts_with(['.', ')']) && rest[digits + 1..].starts_with([' ', '\t']) {
            rest = rest[digits + 1..].trim_start();
        } else {
            return line;
        }
    }
    for checkbox in ["[ ]", "[x]", "[X]"] {
        if let Some(after) = rest.strip_prefix(checkbox) {
            if after.is_empty() || after.starts_with([' ', '\t']) {
                return after.trim_start();
            }
        }
    }
    rest
}

/// `|---|:--:|` and the like: only pipes, dashes, colons and spaces, with at least one dash.
fn is_table_separator(line: &str) -> bool {
    line.contains('-') && line.contains('|') && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'))
}

/// A table row starts or ends with a pipe.
fn is_table_row(line: &str) -> bool {
    line.starts_with('|') || (line.ends_with('|') && !line.ends_with("\\|"))
}

/// The cells of a table row, with the outer pipes taken off. `\|` is a pipe inside a cell.
fn table_cells(line: &str) -> Vec<String> {
    let inner = line.strip_prefix('|').unwrap_or(line);
    let inner = if inner.ends_with('|') && !inner.ends_with("\\|") { &inner[..inner.len() - 1] } else { inner };
    let placeholder = '\u{1F}';
    inner
        .replace("\\|", &placeholder.to_string())
        .split('|')
        .map(|cell| strip_emphasis(&cell.replace(placeholder, "|")))
        .collect()
}

/// True for a line of three or more dashes, stars or underscores (a horizontal rule).
fn is_rule_line(line: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    compact.chars().count() >= 3 && ['-', '*', '_'].iter().any(|m| compact.chars().all(|c| c == *m))
}

/// Reads a Markdown file.
///
/// - Blank lines, headings (a line starting with "#", the same rule as a txt comment), horizontal rules and
///   code blocks (between ``` fences) are left out.
/// - A list item loses its marker and checkbox (`- [x] word`), and `**`, `_` and `` ` `` marks around the word.
///   What is left is a word, or `heard -> word`.
/// - A table row (starts or ends with `|`): the separator row (`|---|---|`) is left out. A first row that names
///   the columns is a header (same test as for csv); when it names a word column (as for csv) the columns are read by name, and
///   when it does not, or there is no header, the last filled cell is the word and the first is its heard-as
///   (when they differ). One filled cell is the word alone.
/// - Any other line is read as in a txt file.
pub fn parse_markdown_lines(text: &str) -> ParsedImport {
    let mut out = ParsedImport::default();
    let mut columns: Option<Columns> = None;
    let mut in_table = false;
    let mut in_fence = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with("```") || line.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if line.is_empty() {
            in_table = false;
            columns = None;
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if is_table_separator(line) {
            continue;
        }
        if is_table_row(line) {
            let cells = table_cells(line);
            let first_row = !in_table;
            in_table = true;
            if first_row && is_header_row(&cells) {
                let named = columns_from_header(&cells);
                columns = named.written.map(|_| named);
                continue;
            }
            let row = match columns {
                Some(columns) => row_by_columns(&cells, columns),
                None => {
                    let filled: Vec<&String> = cells.iter().filter(|c| !c.trim().is_empty()).collect();
                    match filled.as_slice() {
                        [] => continue,
                        [only] => Some((only.trim().to_string(), None)),
                        [heard, .., word] => Some((word.trim().to_string(), heard_if_different(word, heard))),
                    }
                }
            };
            match row {
                Some(line) => out.lines.push(line),
                None => out.skipped += 1,
            }
            continue;
        }
        in_table = false;
        columns = None;
        if is_rule_line(line) {
            continue;
        }
        let item = strip_list_marker(line);
        match word_or_arrow(&strip_emphasis(item)) {
            Some((word, heard)) => out.lines.push((strip_emphasis(&word), heard.map(|h| strip_emphasis(&h)))),
            None => out.skipped += 1,
        }
    }
    out
}

/// Writes the word-list export: the person's, learned and starter entries (never the
/// organisation's), sorted by word with ties by id, one line per heard-as and
/// a line with the word alone for an entry with none, joined with "\n" and a
/// final "\n".
pub fn export_text(entries: &[DictEntry]) -> String {
    let mut listed: Vec<&DictEntry> = entries
        .iter()
        .filter(|entry| !is_organisation_id(&entry.id))
        .collect();
    listed.sort_by(|a, b| {
        a.word.to_lowercase().cmp(&b.word.to_lowercase()).then(a.id.cmp(&b.id))
    });
    let mut lines: Vec<String> = Vec::new();
    for entry in listed {
        if entry.heard_as.is_empty() {
            lines.push(entry.word.clone());
        } else {
            for heard in &entry.heard_as {
                lines.push(format!("{} {} {}", heard, ARROW, entry.word));
            }
        }
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

/// Adds each line with `add_word`, skipping lines it refuses, and returns the
/// file and the count of lines added or changed.
pub fn import_lines(
    file: &DictionaryFile,
    lines: &[(String, Option<String>)],
    source: EntrySource,
    now_utc: &str,
) -> (DictionaryFile, u32) {
    let mut current = file.clone();
    let mut count: u32 = 0;
    for (word, heard) in lines {
        let heard_text = heard.as_deref();
        match add_word(&current, word, heard_text, source, now_utc) {
            Ok((next, _entry)) => {
                current = next;
                count += 1;
            }
            Err(_) => {
                // The line is refused and skipped.
            }
        }
    }
    (current, count)
}

/// Like `import_lines`, and also counts the lines `add_word` refused (an empty word, or one over 60 characters).
pub fn import_lines_counted(
    file: &DictionaryFile,
    lines: &[(String, Option<String>)],
    source: EntrySource,
    now_utc: &str,
) -> (DictionaryFile, u32, u32) {
    let mut current = file.clone();
    let mut added: u32 = 0;
    let mut refused: u32 = 0;
    for (word, heard) in lines {
        match add_word(&current, word, heard.as_deref(), source, now_utc) {
            Ok((next, _entry)) => {
                current = next;
                added += 1;
            }
            Err(_) => refused += 1,
        }
    }
    (current, added, refused)
}

/// Reads a file in the given format and adds its lines: the one step behind the Import button.
pub fn import_text(
    file: &DictionaryFile,
    text: &str,
    format: ImportFormat,
    source: EntrySource,
    now_utc: &str,
) -> (DictionaryFile, ImportResult) {
    let parsed = parse_import(text, format);
    let (next, added, refused) = import_lines_counted(file, &parsed.lines, source, now_utc);
    (next, ImportResult { added, skipped: parsed.skipped + refused })
}

/// Reads the organisation word list in the word-list format: entries "org-1", "org-2"
/// and so on in file order, source Organisation, uses 0.
// CHOICE: `added_utc` is empty for organisation entries, since this pure file
// takes no time.
pub fn organisation_entries(text: &str) -> Vec<DictEntry> {
    let lines = parse_word_lines(text);
    let mut entries = Vec::new();
    for (index, (word, heard)) in lines.into_iter().enumerate() {
        let heard_as = match heard {
            Some(text) => vec![text.to_lowercase()],
            None => Vec::new(),
        };
        entries.push(DictEntry {
            id: format!("org-{}", index + 1),
            word,
            heard_as,
            source: EntrySource::Organisation,
            uses: 0,
            added_utc: String::new(),
        });
    }
    entries
}
