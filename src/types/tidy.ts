// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/types/tidy.ts
// TypeScript mirrors of the tidy rules types (src-tauri/src/types/tidy.rs). Added 2026-12-14: the clean-up
// model was removed and these rules, kept in tidy-rules.json, tidy the transcript instead.

/**
 * What a rule does.
 * - remove: takes out each word or phrase in `find` (comma-separated) and the commas left behind.
 * - replace: plain `find` text becomes `replace`.
 * - pattern: `find` is a regular expression (Rust regex syntax, 500 characters at most), `replace` may use $1.
 * - repeatedWords: keeps one of a word said twice in a row; `find` lists the words that may repeat.
 * - layout: spoken layout commands. `find` lists the phrases that are said (comma-separated); `replace` holds one
 *   action, a TidyLayoutAction. Whole phrases, capital letters ignored.
 * - punctuation: spoken punctuation ("comma", "full stop", "question mark"). `find` lists the phrases said; with `replace`
 *   empty each gives its own standard mark, with a mark in `replace` every phrase of the rule gives that mark.
 *   "dot" and "period" are never turned into ".".
 * - spacing: fixed. Double spaces, and the spaces around , . ; : ? !
 * - sentenceCase: fixed. Capitals at the start and after . ? ! and "I".
 */
export type TidyKind = 'remove' | 'replace' | 'pattern' | 'repeatedWords' | 'layout' | 'punctuation' | 'spacing' | 'sentenceCase';

/**
 * What a layout rule does, as it is written in `replace`:
 * lineBreak (a new line), paragraph (a blank line), bullet ("- "), numbered ("1. ", "2. ", counting on within one
 * run of numbered items), subBullet (four spaces, then "- "), saidNumber (a numbered item at a number said on its
 * own; `find` lists the number words) and joinPauses (takes out the "..." of a pause; `find` lists the marks).
 */
export type TidyLayoutAction = 'lineBreak' | 'paragraph' | 'bullet' | 'numbered' | 'subBullet' | 'saidNumber' | 'joinPauses';

/** Who made the rule: one of the starting rules, the person, or a connected app (MCP). */
export type TidySource = 'builtIn' | 'person' | 'mcp';

/** One row of the rules table. The rules apply from the top down. */
export interface TidyRule {
  /** "builtin-fillers" and so on for the starting rules, otherwise "r-<UTC time>-<n>". The core gives it on adding. */
  id: string;
  enabled: boolean;
  kind: TidyKind;
  find: string;
  replace: string;
  /** Whole words only (remove and replace). A pattern writes its own word edges. */
  wholeWords: boolean;
  /** Capital letters must match. Off means "Um" and "um" are the same. */
  matchCase: boolean;
  /** Why the rule exists. */
  note: string;
  source: TidySource;
  /** How many changes the rule has made in all (three words taken out of one transcript count 3). */
  hits: number;
  /** UTC with a trailing Z. */
  createdUtc: string;
}

/** What applying the rules to a text gave. */
export interface TidyResult {
  /** The tidied text. It may be empty (a transcript of only filler words) and may hold line breaks. */
  text: string;
  /** For each rule that changed the text, in table order: its id and how many changes it made. */
  fired: [string, number][];
}
