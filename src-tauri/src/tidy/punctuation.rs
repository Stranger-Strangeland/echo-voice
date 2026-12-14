// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/tidy/punctuation.rs
//! Spoken punctuation (2026-12-14, maintainer): "hello comma world" gives "hello, world", "is it ready question mark"
//! gives "is it ready?" and "open bracket see above close bracket" gives "(see above)".
//!
//! A `punctuation` rule lists the phrases that are said (`find`, separated by commas). With `replace` empty
//! each phrase gives its own standard mark (the table below). With a mark in `replace` every phrase of the
//! rule gives that mark, so a person can add "tilde" with "~".
//!
//! What a match does:
//! - an ordinary mark (`. , ? ! : ; …` and any mark a person adds) attaches to the word before it, with no
//!   space, and the space after it is kept or put in;
//! - an opening mark ("open bracket", "open quote") has no space after it;
//! - a closing bracket or quote attaches to the word before it;
//! - the commas and full stops Whisper wrote around the spoken words are removed, so a mark is never doubled or
//!   mixed ("hello, comma, world" and "hello comma world" both give "hello, world"). Before an opening mark the
//!   punctuation of the words before it stays ("see, open bracket" gives "see, ("). After a closing bracket or
//!   quote, what Whisper wrote stays, because it is the sentence's own ("close bracket." is ").").
//!
//! "dot" is never a standard phrase for ".", and neither is "period": the maintainer says "dot point" for a bullet and
//! means a span of time by "period". A person who adds their own rule can still use them.
//!
//! Known trade-off of fixed phrases: the phrase is acted on wherever it is said. "Colon" the body part or "comma"
//! the butterfly become marks. Switch the rule off, or edit its phrases, if that gets in the way.
//!
//! A mark that comes from a person's own rule is an opening mark when it starts with one of ( [ { “ ‘ « and a
//! closing bracket or quote when it ends with one of ) ] } ” ’ »; anything else is an ordinary mark. A plain
//! straight quote (") in a person's own rule is therefore an ordinary mark, attached to the word before it.

use regex::RegexBuilder;

use crate::tidy::engine::{is_hspace, is_whole, terms_of};
use crate::tidy::layout::normal;
use crate::types::tidy::TidyRule;

/// How a mark sits in the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    /// Attaches to the word before; the punctuation Whisper wrote on both sides goes.
    Plain,
    /// Has no space after it; the punctuation Whisper wrote after the phrase goes, the one before stays.
    Open,
    /// A closing bracket or quote: attaches to the word before; what Whisper wrote after it stays.
    Close,
}

/// The standard phrases and their marks. Not in the table, on purpose: "dot" and "period".
pub const STANDARD: [(&str, &str, bool, bool); 13] = [
    // (phrase, mark, opens, closes)
    ("full stop", ".", false, false),
    ("comma", ",", false, false),
    ("question mark", "?", false, false),
    ("exclamation mark", "!", false, false),
    ("exclamation point", "!", false, false),
    ("colon", ":", false, false),
    ("semicolon", ";", false, false),
    ("semi colon", ";", false, false),
    ("open bracket", "(", true, false),
    ("close bracket", ")", false, true),
    ("open quote", "\"", true, false),
    ("close quote", "\"", false, true),
    ("ellipsis", "\u{2026}", false, false),
];

/// Whether any phrase in a comma-separated list is one of the standard ones.
pub fn has_standard_phrase(find: &str) -> bool {
    terms_of(find).iter().any(|term| standard(&normal(term)).is_some())
}

fn standard(key: &str) -> Option<(&'static str, Class)> {
    STANDARD.iter().find(|(phrase, ..)| *phrase == key).map(|(_, mark, opens, closes)| {
        (*mark, if *opens { Class::Open } else if *closes { Class::Close } else { Class::Plain })
    })
}

/// The class of a mark a person typed in their own rule.
fn class_of_mark(mark: &str) -> Class {
    if mark.starts_with(['(', '[', '{', '\u{201c}', '\u{2018}', '\u{ab}']) {
        Class::Open
    } else if mark.ends_with([')', ']', '}', '\u{201d}', '\u{2019}', '\u{bb}']) {
        Class::Close
    } else {
        Class::Plain
    }
}

/// The punctuation Whisper puts around a word.
const WHISPER_MARKS: [char; 6] = [',', '.', ';', ':', '!', '?'];

/// Characters a mark may be followed directly by, without a space between.
const NO_SPACE_BEFORE: &str = ",.;:!?)]}\u{201d}\u{2019}\u{bb}";

struct Phrase {
    key: String,
    mark: String,
    class: Class,
}

/// Applies one punctuation rule. Gives the new text and how many phrases it turned into marks.
pub fn apply_punctuation(text: &str, rule: &TidyRule) -> (String, u64) {
    let custom = rule.replace.trim();
    let mut phrases: Vec<Phrase> = Vec::new();
    for term in terms_of(&rule.find) {
        let key = normal(&term);
        if key.is_empty() || phrases.iter().any(|p| p.key == key) {
            continue;
        }
        let found = if custom.is_empty() { standard(&key).map(|(m, c)| (m.to_string(), c)) } else { Some((custom.to_string(), class_of_mark(custom))) };
        if let Some((mark, class)) = found {
            phrases.push(Phrase { key, mark, class });
        }
    }
    if phrases.is_empty() {
        return (text.to_string(), 0);
    }
    let mut order: Vec<&Phrase> = phrases.iter().collect();
    order.sort_by(|a, b| b.key.chars().count().cmp(&a.key.chars().count()).then_with(|| a.key.cmp(&b.key)));
    let pattern = order
        .iter()
        .map(|p| p.key.split(' ').map(regex::escape).collect::<Vec<_>>().join(r"[\s\-]+"))
        .collect::<Vec<_>>()
        .join("|");
    let Ok(re) = RegexBuilder::new(&pattern).case_insensitive(true).build() else { return (text.to_string(), 0) };

    // The whole-phrase matches, left to right.
    let mut hits: Vec<(usize, usize, &Phrase)> = Vec::new();
    let mut pos = 0;
    while pos <= text.len() {
        let Some(m) = re.find_at(text, pos) else { break };
        if m.start() == m.end() {
            pos = m.end() + text[m.end()..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        if is_whole(text, m.start(), m.end()) {
            let key = normal(&text[m.start()..m.end()]);
            if let Some(phrase) = phrases.iter().find(|p| p.key == key) {
                hits.push((m.start(), m.end(), phrase));
            }
            pos = m.end();
        } else {
            pos = m.start() + text[m.start()..].chars().next().map_or(1, char::len_utf8);
        }
    }
    if hits.is_empty() {
        return (text.to_string(), 0);
    }

    let mut out = String::with_capacity(text.len() + 8);
    let mut cursor = 0;
    // Everything in `out` before this point is a mark put in by a rule or text after one; Whisper's marks
    // are only taken off after it.
    let mut protected = 0;
    let mut last_was_open = false;
    let mut count = 0u64;
    for (start, end, phrase) in hits {
        out.push_str(&text[cursor..start]);
        let kept = out.trim_end_matches(is_hspace).len().max(protected.min(out.len()));
        out.truncate(kept);
        if phrase.class != Class::Open {
            // Whisper's own mark straight before the spoken one goes.
            while out.len() > protected && out.ends_with(WHISPER_MARKS) {
                out.pop();
            }
            let kept = out.trim_end_matches(is_hspace).len().max(protected.min(out.len()));
            out.truncate(kept);
        }
        if phrase.class == Class::Open && !out.is_empty() && !out.ends_with('\n') && !(last_was_open && out.len() == protected) {
            out.push(' ');
        }
        out.push_str(&phrase.mark);
        protected = out.len();
        last_was_open = phrase.class == Class::Open;
        count += 1;
        cursor = end;
        if phrase.class != Class::Close {
            // Whisper's own mark straight after the spoken one goes.
            let rest = &text[cursor..];
            let run = rest.len() - rest.trim_start_matches(WHISPER_MARKS).len();
            cursor += run;
        }
        let rest = &text[cursor..];
        let trimmed = rest.trim_start_matches(is_hspace);
        let gap = rest.len() - trimmed.len();
        if phrase.class != Class::Open {
            let next = trimmed.chars().next();
            let wants_space = next.is_some_and(|c| !c.is_whitespace() && !NO_SPACE_BEFORE.contains(c) && (gap > 0 || c.is_alphanumeric()));
            if wants_space {
                out.push(' ');
            }
        }
        cursor += gap;
    }
    out.push_str(&text[cursor..]);
    (out, count)
}
