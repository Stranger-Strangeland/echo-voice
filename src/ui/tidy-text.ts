// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/tidy-text.ts
// Plain-text helpers for the Tidy tab: kind names, which fields a kind uses, a blank rule and a summary of what fired.
// Added 2026-12-14 with the tidy rules; pure, so it is tested without a window.

import type { TidyKind, TidyLayoutAction, TidyResult, TidyRule } from '../types/tidy';

/** The kinds a person may add, in the order a picker lists them. The two fixed kinds exist only as starting rules. */
export const ADDABLE_KINDS: readonly TidyKind[] = ['remove', 'replace', 'pattern', 'repeatedWords', 'layout', 'punctuation'];

/** The actions of a layout rule, in the order the picker lists them, with the plain words the window shows. */
export const LAYOUT_ACTIONS: readonly { value: TidyLayoutAction; label: string }[] = [
  { value: 'lineBreak', label: 'Line break' },
  { value: 'paragraph', label: 'Blank line' },
  { value: 'bullet', label: 'Bullet (- )' },
  { value: 'numbered', label: 'Numbered (1. )' },
  { value: 'subBullet', label: 'Indented bullet' },
  { value: 'saidNumber', label: 'Said number (4. )' },
  { value: 'joinPauses', label: 'No pause dots' },
];

/** The window's words for a layout action; an unknown or empty one is shown as it is, so it can be seen and fixed. */
export function layoutActionLabel(action: string): string {
  const found = LAYOUT_ACTIONS.find((a) => a.value === action.trim());
  if (found) return found.label;
  return action.trim() === '' ? '(no action chosen)' : action;
}

/** Whether a kind's Replace box is a picker of layout actions. */
export function usesAction(kind: TidyKind): boolean {
  return kind === 'layout';
}

const KIND_LABELS: Readonly<Record<TidyKind, string>> = {
  remove: 'Remove words',
  replace: 'Replace text',
  pattern: 'Pattern (regular expression)',
  repeatedWords: 'Repeated words',
  layout: 'Layout',
  punctuation: 'Spoken punctuation',
  spacing: 'Spacing',
  sentenceCase: 'Capital letters',
};

/** One short line saying what each kind of rule does, shown in the editor. */
const KIND_HELP: Readonly<Record<TidyKind, string>> = {
  remove: 'Remove: takes out these words. Put a comma between them. The commas left behind are tidied too.',
  replace: 'Replace: swaps one word or phrase for another.',
  pattern: 'Pattern: an advanced find, written as a regular expression. Use it only when Remove and Replace cannot do the job.',
  repeatedWords: 'Repeated words: keeps one of a word said twice in a row. The words listed here may repeat, such as "had had".',
  layout: 'Layout: spoken words that set out the text, such as "new bullet". Put a comma between phrases, then choose what they do. A phrase acts wherever you say it.',
  punctuation: 'Spoken punctuation: "comma" or "full stop" becomes the mark. Leave Replace empty for each phrase\'s usual mark, or type one mark. "Dot" and "period" never become a full stop.',
  spacing: 'Spacing: fixes double spaces and the spaces around commas and full stops. It has no settings. Switch it on or off.',
  sentenceCase: 'Capital letters: capitals at the start of each sentence, and "I". It has no settings. Switch it on or off.',
};

/** What the Find box means for each kind, shown as its label or hint. */
const FIND_LABELS: Readonly<Record<TidyKind, string>> = {
  remove: 'Words to remove, separated by commas',
  replace: 'Text to find',
  pattern: 'Pattern to find (at most 500 characters)',
  repeatedWords: 'Words that may repeat, separated by commas',
  layout: 'Phrases you say, separated by commas',
  punctuation: 'Phrases you say, separated by commas',
  spacing: '',
  sentenceCase: '',
};

/** The name of a kind as the window shows it. */
export function kindLabel(kind: TidyKind): string {
  return KIND_LABELS[kind];
}

/** The one-line explanation of a kind. */
export function kindHelp(kind: TidyKind): string {
  return KIND_HELP[kind];
}

/** The label for the Find box of a kind; empty when the kind has no Find box. */
export function findLabel(kind: TidyKind): string {
  return FIND_LABELS[kind];
}

/** Which of a rule's boxes apply to its kind, so the editor shows only those. */
export function fieldsFor(kind: TidyKind): { find: boolean; replace: boolean; wholeWords: boolean; matchCase: boolean } {
  switch (kind) {
    case 'remove':
      return { find: true, replace: false, wholeWords: true, matchCase: true };
    case 'replace':
      return { find: true, replace: true, wholeWords: true, matchCase: true };
    case 'pattern':
      return { find: true, replace: true, wholeWords: false, matchCase: true };
    case 'repeatedWords':
      return { find: true, replace: false, wholeWords: false, matchCase: true };
    case 'punctuation':
      // The Replace box is the mark itself; empty means each phrase's usual mark.
      return { find: true, replace: true, wholeWords: false, matchCase: false };
    case 'layout':
      // The Replace box is a picker of actions (see `usesAction`). Phrases are whole and ignore capitals.
      return { find: true, replace: true, wholeWords: false, matchCase: false };
    default:
      return { find: false, replace: false, wholeWords: false, matchCase: false };
  }
}

/** A rule to start the editor with. The core gives the id, time and source when it is saved. */
export function blankRule(kind: TidyKind = 'replace'): TidyRule {
  return {
    id: '',
    enabled: true,
    kind,
    find: kind === 'repeatedWords' ? 'had, that, is, bye, so, no' : '',
    replace: kind === 'layout' ? 'bullet' : '',
    wholeWords: true,
    matchCase: false,
    note: '',
    source: 'person',
    hits: 0,
    createdUtc: '',
  };
}

/** The name of who made a rule. */
export function sourceLabel(source: TidyRule['source']): string {
  if (source === 'builtIn') return 'Starting rule';
  return source === 'mcp' ? 'Added by a connected app' : 'You';
}

/** One sentence on what a preview did, using the rule table for names. */
export function firedSummary(result: TidyResult, rules: readonly TidyRule[]): string {
  if (result.fired.length === 0) return 'No rule changed this text.';
  const parts = result.fired.map(([id, count]) => {
    const rule = rules.find((r) => r.id === id);
    const name = rule ? ruleName(rule) : 'a rule that is gone';
    return `${name} (${count})`;
  });
  const changed = `Changed by ${parts.join(', ')}.`;
  // Nothing left (only filler words): the recording would count as one in which nothing was heard.
  return result.text.trim() === '' ? `Nothing is left, so nothing would be pasted. ${changed}` : changed;
}

/** A short name for a rule in a sentence: its note's first words, else its kind. */
export function ruleName(rule: TidyRule): string {
  const note = rule.note.trim();
  if (!note) return kindLabel(rule.kind);
  const firstSentence = note.split(/(?<=[.!?])\s/)[0];
  return firstSentence.length > 40 ? `${firstSentence.slice(0, 37)}...` : firstSentence;
}

/**
 * How many rules an export file's text holds, for the import question; null when it is not one
 * (the core says why when asked to import it). 2026-12-14.
 */
export function rulesInFile(text: string): number | null {
  try {
    const file = JSON.parse(text.replace(/^\uFEFF/, '')) as { format?: unknown; rules?: unknown };
    if (file.format !== 'echo-voice-tidy-rules' || !Array.isArray(file.rules)) return null;
    return file.rules.length;
  } catch {
    return null;
  }
}
