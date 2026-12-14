// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/api/tidy.ts
// Calls from the window to the Rust core's tidy rules commands. Each change answers with the whole table,
// and also reaches every window as the `tidy-rules` event (see `onTidyRules` in events.ts).

import { invoke } from '@tauri-apps/api/core';
import type { TidyResult, TidyRule } from '../types/tidy';

/** The rules, in the order they apply. */
export function getTidyRules(): Promise<TidyRule[]> {
  return invoke('get_tidy_rules');
}

/**
 * Adds a rule (when its id is not in the table: the core then gives it an id, the time and source "person"),
 * or changes the rule with that id. Rejects with a sentence when the rule is not valid: a bad pattern, nothing
 * to find, or a starting rule's kind changed.
 */
export function saveTidyRule(rule: TidyRule): Promise<TidyRule[]> {
  return invoke('save_tidy_rule', { rule });
}

/** Deletes a rule. Rejects for a starting rule, which can only be switched off. */
export function deleteTidyRule(id: string): Promise<TidyRule[]> {
  return invoke('delete_tidy_rule', { id });
}

/** Moves a rule to a place in the table; 0 is the top. */
export function moveTidyRule(id: string, toIndex: number): Promise<TidyRule[]> {
  return invoke('move_tidy_rule', { id, toIndex });
}

/** Puts the starting rules back as they began, first, and keeps the person's own rules after them. */
export function resetTidyRules(): Promise<TidyRule[]> {
  return invoke('reset_tidy_rules');
}

/** Applies the rules as they are now to a text. Nothing is saved or counted. */
export function previewTidy(text: string): Promise<TidyResult> {
  return invoke('preview_tidy', { text });
}

/** The rules as an export file's text (JSON), for the window to save as echo-voice-tidy-rules.json. */
export function exportTidyRules(): Promise<string> {
  return invoke('export_tidy_rules');
}

/**
 * Replaces the rules with those in an export file's text; a copy of the old rules is kept as
 * tidy-rules.json.before-import. Rejects with a sentence, and changes nothing, when the file is refused.
 */
export function importTidyRules(text: string): Promise<TidyRule[]> {
  return invoke('import_tidy_rules', { text });
}
