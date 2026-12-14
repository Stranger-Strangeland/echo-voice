// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/home.ts
// The Home tab of the main window: the latest transcript, the search box, the history and the retention foot line.

import { el, clear, on } from './dom';
import { button, section } from './controls';
import { renderHistory } from './history';
import { footLine } from './retention-steps';
import { tzOffsetMinutes } from './platform';
import { copyText, copyTranscript, editTranscript, getTranscript, listTranscripts } from '../api/transcripts';
import { onTranscript } from '../api/events';
import type { Effective } from '../types/settings';
import type { Transcript, TranscriptMeta } from '../types/transcript';

/** The previous `ev-transcript` listener, dropped when the tab is drawn again. */
let offTranscript: (() => void) | null = null;

/** The pending search timer, cleared when the tab is drawn again. */
let searchTimer: number | undefined;

/**
 * Draws the Home tab: the latest transcript in an editable box with Copy and Save edit,
 * a search box over the history, and the retention foot line with its Change link.
 */
export async function renderHome(root: HTMLElement, effective: Effective): Promise<void> {
  clear(root);
  window.clearTimeout(searchTimer);
  if (offTranscript) offTranscript();
  offTranscript = null;

  const offsetMinutes = tzOffsetMinutes();
  let metas: TranscriptMeta[] = [];
  let latest: Transcript | null = null;
  let showingOriginal = false;

  const editor = el('textarea', {
    class: 'ev-textarea',
    rows: '8',
    'aria-label': 'Latest transcript',
  });
  const linkRow = el('div', { class: 'ev-row' });
  const line = el('p', { class: 'ev-help' });
  const search = el('input', {
    class: 'ev-input',
    type: 'search',
    placeholder: 'Search transcripts',
    'aria-label': 'Search transcripts',
  });
  const list = el('div', { class: 'ev-history' });

  function shownText(): string {
    if (!latest) return '';
    return showingOriginal ? latest.text : (latest.tidyText ?? latest.text);
  }

  function renderEditor(): void {
    clear(linkRow);
    line.textContent = '';
    if (!latest) {
      editor.value = '';
      editor.disabled = true;
      linkRow.append(el('span', { class: 'ev-help' }, 'No transcript yet. Press the hotkey and speak.'));
      return;
    }
    editor.disabled = false;
    editor.value = shownText();
    linkRow.append(
      button('Copy', () => { void copyShown(); }),
      button('Save edit', () => { void saveEdit(); }, 'primary'),
    );
    if (latest.tidyText !== null) {
      linkRow.append(button(
        showingOriginal ? 'Show the tidied text' : 'Show what I said',
        () => { showingOriginal = !showingOriginal; renderEditor(); },
        'plain',
      ));
    }
  }

  async function copyShown(): Promise<void> {
    try {
      await copyText(shownText());
      line.textContent = 'Copied.';
    } catch (e) {
      line.textContent = String(e);
    }
  }

  async function saveEdit(): Promise<void> {
    if (!latest) return;
    const edited = editor.value;
    if (edited === shownText()) {
      line.textContent = 'Nothing to save.';
      return;
    }
    try {
      // Learned words come back to the window as notices from the core.
      await editTranscript(latest.meta.id, edited);
      line.textContent = 'Saved.';
    } catch (e) {
      line.textContent = String(e);
    }
  }

  function renderList(): void {
    renderHistory(list, metas, Date.now(), offsetMinutes, onCopy, onOpen);
  }

  function onCopy(id: string): void {
    const meta = metas.find((m) => m.id === id);
    copyTranscript(id, meta ? meta.tidied : false).catch((e: unknown) => {
      line.textContent = String(e);
    });
  }

  async function onOpen(id: string): Promise<void> {
    try {
      latest = await getTranscript(id);
      showingOriginal = false;
      renderEditor();
    } catch (e) {
      line.textContent = String(e);
    }
  }

  async function runSearch(): Promise<void> {
    const query = search.value.trim();
    try {
      metas = await listTranscripts(query === '' ? null : query);
    } catch (e) {
      line.textContent = String(e);
    }
    renderList();
  }

  async function loadLatest(): Promise<void> {
    try {
      metas = await listTranscripts(null);
      const first = metas[0];
      latest = first ? await getTranscript(first.id) : null;
    } catch (e) {
      line.textContent = String(e);
      metas = [];
      latest = null;
    }
    showingOriginal = false;
    renderEditor();
    renderList();
  }

  on(search, 'input', () => {
    window.clearTimeout(searchTimer);
    // CHOICE: 250 ms of quiet after typing stops before the search runs.
    searchTimer = window.setTimeout(() => { void runSearch(); }, 250);
  });

  const change = el('a', { href: '#', class: 'ev-link' }, 'Change');
  on(change, 'click', (e) => {
    e.preventDefault();
    // CHOICE: the Change link asks the shell (app.ts) to open Settings on Storage through this window event.
    window.dispatchEvent(new CustomEvent<string>('ev-open-settings', { detail: 'storage' }));
  });

  root.append(
    section('Latest transcript', el('div', {}, editor, linkRow, line)),
    section('History', search, list),
    el('p', { class: 'ev-foot' }, footLine(effective.settings.retentionMinutes), ' ', change),
  );

  renderEditor();
  renderList();
  await loadLatest();
  // CHOICE: a new transcript replaces the box even while it is being edited.
  offTranscript = await onTranscript(() => { void loadLatest(); });
}
