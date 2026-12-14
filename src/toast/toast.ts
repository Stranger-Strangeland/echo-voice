// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/toast/toast.ts
// Draws the paste toast window and runs its timer, its buttons and its Show panel against the core.

import { el, clear, on } from '../ui/dom';
import { button } from '../ui/controls';
import { startToast, toastAction, toastTick, closedLine } from './toast-state';
import type { ToastState } from './toast-state';
import { renderPanel } from './toast-panel';
import { getToast, toastCopy, toastDiscard, toastHide, toastPanel } from '../api/toast';
import { copyText, editTranscript, undoDiscard } from '../api/transcripts';
import { onToast, onToastHide } from '../api/events';
import { watchCardHeight } from './toast-fit';
import type { ToastData } from '../types/status';

/** How often the timer checks the toast, in milliseconds. */
const TICK_MS = 250;

/** The toast before any has arrived; the window stays hidden while its view is 'hidden'. */
const EMPTY: ToastData = {
  transcriptId: '',
  text: '',
  heading: '',
  reason: 'no-field',
  hideAfterSeconds: 0,
};

/**
 * Draws the paste toast into `root`, listens to the core for toasts and hides, and keeps the timer running.
 * Copy, Show and Discard call the core; the Show panel is drawn by `renderPanel`.
 */
export function runToast(root: HTMLElement): void {
  clear(root);
  let state: ToastState = { data: EMPTY, view: 'hidden', timerFromMs: 0, hovering: false };

  const heading = el('p', { class: 'ev-toast-heading' });
  const line = el('p', { class: 'ev-toast-preview' });
  const note = el('p', { class: 'ev-toast-note', role: 'status' });
  const problem = el('p', { class: 'ev-notice ev-notice-problem', role: 'alert' });
  const buttons = el('div', { class: 'ev-toast-buttons' });
  const panel = el('div', { class: 'ev-toast-panel' });
  const card = el(
    'div',
    { class: 'ev-toast', role: 'region', 'aria-label': 'Echo Voice paste toast' },
    heading,
    line,
    note,
    problem,
    buttons,
    panel,
  );
  root.appendChild(card);

  // Keeps the window as tall as the card, so the heading, the preview and every button are always whole.
  watchCardHeight(card);

  /** Shows a sentence from the core as it is, in the problem line. */
  function showProblem(message: string): void {
    problem.textContent = message;
    problem.hidden = false;
  }

  /** Runs a call to the core and shows its failure, if any. */
  function run(work: Promise<unknown>): void {
    work.catch((message: unknown) => showProblem(String(message)));
  }

  /** Moves to the next state, making the window and the page agree with it. */
  function apply(next: ToastState): void {
    const prev = state.view;
    state = next;
    if (next.view === 'panel' && prev !== 'panel') run(toastPanel(true));
    if (prev === 'panel' && next.view !== 'panel') run(toastPanel(false));
    if (next.view === 'hidden' && prev !== 'hidden') run(toastHide());
    render();
  }

  /** Copies the whole transcript through the core, then moves to Copied. */
  function copyClosed(): void {
    run(toastCopy(state.data.transcriptId).then(() => apply(toastAction(state, 'copy', Date.now()))));
  }

  /** Deletes the transcript through the core, then moves to Discarded with Undo. */
  function discardToast(): void {
    run(toastDiscard(state.data.transcriptId).then(() => apply(toastAction(state, 'discard', Date.now()))));
  }

  /** Writes the discarded transcript back through the core, then closes the toast. */
  function undoToast(): void {
    run(undoDiscard(state.data.transcriptId).then(() => apply(toastAction(state, 'undo', Date.now()))));
  }

  /** Opens the Show panel. */
  function showPanel(): void {
    apply(toastAction(state, 'show', Date.now()));
  }

  /** The actions of the Show panel. */
  const panelActions = {
    copySelection: (text: string): void => run(copyText(text)),
    copyAll: (text: string): void =>
      run(copyText(text).then(() => apply(toastAction(state, 'copy', Date.now())))),
    discard: discardToast,
    close: (): void => apply(toastAction(state, 'close-panel', Date.now())),
    edited: (text: string): void => {
      state = { ...state, data: { ...state.data, text } };
      run(editTranscript(state.data.transcriptId, text));
    },
  };

  /** Draws the card for the current state. Called only when the view changes, so buttons keep their focus. */
  function render(): void {
    const view = state.view;
    const inPanel = view === 'panel';
    heading.textContent = state.data.heading;
    line.textContent = closedLine(state.data.text);
    line.hidden = view !== 'closed';
    note.textContent = view === 'discarded' ? 'Discarded' : 'Copied';
    note.hidden = view !== 'copied' && view !== 'discarded';
    clear(buttons);
    if (view === 'closed') {
      buttons.append(
        button('Copy', copyClosed, 'primary'),
        button('Show', showPanel),
        button('Discard', discardToast, 'danger'),
      );
    } else if (view === 'discarded') {
      buttons.append(button('Undo', undoToast));
    }
    buttons.hidden = view !== 'closed' && view !== 'discarded';
    clear(panel);
    panel.hidden = !inPanel;
    if (inPanel) renderPanel(panel, state.data.text, panelActions);
    problem.textContent = '';
    problem.hidden = true;
  }

  // The core's toast events.
  run(onToast((data: ToastData) => apply(startToast(data, Date.now()))));
  run(
    onToastHide(() => {
      // The core has already hidden the window, so nothing is sent back.
      state = { ...state, view: 'hidden' };
      render();
    }),
  );

  // CHOICE: on start, show a toast the core already holds, so one made before this window opened is not lost.
  run(
    getToast().then((data) => {
      if (data !== null) apply(startToast(data, Date.now()));
    }),
  );

  // Escape closes an open Show panel, the same as hiding it.
  on(window, 'keydown', (e: KeyboardEvent) => {
    if (e.key === 'Escape' && state.view === 'panel') apply(toastAction(state, 'escape', Date.now()));
  });

  // The hover pauses the timer. It changes no view, so the card is not redrawn.
  on(card, 'pointerenter', () => {
    state = toastAction(state, 'hover-on', Date.now());
  });
  on(card, 'pointerleave', () => {
    state = toastAction(state, 'hover-off', Date.now());
  });

  // The timer: hides the toast when its time has passed.
  setInterval(() => {
    const next = toastTick(state, Date.now());
    if (next.view !== state.view) apply(next);
    else state = next;
  }, TICK_MS);

  render();
}
