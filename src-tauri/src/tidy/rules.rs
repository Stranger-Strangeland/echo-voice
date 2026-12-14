// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/tidy/rules.rs
//! Checks and edits the rules table: add, change, delete, move and reset. Pure functions on a list of
//! rules; files, state and events are in `ops.rs`.

use crate::tidy::builtin::{is_builtin_id, reset_to_builtins};
use crate::tidy::engine::{compile_pattern, MAX_PATTERN_CHARS};
use crate::tidy::layout::{action_refusal, LayoutAction};
use crate::tidy::punctuation::has_standard_phrase;
use crate::types::tidy::{TidyKind, TidyRule, TidySource};
use crate::util::time::{compact_utc, iso_utc};

/// The most rules the table holds, so a connected app cannot fill it.
pub const MAX_RULES: usize = 200;
/// The longest `find` text, in characters (a pattern may be `MAX_PATTERN_CHARS`).
pub const MAX_FIND_CHARS: usize = MAX_PATTERN_CHARS;
/// The longest `replace` text, in characters.
pub const MAX_REPLACE_CHARS: usize = 500;
/// The longest note, in characters.
pub const MAX_NOTE_CHARS: usize = 300;

/// Checks a rule is safe to keep; the sentence says what to change.
pub fn validate_rule(rule: &TidyRule) -> Result<(), String> {
    if rule.find.chars().count() > MAX_FIND_CHARS {
        return Err(format!("The words to find are longer than {MAX_FIND_CHARS} characters. Use fewer."));
    }
    if rule.replace.chars().count() > MAX_REPLACE_CHARS {
        return Err(format!("The replacement is longer than {MAX_REPLACE_CHARS} characters. Use less."));
    }
    if rule.note.chars().count() > MAX_NOTE_CHARS {
        return Err(format!("The note is longer than {MAX_NOTE_CHARS} characters. Shorten it."));
    }
    match rule.kind {
        TidyKind::Remove => {
            if !rule.find.split(',').any(|term| !term.trim().is_empty()) {
                return Err("A rule that removes words needs at least one word to remove.".to_string());
            }
        }
        TidyKind::Replace => {
            if rule.find.trim().is_empty() {
                return Err("A rule that replaces text needs the text to find.".to_string());
            }
        }
        TidyKind::Pattern => {
            compile_pattern(&rule.find, rule.match_case)?;
        }
        TidyKind::Layout => {
            if !rule.find.split(',').any(|term| !term.trim().is_empty()) {
                return Err("A layout rule needs at least one phrase to listen for.".to_string());
            }
            if LayoutAction::parse(&rule.replace).is_none() {
                return Err(action_refusal());
            }
        }
        TidyKind::Punctuation => {
            if !rule.find.split(',').any(|term| !term.trim().is_empty()) {
                return Err("A punctuation rule needs at least one phrase to listen for.".to_string());
            }
            if rule.replace.trim().is_empty() && !has_standard_phrase(&rule.find) {
                return Err("None of these phrases has a standard mark. Type the mark to put in, in the Replace box.".to_string());
            }
        }
        TidyKind::RepeatedWords | TidyKind::Spacing | TidyKind::SentenceCase => {}
    }
    Ok(())
}

/// A new rule id that is not in use: "r-<compact UTC time>-<n>".
fn new_id(rules: &[TidyRule], now_ms: i64) -> String {
    let stem = format!("r-{}", compact_utc(now_ms));
    (1u32..)
        .map(|n| format!("{stem}-{n}"))
        .find(|id| !rules.iter().any(|r| &r.id == id))
        .unwrap_or_else(|| stem.clone())
}

/// Adds a new rule at the end. The core gives it its id, its time, `source` and no hits; the rest comes from `rule`.
pub fn add_rule(rules: &[TidyRule], rule: TidyRule, source: TidySource, now_ms: i64) -> Result<(Vec<TidyRule>, TidyRule), String> {
    if rules.len() >= MAX_RULES {
        return Err(format!("The table is full: {MAX_RULES} rules at most. Delete one first."));
    }
    let mut rule = rule;
    rule.source = if source == TidySource::BuiltIn { TidySource::Person } else { source };
    rule.id = new_id(rules, now_ms);
    rule.created_utc = iso_utc(now_ms);
    rule.hits = 0;
    validate_rule(&rule)?;
    let mut out = rules.to_vec();
    out.push(rule.clone());
    Ok((out, rule))
}

/// Changes the rule with the same id. Its id, source, hit count and time stay; for a starting rule the kind
/// stays too, and the refusal says so.
pub fn update_rule(rules: &[TidyRule], rule: TidyRule) -> Result<(Vec<TidyRule>, TidyRule), String> {
    let Some(position) = rules.iter().position(|r| r.id == rule.id) else {
        return Err("There is no rule with that id.".to_string());
    };
    let old = &rules[position];
    if is_builtin_id(&old.id) && rule.kind != old.kind {
        return Err("A starting rule cannot change what it does. Switch it off, or add a rule of your own.".to_string());
    }
    let mut next = rule;
    next.source = old.source;
    next.hits = old.hits;
    next.created_utc = old.created_utc.clone();
    if is_builtin_id(&old.id) {
        next.kind = old.kind;
    }
    validate_rule(&next)?;
    let mut out = rules.to_vec();
    out[position] = next.clone();
    Ok((out, next))
}

/// Deletes a rule of the person's or of a connected app. A starting rule is only switched off.
pub fn delete_rule(rules: &[TidyRule], id: &str) -> Result<Vec<TidyRule>, String> {
    if is_builtin_id(id) {
        return Err("A starting rule cannot be deleted, only switched off.".to_string());
    }
    if !rules.iter().any(|r| r.id == id) {
        return Err("There is no rule with that id.".to_string());
    }
    Ok(rules.iter().filter(|r| r.id != id).cloned().collect())
}

/// Moves a rule to a place in the table (0 is the top). A place past the end means the end.
pub fn move_rule(rules: &[TidyRule], id: &str, to_index: usize) -> Result<Vec<TidyRule>, String> {
    let Some(from) = rules.iter().position(|r| r.id == id) else {
        return Err("There is no rule with that id.".to_string());
    };
    let mut out = rules.to_vec();
    let rule = out.remove(from);
    out.insert(to_index.min(out.len()), rule);
    Ok(out)
}

/// The starting rules back as they began, first, and the other rules after them in their own order.
pub fn reset_rules(rules: &[TidyRule]) -> Vec<TidyRule> {
    reset_to_builtins(rules)
}

/// Adds each fired count to its rule's hit count. Ids no longer in the table are skipped.
pub fn add_hits(rules: &mut [TidyRule], fired: &[(String, u64)]) {
    for (id, count) in fired {
        if let Some(rule) = rules.iter_mut().find(|r| &r.id == id) {
            rule.hits = rule.hits.saturating_add(*count);
        }
    }
}
