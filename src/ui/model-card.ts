// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/model-card.ts
// The model table of Settings > Model: one row for each speech model, opening to its plain-words details and buttons.

import { el } from './dom';
import { button, selectRow } from './controls';
import { formatBytes, fitWords, werWords } from './format';
import { isNumberKey, parameterShort } from './model-sort';
import type { ModelSort, ModelSortKey } from './model-sort';
import type { ModelCard } from '../types/models';

/** The things a card's buttons can ask the page to do. */
export interface CardActions {
  download: (id: string) => void;
  pause: (id: string) => void;
  importFile: (id: string) => void;
  remove: (id: string) => void;
  use: (id: string, language: string | null) => void;
}

/** What the page keeps between redraws, and what a table asks of it. */
export interface TableView {
  /** The sort the headings show, or null for a table whose headings do not sort. */
  sort: ModelSort | null;
  /** The ids of the rows that are open. The table adds and removes ids as rows open and close. */
  open: Set<string>;
  /** The language chosen on each card, kept while the page redraws. */
  languages: Map<string, string>;
  /** Called when a sortable heading is clicked. */
  onSort: (key: ModelSortKey) => void;
  /** An extra line for the foot of a row's details, or null. */
  note?: (card: ModelCard) => string | null;
}

/** The four columns of the table. */
const COLUMNS: { key: ModelSortKey; label: string; numeric: boolean }[] = [
  { key: 'name', label: 'Name', numeric: false },
  { key: 'download', label: 'Download size', numeric: true },
  { key: 'parameters', label: 'How big (parameters)', numeric: true },
  { key: 'memory', label: 'Memory while working', numeric: true },
];

/** One plain line of the card: a label and its text. */
function line(label: string, text: string): HTMLElement {
  return el('div', { class: 'mt-line' }, el('span', { class: 'ev-label' }, label), el('span', {}, text));
}

/** The words shown for a language choice code. */
function languageLabel(code: string): string {
  if (code === 'nb') return 'Bokmål';
  if (code === 'nn') return 'Nynorsk';
  if (code === 'nb-en') return 'Norwegian speech to English text';
  return code;
}

/** The fit line, in the class that colours it. */
function fitLine(card: ModelCard): HTMLElement {
  const cls = card.fit === 'easy' ? 'ev-fit-easy' : card.fit === 'close' ? 'ev-fit-close' : 'ev-fit-too-big';
  return el('div', { class: 'mt-line ' + cls }, el('span', { class: 'ev-label' }, 'Memory check'), el('span', {}, fitWords(card.fit)));
}

/** The disk line: free space, and the refusal when the download would not fit. */
function diskLine(card: ModelCard): HTMLElement {
  const row = el('div', { class: 'mt-line' }, el('span', { class: 'ev-label' }, 'Disk'), el('span', {}, 'Free space: ' + formatBytes(card.freeBytes)));
  if (!card.diskOk) {
    row.appendChild(el('span', { class: 'ev-help' }, 'Not enough free space: keep at least 2 GB free after the download.'));
  }
  return row;
}

/** The download progress bar with its percent text. */
function progressLine(card: ModelCard): HTMLElement {
  const progress = card.progress;
  if (!progress) return el('div', {});
  const percent = progress.totalBytes > 0 ? Math.floor((progress.doneBytes / progress.totalBytes) * 100) : 0;
  const bar = el('progress', { class: 'ev-progress', max: '100', value: String(percent) });
  let text = percent + '%';
  if (progress.state === 'verifying') text = 'Checking the file...';
  else if (progress.state === 'paused') text = percent + '%, paused';
  else if (progress.state === 'failed') text = progress.message;
  return el('div', { class: 'mt-line' }, bar, el('span', { class: 'ev-help' }, text));
}

/** The buttons the card's state allows. */
function buttonRow(card: ModelCard, actions: CardActions, language: string | null): HTMLElement {
  const row = el('div', { class: 'mt-actions' });
  const id = card.info.id;
  const state = card.progress ? card.progress.state : null;
  if (state === 'running') {
    row.appendChild(button('Pause', () => actions.pause(id)));
  } else if (state === 'paused') {
    row.appendChild(button('Resume', () => actions.download(id)));
  } else if (!card.installed) {
    if (card.downloadAllowed && card.diskOk) row.appendChild(button('Download', () => actions.download(id), 'primary'));
    row.appendChild(button('Import', () => actions.importFile(id)));
  } else {
    if (!card.inUse) row.appendChild(button('Use', () => actions.use(id, language), 'primary'));
    if (!card.info.bundled) row.appendChild(button('Delete', () => actions.remove(id), 'danger'));
  }
  return row;
}

/** The language select shown when the model offers a choice of language. */
function languageRow(card: ModelCard, current: string | null, onPick: (code: string) => void): HTMLElement {
  const options = card.info.languages.map((code) => ({ value: code, label: languageLabel(code) }));
  return selectRow('Language', options, current ?? card.info.languages[0], false, onPick);
}

/** The short state shown in the name cell, so downloads and the model in use show without opening the row. */
function statusText(card: ModelCard): string {
  const progress = card.progress;
  if (progress) {
    const percent = progress.totalBytes > 0 ? Math.floor((progress.doneBytes / progress.totalBytes) * 100) : 0;
    if (progress.state === 'running') return 'Downloading ' + percent + '%';
    if (progress.state === 'paused') return 'Download paused at ' + percent + '%';
    if (progress.state === 'verifying') return 'Checking the file';
    if (progress.state === 'failed') return 'Download failed';
  }
  if (!card.allowed) return 'Not allowed by your organisation';
  if (card.inUse) return 'In use';
  return card.installed ? 'Installed' : 'Not downloaded';
}

/** The size the memory column shows: "about" unless it was measured. */
function memoryText(card: ModelCard): string {
  return (card.info.measured ? '' : 'about ') + formatBytes(card.info.memoryBytes);
}

/**
 * The details under a row: the plain-words lines that the columns do not show,
 * the fit and disk checks, the language choice when there is one, and the buttons the model's state allows.
 */
function details(card: ModelCard, actions: CardActions, view: TableView): HTMLElement {
  const box = el('div', { class: 'mt-details' });
  const info = card.info;
  if (info.parameters && parameterShort(info.parameters) !== info.parameters.trim()) {
    box.appendChild(line('How big is the brain', info.parameters + ' parameters'));
  }
  box.appendChild(line('Made in', info.madeIn));
  box.appendChild(line('Good for', info.goodFor));
  box.appendChild(line('Speed', info.speed));
  if (info.language === 'English') {
    box.appendChild(line('Australian English', werWords(info.auWerPercent)));
  }
  box.appendChild(line('Licence', info.licence));

  box.appendChild(fitLine(card));
  box.appendChild(diskLine(card));

  const note = view.note ? view.note(card) : null;
  if (note) box.appendChild(el('p', { class: 'ev-help' }, note));

  if (!card.allowed) {
    box.appendChild(el('div', { class: 'ev-help' }, 'Your organisation does not allow this model.'));
    return box;
  }

  // CHOICE: the language the card starts with is the model's first choice; the page keeps the pick across redraws.
  const first = info.languages.length > 0 ? info.languages[0] : null;
  const chosen = view.languages.get(info.id);
  let language: string | null = chosen !== undefined && info.languages.includes(chosen) ? chosen : first;
  if (info.languages.length > 0) {
    box.appendChild(languageRow(card, language, (code) => {
      language = code;
      view.languages.set(info.id, code);
    }));
  }

  if (card.progress) box.appendChild(progressLine(card));
  box.appendChild(buttonRow(card, actions, language));
  return box;
}

/** The arrow a heading shows: up, down, or both when the column is not the sort. */
function arrowFor(sorted: boolean, ascending: boolean): string {
  if (!sorted) return '↕';
  return ascending ? '↑' : '↓';
}

/** The heading row. With a sort, each heading is a button; without one, plain text. */
function headRow(view: TableView): HTMLElement {
  const row = el('tr', {});
  for (const column of COLUMNS) {
    const sort = view.sort;
    const cls = column.numeric ? 'mt-num' : '';
    const th = el('th', { scope: 'col', class: cls });
    if (!sort) {
      th.append(column.label);
      row.appendChild(th);
      continue;
    }
    const active = sort.key === column.key;
    th.setAttribute('aria-sort', active ? (sort.ascending ? 'ascending' : 'descending') : 'none');
    const sorter = el('button', { type: 'button', class: 'mt-sort', 'data-key': column.key },
      el('span', {}, column.label),
      el('span', { class: 'mt-arrow', 'aria-hidden': 'true' }, arrowFor(active, sort.ascending)));
    sorter.setAttribute('title', isNumberKey(column.key)
      ? 'Sort by ' + column.label.toLowerCase() + '. Largest first, then smallest first.'
      : 'Sort by ' + column.label.toLowerCase() + '. A to Z, then Z to A.');
    sorter.addEventListener('click', () => view.onSort(column.key));
    th.appendChild(sorter);
    row.appendChild(th);
  }
  return row;
}

/** Opens or closes one row and its details, and records it in the page's list. */
function setOpen(view: TableView, id: string, row: HTMLElement, more: HTMLElement, detail: HTMLElement, open: boolean): void {
  if (open) view.open.add(id);
  else view.open.delete(id);
  row.classList.toggle('mt-open', open);
  more.setAttribute('aria-expanded', open ? 'true' : 'false');
  detail.hidden = !open;
}

/** The two table rows of one model: the row of figures and the details row under it. */
function modelRows(card: ModelCard, actions: CardActions, view: TableView): HTMLElement[] {
  const info = card.info;
  const detailId = 'mt-detail-' + info.id.replace(/[^A-Za-z0-9_-]/g, '-');

  const tags: string[] = [];
  if (info.bundled) tags.push('default, included');
  else if (info.preview) tags.push('preview');
  const nameCell = el('th', { scope: 'row', class: 'mt-name' });
  const title = el('div', { class: 'mt-title' }, el('strong', {}, info.name));
  if (tags.length > 0) title.append(' ', el('span', { class: 'mt-tag' }, '(' + tags.join(', ') + ')'));
  const more = el('button', { type: 'button', class: 'mt-more', 'aria-expanded': 'false', 'aria-controls': detailId }, 'Details');
  const status = el('span', { class: 'mt-status' + (card.inUse ? ' mt-status-use' : '') }, statusText(card));
  nameCell.append(title, el('div', { class: 'mt-sub' }, more, status));

  const row = el('tr', { class: 'mt-row' },
    nameCell,
    el('td', { class: 'mt-num' }, formatBytes(info.downloadBytes)),
    el('td', { class: 'mt-num' }, parameterShort(info.parameters ?? '')),
    el('td', { class: 'mt-num' }, memoryText(card)),
  );
  const detail = el('tr', { class: 'mt-detail', id: detailId },
    el('td', { colspan: String(COLUMNS.length) }, details(card, actions, view)));

  const toggle = (): void => setOpen(view, info.id, row, more, detail, !view.open.has(info.id));
  more.addEventListener('click', toggle);
  row.addEventListener('click', (event) => {
    const target = event.target;
    // A click on a button, link or control inside the row is that control's own, not the row's.
    if (target instanceof Element && target.closest('button, a, select, input, label')) return;
    toggle();
  });
  setOpen(view, info.id, row, more, detail, view.open.has(info.id));
  return [row, detail];
}

/**
 * Builds the model table: a heading row, then two rows for each card (its figures and its details).
 * The cards are drawn in the order given. The table scrolls sideways in a narrow window.
 */
export function modelTable(
  cards: readonly ModelCard[],
  actions: CardActions,
  view: TableView,
  caption: string,
): HTMLElement {
  const table = el('table', { class: 'mt-table' });
  table.appendChild(el('caption', { class: 'mt-caption' }, caption));
  table.appendChild(el('thead', {}, headRow(view)));
  const body = el('tbody', {});
  for (const card of cards) body.append(...modelRows(card, actions, view));
  table.appendChild(body);
  return el('div', { class: 'mt-wrap', role: 'region', 'aria-label': caption, tabindex: '0' }, table);
}
