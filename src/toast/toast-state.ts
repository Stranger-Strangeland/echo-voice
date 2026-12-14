// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/toast/toast-state.ts
// The paste toast's state machine: open, show, copy, discard, hide.

import type { ToastData } from '../types/status';

/** The toast's view: closed, showing a panel, copied, discarded or hidden. */
export type ToastView = 'closed' | 'panel' | 'copied' | 'discarded' | 'hidden';

/** The toast's state: its data, current view, when the timer started and whether it is paused. */
export interface ToastState {
  data: ToastData;
  view: ToastView;
  timerFromMs: number;
  hovering: boolean;
}

/** An action the person or the timer can take on the toast. */
export type ToastAction =
  | 'copy'
  | 'show'
  | 'discard'
  | 'undo'
  | 'close-panel'
  | 'hover-on'
  | 'hover-off'
  | 'escape';

/** Start a toast for a finished transcript: closed, with the timer from now. */
export function startToast(data: ToastData, nowMs: number): ToastState {
  return { data, view: 'closed', timerFromMs: nowMs, hovering: false };
}

/** Apply an action to the toast state. The timer restarts at each change of view. */
export function toastAction(state: ToastState, action: ToastAction, nowMs: number): ToastState {
  switch (action) {
    case 'copy':
      return { ...state, view: 'copied', timerFromMs: nowMs };
    case 'show':
      return { ...state, view: 'panel', timerFromMs: nowMs };
    case 'discard':
      return { ...state, view: 'discarded', timerFromMs: nowMs };
    case 'undo':
      if (state.view === 'discarded') {
        return { ...state, view: 'closed', timerFromMs: nowMs };
      }
      return state;
    case 'close-panel':
    case 'escape':
      if (state.view === 'panel') {
        return { ...state, view: 'closed', timerFromMs: nowMs };
      }
      return state;
    case 'hover-on':
      return { ...state, hovering: true };
    case 'hover-off':
      return { ...state, hovering: false, timerFromMs: nowMs };
  }
}

/** Tick the toast's auto-hide timer. Closed hides after hideAfterSeconds, copied after 1,500 ms, discarded after 5,000 ms; panel never hides by itself. */
export function toastTick(state: ToastState, nowMs: number): ToastState {
  if (state.view === 'closed' && !state.hovering && state.data.hideAfterSeconds > 0) {
    if (nowMs - state.timerFromMs >= state.data.hideAfterSeconds * 1000) {
      return { ...state, view: 'hidden' };
    }
  }
  if (state.view === 'copied' && nowMs - state.timerFromMs >= 1500) {
    return { ...state, view: 'hidden' };
  }
  if (state.view === 'discarded' && nowMs - state.timerFromMs >= 5000) {
    return { ...state, view: 'hidden' };
  }
  return state;
}

/** The first line of the text, about 80 characters, for the closed toast. */
export function closedLine(text: string): string {
  // CHOICE: cut at 80 characters and add '...' when the first line is longer.
  const line = text.split('\n', 1)[0];
  if (line.length <= 80) {
    return line;
  }
  return line.slice(0, 80) + '...';
}

/** True when the selection holds at least one character that is not white space. */
export function canCopySelection(selected: string): boolean {
  return /\S/.test(selected);
}
