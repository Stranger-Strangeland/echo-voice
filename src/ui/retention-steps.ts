// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/retention-steps.ts
// The retention steps and their labels, and the foot line that says how long transcripts are kept.

/** The retention steps in minutes, smallest first. */
export const RETENTION_STEPS: readonly number[] = [
  1, 5, 15, 30, 60, 120, 240, 480, 720, 1440, 2880, 4320, 10080, 20160, 30240, 43200,
];

// The labels, in the same order as the steps.
const LABELS: readonly string[] = [
  '1 minute',
  '5 minutes',
  '15 minutes',
  '30 minutes',
  '1 hour',
  '2 hours',
  '4 hours',
  '8 hours',
  '12 hours',
  '1 day',
  '2 days',
  '3 days',
  '7 days',
  '14 days',
  '21 days',
  '30 days',
];

/** The label of a step; another value gets the label of the largest step at or below it (1 minute at least). */
export function retentionLabel(minutes: number): string {
  let index = 0;
  // CHOICE: a value that is not a number (NaN) gets the first label.
  for (let i = 0; i < RETENTION_STEPS.length; i += 1) {
    if (RETENTION_STEPS[i] <= minutes) {
      index = i;
    }
  }
  return LABELS[index];
}

/** The foot line of the home tab: "Kept for " and the label, then a full stop. */
export function footLine(minutes: number): string {
  return 'Kept for ' + retentionLabel(minutes) + '.';
}
