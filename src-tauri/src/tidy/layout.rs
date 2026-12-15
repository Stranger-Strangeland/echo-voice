// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/tidy/layout.rs
//! Spoken layout commands (2026-12-14, maintainer): "new line", "new paragraph", "new bullet", "new number" and
//! "sub bullet" turn into line breaks, blank lines and list markers.
//!
//! This is the fixed-phrase version, with no language model. A `layout` rule lists the phrases that are
//! said (`find`, separated by commas) and one action (`replace`). The rules in a row of layout rules are
//! applied together, in one pass over the text, so a numbered list can be counted across a mix of rules.
//!
//! What a match does:
//! - the phrase goes, with the spaces and the one comma or full stop Whisper put straight after it;
//! - the text before it loses a trailing comma. It loses a trailing full stop too when it is a list item
//!   (so "New bullet, bottles. New bullet, jugs." gives items with no full stops); a full stop that ends an
//!   ordinary sentence before a line break or paragraph stays;
//! - the action puts its line breaks and marker in place. There are never more than two line breaks in a row.
//!
//! Numbered items take the number that was said (2026-12-14, maintainer): "point number 2, Cats, point number 3, Dogs"
//! gives "2. Cats" and "3. Dogs". The number may be a word ("one" to "twenty") or digits, with the comma or
//! full stop Whisper put after it. Without a spoken number the count goes on from the line above.
//!
//! A list that follows a line ending in a comma turns that comma into a colon ("Here is the list, new bullet,
//! apples" gives "Here is the list:" and a bullet).
//!
//! Whisper writes some phrases in odd ways, and the "point" phrases are matched in those ways too:
//! "dotpoint", "bulletpoint", "next.point", "new.point", "next. point" and ".point" at the start of a word. A "."
//! counts as the word "dot" only straight before "point" (so "example.com" and "notes.txt" are never touched),
//! and never when "number" follows ("next. Point number 2" is a numbered item, not a bullet).
//!
//! Two actions do not listen for a phrase (2026-12-16; see `said.rs`): "saidNumber" starts a
//! numbered item at a number said on its own ("Four. Make it last"), and "joinPauses" takes out the "..." of a pause.
//!
//! Known trade-off of fixed phrases: the phrase is acted on wherever it is said. "Use a bullet point to
//! mark it" becomes a list item. Switch the rule off, or change its phrases, if that gets in the way.

use regex::{Regex, RegexBuilder};

use crate::tidy::engine::{is_hspace, is_whole, is_word_char, terms_of};
use crate::tidy::said::{join_pauses, said_numbers, with_capital, NUMBER_WORDS};
use crate::types::tidy::TidyRule;

/// The actions a layout rule may hold in `replace`, as they are written.
pub const ACTION_NAMES: [&str; 7] = ["lineBreak", "paragraph", "bullet", "numbered", "subBullet", "saidNumber", "joinPauses"];

/// What a layout phrase does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutAction {
    /// A new line.
    LineBreak,
    /// A blank line.
    Paragraph,
    /// A new line starting "- ".
    Bullet,
    /// A new line starting "1. ", "2. " and so on.
    Numbered,
    /// A new line starting four spaces, then "- ".
    SubBullet,
    /// A numbered item at a number said on its own; `find` lists the number words.
    SaidNumber,
    /// The "..." of a pause goes; `find` lists the marks ("..." and "…").
    JoinPauses,
}

impl LayoutAction {
    /// The action written in a rule's `replace`; spaces around it are ignored.
    pub fn parse(text: &str) -> Option<LayoutAction> {
        match text.trim() {
            "lineBreak" => Some(LayoutAction::LineBreak),
            "paragraph" => Some(LayoutAction::Paragraph),
            "bullet" => Some(LayoutAction::Bullet),
            "numbered" => Some(LayoutAction::Numbered),
            "subBullet" => Some(LayoutAction::SubBullet),
            "saidNumber" => Some(LayoutAction::SaidNumber),
            "joinPauses" => Some(LayoutAction::JoinPauses),
            _ => None,
        }
    }

    /// Whether the action starts a list item.
    fn is_item(self) -> bool {
        matches!(self, LayoutAction::Bullet | LayoutAction::Numbered | LayoutAction::SubBullet | LayoutAction::SaidNumber)
    }
}

/// The sentence for a `replace` that is not one of the actions.
pub fn action_refusal() -> String {
    format!(
        "A layout rule needs one action: {}. Choose it in the Replace box.",
        ACTION_NAMES.join(", ")
    )
}

/// A phrase in lower case with each run of spaces and hyphens as one space ("Sub-bullet" and "sub  bullet"
/// both read "sub bullet").
pub(crate) fn normal(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// One match of a layout phrase in the text.
struct Hit {
    start: usize,
    end: usize,
    action: LayoutAction,
    /// The index of the rule in the block that owns the phrase.
    rule: usize,
    /// The number that was said after a numbered phrase ("point number 2"), when there was one.
    number: Option<u64>,
}

/// One phrase of the block: its key (lower case, single spaces), what it does, which rule owns it, and the
/// regular expression that matches exactly this phrase in any of its written forms.
struct Entry {
    key: String,
    action: LayoutAction,
    rule: usize,
    exact: Regex,
    pattern: String,
}

/// The regular expression text for one phrase. Spaces and hyphens inside a phrase match either. A phrase
/// that ends in "point" also matches it joined to the word before ("dotpoint", "bulletpoint"), and a phrase
/// that ends in "dot point" also matches the "." Whisper writes for the spoken word "dot" ("next.point",
/// "next. point", and ".point" on its own; the start of a ".point" is checked in `find_hits`).
fn phrase_pattern(key: &str) -> String {
    let words: Vec<&str> = key.split(' ').collect();
    let escaped: Vec<String> = words.iter().map(|w| regex::escape(w)).collect();
    let n = words.len();
    let ends_in_point = n >= 2 && words[n - 1] == "point";
    let mut main = String::new();
    for (index, word) in escaped.iter().enumerate() {
        if index > 0 {
            main.push_str(if ends_in_point && index == n - 1 { r"[\s\-]*" } else { r"[\s\-]+" });
        }
        main.push_str(word);
    }
    if ends_in_point && words[n - 2] == "dot" {
        let dotted = if n == 2 {
            r"\.point".to_string()
        } else {
            format!(r"{}[\s\-]*\.[ \t]*point", escaped[..n - 2].join(r"[\s\-]+"))
        };
        return format!("(?:{main}|{dotted})");
    }
    format!("(?:{main})")
}

/// The regular expression for all the phrases, longest first, and each phrase with its action and rule.
fn phrase_table(rules: &[&TidyRule]) -> Option<(Regex, Vec<Entry>)> {
    let mut table: Vec<Entry> = Vec::new();
    for (index, rule) in rules.iter().enumerate() {
        let Some(action) = LayoutAction::parse(&rule.replace) else { continue };
        if matches!(action, LayoutAction::SaidNumber | LayoutAction::JoinPauses) {
            continue;
        }
        for term in terms_of(&rule.find) {
            let key = normal(&term);
            // The first rule that holds a phrase keeps it.
            if key.is_empty() || table.iter().any(|e| e.key == key) {
                continue;
            }
            let pattern = phrase_pattern(&key);
            let Ok(exact) = RegexBuilder::new(&format!("^{pattern}$")).case_insensitive(true).build() else { continue };
            table.push(Entry { key, action, rule: index, exact, pattern });
        }
    }
    if table.is_empty() {
        return None;
    }
    let mut order: Vec<&Entry> = table.iter().collect();
    order.sort_by(|a, b| b.key.chars().count().cmp(&a.key.chars().count()).then_with(|| a.key.cmp(&b.key)));
    let pattern = order.iter().map(|e| e.pattern.as_str()).collect::<Vec<_>>().join("|");
    let re = RegexBuilder::new(&pattern).case_insensitive(true).build().ok()?;
    Some((re, table))
}

/// The number said straight after a numbered phrase, in `rest` (the text after the phrase): a word from
/// "one" to "twenty" or up to four digits, after a space, with the comma or the full stops Whisper put after
/// it. Gives the bytes used and the number. "2.5 kg", "1,000", "2nd" and "one-off" are not numbers here.
fn spoken_number(rest: &str) -> Option<(usize, u64)> {
    let trimmed = rest.trim_start_matches(is_hspace);
    let lead = rest.len() - trimmed.len();
    if lead == 0 {
        return None;
    }
    let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
    let (len, value) = if !digits.is_empty() {
        if digits.len() > 4 {
            return None;
        }
        let after = &trimmed[digits.len()..];
        let mut chars = after.chars();
        match chars.next() {
            Some(c) if is_word_char(c) => return None,
            Some('.') | Some(',') if chars.next().is_some_and(|d| d.is_ascii_digit()) => return None,
            _ => {}
        }
        (digits.len(), digits.parse::<u64>().ok()?)
    } else {
        let word: String = trimmed.chars().take_while(|c| c.is_alphabetic()).collect();
        let index = NUMBER_WORDS.iter().position(|w| w.eq_ignore_ascii_case(&word))?;
        if trimmed[word.len()..].chars().next().is_some_and(is_word_char) {
            return None;
        }
        (word.len(), index as u64 + 1)
    };
    // The comma, or the full stops or ellipsis, Whisper put after the number.
    let after = &trimmed[len..];
    let mark = if after.starts_with(',') {
        1
    } else {
        after.chars().take_while(|c| *c == '.' || *c == '\u{2026}').map(char::len_utf8).sum()
    };
    Some((lead + len + mark, value))
}

/// Whether the word "number" comes next (after spaces), as a whole word.
fn number_follows(rest: &str) -> bool {
    let rest = rest.trim_start_matches(is_hspace);
    rest.len() >= 6
        && rest.is_char_boundary(6)
        && rest[..6].eq_ignore_ascii_case("number")
        && !rest[6..].chars().next().is_some_and(is_word_char)
}

/// The matches, left to right, that are whole phrases.
fn find_hits(text: &str, re: &Regex, table: &[Entry]) -> Vec<Hit> {
    let mut hits = Vec::new();
    let mut pos = 0;
    while pos <= text.len() {
        let Some(m) = re.find_at(text, pos) else { break };
        if m.start() == m.end() {
            pos = m.end() + text[m.end()..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let matched = &text[m.start()..m.end()];
        let mut ok = is_whole(text, m.start(), m.end());
        // A ".point" stands for "dot point" only at the start of a word.
        if ok && matched.starts_with('.') && text[..m.start()].chars().next_back().is_some_and(|c| !c.is_whitespace()) {
            ok = false;
        }
        // A "." read as the word "dot" never takes the "Point" of "Point number 2".
        if ok && matched.contains('.') && number_follows(&text[m.end()..]) {
            ok = false;
        }
        if ok {
            if let Some(entry) = table.iter().find(|e| e.exact.is_match(matched)) {
                let mut end = m.end();
                let mut number = None;
                if entry.action == LayoutAction::Numbered {
                    if let Some((used, value)) = spoken_number(&text[end..]) {
                        end += used;
                        number = Some(value);
                    }
                }
                hits.push(Hit { start: m.start(), end, action: entry.action, rule: entry.rule, number });
                pos = end;
                continue;
            }
            pos = m.end();
        } else {
            pos = m.start() + text[m.start()..].chars().next().map_or(1, char::len_utf8);
        }
    }
    hits
}

/// A line that is only a list marker, with nothing after it: "- ", "    - ", "1. ".
fn is_empty_marker(line: &str) -> bool {
    let body = line.trim_end_matches(is_hspace);
    let body = body.trim_start_matches(is_hspace);
    if body == "-" {
        return true;
    }
    match body.strip_suffix('.') {
        Some(digits) => !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()),
        None => false,
    }
}

/// The number at the start of a numbered item's line ("3. milk" gives 3), when the line is one.
fn item_number(line: &str) -> Option<u64> {
    let digits: String = line.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return None;
    }
    let rest = &line[digits.len()..];
    if rest.starts_with(". ") || rest == "." {
        digits.parse().ok()
    } else {
        None
    }
}

/// The start of the last line of `out`.
fn last_line_start(out: &str) -> usize {
    out.rfind('\n').map_or(0, |i| i + 1)
}

/// Puts one action's line breaks and marker at the end of `out`. A numbered item uses the number that was
/// said (`spoken`) when there is one.
fn put_action(out: &mut String, action: LayoutAction, spoken: Option<u64>) {
    // A list marker with nothing after it is replaced, so "new bullet new bullet" gives one marker.
    let start = last_line_start(out);
    if is_empty_marker(&out[start..]) {
        out.truncate(start);
    }
    // Spaces at the end of the line go; line breaks are counted.
    let kept = out.trim_end_matches(is_hspace).len();
    out.truncate(kept);
    let newlines = out.chars().rev().take_while(|c| *c == '\n').count();
    let want = match action {
        LayoutAction::LineBreak => (newlines + 1).min(2),
        LayoutAction::Paragraph => 2,
        // A list item needs a line of its own; at the very start of the text there is nothing to leave.
        _ => if out.is_empty() { 0 } else { newlines.max(1) },
    };
    for _ in newlines..want {
        out.push('\n');
    }
    match action {
        LayoutAction::LineBreak | LayoutAction::Paragraph => {}
        LayoutAction::Bullet => out.push_str("- "),
        LayoutAction::SubBullet => out.push_str("    - "),
        LayoutAction::JoinPauses => {}
        LayoutAction::Numbered | LayoutAction::SaidNumber => {
            // The number that was said, else it counts on from the line straight above when that is a
            // numbered item; any other line, or a blank line between, starts again at 1.
            let number = if let Some(said) = spoken {
                said
            } else if want == 1 {
                let above_end = out.len() - 1;
                let above_start = out[..above_end].rfind('\n').map_or(0, |i| i + 1);
                item_number(&out[above_start..above_end]).map_or(1, |n| n.saturating_add(1))
            } else {
                1
            };
            out.push_str(&format!("{number}. "));
        }
    }
}

/// The text between two matches, cleaned: the comma or full stop that Whisper put after the phrase before
/// it goes (`after_phrase`), and the one before the phrase after it goes when it is a comma, or a full
/// stop at the end of a list item. A comma that ends the line before a list (`list_follows`) becomes a colon.
fn clean_piece(piece: &str, after_phrase: bool, break_follows: bool, in_item: bool, list_follows: bool) -> String {
    let mut text = piece;
    if after_phrase {
        text = text.trim_start_matches(is_hspace);
        if let Some(rest) = text.strip_prefix([',', '.', ';', ':']) {
            // Not the first dots of an ellipsis.
            if !rest.starts_with('.') {
                text = rest.trim_start_matches(is_hspace);
            }
        }
    }
    let mut text = text.trim_end_matches(is_hspace);
    if let Some(rest) = text.strip_suffix(',') {
        // A comma before a break, or at the end of a list item, is Whisper's pause, not the item's.
        if break_follows || in_item {
            text = rest.trim_end_matches(is_hspace);
            if list_follows && !in_item && !text.is_empty() && !text.ends_with([':', '.', '?', '!', ';']) {
                return format!("{text}:");
            }
        }
    } else if in_item {
        // A full stop at the end of a list item too (not the last dot of an ellipsis).
        if let Some(rest) = text.strip_suffix('.') {
            if !rest.ends_with('.') {
                text = rest.trim_end_matches(is_hspace);
            }
        }
    }
    text.to_string()
}

/// Applies a block of layout rules (rules that sit next to each other in the table) to a text.
/// Gives the new text and, for each rule in the block, how many phrases it matched. A text with no layout
/// phrase comes back as it was.
pub fn apply_layout_block(text: &str, rules: &[&TidyRule]) -> (String, Vec<u64>) {
    let mut counts = vec![0u64; rules.len()];
    // The dots of pauses go first, so the phrases and numbers after them are seen in running text.
    let mut joined = text.to_string();
    for (index, rule) in rules.iter().enumerate() {
        if LayoutAction::parse(&rule.replace) == Some(LayoutAction::JoinPauses) {
            let (next, count) = join_pauses(&joined, &terms_of(&rule.find));
            joined = next;
            counts[index] = count;
        }
    }
    let text = joined.as_str();
    let mut hits = match phrase_table(rules) {
        Some((re, table)) => find_hits(text, &re, &table),
        None => Vec::new(),
    };
    for (index, rule) in rules.iter().enumerate() {
        if LayoutAction::parse(&rule.replace) == Some(LayoutAction::SaidNumber) {
            for said in said_numbers(text, &terms_of(&rule.find)) {
                // A number that belongs to a phrase ("point number 2") is the phrase's.
                if hits.iter().all(|h| said.end <= h.start || said.start >= h.end) {
                    hits.push(Hit { start: said.start, end: said.end, action: LayoutAction::SaidNumber, rule: index, number: Some(said.value) });
                }
            }
        }
    }
    if hits.is_empty() {
        return (joined, counts);
    }
    hits.sort_by_key(|h| h.start);
    let mut out = String::with_capacity(text.len() + 16);
    let mut from = 0;
    let mut previous: Option<&Hit> = None;
    for hit in &hits {
        out.push_str(&piece_between(text, from, hit.start, previous, Some(hit.action)));
        put_action(&mut out, hit.action, hit.number);
        counts[hit.rule] += 1;
        previous = Some(hit);
        from = hit.end;
    }
    out.push_str(&piece_between(text, from, text.len(), previous, None));
    (tidy_lines(&out), counts)
}

/// The text from `from` to `to`, between two matches (or the last match and the end), cleaned.
fn piece_between(text: &str, from: usize, to: usize, previous: Option<&Hit>, next: Option<LayoutAction>) -> String {
    let in_item = previous.is_some_and(|h| h.action.is_item());
    let raw = &text[from..to];
    let piece = clean_piece(raw, previous.is_some(), next.is_some(), in_item, next.is_some_and(LayoutAction::is_item));
    let Some(hit) = previous.filter(|h| h.action == LayoutAction::SaidNumber) else { return piece };
    // An item of several sentences keeps its last full stop; one short item loses it, as bullets do.
    let mut piece = piece;
    let several = piece.contains(". ") || piece.contains("? ") || piece.contains("! ");
    if several && raw.trim_end().ends_with('.') && !piece.ends_with('.') {
        piece.push('.');
    }
    // The number had the capital of the sentence; the first word takes it over.
    if text[hit.start..].starts_with(char::is_uppercase) {
        piece = with_capital(&piece);
    }
    piece
}

/// Spaces trimmed at the end of each line (a line that is only a marker keeps its space), and no more than
/// two line breaks in a row.
fn tidy_lines(text: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        lines.push(if is_empty_marker(line) { line } else { line.trim_end_matches(is_hspace) });
    }
    let mut out = String::with_capacity(text.len());
    let mut blank_run = 0;
    for (index, line) in lines.iter().enumerate() {
        if line.is_empty() && index > 0 {
            blank_run += 1;
            if blank_run > 1 {
                continue;
            }
        } else if !line.is_empty() {
            blank_run = 0;
        }
        if index > 0 {
            out.push('\n');
        }
        out.push_str(line);
    }
    out
}
