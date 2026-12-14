// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/history.ts
// Renders the History list of held transcripts on the Home tab.

import { el, clear, on } from './dom';
import { button } from './controls';
import { formatWhen, formatLength } from './format';
import type { TranscriptMeta } from '../types/transcript';

/**
 * Draws one row per held transcript into `list`, newest first: the local time,
 * the length, the first line and a Copy button. Choosing a row opens the
 * transcript. An empty list shows one plain line.
 */
export function renderHistory(
  list: HTMLElement,
  metas: TranscriptMeta[],
  nowMs: number,
  offsetMinutes: number,
  onCopy: (id: string) => void,
  onOpen: (id: string) => void,
): void {
  clear(list);
  if (metas.length === 0) {
    list.appendChild(el('p', { class: 'ev-help' }, 'No transcripts held.'));
    return;
  }
  // CHOICE: rows sort on the creation time, newest first; a tie falls back to the id, lowest first.
  const sorted = [...metas].sort((a, b) => b.createdMs - a.createdMs || (a.id < b.id ? -1 : 1));
  for (const meta of sorted) {
    const when = formatWhen(meta.createdMs, nowMs, offsetMinutes);
    const length = formatLength(meta.seconds);
    // CHOICE: the row's text is one button that opens the transcript, with Copy beside it.
    const open = el(
      'button',
      { type: 'button', class: 'ev-history-open', 'aria-label': `Open transcript from ${when}` },
      el('span', { class: 'ev-history-when' }, when),
      el('span', { class: 'ev-history-length' }, length),
      el('span', { class: 'ev-history-line' }, meta.firstLine),
    );
    on(open, 'click', () => onOpen(meta.id));
    const copy = button('Copy', () => onCopy(meta.id), 'plain');
    list.appendChild(el('div', { class: 'ev-history-item' }, open, copy));
  }
}
