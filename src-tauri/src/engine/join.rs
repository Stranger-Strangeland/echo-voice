// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/engine/join.rs
//! Joins speech pieces into transcript text and trims live text for the pill.

/// Whole-piece outputs that mean the model heard no useful speech.
pub const SILENCE_TEXTS: [&str; 8] = [
    "",
    "[BLANK_AUDIO]",
    "[ Silence ]",
    "(silence)",
    "[MUSIC]",
    "you",
    "Thank you.",
    "Thanks for watching!",
];

/// Returns whether the trimmed text is one of the silence outputs, ignoring case.
pub fn is_silence_text(text: &str) -> bool {
    let trimmed = text.trim();
    SILENCE_TEXTS
        .iter()
        .any(|silence| trimmed.eq_ignore_ascii_case(silence))
}

/// Abbreviations whose full stop belongs to the word, so it is never dropped at a join. Lower case.
pub const ABBREVIATIONS: [&str; 14] = [
    "etc.", "e.g.", "i.e.", "mr.", "mrs.", "ms.", "dr.", "vs.", "prof.", "st.", "inc.", "ltd.", "approx.", "cf.",
];

/// The most characters of earlier text handed to the engine as context.
pub const CONTEXT_MAX_CHARS: usize = 200;

/// The least room, in characters, worth giving the context; with less the context is left out.
pub const CONTEXT_MIN_CHARS: usize = 20;

/// The most characters of the whole prompt (dictionary hint, then context).
/// Whisper's prompt slot holds 223 tokens; at a pessimistic 3 characters a token that is about 660.
pub const PROMPT_TOTAL_CHARS: usize = 660;

/// Returns whether a word is a lone "i" (or "i'm", "i'll"): a capital I the model wrote small, so a sentence start.
fn is_lone_i(word: &str) -> bool {
    let word = word.trim_end_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '\u{2019}');
    word == "i" || word.starts_with("i'") || word.starts_with("i\u{2019}")
}

/// Returns whether `previous_last` ends a piece with a single full stop that the next piece should make
/// the text lose: it is no abbreviation, initialism or number, and `next_first` starts in lower case.
pub fn continues_sentence(previous_last: &str, next_first: &str) -> bool {
    if !previous_last.ends_with('.') || previous_last.ends_with("..") {
        return false;
    }
    let body = previous_last.trim_end_matches('.');
    if body.is_empty() || body.contains('.') {
        return false;
    }
    if body.chars().next_back().map(|c| c.is_ascii_digit()).unwrap_or(false) {
        return false;
    }
    let bare = previous_last
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    if ABBREVIATIONS.contains(&bare.as_str()) {
        return false;
    }
    match next_first.chars().next() {
        Some(first) if first.is_lowercase() => !is_lone_i(next_first),
        _ => false,
    }
}

/// Joins non-silence pieces with single spaces, removes a repeated boundary word, and drops the full stop
/// at a piece's end when the next piece goes on in lower case (a pause is not always the end of a sentence).
pub fn join_pieces(texts: &[String]) -> String {
    let mut joined = String::new();
    let mut previous_last: Option<String> = None;

    for text in texts {
        if is_silence_text(text) {
            continue;
        }

        let mut words = text.split_whitespace().peekable();
        if let (Some(first), Some(last)) = (words.peek(), previous_last.as_deref()) {
            if first.eq_ignore_ascii_case(last) {
                words.next();
            }
        }
        if let (Some(first), Some(last)) = (words.peek(), previous_last.as_deref()) {
            if continues_sentence(last, first) {
                joined.pop();
            }
        }

        let mut piece_last = None;
        for word in words {
            if !joined.is_empty() {
                joined.push(' ');
            }
            joined.push_str(word);
            piece_last = Some(word);
        }
        if let Some(word) = piece_last {
            previous_last = Some(word.to_string());
        }
    }

    joined
}

/// Returns the earlier text as context for the next piece: at most `max_chars`, starting on a word
/// boundary, with one trailing full stop removed (a "?" or "!" stays) so the model sees an unfinished
/// sentence and decides for itself whether the next piece continues it.
pub fn context_tail(earlier: &str, max_chars: usize) -> String {
    let trimmed = earlier.trim();
    let last_word = trimmed.rsplit(char::is_whitespace).next().unwrap_or("");
    // CHOICE: an abbreviation, initialism or number keeps its full stop in the context, as in the join rule.
    let text = if continues_sentence(last_word, "a") { &trimmed[..trimmed.len() - 1] } else { trimmed };
    live_tail(text, max_chars).trim().to_string()
}

/// Builds the engine prompt for a piece: the dictionary hint first, then the earlier text as context.
/// The whole stays within `PROMPT_TOTAL_CHARS`. The context is trimmed first (to the room the hint leaves,
/// and left out below `CONTEXT_MIN_CHARS`); only a hint that alone passes the total is cut, at a ", " boundary.
pub fn prompt_with_context(hint: Option<&str>, earlier: &str) -> Option<String> {
    let mut hint = hint.map(str::trim).filter(|h| !h.is_empty()).map(str::to_string);
    if let Some(text) = hint.as_mut() {
        while text.chars().count() > PROMPT_TOTAL_CHARS {
            match text.rfind(", ") {
                Some(at) => text.truncate(at),
                None => break,
            }
        }
    }
    // The ". " between the hint and the context closes the word list.
    let separator = if hint.is_some() { 2 } else { 0 };
    let used = hint.as_ref().map(|h| h.chars().count()).unwrap_or(0) + separator;
    let room = PROMPT_TOTAL_CHARS.saturating_sub(used).min(CONTEXT_MAX_CHARS);
    let context = if room >= CONTEXT_MIN_CHARS { context_tail(earlier, room) } else { String::new() };
    match (hint, context.is_empty()) {
        (Some(h), true) => Some(h),
        (Some(h), false) => Some(format!("{h}. {context}")),
        (None, true) => None,
        (None, false) => Some(context),
    }
}

/// Returns at most the last `max_chars` characters, beginning on a word boundary where possible.
pub fn live_tail(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }

    let char_count = text.chars().count();
    if char_count <= max_chars {
        return text.to_string();
    }

    let start = text
        .char_indices()
        .nth(char_count - max_chars)
        .map(|(index, _)| index)
        .unwrap_or(0);
    let at_word_start = text[..start]
        .chars()
        .next_back()
        .map(char::is_whitespace)
        .unwrap_or(false);
    if at_word_start {
        return text[start..].to_string();
    }

    let cut = &text[start..];
    match cut.find(char::is_whitespace) {
        Some(index) => cut[index..].trim_start().to_string(),
        // CHOICE: A single word longer than the limit keeps its final fragment.
        None => cut.to_string(),
    }
}
