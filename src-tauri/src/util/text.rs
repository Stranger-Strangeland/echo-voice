// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/util/text.rs
//! Small pure text helpers for counting words, comparing words and measuring how alike two texts are.

/// Counts the words in `text`, split on white space.
pub fn word_count(text: &str) -> u32 {
    text.split_whitespace().count() as u32
}

/// Returns `text` on one line (white space runs made one space), cut at `max_chars` characters with "..." added when cut.
pub fn first_line(text: &str, max_chars: usize) -> String {
    let one_line = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    if one_line.chars().count() <= max_chars {
        return one_line;
    }
    let mut cut: String = one_line.chars().take(max_chars).collect();
    cut.push_str("...");
    cut
}

/// Returns `word` in lower case with leading and trailing punctuation removed.
pub fn compare_form(word: &str) -> String {
    // CHOICE: "punctuation" means any character that is not a letter or digit; marks inside a word (such as an apostrophe) stay.
    word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}

/// Returns the `compare_form` of each word in `text`, leaving out empty ones.
pub fn compare_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(compare_form)
        .filter(|w| !w.is_empty())
        .collect()
}

/// Returns the length of the longest common subsequence of `a` and `b`.
pub fn lcs_len(a: &[String], b: &[String]) -> usize {
    if a.is_empty() || b.is_empty() {
        return 0;
    }
    let mut prev = vec![0usize; b.len() + 1];
    let mut curr = vec![0usize; b.len() + 1];
    for x in a {
        for (j, y) in b.iter().enumerate() {
            curr[j + 1] = if x == y {
                prev[j] + 1
            } else {
                prev[j + 1].max(curr[j])
            };
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

/// Returns the edit distance between `a` and `b`, counted in characters.
pub fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            curr[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(curr[j] + 1);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

fn letters_and_digits(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// Returns 1 minus the edit distance of the lower-case letters and digits of `a` and `b` over the longer length (1.0 when both are empty).
pub fn letters_alike(a: &str, b: &str) -> f32 {
    let a = letters_and_digits(a);
    let b = letters_and_digits(b);
    let longer = a.chars().count().max(b.chars().count());
    if longer == 0 {
        return 1.0;
    }
    1.0 - levenshtein(&a, &b) as f32 / longer as f32
}

/// Tells whether the bytes before `start` and from `end` in `text` are not letters or digits, or are the text's ends.
pub fn is_whole_word_at(text: &str, start: usize, end: usize) -> bool {
    // CHOICE: a range that is out of bounds or not on character boundaries is not a whole word.
    let before = match text.get(..start) {
        Some(s) => s,
        None => return false,
    };
    let after = match text.get(end..) {
        Some(s) => s,
        None => return false,
    };
    let before_ok = before.chars().next_back().map_or(true, |c| !c.is_alphanumeric());
    let after_ok = after.chars().next().map_or(true, |c| !c.is_alphanumeric());
    before_ok && after_ok
}
