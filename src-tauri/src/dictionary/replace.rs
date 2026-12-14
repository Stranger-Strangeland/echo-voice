// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/dictionary/replace.rs
//! Applies dictionary replacements and reports which dictionary entries were used.

use crate::types::dictionary::DictEntry;
use crate::util::text::is_whole_word_at;

#[derive(Clone, Copy)]
enum MatchStyle {
    Exact,
    WhiteSpace,
    WordForm,
}

fn same_char(a: char, b: char) -> bool {
    a.to_lowercase().eq(b.to_lowercase())
}

fn match_exact(text: &str, start: usize, pattern: &str) -> Option<usize> {
    if pattern.is_empty() {
        return None;
    }
    let mut end = start;
    for expected in pattern.chars() {
        let actual = text.get(end..)?.chars().next()?;
        if !same_char(actual, expected) {
            return None;
        }
        end += actual.len_utf8();
    }
    Some(end)
}

fn match_spaced(text: &str, start: usize, pattern: &str) -> Option<usize> {
    let parts: Vec<&str> = pattern.split_whitespace().collect();
    let mut end = match_exact(text, start, parts.first()?)?;
    for part in parts.iter().skip(1) {
        let mut spaced = end;
        while let Some(c) = text.get(spaced..)?.chars().next() {
            if !c.is_whitespace() {
                break;
            }
            spaced += c.len_utf8();
        }
        if spaced == end {
            return None;
        }
        end = match_exact(text, spaced, part)?;
    }
    Some(end)
}

fn match_word_form(text: &str, start: usize, pattern: &str) -> Option<usize> {
    let parts: Vec<&str> = pattern
        .split(|c| c == ' ' || c == '-')
        .filter(|part| !part.is_empty())
        .collect();
    let mut end = match_exact(text, start, parts.first()?)?;
    for part in parts.iter().skip(1) {
        if let Some(c) = text.get(end..)?.chars().next() {
            if c == ' ' || c == '-' {
                end += c.len_utf8();
            }
        }
        end = match_exact(text, end, part)?;
    }
    Some(end)
}

fn match_at(text: &str, start: usize, pattern: &str, style: MatchStyle) -> Option<usize> {
    let end = match style {
        MatchStyle::Exact => match_exact(text, start, pattern),
        MatchStyle::WhiteSpace => match_spaced(text, start, pattern),
        MatchStyle::WordForm => match_word_form(text, start, pattern),
    }?;
    if is_whole_word_at(text, start, end) {
        Some(end)
    } else {
        None
    }
}

fn find_match(text: &str, pattern: &str, style: MatchStyle, from: usize) -> Option<(usize, usize)> {
    for (offset, _) in text.get(from..)?.char_indices() {
        let start = from + offset;
        if let Some(end) = match_at(text, start, pattern, style) {
            return Some((start, end));
        }
    }
    None
}

fn replace_pattern(text: &str, pattern: &str, replacement: &str, style: MatchStyle) -> (String, bool) {
    let mut output = String::with_capacity(text.len());
    let mut copied_to = 0;
    let mut search_from = 0;
    let mut changed = false;
    while let Some((start, end)) = find_match(text, pattern, style, search_from) {
        output.push_str(&text[copied_to..start]);
        output.push_str(replacement);
        copied_to = end;
        search_from = end;
        changed = true;
    }
    if !changed {
        return (text.to_string(), false);
    }
    output.push_str(&text[copied_to..]);
    (output, true)
}

fn note_used(used: &mut Vec<String>, id: &str) {
    if !used.iter().any(|used_id| used_id == id) {
        used.push(id.to_string());
    }
}

/// Replaces heard-as texts with their dictionary words and returns the ids used.
pub fn replace_heard(text: &str, entries: &[DictEntry]) -> (String, Vec<String>) {
    let mut patterns: Vec<(&DictEntry, &str)> = entries
        .iter()
        .flat_map(|entry| entry.heard_as.iter().map(move |heard| (entry, heard.as_str())))
        .collect();
    patterns.sort_by(|(entry_a, heard_a), (entry_b, heard_b)| {
        heard_b
            .chars()
            .count()
            .cmp(&heard_a.chars().count())
            .then_with(|| entry_a.word.cmp(&entry_b.word))
            // CHOICE: Heard text and id break otherwise equal sorts deterministically.
            .then_with(|| heard_a.cmp(heard_b))
            .then_with(|| entry_a.id.cmp(&entry_b.id))
    });
    // Every match is found in the original text, longest heard-as first, and a later
    // match may not overlap an earlier one. Replacing one after another would let a shorter heard-as
    // ("new south") match inside a word already put in ("New South Wales").
    let mut spans: Vec<(usize, usize, &str)> = Vec::new();
    let mut used = Vec::new();
    for (entry, heard) in patterns {
        let mut from = 0;
        while let Some((start, end)) = find_match(text, heard, MatchStyle::WhiteSpace, from) {
            from = end.max(start + 1);
            if spans.iter().any(|&(s, e, _)| start < e && s < end) {
                continue;
            }
            spans.push((start, end, entry.word.as_str()));
            note_used(&mut used, &entry.id);
        }
    }
    spans.sort_by_key(|&(start, _, _)| start);
    let mut result = String::with_capacity(text.len());
    let mut copied_to = 0;
    for (start, end, word) in spans {
        result.push_str(&text[copied_to..start]);
        result.push_str(word);
        copied_to = end;
    }
    result.push_str(&text[copied_to..]);
    (result, used)
}

/// Writes dictionary words in their canonical form across spaces, hyphens and case.
pub fn fix_word_forms(text: &str, entries: &[DictEntry]) -> (String, Vec<String>) {
    let mut result = text.to_string();
    let mut used = Vec::new();
    for entry in entries {
        let (next, changed) = replace_pattern(&result, &entry.word, &entry.word, MatchStyle::WordForm);
        result = next;
        if changed {
            note_used(&mut used, &entry.id);
        }
    }
    (result, used)
}

/// Applies heard-as replacement then word-form fixing, with sorted unique ids.
pub fn apply_dictionary(text: &str, entries: &[DictEntry]) -> (String, Vec<String>) {
    let (replaced, heard_ids) = replace_heard(text, entries);
    let (fixed, form_ids) = fix_word_forms(&replaced, entries);
    let mut used = heard_ids;
    for id in form_ids {
        note_used(&mut used, &id);
    }
    used.sort();
    used.dedup();
    (fixed, used)
}

/// Returns ids of entries whose word appears as whole words, case ignored.
pub fn words_present(text: &str, entries: &[DictEntry]) -> Vec<String> {
    entries
        .iter()
        .filter(|entry| find_match(text, &entry.word, MatchStyle::Exact, 0).is_some())
        .map(|entry| entry.id.clone())
        .collect()
}
