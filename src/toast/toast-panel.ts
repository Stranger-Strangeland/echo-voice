// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/toast/toast-panel.ts
// Draws the Show panel of the paste toast: the full text in an editable box with copy, discard and close.

import { el, clear, on } from '../ui/dom';
import { button } from '../ui/controls';
import { canCopySelection } from './toast-state';

/**
 * Draws the paste toast's Show panel into `root`.
 *
 * The panel holds the full text in an editable textarea with Copy selection,
 * Copy all, Discard and Close. Copy selection stays disabled until the selected
 * part holds a character that is not white space. When the panel closes and the
 * text changed, the new text is reported through `actions.edited`.
 */
export function renderPanel(
  root: HTMLElement,
  text: string,
  actions: {
    copySelection: (text: string) => void;
    copyAll: (text: string) => void;
    discard: () => void;
    close: () => void;
    edited: (text: string) => void;
  },
): void {
  clear(root);

  const area = el('textarea', {
    class: 'ev-textarea',
    id: 'ev-toast-text',
    rows: '8',
    spellcheck: 'false',
  });
  area.value = text;

  const copySelectionButton = button('Copy selection', () => {
    actions.copySelection(area.value.substring(area.selectionStart, area.selectionEnd));
  }, 'plain');
  copySelectionButton.disabled = true;

  const refreshCopySelection = (): void => {
    const selected = area.value.substring(area.selectionStart, area.selectionEnd);
    copySelectionButton.disabled = !canCopySelection(selected);
  };
  on(area, 'select', refreshCopySelection);
  on(area, 'keyup', refreshCopySelection);
  on(area, 'mouseup', refreshCopySelection);

  let closed = false;
  const closePanel = (): void => {
    if (closed) {
      return;
    }
    closed = true;
    const current = area.value;
    if (current !== text) {
      actions.edited(current);
    }
    actions.close();
  };

  const panel = el(
    'div',
    { class: 'ev-toast-panel', role: 'group', 'aria-label': 'Transcript text' },
    el('label', { class: 'ev-label', for: 'ev-toast-text' }, 'Transcript text'),
    area,
    el(
      'div',
      { class: 'ev-toast-buttons' },
      copySelectionButton,
      button('Copy all', () => actions.copyAll(area.value), 'primary'),
      button('Discard', () => actions.discard(), 'danger'),
      button('Close', closePanel, 'plain'),
    ),
  );
  root.appendChild(panel);

  // CHOICE: Esc closes the panel from anywhere in the toast window, as 5.1a says.
  on(root, 'keydown', (e) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      closePanel();
    }
  });
}
