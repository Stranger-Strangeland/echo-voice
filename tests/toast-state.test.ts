// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/toast-state.test.ts
// Tests the paste toast's state transitions, timers and text helpers.
import { describe, it, expect } from 'vitest';
import {
  startToast,
  toastAction,
  toastTick,
  closedLine,
  canCopySelection,
} from '../src/toast/toast-state';
import type { ToastData } from '../src/types/status';

// CHOICE: Fixture fields not relevant to a case use these simple values.
function makeData(hideAfterSeconds = 20): ToastData {
  return {
    transcriptId: 't-20261211T093015Z-01',
    text: 'A short dictated note.',
    heading: 'No text field to paste into',
    reason: 'no-field',
    hideAfterSeconds,
  };
}

describe('toast state', () => {
  it('startToast is closed with the timer from now', () => {
    const data = makeData();
    const state = startToast(data, 0);

    expect(state.data).toEqual(data);
    expect(state.view).toBe('closed');
    expect(state.timerFromMs).toBe(0);
    expect(state.hovering).toBe(false);
  });

  it('toastTick is still closed at 19,999 ms and hidden at 20,000 ms', () => {
    const state = startToast(makeData(), 0);

    expect(toastTick(state, 19_999).view).toBe('closed');
    expect(toastTick(state, 20_000).view).toBe('hidden');
  });

  it('hovering stops the timer and hover off restarts it from now', () => {
    const state = startToast(makeData(), 0);
    const hovering = toastAction(state, 'hover-on', 1_000);

    expect(hovering.hovering).toBe(true);
    expect(toastTick(hovering, 60_000).view).toBe('closed');

    const resumed = toastAction(hovering, 'hover-off', 60_000);
    expect(resumed.hovering).toBe(false);
    expect(resumed.timerFromMs).toBe(60_000);
    expect(toastTick(resumed, 79_999).view).toBe('closed');
    expect(toastTick(resumed, 80_000).view).toBe('hidden');
  });

  it('show gives the panel, which never hides by itself', () => {
    const state = startToast(makeData(), 0);
    const panel = toastAction(state, 'show', 1_000);

    expect(panel.view).toBe('panel');
    expect(toastTick(panel, 600_000).view).toBe('panel');
  });

  it('copy gives copied, hidden after 1,500 ms', () => {
    const state = startToast(makeData(), 0);
    const copied = toastAction(state, 'copy', 0);

    expect(copied.view).toBe('copied');
    expect(toastTick(copied, 1_499).view).toBe('copied');
    expect(toastTick(copied, 1_500).view).toBe('hidden');
  });

  it('discard allows undo before 5,000 ms and otherwise hides at 5,000 ms', () => {
    const state = startToast(makeData(), 0);
    const discarded = toastAction(state, 'discard', 0);

    expect(discarded.view).toBe('discarded');
    expect(toastTick(discarded, 4_999).view).toBe('discarded');
    expect(toastAction(discarded, 'undo', 4_999).view).toBe('closed');
    expect(toastTick(discarded, 5_000).view).toBe('hidden');
  });

  it('escape in the panel gives closed', () => {
    const state = startToast(makeData(), 0);
    const panel = toastAction(state, 'show', 0);

    expect(toastAction(panel, 'escape', 0).view).toBe('closed');
  });

  it('hideAfterSeconds 0 is never hidden by time', () => {
    const state = startToast(makeData(0), 0);

    expect(toastTick(state, 600_000).view).toBe('closed');
  });

  it('closedLine cuts to 80 characters plus an ellipsis and selections need text', () => {
    expect(closedLine('a'.repeat(100))).toBe(`${'a'.repeat(80)}...`);
    expect(canCopySelection('  ')).toBe(false);
    expect(canCopySelection('a')).toBe(true);
  });
});
