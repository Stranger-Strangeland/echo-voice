// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/retention-steps.test.ts
// Tests the retention steps, their labels and the transcript retention foot line.
import { describe, it, expect } from 'vitest';
import { RETENTION_STEPS, retentionLabel, footLine } from '../src/ui/retention-steps';

describe('retention steps', () => {
  it('has 16 values, first 1 and last 43200', () => {
    expect(RETENTION_STEPS).toHaveLength(16);
    expect(RETENTION_STEPS[0]).toBe(1);
    expect(RETENTION_STEPS[15]).toBe(43200);
  });

  it('labels 1, 60, 4320 and 43200 in minutes, hours and days', () => {
    expect(retentionLabel(1)).toBe('1 minute');
    expect(retentionLabel(60)).toBe('1 hour');
    expect(retentionLabel(4320)).toBe('3 days');
    expect(retentionLabel(43200)).toBe('30 days');
  });

  it('gives a value between steps the label of the step below it', () => {
    expect(retentionLabel(100)).toBe(retentionLabel(60));
    expect(retentionLabel(100)).toBe('1 hour');
  });

  it('gives 0 the one-minute label', () => {
    expect(retentionLabel(0)).toBe('1 minute');
  });

  it('writes the foot line for three days', () => {
    expect(footLine(4320)).toBe('Kept for 3 days.');
  });
});
