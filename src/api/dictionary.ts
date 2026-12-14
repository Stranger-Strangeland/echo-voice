// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/api/dictionary.ts
// Calls from the window to the Rust core's dictionary commands.

import { invoke } from '@tauri-apps/api/core';
import type { DictEntry } from '../types/dictionary';

/** Lists every dictionary entry, the person's, learned, starter and organisation ones. */
export function listDictionary(): Promise<DictEntry[]> {
  return invoke('list_dictionary');
}

/** Adds a word, with the text the model writes by mistake when there is one. */
export function addWord(word: string, heard: string | null): Promise<DictEntry> {
  return invoke('add_word', { word, heard });
}

/** Replaces a word and its heard-as texts. */
export function updateWord(id: string, word: string, heardAs: string[]): Promise<DictEntry> {
  return invoke('update_word', { id, word, heardAs });
}

/** Deletes a word from the person's dictionary. */
export function deleteWord(id: string): Promise<void> {
  return invoke('delete_word', { id });
}

/** Undoes a word the dictionary learned, so the pair is never learned again. */
export function undoLearned(id: string): Promise<void> {
  return invoke('undo_learned', { id });
}

/** What an import did: lines added, and lines left out (no word, or a word the dictionary refuses). */
export interface ImportResult {
  added: number;
  skipped: number;
}

/** The file formats the dictionary can import. The core reads anything else as 'txt'. */
export type ImportFormat = 'txt' | 'md' | 'csv';

/**
 * Reads dictionary lines from the text of a .txt, .md or .csv file. `format` is the file's format; left out it is
 * 'txt', as before. The core also accepts a file name or an extension there ("words.csv", ".md").
 */
export function importDictionary(text: string, format?: ImportFormat | string): Promise<ImportResult> {
  return invoke('import_dictionary', format === undefined ? { text } : { text, format });
}

/** Returns the dictionary as text, one entry per line. */
export function exportDictionary(): Promise<string> {
  return invoke('export_dictionary');
}

/** Adds the Australian starter list and returns how many words were added. */
export function addStarterList(): Promise<number> {
  return invoke('add_starter_list');
}

/** Empties the person's dictionary (a copy is kept beside it) and answers with how many words went. */
export function resetDictionary(): Promise<number> {
  return invoke<number>('reset_dictionary');
}
