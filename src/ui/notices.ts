// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/notices.ts
// Shows the one-line notices (info, learned words and problems) in the window's notice area.
import { el } from './dom';
import { button } from './controls';
import type { Notice, NoticeKind } from '../types/status';

/** Time before an Info or Learned notice fades, in milliseconds. */
const FADE_AFTER_MS = 8000;

// CHOICE: the fade takes 400 ms, then the line is removed.
const FADE_MS = 400;

/** The notice area: a polite live region at the top of the window. */
export function noticeArea(): HTMLElement {
  // CHOICE: the area has no class; the window's layout places it and no style is needed.
  return el('div', { 'aria-live': 'polite' });
}

/**
 * Adds one notice line to the area. Info and Learned lines fade after 8 seconds;
 * Problem lines stay until the person closes them. A Learned line with an undo id
 * gets an Undo button, which calls `onUndo` with that id and removes the line.
 */
export function showNotice(area: HTMLElement, notice: Notice, onUndo: (id: string) => void): void {
  const line = el('div', { class: lineClass(notice.kind) }, notice.text);

  if (notice.kind === 'learned' && notice.undoId !== null) {
    const undoId = notice.undoId;
    line.appendChild(
      button(
        'Undo',
        () => {
          onUndo(undoId);
          line.remove();
        },
        'plain',
      ),
    );
  }

  if (notice.kind === 'problem') {
    line.appendChild(button('Close', () => line.remove(), 'plain'));
  }

  area.appendChild(line);

  if (notice.kind !== 'problem') {
    window.setTimeout(() => fade(line), FADE_AFTER_MS);
  }
}

/** The classes of a notice line for its kind. */
function lineClass(kind: NoticeKind): string {
  if (kind === 'learned') {
    return 'ev-notice ev-notice-learned';
  }
  if (kind === 'problem') {
    return 'ev-notice ev-notice-problem';
  }
  return 'ev-notice';
}

/** Fades a line out, then removes it. */
function fade(line: HTMLElement): void {
  line.style.transition = `opacity ${FADE_MS}ms`;
  line.style.opacity = '0';
  window.setTimeout(() => line.remove(), FADE_MS);
}
