// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/tidy/engine.rs
//! Applies the tidy rules to a text: pure, deterministic, no files, no network and no model.
//!
//! Every rule is a small, careful change that must never change what was said. A rule that finds
//! nothing leaves the text as it was. There is no safety net: a result may be empty (a recording of only
//! fillers) and may have lost most of its words (maintainer, 2026-12-14: "If I said 'um um um um um um' I'd expect
//! that to be cleaned out").
//!
//! Checked in regex 1.13.2 (crate sources): `RegexBuilder::case_insensitive`, `Regex::find_at(haystack, start)`
//! (it looks at text before `start` for anchors, and matches may not start before it), `regex::escape`,
//! `regex::NoExpand` for a replacement used as plain text, and the linear-time search (no backtracking).

use regex::{NoExpand, Regex, RegexBuilder};

use crate::tidy::layout::apply_layout_block;
use crate::tidy::punctuation::apply_punctuation;
use crate::types::tidy::{TidyKind, TidyResult, TidyRule};

/// The longest regular expression a rule may hold, in characters.
pub const MAX_PATTERN_CHARS: usize = 500;

/// Abbreviations whose full stop does not end a sentence, so the next word keeps its case.
pub(crate) const ABBREVIATIONS: [&str; 14] = [
    "mr", "mrs", "ms", "dr", "prof", "sr", "jr", "st", "vs", "etc", "approx", "inc", "ltd", "fig",
];

/// Compiles a pattern the way rules use it: case-insensitive unless `match_case`.
/// A plain sentence says why it was refused.
pub fn compile_pattern(pattern: &str, match_case: bool) -> Result<Regex, String> {
    if pattern.trim().is_empty() {
        return Err("A pattern needs something to look for.".to_string());
    }
    if pattern.chars().count() > MAX_PATTERN_CHARS {
        return Err(format!("This pattern is longer than {MAX_PATTERN_CHARS} characters. Use a shorter one."));
    }
    RegexBuilder::new(pattern)
        .case_insensitive(!match_case)
        .build()
        .map_err(|error| {
            // The crate's message is long and has the pattern in it; its first line says what is wrong.
            let reason = error.to_string();
            let line = reason.lines().rev().find(|l| l.trim_start().starts_with("error:")).unwrap_or("it is not valid");
            let line = line.trim().trim_start_matches("error:").trim();
            format!("This pattern cannot be used: {line}.")
        })
}

/// Applies the enabled rules, top to bottom. Layout rules that sit next to each other are applied together
/// (see `layout.rs`). The result may be empty.
pub fn apply_rules(text: &str, rules: &[TidyRule]) -> TidyResult {
    let mut current = text.to_string();
    let mut fired: Vec<(String, u64)> = Vec::new();
    let enabled: Vec<&TidyRule> = rules.iter().filter(|rule| rule.enabled).collect();
    let mut index = 0;
    while index < enabled.len() {
        if enabled[index].kind == TidyKind::Layout {
            let mut end = index;
            while end < enabled.len() && enabled[end].kind == TidyKind::Layout {
                end += 1;
            }
            let block = &enabled[index..end];
            let (next, counts) = apply_layout_block(&current, block);
            if next != current {
                for (rule, count) in block.iter().zip(counts) {
                    if count > 0 {
                        fired.push((rule.id.clone(), count));
                    }
                }
                current = next;
            }
            index = end;
            continue;
        }
        let (next, count) = apply_rule(&current, enabled[index]);
        if count > 0 && next != current {
            fired.push((enabled[index].id.clone(), count));
            current = next;
        }
        index += 1;
    }
    TidyResult { text: current, fired }
}

/// Applies one rule; the count is how many changes it made (0 when the text did not change).
fn apply_rule(text: &str, rule: &TidyRule) -> (String, u64) {
    let (next, count) = match rule.kind {
        TidyKind::Remove => remove_terms(text, rule),
        TidyKind::Replace => replace_text(text, rule),
        TidyKind::Pattern => replace_pattern(text, rule),
        TidyKind::RepeatedWords => collapse_repeats(text, rule),
        TidyKind::Layout => {
            let (next, counts) = apply_layout_block(text, &[rule]);
            (next, counts.iter().sum())
        }
        TidyKind::Punctuation => apply_punctuation(text, rule),
        TidyKind::Spacing => fix_spacing(text),
        TidyKind::SentenceCase => fix_case(text),
    };
    if next == text { (next, 0) } else { (next, count.max(1)) }
}

// ---- shared helpers ----

/// A space, tab or no-break space: white space that is not a line break.
pub(crate) fn is_hspace(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\u{a0}'
}

/// A character that is part of a word for the whole-word check: letters, digits, "_", apostrophes and hyphens.
pub(crate) fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '\'' || c == '\u{2019}' || c == '-'
}

/// Whether a match is a whole word: the character before and the character after are not word
/// characters. An edge that is itself not a word character (a term such as "&") needs no check.
pub(crate) fn is_whole(text: &str, start: usize, end: usize) -> bool {
    let matched = &text[start..end];
    let left_open = matched.chars().next().is_some_and(is_word_char);
    let right_open = matched.chars().next_back().is_some_and(is_word_char);
    if left_open && text[..start].chars().next_back().is_some_and(is_word_char) {
        return false;
    }
    if right_open && text[end..].chars().next().is_some_and(is_word_char) {
        return false;
    }
    true
}

/// The terms of a comma-separated list, trimmed, with empty ones left out.
pub(crate) fn terms_of(list: &str) -> Vec<String> {
    list.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect()
}

/// One regular expression matching any of the plain-text terms, longest first.
fn terms_regex(terms: &[String], match_case: bool) -> Option<Regex> {
    if terms.is_empty() {
        return None;
    }
    let mut sorted: Vec<&String> = terms.iter().collect();
    sorted.sort_by(|a, b| b.chars().count().cmp(&a.chars().count()).then_with(|| a.cmp(b)));
    sorted.dedup();
    let pattern = sorted.iter().map(|t| regex::escape(t)).collect::<Vec<_>>().join("|");
    RegexBuilder::new(&pattern).case_insensitive(!match_case).build().ok()
}

/// The next match at or after `from` that is a whole word (when `whole`).
fn next_match(re: &Regex, text: &str, from: usize, whole: bool) -> Option<(usize, usize)> {
    let mut pos = from;
    while pos <= text.len() {
        let m = re.find_at(text, pos)?;
        if m.start() == m.end() {
            // A term cannot be empty, but never loop on an empty match.
            pos = m.end() + text[m.end()..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        if !whole || is_whole(text, m.start(), m.end()) {
            return Some((m.start(), m.end()));
        }
        pos = m.start() + text[m.start()..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// Whether a word may take a capital without damage: it starts with a lower-case letter and has no
/// capital inside (iPhone, eBay) and nothing that makes it an address, such as "." "@" "/" inside.
pub(crate) fn can_capitalise(word: &str) -> bool {
    let core = word.trim_matches(|c: char| !c.is_alphanumeric());
    let Some(first) = core.chars().next() else { return false };
    if !first.is_alphabetic() || !first.is_lowercase() {
        return false;
    }
    if core.chars().skip(1).any(|c| c.is_uppercase()) {
        return false;
    }
    !core.chars().any(|c| matches!(c, '.' | '@' | '/' | '\\' | '_' | ':'))
}

/// The word at the start of `text` (up to white space).
pub(crate) fn first_word(text: &str) -> &str {
    text.split(char::is_whitespace).next().unwrap_or("")
}

/// `text` with its first letter made a capital (the first character that is a letter).
fn capitalise_first(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut done = false;
    for c in text.chars() {
        if !done && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            done = true;
        } else {
            out.push(c);
        }
    }
    out
}

// ---- Remove ----

/// Removes each listed word or phrase and tidies the commas and spaces left behind.
fn remove_terms(text: &str, rule: &TidyRule) -> (String, u64) {
    let Some(re) = terms_regex(&terms_of(&rule.find), rule.match_case) else { return (text.to_string(), 0) };
    if !rule.whole_words {
        let count = re.find_iter(text).count() as u64;
        return (re.replace_all(text, NoExpand("")).into_owned(), count);
    }
    let mut out = text.to_string();
    let mut pos = 0;
    let mut count = 0u64;
    while let Some((start, end)) = next_match(&re, &out, pos, true) {
        let (next, resume) = splice_out(&out, start, end);
        out = next;
        pos = resume;
        count += 1;
    }
    (out, count)
}

/// Takes the word at `start..end` out of the text with the pause marks that went with it, and says
/// where the search for the next word should go on from.
///
/// A filler is usually written with its own commas ("So, um, I think"). A comma straight after the filler
/// goes with it. A comma before it stays when the filler sat between two commas, so a list keeps its
/// separator ("apples, um, oranges" gives "apples, oranges"), and goes when nothing follows
/// but the end of the sentence ("Well, um." gives "Well.").
fn splice_out(text: &str, start: usize, end: usize) -> (String, usize) {
    let before_full = &text[..start];
    let before = before_full.trim_end_matches(is_hspace);
    let space_before = before.len() != before_full.len();
    let rest_full = &text[end..];
    let mut after = rest_full.trim_start_matches(is_hspace);
    let mut space_after = after.len() != rest_full.len();
    if let Some(stripped) = after.strip_prefix(',') {
        let trimmed = stripped.trim_start_matches(is_hspace);
        space_after = space_after || trimmed.len() != stripped.len();
        after = trimmed;
    }
    let at_line_start = before.is_empty() || before.ends_with('\n');
    let last = before.chars().next_back();
    let sentence_start = at_line_start || matches!(last, Some('.') | Some('?') | Some('!'));
    let after_is_end = after.is_empty() || after.starts_with('\n');
    let after_is_mark = after.starts_with(['.', '?', '!', ';', ':', ')', ']', '"', '\u{201d}', '\u{2019}']);
    let mut head = before.to_string();
    if last == Some(',') && (after_is_end || after_is_mark) {
        head.pop();
    }
    // A filler that stood alone as a sentence ("Yes. Um. No.") takes its own mark with it.
    let own_mark = (head.is_empty() || head.ends_with(['.', '?', '!', '\n'])) && after.starts_with(['.', '?', '!']);
    let after = if own_mark { after.trim_start_matches(['.', '?', '!']).trim_start_matches(is_hspace) } else { after };
    let after_is_end = after.is_empty() || after.starts_with('\n');
    let after_is_mark = after.starts_with(['.', '?', '!', ';', ':', ')', ']', '"', '\u{201d}', '\u{2019}']);
    let mut tail = after.to_string();
    let was_capital = text[start..end].chars().next().is_some_and(char::is_uppercase);
    if was_capital && sentence_start && can_capitalise(first_word(&tail)) {
        tail = capitalise_first(&tail);
    }
    let separator = if head.is_empty() || head.ends_with('\n') || after_is_end || after_is_mark {
        ""
    } else if space_before || space_after {
        " "
    } else {
        ""
    };
    let resume = head.len();
    (format!("{head}{separator}{tail}"), resume)
}

// ---- Replace and Pattern ----

/// Replaces plain text, whole words only when asked.
fn replace_text(text: &str, rule: &TidyRule) -> (String, u64) {
    let find = rule.find.trim();
    if find.is_empty() {
        return (text.to_string(), 0);
    }
    let Ok(re) = RegexBuilder::new(&regex::escape(find)).case_insensitive(!rule.match_case).build() else {
        return (text.to_string(), 0);
    };
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    let mut count = 0u64;
    for m in re.find_iter(text) {
        if rule.whole_words && !is_whole(text, m.start(), m.end()) {
            continue;
        }
        out.push_str(&text[last..m.start()]);
        out.push_str(&rule.replace);
        last = m.end();
        count += 1;
    }
    out.push_str(&text[last..]);
    (out, count)
}

/// Replaces with a regular expression. A pattern that does not compile does nothing.
fn replace_pattern(text: &str, rule: &TidyRule) -> (String, u64) {
    let Ok(re) = compile_pattern(&rule.find, rule.match_case) else { return (text.to_string(), 0) };
    let count = re.find_iter(text).count() as u64;
    if count == 0 {
        return (text.to_string(), 0);
    }
    (re.replace_all(text, rule.replace.as_str()).into_owned(), count)
}

// ---- RepeatedWords ----

/// The words of a text, with their byte ranges: letters and digits, with an apostrophe or hyphen between them.
fn word_ranges(text: &str) -> Vec<(usize, usize)> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut words = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].1.is_alphanumeric() {
            i += 1;
            continue;
        }
        let start = chars[i].0;
        let mut j = i + 1;
        while j < chars.len() {
            let c = chars[j].1;
            let joins = matches!(c, '\'' | '\u{2019}' | '-')
                && chars.get(j + 1).is_some_and(|(_, next)| next.is_alphanumeric());
            if c.is_alphanumeric() || joins {
                j += 1;
            } else {
                break;
            }
        }
        let end = chars.get(j).map_or(text.len(), |(index, _)| *index);
        words.push((start, end));
        i = j;
    }
    words
}

/// Keeps one of a word said twice or more in a row, with only spaces between. Words in `find` may repeat.
fn collapse_repeats(text: &str, rule: &TidyRule) -> (String, u64) {
    let allowed: Vec<String> = terms_of(&rule.find).iter().map(|t| t.to_lowercase()).collect();
    let words = word_ranges(text);
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    let mut count = 0u64;
    // The word kept, with the end of the last copy of it that was left out (a third copy has a space-only gap after that).
    let mut previous: Option<(usize, usize, usize)> = None;
    for (start, end) in words {
        let word = &text[start..end];
        if let Some((kept_start, kept_end, last_end)) = previous {
            let gap = &text[last_end..start];
            let prev_word = &text[kept_start..kept_end];
            let same = if rule.match_case { prev_word == word } else { prev_word.to_lowercase() == word.to_lowercase() };
            if same
                && !gap.is_empty()
                && gap.chars().all(is_hspace)
                && word.chars().any(char::is_alphabetic)
                && !allowed.contains(&word.to_lowercase())
            {
                out.push_str(&text[copied..last_end]);
                copied = end;
                count += 1;
                previous = Some((kept_start, kept_end, end));
                continue;
            }
        }
        previous = Some((start, end, end));
    }
    out.push_str(&text[copied..]);
    (out, count)
}

// ---- Spacing ----

/// Collapses runs of spaces, keeps spaces out from before , . ; : ? ! and puts one after them, and trims the ends.
///
/// The space after a mark is added only where a missing space is plain: after "," ";" and "!" before a
/// letter, after "?" before a capital, and after "." before a capital when a word of two letters or
/// more comes first. So "1,000", "3.5", "e.g.", "U.S.", "example.com", "std::vector" and
/// "page?id=5" are left as they are.
fn fix_spacing(text: &str) -> (String, u64) {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 8);
    let mut count = 0u64;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if is_hspace(c) {
            let mut j = i;
            while j < chars.len() && is_hspace(chars[j]) {
                j += 1;
            }
            let run = j - i;
            let next = chars.get(j).copied();
            let at_line_start = out.is_empty() || out.ends_with('\n');
            // The four-space indent of a sub-bullet ("    - item") is layout, not a stray space.
            if at_line_start && c == ' ' && run == 4 && next == Some('-') && chars.get(j + 1) == Some(&' ') {
                out.push_str("    ");
                i = j;
                continue;
            }
            let drop = match next {
                None | Some('\n') | Some('\r') => true,
                _ if at_line_start => true,
                Some(',') | Some(';') | Some('?') | Some('!') => true,
                Some('.') | Some(':') => chars.get(j + 1).map_or(true, |after| after.is_whitespace()),
                _ => false,
            };
            if drop {
                count += 1;
            } else {
                if run > 1 || c != ' ' {
                    count += 1;
                }
                out.push(' ');
            }
            i = j;
            continue;
        }
        out.push(c);
        if let Some(&next) = chars.get(i + 1) {
            let prev = if i > 0 { Some(chars[i - 1]) } else { None };
            let add = match c {
                ',' | ';' | '!' => next.is_alphabetic(),
                '?' => next.is_uppercase(),
                '.' => next.is_uppercase()
                    && prev.is_some_and(char::is_lowercase)
                    && i >= 2
                    && chars[i - 2].is_alphabetic(),
                _ => false,
            };
            if add {
                out.push(' ');
                count += 1;
            }
        }
        i += 1;
    }
    (out, count)
}

// ---- SentenceCase ----

/// The pieces of one white-space-separated token: the marks before the word, the word, the marks after.
/// A token with no letter or digit is all "marks before".
fn split_token(token: &str) -> (&str, &str, &str) {
    let core_start = token.find(char::is_alphanumeric).unwrap_or(token.len());
    let core_end = token
        .rfind(char::is_alphanumeric)
        .map_or(core_start, |i| i + token[i..].chars().next().map_or(0, char::len_utf8));
    (&token[..core_start], &token[core_start..core_end], &token[core_end..])
}

/// Whether the closing marks of a token end a sentence, given the word before them.
fn ends_sentence(core: &str, trail: &str) -> bool {
    let marks = trail.trim_end_matches(['"', '\'', '\u{201d}', '\u{2019}', ')', ']']);
    if marks.ends_with("..") || marks.ends_with('\u{2026}') {
        return false;
    }
    if marks.ends_with('?') || marks.ends_with('!') {
        return true;
    }
    if !marks.ends_with('.') {
        return false;
    }
    let lower = core.to_lowercase();
    // A number and a full stop may be a list number or an ordinal ("3. the end"), so the next word keeps its case.
    if core.chars().all(|c| c.is_ascii_digit()) || core.contains('.') || ABBREVIATIONS.contains(&lower.as_str()) {
        return false;
    }
    let single_letter = core.chars().count() == 1 && core.chars().all(char::is_alphabetic);
    !(single_letter && lower != "i" && lower != "a")
}

/// A capital letter at the start of the text and after . ? !, and "i" becomes "I".
fn fix_case(text: &str) -> (String, u64) {
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut at_start = true;
    let mut index = 0;
    while index < text.len() {
        let rest = &text[index..];
        let skipped = rest.len() - rest.trim_start_matches(char::is_whitespace).len();
        // A line break ends a sentence: the text after "new line" or "new paragraph" starts a new one.
        let after_break = index == 0 || rest[..skipped].contains('\n');
        if rest[..skipped].contains('\n') {
            at_start = true;
        }
        index += skipped;
        if index >= text.len() {
            break;
        }
        let rest = &text[index..];
        let token_len = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let token = &rest[..token_len];
        // A bullet ("- item") at the start of a line: the item's first word keeps its case (maintainer, 2026-12-14).
        if after_break && token == "-" {
            at_start = false;
            index += token_len;
            continue;
        }
        let (lead, core, trail) = split_token(token);
        let core_at = index + lead.len();
        let lone_i = core == "i"
            && lead.chars().all(|c| matches!(c, '"' | '\'' | '\u{201c}' | '\u{2018}'))
            && !trail.contains([')', ']']);
        let contraction = ["i'm", "i'll", "i'd", "i've"].contains(&core)
            && lead.chars().all(|c| matches!(c, '"' | '\'' | '\u{201c}' | '\u{2018}'))
            && !trail.contains([')', ']']);
        if lone_i || contraction {
            edits.push((core_at, core_at + 1, "I".to_string()));
        } else if at_start && can_capitalise(token) && !trail.starts_with(')') {
            // A word closed by a bracket ("(i)", "a)") is a list marker, not the start of a sentence.
            let first_len = core.chars().next().map_or(0, char::len_utf8);
            let upper: String = core.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
            edits.push((core_at, core_at + first_len, upper));
        }
        at_start = if core.is_empty() {
            at_start || lead.contains(['?', '!'])
        } else {
            ends_sentence(core, trail)
        };
        index += token_len;
    }
    if edits.is_empty() {
        return (text.to_string(), 0);
    }
    let count = edits.len() as u64;
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (start, end, replacement) in edits {
        out.push_str(&text[copied..start]);
        out.push_str(&replacement);
        copied = end;
    }
    out.push_str(&text[copied..]);
    (out, count)
}
