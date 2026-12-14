// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/dictionary-import.test.ts
// Tests the Import button's pure parts (src/ui/dictionary-import.ts): the file kinds it takes, how a file's format
// is told, and the sentence said after an import.
import { describe, it, expect } from 'vitest';
import { IMPORT_ACCEPT, IMPORT_HELP, importFormatOf, importMessage } from '../src/ui/dictionary-import';

describe('the file picker', () => {
  it('takes .txt, .md and .csv with their MIME types', () => {
    for (const part of ['.txt', '.md', '.csv', 'text/plain', 'text/markdown', 'text/csv']) {
      expect(IMPORT_ACCEPT.split(',')).toContain(part);
    }
  });

  it('has a help line that names the three kinds', () => {
    expect(IMPORT_HELP).toBe(
      "Import a .txt (one word per line, or 'heard as -> word'), a Markdown list or table, or a .csv.",
    );
  });
});

describe('importFormatOf', () => {
  it('reads the extension, in any case', () => {
    expect(importFormatOf('words.txt')).toBe('txt');
    expect(importFormatOf('Words.CSV')).toBe('csv');
    expect(importFormatOf('my notes.md')).toBe('md');
    expect(importFormatOf('notes.markdown')).toBe('md');
    expect(importFormatOf('a.b.c.csv')).toBe('csv');
  });

  it('falls back to the MIME type, then to txt', () => {
    expect(importFormatOf('export', 'text/csv')).toBe('csv');
    expect(importFormatOf('export', 'text/markdown')).toBe('md');
    expect(importFormatOf('export', 'text/plain')).toBe('txt');
    expect(importFormatOf('export')).toBe('txt');
    expect(importFormatOf('words.docx')).toBe('txt');
  });

  it('trusts the extension over the MIME type (Windows says a csv is Excel)', () => {
    expect(importFormatOf('words.csv', 'application/vnd.ms-excel')).toBe('csv');
  });
});

describe('importMessage', () => {
  it('says how many were added and how many lines were skipped', () => {
    expect(importMessage(54, 2)).toBe('Imported 54 words. 2 lines were skipped.');
  });

  it('says nothing of skipped lines when none were', () => {
    expect(importMessage(54, 0)).toBe('Imported 54 words.');
  });

  it('uses the singular for one', () => {
    expect(importMessage(1, 1)).toBe('Imported 1 word. 1 line was skipped.');
    expect(importMessage(0, 3)).toBe('Imported 0 words. 3 lines were skipped.');
  });
});
