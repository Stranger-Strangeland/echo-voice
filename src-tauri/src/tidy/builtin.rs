// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/tidy/builtin.rs
//! The starting rules, in the order they apply, and how to bring them back.

use crate::tidy::said::NUMBER_WORDS;
use crate::types::tidy::{TidyKind, TidyRule, TidySource};

/// The id of the filler-word rule.
pub const BUILTIN_FILLERS: &str = "builtin-fillers";
/// The id of the repeated-word rule.
pub const BUILTIN_REPEATED: &str = "builtin-repeated-words";
/// The ids of the five layout rules (spoken line breaks, paragraphs, bullets and numbers).
pub const BUILTIN_LAYOUT_NEW_LINE: &str = "builtin-layout-new-line";
pub const BUILTIN_LAYOUT_PARAGRAPH: &str = "builtin-layout-paragraph";
pub const BUILTIN_LAYOUT_BULLET: &str = "builtin-layout-bullet";
pub const BUILTIN_LAYOUT_NUMBERED: &str = "builtin-layout-numbered";
pub const BUILTIN_LAYOUT_SUB_BULLET: &str = "builtin-layout-sub-bullet";
/// The ids of the pause rule and the said-number rule (2026-12-16).
pub const BUILTIN_PAUSES: &str = "builtin-layout-pauses";
pub const BUILTIN_SAID_NUMBER: &str = "builtin-layout-said-number";
/// The id of the spoken-punctuation rule (2026-12-14, maintainer).
pub const BUILTIN_PUNCTUATION: &str = "builtin-punctuation";
/// The id of the spacing rule.
pub const BUILTIN_SPACING: &str = "builtin-spacing";
/// The id of the sentence-case rule.
pub const BUILTIN_SENTENCE_CASE: &str = "builtin-sentence-case";

/// The words the filler rule removes to begin with.
pub const DEFAULT_FILLERS: &str = "um, uh, er, erm, ah, hmm, mm";
/// The words the repeated-word rule leaves alone to begin with ("had had", "that that" and "is is" are real
/// English; "bye bye", "so so" and "no no" are said on purpose). the maintainer, 2026-12-14: "bye, so, no" added.
pub const DEFAULT_REPEAT_EXCEPTIONS: &str = "had, that, is, bye, so, no";
/// The phrases of the bullet and numbered starting rules (2026-12-14, maintainer: "point number one", "dot point"),
/// and the ones they had before. A saved table that still holds exactly the old phrases (as a set) is upgraded
/// once, when it is loaded.
pub const DEFAULT_BULLET: &str = "new bullet, next bullet, bullet point, dot point, next dot point, new dot point";
pub const OLD_BULLET: &str = "new bullet, next bullet, bullet point";
pub const DEFAULT_NUMBERED: &str = "point number, next number, new number, numbered point, item number";
pub const OLD_NUMBERED: &str = "new number, next number, numbered point";
/// The notes of the two rules, new and old (a note is replaced in the upgrade only when it is still the old one).
const NOTE_BULLET: &str = "Starts a bullet (- ). \"Dot point\" and \"bullet point\" count too, so a sentence that says them in passing becomes a list item.";
const OLD_NOTE_BULLET: &str = "Starts a bullet (- ). \"Bullet point\" counts too, so a sentence that says it in passing becomes a list item.";
const NOTE_NUMBERED: &str = "Starts a numbered item (1. 2. 3.). Say the number after the phrase (\"point number 2\") and the item takes it; without one it counts on. The count starts again after any line that is not a numbered item. \"Item number\" counts too, wherever it is said.";
const OLD_NOTE_NUMBERED: &str = "Starts a numbered item (1. 2. 3.). The count starts again after any line that is not a numbered item.";
/// The phrases the spoken-punctuation rule listens for to begin with. "dot" and "period" are left out on purpose.
pub const DEFAULT_PUNCTUATION: &str = "full stop, comma, question mark, exclamation mark, exclamation point, colon, semicolon, semi colon, open bracket, close bracket, open quote, close quote, ellipsis";

/// The list the starting rule began with before 2026-12-14. A saved table that still holds exactly this
/// (as a set of words) is upgraded to the new list once, when it is loaded.
pub const OLD_REPEAT_EXCEPTIONS: &str = "had, that, is";

/// The "created" time written into the starting rules, so the same starting rules are the same on every computer.
const BUILTIN_CREATED: &str = "2026-12-14T00:00:00Z";

fn builtin(id: &str, kind: TidyKind, find: &str, note: &str) -> TidyRule {
    builtin_with(id, kind, find, "", note)
}

fn builtin_with(id: &str, kind: TidyKind, find: &str, replace: &str, note: &str) -> TidyRule {
    TidyRule {
        id: id.to_string(),
        enabled: true,
        kind,
        find: find.to_string(),
        replace: replace.to_string(),
        whole_words: true,
        match_case: false,
        note: note.to_string(),
        source: TidySource::BuiltIn,
        hits: 0,
        created_utc: BUILTIN_CREATED.to_string(),
    }
}

/// The starting rules, all on, in the order they apply.
pub fn builtin_rules() -> Vec<TidyRule> {
    vec![
        builtin(BUILTIN_FILLERS, TidyKind::Remove, DEFAULT_FILLERS,
            "Takes out filler sounds such as um and uh, and the commas left around them."),
        builtin_with(BUILTIN_PAUSES, TidyKind::Layout, "..., \u{2026}", "joinPauses",
            "Takes out the dots (...) the speech model writes when you pause, and runs the sentence on. Say \"ellipsis\" when you want them."),
        builtin(BUILTIN_REPEATED, TidyKind::RepeatedWords, DEFAULT_REPEAT_EXCEPTIONS,
            "Keeps one of a word said twice in a row (\"the the\"). The words listed may repeat."),
        builtin_with(BUILTIN_LAYOUT_NEW_LINE, TidyKind::Layout, "new line, next line", "lineBreak",
            "Says \"new line\" and a line break goes in. It acts wherever you say it, also in the middle of a sentence."),
        builtin_with(BUILTIN_LAYOUT_PARAGRAPH, TidyKind::Layout, "new paragraph, next paragraph", "paragraph",
            "Says \"new paragraph\" and a blank line goes in."),
        builtin_with(BUILTIN_LAYOUT_BULLET, TidyKind::Layout, DEFAULT_BULLET, "bullet", NOTE_BULLET),
        builtin_with(BUILTIN_LAYOUT_NUMBERED, TidyKind::Layout, DEFAULT_NUMBERED, "numbered", NOTE_NUMBERED),
        builtin_with(BUILTIN_SAID_NUMBER, TidyKind::Layout, &NUMBER_WORDS.join(", "), "saidNumber",
            "Say a number at the start of a sentence, then pause (\"Four. Make it last\"), and it starts a numbered item (4. ). With a comma (\"One, tea. Two, milk\") it needs a run of numbers."),
        builtin_with(BUILTIN_LAYOUT_SUB_BULLET, TidyKind::Layout, "sub bullet, indented bullet", "subBullet",
            "Starts an indented bullet under another."),
        builtin(BUILTIN_PUNCTUATION, TidyKind::Punctuation, DEFAULT_PUNCTUATION,
            "Says \"comma\", \"full stop\", \"question mark\", \"open bracket\" and the like, and the mark goes in. \"Dot\" and \"period\" are never turned into a full stop. It acts wherever you say it, so \"colon\" the body part becomes a mark."),
        builtin(BUILTIN_SPACING, TidyKind::Spacing, "",
            "Fixes double spaces, and the spaces around commas and full stops."),
        builtin(BUILTIN_SENTENCE_CASE, TidyKind::SentenceCase, "",
            "Capital letters at the start of the text and of each sentence, and \"I\"."),
    ]
}

/// Whether an id belongs to a starting rule.
pub fn is_builtin_id(id: &str) -> bool {
    builtin_rules().iter().any(|rule| rule.id == id)
}

/// Brings the starting rules back to how they began and puts them first, in order; the person's own
/// rules follow in the order they had. A starting rule keeps its hit count.
pub fn reset_to_builtins(current: &[TidyRule]) -> Vec<TidyRule> {
    let mut out = builtin_rules();
    for rule in &mut out {
        if let Some(old) = current.iter().find(|r| r.id == rule.id) {
            rule.hits = old.hits;
        }
    }
    out.extend(current.iter().filter(|r| !is_builtin_id(&r.id)).cloned());
    out
}

/// Adds any starting rule that is missing from a table (a hand-edited file, or a starting rule added by a
/// later version), each in its own place: straight before the next starting rule that is in the table, so
/// the layout rules land before Spacing; when no later starting rule is there, straight after the last
/// earlier one; and at the end when the table holds none.
pub fn with_missing_builtins(mut rules: Vec<TidyRule>) -> Vec<TidyRule> {
    let all = builtin_rules();
    for (position, rule) in all.iter().enumerate() {
        if rules.iter().any(|r| r.id == rule.id) {
            continue;
        }
        let next = all[position + 1..].iter().find_map(|later| rules.iter().position(|r| r.id == later.id));
        let at = match next {
            Some(index) => index,
            None => all[..position]
                .iter()
                .rev()
                .find_map(|earlier| rules.iter().position(|r| r.id == earlier.id))
                .map_or(rules.len(), |index| index + 1),
        };
        rules.insert(at, rule.clone());
    }
    rules
}

/// The words of a comma-separated list, trimmed and lower case, as a sorted set.
fn word_set(list: &str) -> Vec<String> {
    let mut words: Vec<String> = list.split(',').map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()).collect();
    words.sort();
    words.dedup();
    words
}

/// The one-time upgrade of the repeated-words starting rule (2026-12-14, maintainer): a table that still holds the
/// old default list ("had, that, is") gets the new one. A list the person has changed is left alone.
pub fn upgrade_repeat_exceptions(rules: &mut [TidyRule]) {
    if let Some(rule) = rules.iter_mut().find(|r| r.id == BUILTIN_REPEATED) {
        if word_set(&rule.find) == word_set(OLD_REPEAT_EXCEPTIONS) {
            rule.find = DEFAULT_REPEAT_EXCEPTIONS.to_string();
        }
    }
}

/// The one-time upgrade of the bullet and numbered starting rules (2026-12-14, maintainer: "dot point", "point number"):
/// a rule that still holds exactly its old phrases (as a set of trimmed, lower-case phrases) gets the new
/// ones, and its old note the new note. A rule the person changed is left alone.
pub fn upgrade_layout_phrases(rules: &mut [TidyRule]) {
    let upgrades = [
        (BUILTIN_LAYOUT_BULLET, OLD_BULLET, DEFAULT_BULLET, OLD_NOTE_BULLET, NOTE_BULLET),
        (BUILTIN_LAYOUT_NUMBERED, OLD_NUMBERED, DEFAULT_NUMBERED, OLD_NOTE_NUMBERED, NOTE_NUMBERED),
    ];
    for (id, old, new, old_note, new_note) in upgrades {
        if let Some(rule) = rules.iter_mut().find(|r| r.id == id) {
            if word_set(&rule.find) == word_set(old) {
                rule.find = new.to_string();
                if rule.note == old_note {
                    rule.note = new_note.to_string();
                }
            }
        }
    }
}
