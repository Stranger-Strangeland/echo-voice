// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/dictionary-tab.ts
// Renders the Dictionary tab of the main window: one box to add a word, the entry list, and import, export and the starter list.

import { el, clear, on } from './dom';
import { button, section, confirmAction } from './controls';
import { lockNote } from './lock';
import {
  listDictionary,
  addWord,
  updateWord,
  deleteWord,
  importDictionary,
  exportDictionary,
  addStarterList,
  resetDictionary,
} from '../api/dictionary';
import type { DictEntry } from '../types/dictionary';
import { IMPORT_ACCEPT, IMPORT_HELP, importFormatOf, importMessage } from './dictionary-import';

// CHOICE: the block does not state a sort order, so the list is sorted by word, case ignored, ties by id.
/** Sorts entries by word, case ignored, ties by id. */
function byWord(a: DictEntry, b: DictEntry): number {
  const x = a.word.toLowerCase();
  const y = b.word.toLowerCase();
  if (x !== y) return x < y ? -1 : 1;
  if (a.id !== b.id) return a.id < b.id ? -1 : 1;
  return 0;
}

/** One row of the list: the word, where it came from, uses, the heard-as opener, and Delete or the lock note. */
function entryRow(entry: DictEntry, reload: () => Promise<void>, say: (text: string) => void): HTMLElement {
  const locked = entry.source === 'organisation';
  const wordInput = el('input', { class: 'ev-input', type: 'text', value: entry.word, 'aria-label': 'Word' });
  const heardInputs = entry.heardAs.map((heard) =>
    el('input', { class: 'ev-input', type: 'text', value: heard, 'aria-label': 'Heard as' }),
  );
  const extraInput = el('input', {
    class: 'ev-input',
    type: 'text',
    placeholder: 'Add another heard-as text',
    'aria-label': 'Add another heard-as text',
  });
  if (locked) {
    wordInput.disabled = true;
    for (const input of heardInputs) input.disabled = true;
    extraInput.disabled = true;
  }
  const saveButton = button('Save', () => {
    void (async () => {
      const word = wordInput.value.trim();
      const heardAs = heardInputs.map((input) => input.value.trim()).filter((value) => value.length > 0);
      const extra = extraInput.value.trim();
      if (extra.length > 0) heardAs.push(extra);
      try {
        await updateWord(entry.id, word, heardAs);
        say('Saved.');
        await reload();
      } catch (err) {
        say(String(err));
      }
    })();
  });
  const openerChildren: (Node | string)[] = [
    el('summary', {}, entry.heardAs.length > 0 ? `Heard as: ${entry.heardAs.join(', ')}` : 'Heard as'),
    el(
      'p',
      { class: 'ev-help' },
      locked ? 'This word is set by your organisation.' : 'Edit the word or its heard-as texts, then Save.',
    ),
    wordInput,
    ...heardInputs,
    extraInput,
  ];
  if (!locked) openerChildren.push(saveButton);
  const opener = el('details', { class: 'ev-dict-open' }, ...openerChildren);
  const deleteButton = button('Delete', () => {
    void (async () => {
      // CHOICE: deleting asks first, as the other destructive actions in the window do.
      const ok = await confirmAction(`Delete "${entry.word}" from the dictionary?`, 'Delete');
      if (!ok) return;
      try {
        await deleteWord(entry.id);
        say('Deleted.');
        await reload();
      } catch (err) {
        say(String(err));
      }
    })();
  }, 'danger');
  const uses = entry.uses === 1 ? 'used once' : `used ${entry.uses} times`;
  return el(
    'div',
    { class: 'ev-dict-row' },
    el('strong', { class: 'ev-dict-word' }, entry.word),
    el('span', { class: 'ev-dict-end' }, locked ? lockNote() : deleteButton),
    el('span', { class: 'ev-help ev-dict-meta' }, `${entry.source}, ${uses}`),
    opener,
  );
}

/** Renders the Dictionary tab into root: the add box, the list, and the Import, Export and starter buttons. */
export async function renderDictionary(root: HTMLElement): Promise<void> {
  clear(root);
  const message = el('p', { class: 'ev-help' });
  const say = (text: string): void => {
    clear(message);
    message.append(text);
  };
  const listBox = el('div', {});
  const reload = async (): Promise<void> => {
    clear(listBox);
    let entries: DictEntry[] = [];
    try {
      entries = await listDictionary();
    } catch (err) {
      say(String(err));
    }
    entries.sort(byWord);
    if (entries.length === 0) {
      listBox.append(el('p', { class: 'ev-help' }, 'No words yet. Add one above.'));
      return;
    }
    for (const entry of entries) listBox.append(entryRow(entry, reload, say));
  };
  const wordBox = el('input', {
    class: 'ev-input',
    type: 'text',
    placeholder: 'Type a word',
    'aria-label': 'Word to add to the dictionary',
  });
  const addForm = el('form', {}, wordBox);
  on(addForm, 'submit', (e) => {
    e.preventDefault();
    void (async () => {
      const word = wordBox.value.trim();
      if (word.length === 0) return;
      try {
        await addWord(word, null);
        wordBox.value = '';
        say(`Added "${word}".`);
        await reload();
      } catch (err) {
        say(String(err));
      }
    })();
  });
  const fileInput = el('input', {
    type: 'file',
    accept: IMPORT_ACCEPT,
    hidden: '',
    'aria-label': 'Import a dictionary file (.txt, .md or .csv)',
  });
  on(fileInput, 'change', () => {
    const file = fileInput.files?.[0];
    if (!file) return;
    void (async () => {
      try {
        const text = await file.text();
        const result = await importDictionary(text, importFormatOf(file.name, file.type));
        say(importMessage(result.added, result.skipped));
        await reload();
      } catch (err) {
        say(String(err));
      }
      fileInput.value = '';
    })();
  });
  const importButton = button('Import', () => fileInput.click());
  const exportButton = button('Export', () => {
    void (async () => {
      try {
        const text = await exportDictionary();
        const blob = new Blob([text], { type: 'text/plain' });
        const url = URL.createObjectURL(blob);
        const link = el('a', { href: url, download: 'echo-voice-dictionary.txt' });
        document.body.append(link);
        link.click();
        link.remove();
        URL.revokeObjectURL(url);
        say('Exported echo-voice-dictionary.txt.');
      } catch (err) {
        say(String(err));
      }
    })();
  });
  const starterButton = button('Add the Australian starter list', () => {
    void (async () => {
      try {
        const count = await addStarterList();
        say(`Added ${count} words from the starter list.`);
        await reload();
      } catch (err) {
        say(String(err));
      }
    })();
  });
  const resetButton = button('Reset list', () => {
    void (async () => {
      const sure = await confirmAction(
        'Are you sure? This removes every word in your dictionary: your own, learned and starter words. '
        + 'Words set by your organisation stay. A copy of the list is kept beside it as dictionary.json.before-reset.',
        'Reset list',
      );
      if (!sure) return;
      try {
        const count = await resetDictionary();
        say(`Removed ${count} words. The list is empty.`);
        await reload();
      } catch (err) {
        say(String(err));
      }
    })();
  }, 'danger');
  // 2026-12-14 (maintainer): the list buttons sit at the top, together in one bank.
  root.append(
    el('div', { class: 'ev-button-bank', role: 'group', 'aria-label': 'Dictionary list' },
      importButton, exportButton, starterButton, resetButton, fileInput),
    el('p', { class: 'ev-help' }, IMPORT_HELP),
    message,
    section(
      'Add a word',
      addForm,
      el('p', { class: 'ev-help' }, 'Type a word and press Enter. Echo Voice writes it this way from now on.'),
    ),
    section('Words', listBox),
  );
  await reload();
}
