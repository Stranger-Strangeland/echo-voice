// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/dictionary-import.ts
// The plain words and small helpers for the dictionary's Import button: which files it takes, how a file is
// told apart, and the sentence said afterwards. (2026-12-14, maintainer: .txt, .md and .csv.)

import type { ImportFormat } from '../api/dictionary';

/** What the file picker accepts: the three extensions and their MIME types. */
export const IMPORT_ACCEPT = '.txt,.md,.csv,text/plain,text/markdown,text/csv';

/** The line beside the Import button. */
export const IMPORT_HELP =
  "Import a .txt (one word per line, or 'heard as -> word'), a Markdown list or table, or a .csv.";

/** The format of a chosen file, from its name first and its MIME type second. Anything else is 'txt'. */
export function importFormatOf(fileName: string, mimeType = ''): ImportFormat {
  const ending = /\.([^./\\]+)$/.exec(fileName.trim().toLowerCase())?.[1] ?? '';
  if (ending === 'csv') return 'csv';
  if (ending === 'md' || ending === 'markdown') return 'md';
  if (ending === 'txt') return 'txt';
  const mime = mimeType.toLowerCase();
  if (mime.includes('csv')) return 'csv';
  if (mime.includes('markdown')) return 'md';
  return 'txt';
}

/** "Imported 54 words. 2 lines were skipped." Nothing is said about skipped lines when none were. */
export function importMessage(added: number, skipped: number): string {
  const words = `Imported ${added} ${added === 1 ? 'word' : 'words'}.`;
  if (skipped <= 0) return words;
  return `${words} ${skipped} ${skipped === 1 ? 'line was' : 'lines were'} skipped.`;
}
