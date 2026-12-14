// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/commands_tidy.rs
//! The window's commands for the tidy rules: list, save, delete, move, reset and preview.
//!
//! Each one is a thin wrapper over `tidy::ops`, which the MCP side calls too. After a change the
//! `tidy-rules` event carries the new list to every window.

use std::sync::Arc;

use tauri::{AppHandle, Manager};

use crate::app::state::AppState;
use crate::tidy::ops;
use crate::types::tidy::{TidyResult, TidyRule, TidySource};

/// The state of the running app.
fn state(app: &AppHandle) -> Arc<AppState> {
    app.state::<Arc<AppState>>().inner().clone()
}

/// The tidy rules, in the order they apply.
#[tauri::command]
pub fn get_tidy_rules(app: AppHandle) -> Vec<TidyRule> {
    ops::list_rules(&state(&app))
}

/// Adds a rule the person made (the core gives it its id, time and source), or changes the rule with that id.
/// It is checked first: a pattern must compile, Remove and Replace need something to find, and a starting
/// rule's kind cannot change. Answers with the whole table.
#[tauri::command]
pub fn save_tidy_rule(app: AppHandle, rule: TidyRule) -> Result<Vec<TidyRule>, String> {
    ops::save_rule(&state(&app), rule, TidySource::Person).map(|(rules, _)| rules)
}

/// Deletes a rule. A starting rule cannot be deleted, only switched off.
#[tauri::command]
pub fn delete_tidy_rule(app: AppHandle, id: String) -> Result<Vec<TidyRule>, String> {
    ops::delete_rule_by_id(&state(&app), &id)
}

/// Moves a rule to a place in the table; 0 is the top.
#[tauri::command]
pub fn move_tidy_rule(app: AppHandle, id: String, to_index: usize) -> Result<Vec<TidyRule>, String> {
    ops::move_rule_to(&state(&app), &id, to_index)
}

/// Brings the four starting rules back as they began, first, and keeps the person's own rules after them.
#[tauri::command]
pub fn reset_tidy_rules(app: AppHandle) -> Result<Vec<TidyRule>, String> {
    ops::reset_all(&state(&app))
}

/// Applies the rules as they are now to a text and answers with the result; nothing is saved or counted.
#[tauri::command]
pub fn preview_tidy(app: AppHandle, text: String) -> TidyResult {
    ops::preview(&state(&app), &text)
}

/// The tidy rules as an export file's text, for the window to save (2026-12-14).
#[tauri::command]
pub fn export_tidy_rules(app: AppHandle) -> Result<String, String> {
    ops::export_rules(&state(&app))
}

/// Replaces the rules with those in an export file's text, after the window has asked the person; a copy of
/// the rules as they were is kept as `tidy-rules.json.before-import`. Answers with the new table.
#[tauri::command]
pub fn import_tidy_rules(app: AppHandle, text: String) -> Result<Vec<TidyRule>, String> {
    ops::import_rules(&state(&app), &text)
}
