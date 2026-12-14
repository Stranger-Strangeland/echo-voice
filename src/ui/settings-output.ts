// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-output.ts
// Builds the Output part of Settings: auto-paste, paste method, clipboard, paste toast time and spelling.
import { el } from './dom';
import { currentSystem } from './platform';
import { section, selectRow, toggleRow } from './controls';
import { isLocked } from './lock';
import type { Effective, PasteMethod, Settings, Spelling } from '../types/settings';

const TOAST_SECONDS: readonly number[] = [5, 10, 20, 30, 60];

// CHOICE: the window has no model catalogue to import, so the models that are not English are named by id prefix.
// NOTE: keep these prefixes in step with the non-English ids in the Rust model list.
const NON_ENGLISH_PREFIXES: readonly string[] = ['kb-whisper', 'nordlyd'];

function isEnglishModel(modelId: string): boolean {
  return !NON_ENGLISH_PREFIXES.some((prefix) => modelId.startsWith(prefix));
}

function toastOptions(current: number): { value: string; label: string }[] {
  const options = TOAST_SECONDS.map((s) => ({ value: String(s), label: `${s} seconds` }));
  // CHOICE: a value outside the list (for example from a hand-edited file) is still shown, so it is not lost.
  if (current > 0 && !TOAST_SECONDS.includes(current)) {
    options.push({ value: String(current), label: `${current} seconds` });
    options.sort((a, b) => Number(a.value) - Number(b.value));
  }
  options.push({ value: '0', label: 'Stay until I choose' });
  return options;
}

/** Builds the Output section: auto-paste, paste method, clipboard restore, paste toast time and spelling. */
export function outputSection(
  effective: Effective,
  save: (settings: Settings) => Promise<void>,
): HTMLElement {
  // The latest settings this section has saved or been given; each change builds on it.
  let current: Settings = effective.settings;

  const change = (patch: Partial<Settings>): void => {
    current = { ...current, ...patch };
    void save(current);
  };

  const autoPaste = toggleRow(
    'Auto-paste',
    current.autoPaste,
    isLocked(effective, 'autoPaste'),
    (value) => change({ autoPaste: value }),
  );

  const method = selectRow(
    'Paste method',
    [
      { value: 'paste', label: 'Paste' },
      { value: 'type', label: 'Type it out' },
    ],
    current.pasteMethod,
    isLocked(effective, 'pasteMethod'),
    (value) => change({ pasteMethod: value as PasteMethod }),
  );
  // 2026-12-13 (maintainer): what the two paste methods do.
  const methodHelp = el('p', { class: 'ev-help' },
    'Paste puts the text on the clipboard and presses the paste keys (Command+V on a Mac, Ctrl+V '
    + 'elsewhere): fast, and the usual choice. Type it out presses a key for each letter, as if you '
    + 'typed it yourself: slower, and it leaves the clipboard alone. Use it for a field that refuses '
    + 'pasting, such as some sign-in boxes, remote desktops and terminals.');

  const restore = toggleRow(
    'Put the old clipboard back',
    current.restoreClipboard,
    isLocked(effective, 'restoreClipboard'),
    (value) => change({ restoreClipboard: value }),
  );

  // 2026-12-13 (maintainer's test on macOS 26): the core puts the old clipboard back only when the
  // system lets Echo Voice read the clipboard without asking. On macOS 26 a read raises an Allow or Deny
  // box unless the app is set to Always Allow in System Settings > Privacy & Security.
  const restoreNote = currentSystem() === 'macos'
    ? el('p', { class: 'ev-help', id: 'ev-restore-note' },
      'On macOS, Echo Voice can only put your old clipboard back if it is allowed to read the clipboard '
      + 'without asking: System Settings > Privacy & Security, paste from other apps, set Echo Voice to '
      + 'Always Allow. Otherwise the transcript stays on the clipboard.')
    : null;

  const toast = selectRow(
    'Hide the paste toast after',
    toastOptions(current.toastSeconds),
    String(current.toastSeconds),
    isLocked(effective, 'toastSeconds'),
    (value) => change({ toastSeconds: Number(value) }),
  );

  const spelling = selectRow(
    'Spelling',
    [
      { value: 'australian', label: 'Australian' },
      { value: 'british', label: 'British' },
      { value: 'as-model', label: 'As the model writes it' },
    ],
    current.spelling,
    isLocked(effective, 'spelling'),
    (value) => change({ spelling: value as Spelling }),
  );

  const children: Node[] = [autoPaste, method, methodHelp, restore];
  if (restoreNote !== null) children.push(restoreNote);
  children.push(toast, spelling);
  if (!isEnglishModel(current.modelId)) {
    children.push(
      el('p', { class: 'ev-help', id: 'ev-spelling-note' }, 'Spelling applies to English models only.'),
    );
  }
  return section('Output', ...children);
}
