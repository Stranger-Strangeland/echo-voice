// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/types/dictionary.ts
// Mirrors the dictionary types the Rust core sends to the window as JSON, field for field.

/** Where a dictionary entry came from: added by the person, learned from a correction, from the organisation, or from the starter list. */
export type EntrySource = 'you' | 'learned' | 'organisation' | 'starter';

/** One dictionary entry: the word as it should be written and the forms the model writes by mistake. */
export interface DictEntry {
  /** "w-1", "w-2" and so on; organisation entries "org-1" and so on. */
  id: string;
  /** The word as it should be written. */
  word: string;
  /** What the model writes by mistake, lower case. */
  heardAs: string[];
  source: EntrySource;
  uses: number;
  addedUtc: string;
}

/** A word just learned, for the "Learned: <word>" note with Undo. */
export interface LearnedNote { entryId: string; word: string; heard: string }
