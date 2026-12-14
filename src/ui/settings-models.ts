// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-models.ts
// Builds the Model part of Settings: the speech model table, and the models left out.
import { el, clear } from './dom';
import { section, confirmAction } from './controls';
import './model-table.css';
import { modelTable } from './model-card';
import type { CardActions, TableView } from './model-card';
import { nextSort, sortCards } from './model-sort';
import type { ModelSort, ModelSortKey } from './model-sort';
import { getModels, downloadModel, pauseDownload, importModel, deleteModel, useModel } from '../api/models';
import { onDownload, onSettings } from '../api/events';
import type { ModelsView } from '../types/models';

function leftOutList(view: ModelsView): HTMLElement {
  const items = view.leftOut.map((item) =>
    el('li', {}, el('strong', {}, item.name), ` (${item.madeIn}): ${item.reason}`),
  );
  return el(
    'details',
    { class: 'ev-folded' },
    el('summary', {}, 'Looked at and not offered'),
    el('ul', {}, ...items),
  );
}

/** Builds the Model section: parameters note, speech model table (sortable), models left out. */
export function modelsSection(): HTMLElement {
  let view: ModelsView | null = null;
  // The sort, the open rows and the language picks stay here, so a reload on a download or settings event keeps them.
  let sort: ModelSort = { key: 'name', ascending: true };
  const open = new Set<string>();
  const languages = new Map<string, string>();
  let focusKey: ModelSortKey | null = null;
  let problem = '';
  let loading = false;
  let seen = false;
  const stops: (() => void)[] = [];
  const body = el('div', { class: 'ev-models' });
  const root = section('Model', body);

  // True while the section is on the page. After it has left the page, the listeners are dropped.
  function alive(): boolean {
    if (root.isConnected) {
      seen = true;
      return true;
    }
    if (seen) stops.splice(0).forEach((stop) => stop());
    return !seen;
  }

  function fail(error: unknown): void {
    // Errors from the core arrive as a sentence; show it as it is.
    problem = typeof error === 'string' ? error : 'Something went wrong. Try again.';
    draw();
  }

  async function reload(): Promise<void> {
    if (loading) return;
    loading = true;
    try {
      view = await getModels();
      problem = '';
    } catch (error) {
      problem = typeof error === 'string' ? error : 'The model list could not be read. Try again.';
    } finally {
      loading = false;
    }
    draw();
  }

  const actions: CardActions = {
    download: (id) => {
      downloadModel(id).then(reload, fail);
    },
    pause: (id) => {
      pauseDownload(id).then(reload, fail);
    },
    importFile: (id) => {
      importModel(id).then(reload, fail);
    },
    remove: (id) => {
      void confirmAction('This deletes the downloaded model files.', 'Delete').then((yes) => {
        if (yes) deleteModel(id).then(reload, fail);
      });
    },
    use: (id, language) => {
      useModel(id, language).then(reload, fail);
    },
  };

  function draw(): void {
    clear(body);
    if (problem) body.append(el('p', { class: 'ev-help', role: 'alert' }, problem));
    if (!view) {
      body.append(el('p', { class: 'ev-help' }, 'Loading the model list.'));
      return;
    }
    const data = view;
    const speech = data.cards.filter((c) => c.info.role === 'speech');
    const tableView: TableView = {
      sort,
      open,
      languages,
      onSort: (key: ModelSortKey) => {
        sort = nextSort(sort, key);
        focusKey = key;
        draw();
      },
    };
    body.append(
      el('p', { class: 'ev-help' }, data.parametersNote),
      el('p', { class: 'ev-help' }, 'Click a heading to sort. Click a row, or its Details button, for the rest.'),
      modelTable(sortCards(speech, sort.key, sort.ascending), actions, tableView, 'Speech models'),
      leftOutList(data),
    );
    // A click on a heading redraws the table; the heading keeps the keyboard focus.
    if (focusKey) {
      const again = body.querySelector<HTMLElement>(`.mt-sort[data-key="${focusKey}"]`);
      if (again) again.focus();
      focusKey = null;
    }
  }

  draw();
  void reload();

  // Refresh on download progress and on new settings.
  void onDownload(() => {
    if (alive()) void reload();
  }).then((stop) => stops.push(stop));
  void onSettings(() => {
    if (!alive()) return;
    void reload();
  }).then((stop) => stops.push(stop));

  return root;
}
