// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/learn/soundkey.rs
//! A short code of how a word sounds, for Echo Voice's mishearing test.

/// A sound key for a text of one or more words, step by step.
/// Lower case, keep only letters a to z, then apply the start rules, the
/// anywhere rules in order, the c/q/z rule, drop vowels after the first
/// letter, collapse runs, and upper case.
pub fn sound_key(text: &str) -> String {
    // Step 1: lower case; keep only the letters a to z (spaces go).
    let mut s: String = text
        .to_lowercase()
        .chars()
        .filter(|c| matches!(c, 'a'..='z'))
        .collect();
    if s.is_empty() {
        return String::new();
    }

    // Step 2: at the start: "kn" becomes "n", "wr" becomes "r", "wh" becomes "w", "x" becomes "s".
    s = replace_start(&s, "kn", "n");
    s = replace_start(&s, "wr", "r");
    s = replace_start(&s, "wh", "w");
    s = replace_start(&s, "x", "s");

    // Step 3: anywhere, in this order: "tch" -> "ch", "sch" -> "sk", "ph" -> "f",
    // "ck" -> "k", "qu" -> "kw", "dg" -> "j", "gh" -> "" (not at the start),
    // "sh" -> "1", "ch" -> "2", "th" -> "0", "x" -> "ks".
    s = replace_all(&s, "tch", "ch");
    s = replace_all(&s, "sch", "sk");
    s = replace_all(&s, "ph", "f");
    s = replace_all(&s, "ck", "k");
    s = replace_all(&s, "qu", "kw");
    s = replace_all(&s, "dg", "j");
    s = remove_gh_not_start(&s);
    s = replace_all(&s, "sh", "1");
    s = replace_all(&s, "ch", "2");
    s = replace_all(&s, "th", "0");
    s = replace_all(&s, "x", "ks");

    // Step 4: "c" before "e", "i" or "y" becomes "s"; any other "c" becomes "k";
    // "q" becomes "k"; "z" becomes "s".
    let mut step4 = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == 'c' {
            let next = chars.get(i + 1).copied();
            if matches!(next, Some('e') | Some('i') | Some('y')) {
                step4.push('s');
            } else {
                step4.push('k');
            }
            i += 1;
        } else if c == 'q' {
            step4.push('k');
            i += 1;
        } else if c == 'z' {
            step4.push('s');
            i += 1;
        } else {
            step4.push(c);
            i += 1;
        }
    }
    s = step4;

    // Step 5: the first letter is kept; after it, the vowels a, e, i, o, u and y are removed.
    let mut step5 = String::with_capacity(s.len());
    let mut first = true;
    for c in s.chars() {
        if first {
            step5.push(c);
            first = false;
        } else if !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y') {
            step5.push(c);
        }
    }
    s = step5;

    // Step 6: runs of the same character become one.
    let mut step6 = String::with_capacity(s.len());
    let mut prev: Option<char> = None;
    for c in s.chars() {
        if prev != Some(c) {
            step6.push(c);
            prev = Some(c);
        }
    }

    // Step 7: upper case.
    step6.to_uppercase()
}

/// If `s` starts with `prefix`, return `replacement` followed by the rest;
/// otherwise return `s` unchanged.
fn replace_start(s: &str, prefix: &str, replacement: &str) -> String {
    if let Some(rest) = s.strip_prefix(prefix) {
        return format!("{}{}", replacement, rest);
    }
    s.to_string()
}

/// Replace every non-overlapping occurrence of `from` with `to`.
fn replace_all(s: &str, from: &str, to: &str) -> String {
    // CHOICE: a simple left-to-right replacement; "sch" is replaced before "ch"
    // so step 3's order is honoured.
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let f: Vec<char> = from.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i..].starts_with(&f) {
            out.push_str(to);
            i += f.len();
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// Remove "gh" everywhere except at the start of the string.
fn remove_gh_not_start(s: &str) -> String {
    // CHOICE: "gh" at the start is kept; every later "gh" is removed.
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if i > 0 && chars[i] == 'g' && chars.get(i + 1) == Some(&'h') {
            i += 2;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}
