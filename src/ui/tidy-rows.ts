// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/tidy-rows.ts
// Pure helpers for the Tidy tab's rules table: who may be deleted, where a rule may move, what makes a row
// look different, and how to patch the rows in place.
// Added 2026-12-14. No DOM here, so it is tested without a window (tests/tidy-tab.test.ts).

import { fieldsFor, layoutActionLabel, usesAction } from './tidy-text';
import type { TidyRule } from '../types/tidy';

/** The most rules the table holds (MAX_RULES in src-tauri/src/tidy/rules.rs). */
export const MAX_RULES = 200;

/** Why a starting rule has no Delete. */
export const STARTING_RULE_NOTE = 'Starting rules cannot be deleted. You can switch them off.';

/** A starting rule can be switched off but not deleted. */
export function canDelete(rule: TidyRule): boolean {
  return rule.source !== 'builtIn';
}

/** The place a rule would move to for one step up or down, or null at the ends or when the id is not in the table. */
export function moveTarget(rules: readonly TidyRule[], id: string, direction: 'up' | 'down'): number | null {
  const at = rules.findIndex((r) => r.id === id);
  if (at < 0) return null;
  const to = direction === 'up' ? at - 1 : at + 1;
  return to < 0 || to >= rules.length ? null : to;
}

/**
 * A text that changes exactly when a row would look different: everything the row shows.
 * Equal signatures mean the row on the page is already right and is left alone.
 */
export function rowSignature(rule: TidyRule): string {
  return JSON.stringify([
    rule.enabled, rule.kind, rule.find, rule.replace, rule.wholeWords, rule.matchCase,
    rule.note, rule.source, rule.hits,
  ]);
}

/** What changed between the rows on the page and a new table, keyed by rule id. */
export interface RowPlan {
  /** Ids on the page that are no longer in the table. */
  remove: string[];
  /** Ids in the table that have no row yet. */
  add: string[];
  /** Ids on the page whose row looks different now. */
  change: string[];
  /** The ids in the new order. */
  order: string[];
}

/** Works out how to patch the rows on the page into the new table. `shown` maps each row's id to its signature. */
export function planRows(shown: ReadonlyMap<string, string>, rules: readonly TidyRule[]): RowPlan {
  const ids = new Set(rules.map((r) => r.id));
  const remove = [...shown.keys()].filter((id) => !ids.has(id));
  const add: string[] = [];
  const change: string[] = [];
  for (const rule of rules) {
    const before = shown.get(rule.id);
    if (before === undefined) add.push(rule.id);
    else if (before !== rowSignature(rule)) change.push(rule.id);
  }
  return { remove, add, change, order: rules.map((r) => r.id) };
}

/**
 * The fewest moves that put `current` (the ids as they sit on the page, after removals) into `wanted` order.
 * Each step is "put this id in front of that one", or in front of null to put it last. Rows already in a
 * right-ordered run are not touched, so the one the person is using keeps its place and focus.
 */
export function reorderSteps(current: readonly string[], wanted: readonly string[]): { id: string; before: string | null }[] {
  const steps: { id: string; before: string | null }[] = [];
  const line = [...current];
  for (let i = 0; i < wanted.length; i++) {
    const id = wanted[i];
    if (line[i] === id) continue;
    const from = line.indexOf(id);
    if (from >= 0) line.splice(from, 1);
    line.splice(i, 0, id);
    steps.push({ id, before: i + 1 < line.length ? line[i + 1] : null });
  }
  return steps;
}

/** The words to show for a rule's Find cell: the find text, or a dash where the kind has no Find box. */
export function findCell(rule: TidyRule): string {
  if (!fieldsFor(rule.kind).find) return '—';
  return rule.find === '' ? '—' : rule.find;
}

/** The words for a rule's Replace-with cell: a dash where the kind does not replace, "(nothing)" for an empty replacement. */
export function replaceCell(rule: TidyRule): string {
  if (!fieldsFor(rule.kind).replace) return '—';
  if (usesAction(rule.kind)) return layoutActionLabel(rule.replace);
  // A spoken-punctuation rule with no mark typed gives each phrase its usual mark.
  if (rule.kind === 'punctuation' && rule.replace === '') return '(usual mark)';
  return rule.replace === '' ? '(nothing)' : rule.replace;
}

/** The option names that apply to a rule's kind and are on, such as "Whole words". Empty when none. */
export function optionsOn(rule: TidyRule): string[] {
  const fields = fieldsFor(rule.kind);
  const out: string[] = [];
  if (fields.wholeWords && rule.wholeWords) out.push('Whole words');
  if (fields.matchCase && rule.matchCase) out.push('Match case');
  return out;
}

/** Whether a kind has any option boxes at all. */
export function hasOptions(rule: TidyRule): boolean {
  const fields = fieldsFor(rule.kind);
  return fields.wholeWords || fields.matchCase;
}

/** A short count line such as "5 rules (200 at most)". */
export function countLine(count: number): string {
  return `${count} ${count === 1 ? 'rule' : 'rules'} (${MAX_RULES} at most)`;
}

/** A call that waits until `ms` have passed with no new call, then runs once with the newest arguments. */
export interface Debounced<A extends unknown[]> {
  call(...args: A): void;
  /** Runs the waiting call now, if there is one. */
  flush(): void;
  /** Drops the waiting call. */
  cancel(): void;
}

/** Makes a debounced version of `fn`. The Try it box uses it so a preview runs when typing pauses. */
export function debounce<A extends unknown[]>(fn: (...args: A) => void, ms: number): Debounced<A> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let waiting: A | null = null;
  const run = (): void => {
    timer = undefined;
    const args = waiting;
    waiting = null;
    if (args !== null) fn(...args);
  };
  return {
    call(...args: A): void {
      waiting = args;
      if (timer !== undefined) clearTimeout(timer);
      timer = setTimeout(run, ms);
    },
    flush(): void {
      if (timer !== undefined) clearTimeout(timer);
      run();
    },
    cancel(): void {
      if (timer !== undefined) clearTimeout(timer);
      timer = undefined;
      waiting = null;
    },
  };
}

/** The sentence for a failed call: the core's own sentence when it sent one, else the fallback. */
export function failureText(error: unknown, fallback: string): string {
  if (typeof error === 'string' && error.trim() !== '') return error;
  if (error instanceof Error && error.message.trim() !== '') return error.message;
  return fallback;
}

/** The fields the editor changes, as the editor holds them. */
export interface EditFields {
  kind: TidyRule['kind'];
  find: string;
  replace: string;
  wholeWords: boolean;
  matchCase: boolean;
  note: string;
  enabled: boolean;
}

/**
 * The rule to send for a save: the newest rule the table holds, with only the boxes the kind shows laid over it.
 * A box the editor does not show (Find for Spacing) is left as the table has it, and so is `enabled` for a rule
 * already in the table, because a switch made elsewhere while the editor was open must not be undone.
 */
export function ruleToSave(latest: TidyRule, edited: EditFields, isNew: boolean): TidyRule {
  const fields = fieldsFor(edited.kind);
  return {
    ...latest,
    kind: isNew ? edited.kind : latest.kind,
    enabled: isNew ? edited.enabled : latest.enabled,
    find: fields.find ? edited.find : latest.find,
    replace: fields.replace ? edited.replace : latest.replace,
    wholeWords: fields.wholeWords ? edited.wholeWords : latest.wholeWords,
    matchCase: fields.matchCase ? edited.matchCase : latest.matchCase,
    note: edited.note,
  };
}

/** A text that changes when something other than the counts and the switch changed in a rule: the editor's base. */
export function contentKey(rule: TidyRule): string {
  return JSON.stringify([rule.kind, rule.find, rule.replace, rule.wholeWords, rule.matchCase, rule.note]);
}
