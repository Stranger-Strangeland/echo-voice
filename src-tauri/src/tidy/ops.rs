// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/tidy/ops.rs
//! The tidy rules held in the app's state: list, save, delete, move, reset, preview and count hits.
//!
//! These are plain Rust functions on the shared `AppState`, so the window's commands (`app/commands_tidy.rs`)
//! and the MCP side use the same code. Each change is written to `tidy-rules.json` before the state
//! changes, and then the `tidy-rules` event carries the new list to the window (when the app has
//! started and holds its handle).

use crate::app::events::emit_tidy_rules;
use crate::app::state::{lock, AppState};
use crate::tidy::engine::apply_rules;
use crate::tidy::rules::{add_hits, add_rule, delete_rule, move_rule, reset_rules, update_rule};
use crate::tidy::store::save_tidy_rules;
use crate::tidy::transfer::{export_text, parse_import};
use crate::types::tidy::{TidyResult, TidyRule, TidySource};
use crate::util::time::now_ms;

/// The rules, in the order they apply.
pub fn list_rules(state: &AppState) -> Vec<TidyRule> {
    lock(&state.tidy_rules).clone()
}

/// One rule by id, so a caller can look at who made it before it changes or deletes it.
pub fn get_rule(state: &AppState, id: &str) -> Option<TidyRule> {
    lock(&state.tidy_rules).iter().find(|r| r.id == id).cloned()
}

/// Tells the window the rules changed, when the app's handle is held.
fn notify(state: &AppState, rules: &[TidyRule]) {
    let handle = lock(&state.app_handle).clone();
    if let Some(app) = handle {
        emit_tidy_rules(&app, rules);
    }
}

/// Works out a new table from the current one, writes it, stores it and tells the window.
/// The lock is held through the write, so two changes (the window's and a connected app's) cannot cross.
fn change<T>(
    state: &AppState,
    work: impl FnOnce(&[TidyRule]) -> Result<(Vec<TidyRule>, T), String>,
) -> Result<(Vec<TidyRule>, T), String> {
    let (rules, extra) = {
        let mut held = lock(&state.tidy_rules);
        let (next, extra) = work(&held)?;
        save_tidy_rules(&state.paths.tidy_rules_file, &next)?;
        *held = next.clone();
        (next, extra)
    };
    notify(state, &rules);
    Ok((rules, extra))
}

/// Adds the rule when its id is not in the table (the core then gives it a new id, the time, `source` and
/// no hits), and changes the rule with that id when it is. Returns the new table and the rule as saved.
/// A starting rule's kind cannot change.
pub fn save_rule(state: &AppState, rule: TidyRule, source: TidySource) -> Result<(Vec<TidyRule>, TidyRule), String> {
    change(state, |current| {
        if !rule.id.is_empty() && current.iter().any(|r| r.id == rule.id) {
            update_rule(current, rule)
        } else {
            add_rule(current, rule, source, now_ms())
        }
    })
}

/// Deletes a rule; a starting rule is refused.
pub fn delete_rule_by_id(state: &AppState, id: &str) -> Result<Vec<TidyRule>, String> {
    change(state, |current| delete_rule(current, id).map(|rules| (rules, ()))).map(|(rules, _)| rules)
}

/// Moves a rule to a place in the table (0 is the top).
pub fn move_rule_to(state: &AppState, id: &str, to_index: usize) -> Result<Vec<TidyRule>, String> {
    change(state, |current| move_rule(current, id, to_index).map(|rules| (rules, ()))).map(|(rules, _)| rules)
}

/// Brings the starting rules back and keeps the others.
pub fn reset_all(state: &AppState) -> Result<Vec<TidyRule>, String> {
    change(state, |current| Ok((reset_rules(current), ()))).map(|(rules, _)| rules)
}

/// Applies the current rules to a text and saves nothing.
pub fn preview(state: &AppState, text: &str) -> TidyResult {
    apply_rules(text, &list_rules(state))
}

/// Adds the fired counts of a tidy that was used to the rules' hit counts, saves and tells the window.
/// A file that cannot be written leaves the counts in memory only; the error is returned for a notice.
pub fn record_hits(state: &AppState, fired: &[(String, u64)]) -> Result<(), String> {
    if fired.is_empty() {
        return Ok(());
    }
    let (rules, saved) = {
        let mut held = lock(&state.tidy_rules);
        add_hits(&mut held, fired);
        (held.clone(), save_tidy_rules(&state.paths.tidy_rules_file, &held))
    };
    notify(state, &rules);
    saved
}

/// The table as an export file's text (2026-12-14).
pub fn export_rules(state: &AppState) -> Result<String, String> {
    export_text(&list_rules(state), now_ms())
}

/// Replaces the table with an export file's rules, after checking all of them (nothing changes when any is
/// refused). The table as it was is kept beside the file as `tidy-rules.json.before-import` first.
pub fn import_rules(state: &AppState, text: &str) -> Result<Vec<TidyRule>, String> {
    let incoming = parse_import(text, now_ms())?;
    let rules = {
        let mut held = lock(&state.tidy_rules);
        let path = &state.paths.tidy_rules_file;
        let mut backup = path.as_os_str().to_os_string();
        backup.push(".before-import");
        let backup = std::path::PathBuf::from(backup);
        let kept = if path.exists() {
            std::fs::copy(path, &backup).map(|_| ()).map_err(|e| e.to_string())
        } else {
            save_tidy_rules(&backup, &held)
        };
        kept.map_err(|e| format!("Your current rules could not be copied first, so nothing was imported: {e}"))?;
        save_tidy_rules(path, &incoming)?;
        *held = incoming.clone();
        incoming
    };
    notify(state, &rules);
    Ok(rules)
}
