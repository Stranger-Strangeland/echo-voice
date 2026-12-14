// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/learn/diff.rs

//! Finds the changed runs between an original transcript and an edited one.

use crate::util::text::compare_form;

/// The changed runs between `original` and `edited`, in text order.
/// Each pair is `(heard, word)`: `heard` is the original run in compared form
/// joined with one space, and `word` is the edited run as written with leading
/// and trailing punctuation removed. A run that is empty on one side gives no
/// pair.
pub fn changed_runs(original: &str, edited: &str) -> Vec<(String, String)> {
    let orig_words: Vec<&str> = original.split_whitespace().collect();
    let edit_words: Vec<&str> = edited.split_whitespace().collect();

    let orig_comp: Vec<String> = orig_words.iter().map(|w| compare_form(w)).collect();
    let edit_comp: Vec<String> = edit_words.iter().map(|w| compare_form(w)).collect();

    let matched = lcs_matches(&orig_comp, &edit_comp);

    let mut runs: Vec<(String, String)> = Vec::new();
    let mut oi = 0;
    let mut ei = 0;
    for &(mi, mj) in &matched {
        let orun = &orig_comp[oi..mi];
        let erun = &edit_words[ei..mj];
        if !orun.is_empty() && !erun.is_empty() {
            let heard = orun.join(" ");
            let word = strip_ends_run(erun);
            if !word.is_empty() {
                runs.push((heard, word));
            }
        }
        oi = mi + 1;
        ei = mj + 1;
    }

    let orun = &orig_comp[oi..];
    let erun = &edit_words[ei..];
    if !orun.is_empty() && !erun.is_empty() {
        let heard = orun.join(" ");
        let word = strip_ends_run(erun);
        if !word.is_empty() {
            runs.push((heard, word));
        }
    }

    runs
}

/// The index pairs matched by the longest common subsequence, in text order.
fn lcs_matches(a: &[String], b: &[String]) -> Vec<(usize, usize)> {
    let n = a.len();
    let m = b.len();
    let mut dp: Vec<Vec<usize>> = vec![vec![0; m + 1]; n + 1];
    for i in 1..=n {
        for j in 1..=m {
            if a[i - 1] == b[j - 1] {
                dp[i][j] = dp[i - 1][j - 1] + 1;
            } else if dp[i - 1][j] >= dp[i][j - 1] {
                dp[i][j] = dp[i - 1][j];
            } else {
                dp[i][j] = dp[i][j - 1];
            }
        }
    }
    let mut i = n;
    let mut j = m;
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    while i > 0 && j > 0 {
        if a[i - 1] == b[j - 1] {
            pairs.push((i - 1, j - 1));
            i -= 1;
            j -= 1;
        } else if dp[i - 1][j] >= dp[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    pairs.reverse();
    pairs
}

/// The edited run as written: each word with leading and trailing punctuation
/// removed, joined with one space. Case is kept.
// CHOICE: punctuation is any non-alphanumeric character at either end of a word.
fn strip_ends_run(run: &[&str]) -> String {
    let kept: Vec<String> = run.iter().map(|w| strip_ends(w)).collect();
    kept.join(" ")
}

/// `word` with leading and trailing non-alphanumeric characters removed.
fn strip_ends(word: &str) -> String {
    let start = match word.find(|c: char| c.is_alphanumeric()) {
        Some(s) => s,
        None => return String::new(),
    };
    let end = match word.rfind(|c: char| c.is_alphanumeric()) {
        Some(e) => e,
        None => return String::new(),
    };
    word[start..=end].to_string()
}
