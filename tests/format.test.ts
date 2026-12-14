// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/format.test.ts
// Tests the pure formatting helpers in src/ui/format.ts.

import { describe, it, expect } from 'vitest';

import { cutLine, formatBytes, formatLength, formatWhen, werWords } from '../src/ui/format';

const nowMs = Date.UTC(2026, 11, 11, 9, 30, 15);

describe('format', () => {
  it('formats a time within today as Today with the local time', () => {
    expect(formatWhen(nowMs - 60 * 60 * 1000, nowMs, 0)).toBe('Today 08:30');
  });

  it('formats a time yesterday as Yesterday with the local time', () => {
    expect(formatWhen(Date.UTC(2026, 11, 10, 18, 2, 0), nowMs, 0)).toBe('Yesterday 18:02');
  });

  it('formats a time within six days as the weekday and date', () => {
    expect(formatWhen(Date.UTC(2026, 11, 7, 9, 30, 0), nowMs, 0)).toBe('Mon 7 Dec 09:30');
  });

  it('formats an older time as a full date', () => {
    expect(formatWhen(Date.UTC(2026, 10, 1, 9, 30, 0), nowMs, 0)).toBe('1 Nov 2026 09:30');
  });

  it('applies the offset when comparing local days', () => {
    expect(formatWhen(Date.UTC(2026, 11, 10, 20, 0, 0), nowMs, 600)).toBe('Today 06:00');
  });

  it('formats lengths as minutes and seconds, with hours past an hour', () => {
    expect(formatLength(42)).toBe('0:42');
    expect(formatLength(725)).toBe('12:05');
    expect(formatLength(3723)).toBe('1:02:03');
  });

  it('formats bytes in megabytes and gigabytes', () => {
    expect(formatBytes(574000000)).toBe('574 MB');
    expect(formatBytes(1250000000)).toBe('1.25 GB');
    expect(formatBytes(2000000000)).toBe('2 GB');
  });

  it('describes the word error rate, or that it is not measured', () => {
    expect(werWords(5.4)).toBe('about 5 words in 100 wrong on a standard Australian test');
    expect(werWords(0.2)).toBe('about 1 words in 100 wrong on a standard Australian test');
    expect(werWords(null)).toBe('Not yet measured on Australian English');
  });

  it('joins lines with spaces and cuts long lines with an ellipsis', () => {
    expect(cutLine('a\nb', 80)).toBe('a b');
    const long = 'x'.repeat(100);
    // The line is cut at max characters and then adds "..." (as first_line in Rust).
    expect(cutLine(long, 80)).toBe('x'.repeat(80) + '...');
  });
});
