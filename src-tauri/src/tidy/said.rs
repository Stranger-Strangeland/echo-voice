// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/tidy/said.rs
//! Pauses in speech (2026-12-16):
//! - a number said on its own, then a pause, starts a numbered item ("Four. Make it last" gives "4. Make it last");
//! - the "..." the speech model writes for a pause goes, and the sentence runs on.
//!
//! Both are actions of `layout` rules ("saidNumber" and "joinPauses"), not new rule kinds: an app without them
//! skips an action it does not know, but would set aside a whole rules file that held an unknown kind.
//!
//! **When a number counts.** It must start a sentence. Then, by the mark after it:
//! - a full stop, "...", a colon or a dash is a plain pause: it counts by itself;
//! - a comma counts only in a run ("One, tea. Two, milk."), so "Two, three and four are fine" is left alone;
//! - no mark counts only between two items of a run ("One, yes. Two maybe. Three. No.");
//! - straight after a question ("How many? Three. Good.") it counts only in a run.
//! Numbers with nothing between them ("One. Two. Three.") are counting, not a list.

use crate::tidy::engine::{can_capitalise, first_word, is_hspace, is_word_char, ABBREVIATIONS};

/// The number words that count, "one" to "twenty", in order. Digits count up to the same number.
pub const NUMBER_WORDS: [&str; 20] = [
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen",
    "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty",
];

/// A number said as the start of an item: its bytes (with the pause mark) and its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaidNumber {
    pub start: usize,
    pub end: usize,
    pub value: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pause {
    Plain,
    Comma,
    None,
}

struct Candidate {
    said: SaidNumber,
    pause: Pause,
    after_question: bool,
}

impl Candidate {
    /// Counts with no other number near it.
    fn stands_alone(&self) -> bool {
        self.pause == Pause::Plain && !self.after_question
    }
}

/// Whether `at` starts a sentence: the start of the text or of a line, or straight after . ? ! : or "…".
fn starts_sentence(text: &str, at: usize) -> bool {
    let before = text[..at].trim_end_matches(is_hspace);
    if before.is_empty() || before.ends_with('\n') {
        return true;
    }
    if before.len() == at || !before.ends_with(['.', '?', '!', ':', '\u{2026}']) {
        return false;
    }
    let last = before.rsplit(char::is_whitespace).next().unwrap_or("").trim_end_matches('.').to_lowercase();
    !ABBREVIATIONS.contains(&last.as_str())
}

/// The number at the start of `text`, as a word or as digits: its length and value.
fn number_at(text: &str) -> Option<(usize, u64)> {
    let word: String = text.chars().take_while(|c| is_word_char(*c)).collect();
    let value = match NUMBER_WORDS.iter().position(|w| w.eq_ignore_ascii_case(&word)) {
        Some(index) => index as u64 + 1,
        None if word.chars().all(|c| c.is_ascii_digit()) => word.parse().ok()?,
        None => return None,
    };
    (1..=NUMBER_WORDS.len() as u64).contains(&value).then_some((word.len(), value))
}

/// The pause mark at the start of `rest` (the text after a number): its length and kind.
fn pause_at(rest: &str) -> (usize, Pause) {
    let dots: usize = rest.chars().take_while(|c| matches!(c, '.' | '\u{2026}')).map(char::len_utf8).sum();
    if dots > 0 {
        // "3.5" is a number, not a pause.
        let glued = rest[dots..].chars().next().is_some_and(char::is_alphanumeric);
        return if dots == 1 && glued { (0, Pause::None) } else { (dots, Pause::Plain) };
    }
    if rest.starts_with(',') {
        let glued = rest[1..].chars().next().is_some_and(|c| c.is_ascii_digit());
        return if glued { (0, Pause::None) } else { (1, Pause::Comma) };
    }
    if let Some(after) = rest.strip_prefix(':') {
        // "3:30" is a time.
        let glued = after.chars().next().is_some_and(char::is_alphanumeric);
        return if glued { (0, Pause::None) } else { (1, Pause::Plain) };
    }
    let trimmed = rest.trim_start_matches(is_hspace);
    let lead = rest.len() - trimmed.len();
    for dash in ["\u{2014}", "\u{2013}", "-"] {
        if trimmed.strip_prefix(dash).is_some_and(|after| after.starts_with(is_hspace)) {
            return (lead + dash.len(), Pause::Plain);
        }
    }
    (0, Pause::None)
}

/// Every number that starts a sentence, with an optional "number" before it ("Number four. ...").
fn candidates(text: &str, words: &[String]) -> Vec<Candidate> {
    let mut found = Vec::new();
    let mut previous = None;
    for (at, c) in text.char_indices() {
        let word_start = is_word_char(c) && !previous.is_some_and(is_word_char);
        previous = Some(c);
        if !word_start || !starts_sentence(text, at) {
            continue;
        }
        let mut number_start = at;
        if first_word(&text[at..]).eq_ignore_ascii_case("number") {
            let rest = &text[at + "number".len()..];
            number_start = text.len() - rest.trim_start_matches(is_hspace).len();
        }
        let Some((len, value)) = number_at(&text[number_start..]) else { continue };
        let is_digits = text[number_start..].starts_with(|c: char| c.is_ascii_digit());
        if !is_digits && !words.iter().any(|w| w.eq_ignore_ascii_case(&text[number_start..number_start + len])) {
            continue;
        }
        // "2. milk" at the start of a line is a list item already.
        let at_line_start = text[..at].trim_end_matches(is_hspace).ends_with('\n');
        if is_digits && at_line_start {
            continue;
        }
        let number_end = number_start + len;
        let (mark, pause) = pause_at(&text[number_end..]);
        // "Two of them came" is about two things, not an item.
        let next = first_word(text[number_end..].trim_start_matches(is_hspace)).to_lowercase();
        if pause == Pause::None && ["of", "or", "and", "to", "more"].contains(&next.as_str()) {
            continue;
        }
        found.push(Candidate {
            said: SaidNumber { start: at, end: number_end + mark, value },
            pause,
            after_question: text[..at].trim_end_matches(is_hspace).ends_with('?'),
        });
    }
    // Numbers with nothing between them, or nothing after the last, are not items.
    let empty: Vec<bool> = (0..found.len())
        .map(|i| text[found[i].said.end..found.get(i + 1).map_or(text.len(), |n| n.said.start)].trim().is_empty())
        .collect();
    let mut index = 0;
    found.retain(|_| {
        let drop = empty[index] || (index > 0 && empty[index - 1]);
        index += 1;
        !drop
    });
    found
}

/// The numbers in a text that start list items. `words` are the number words the rule listens for.
pub fn said_numbers(text: &str, words: &[String]) -> Vec<SaidNumber> {
    let all = candidates(text, words);
    let mut taken = vec![false; all.len()];
    for first in 0..all.len() {
        if taken[first] || all[first].pause == Pause::None {
            continue;
        }
        // Follow the count up from here. Numbers with no mark wait until a marked one comes after them.
        let mut run = vec![first];
        let mut waiting: Vec<usize> = Vec::new();
        for next in first + 1..all.len() {
            let candidate = &all[next];
            let sure = all[*run.last().unwrap_or(&first)].said.value;
            let latest = waiting.last().map_or(sure, |i| all[*i].said.value);
            if candidate.pause == Pause::None {
                if candidate.said.value == latest + 1 {
                    waiting.push(next);
                }
            } else if candidate.said.value == latest + 1 {
                run.append(&mut waiting);
                run.push(next);
            } else if candidate.said.value == sure + 1 {
                // The same number with a pause is the item; the one without was only a word.
                waiting.clear();
                run.push(next);
            } else if candidate.stands_alone() {
                break;
            }
        }
        if run.len() > 1 || all[first].stands_alone() {
            for index in run {
                taken[index] = true;
            }
        }
    }
    all.iter().zip(taken).filter(|(_, taken)| *taken).map(|(c, _)| c.said).collect()
}

/// Words that lose the capital the model gave them after a pause. Any other word keeps it, since it may be a
/// name; "will", "may" and "mark" are left out for that reason.
const COMMON_WORDS: &str = "a about above across actually add after again against all almost also although always am an \
and another any anyone anything are aren't around as ask at away back be because been before being below best better \
between both bring build but by call came can can't cannot change check come could couldn't create decisions did didn't \
different do does doesn't doing don't done down during each either else end enough even ever every everyone everything \
explain explained few find first fix for from further get give go goes going good got had has hasn't have haven't having \
he he'd he'll he's her here here's hers him his how however if in instead into is isn't it it'd it'll it's its just keep \
know last least less let let's like look looking make makes making many maybe me mean means might more most much must my \
need needs neither never new next no nobody none nor not nothing now of off often on once one only open or other others \
our out over own perhaps please possibly probably put quite rather really remove right run said same save say see send \
set she she'd she'll she's should shouldn't show since so some someone something sometimes soon start still stop such \
take tell than that that's the their them then there there's these they they'd they'll they're they've thing things \
think this those though through to together too toward try two three four five six seven eight nine ten turn under \
unless until up us use using usually very want wants was wasn't way we we'd we'll we're we've well were weren't what \
what's when where whether which while who whose why with within without won't work worse would wouldn't write writes \
yes yet you you'd you'll you're you've your yours";

/// Whether a text starts with an everyday word written with one capital.
fn is_common_with_capital(text: &str) -> bool {
    let word: String = text.chars().take_while(|c| is_word_char(*c)).collect();
    let small = word.to_lowercase().replace('\u{2019}', "'");
    let mut letters = word.chars();
    letters.next().is_some_and(char::is_uppercase)
        && !letters.any(char::is_uppercase)
        && COMMON_WORDS.split_whitespace().any(|common| common == small)
}

/// Takes out the dots written for a pause and lets the sentence run on. `marks` says which are taken out:
/// "..." for two or more full stops, "…" for the single character. Gives the text and how many went.
///
/// The end of the text, or of a line, gets a full stop in their place. A number said alone keeps one full
/// stop ("Four... Make it" gives "Four. Make it"), and so does the sentence before one, so that the
/// "saidNumber" rule after this one still sees the pause.
pub fn join_pauses(text: &str, marks: &[String]) -> (String, u64) {
    let full_stops = marks.iter().any(|m| m.starts_with('.'));
    let character = marks.iter().any(|m| m.contains('\u{2026}'));
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut count = 0u64;
    while let Some(at) = rest.find(['.', '\u{2026}']) {
        let run: String = rest[at..].chars().take_while(|c| matches!(c, '.' | '\u{2026}')).collect();
        let after_run = &rest[at + run.len()..];
        out.push_str(&rest[..at]);
        let wanted = if run.contains('\u{2026}') { character } else { full_stops && run.len() > 1 };
        // "../notes" is a path.
        if !wanted || after_run.starts_with(['/', '\\']) {
            out.push_str(&run);
            rest = after_run;
            continue;
        }
        count += 1;
        let kept = out.trim_end_matches(is_hspace).len();
        out.truncate(kept);
        let next = after_run.trim_start_matches(is_hspace);
        let at_start = out.is_empty() || out.ends_with('\n');
        let follows_word = out.chars().next_back().is_some_and(|c| c.is_alphanumeric() || matches!(c, ')' | '"' | '\u{201d}'));
        if next.is_empty() || next.starts_with('\n') {
            if follows_word {
                out.push('.');
            }
            rest = next;
            continue;
        }
        if next.starts_with([',', '.', ';', ':', '?', '!', ')', ']']) || at_start {
            rest = next;
            continue;
        }
        let word_at = out.rfind(|c: char| !is_word_char(c)).map_or(0, |i| i + out[i..].chars().next().map_or(1, char::len_utf8));
        let after_number = starts_sentence(&out, word_at) && number_at(&out[word_at..]).is_some();
        let before_number = number_at(next).is_some_and(|(len, _)| pause_at(&next[len..]).1 != Pause::None);
        if follows_word && (after_number || before_number) {
            out.push_str(". ");
            rest = next;
            continue;
        }
        // After "?" or "!" a new sentence has begun, and its capital stays.
        let goes_on = !out.ends_with(['?', '!']);
        out.push(' ');
        rest = next;
        if goes_on && is_common_with_capital(next) {
            // The everyday words are plain letters, so the first one is a single byte.
            out.push_str(&next[..1].to_lowercase());
            rest = &next[1..];
        }
    }
    out.push_str(rest);
    (out, count)
}

/// `text` with a capital on its first word, for an item whose number word had one.
pub(crate) fn with_capital(text: &str) -> String {
    let lead = text.len() - text.trim_start_matches(is_hspace).len();
    let body = &text[lead..];
    if can_capitalise(first_word(body)) {
        let first = body.chars().next().map_or(0, char::len_utf8);
        return format!("{}{}{}", &text[..lead], body[..first].to_uppercase(), &body[first..]);
    }
    text.to_string()
}
