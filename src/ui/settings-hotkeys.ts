// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-hotkeys.ts
// The Hotkeys section of Settings: the keys, the hold time and the Wayland note.

import './hotkeys.css';
import { el, on } from './dom';
import { button, sliderRow, section } from './controls';
import {
  captureKeyDown,
  captureKeyUp,
  displayShortcut,
  isChord,
  newCapture,
  sideNote,
  type CaptureState,
  type CaptureStep,
} from './key-text';
import { currentSystem, type System } from './platform';
import { accessibilityStatus, checkHotkeys, requestAccessibility } from '../api/settings';
import type { Effective, Settings, Hotkeys, HotkeyProblem } from '../types/settings';

type KeyField = 'toggle' | 'stop' | 'pasteLast' | 'typeOut';

/** The words for each key field, as the block and the defaults name them. */
const FIELD_LABELS: Record<KeyField, string> = {
  toggle: 'Start and stop',
  stop: 'Separate stop key',
  pasteLast: 'Paste last',
  typeOut: 'Type it out',
};

/** The one line under a key's row, for a key whose use is not plain from its name. */
const FIELD_HELP: Partial<Record<KeyField, string>> = {
  typeOut: 'Types the text out key by key instead of pasting. Use it for password fields and apps that block paste. '
    + 'It starts and stops listening like the start key, and a hold works the same way.',
};

const ACCESS_LINE = 'A shortcut made only of modifiers needs the Accessibility permission, and Echo Voice does not have it yet. '
  + 'Switch Echo Voice on in System Settings > Privacy & Security > Accessibility. It starts working as soon as you do.';

/**
 * The row now waiting for a shortcut. Only one row waits at a time, and one pair of window listeners serves it,
 * so a row that was drawn again never leaves an old listener behind that answers the next key press.
 */
interface Capture {
  state: CaptureState;
  system: System;
  button: HTMLButtonElement;
  idleLabel: string;
  problem: HTMLElement;
  finish: (shortcut: string) => void;
}

/** What one key row gives the code that applies a change: where to show the value and the reason. */
interface KeyRow {
  field: KeyField;
  /** The cell that holds the shortcut and its note; once the section is drawn again this is no longer on the page. */
  value: HTMLElement;
  /** Shows a shortcut (or Off) and the note about which side it takes. */
  show: (shortcut: string | null | undefined) => void;
  /** The line under the row, for the reason a shortcut was refused. */
  problem: HTMLElement;
}

/** Shows or hides the reason under a row. */
function setProblem(problem: HTMLElement, message: string): void {
  problem.textContent = message;
  problem.hidden = message === '';
}

/**
 * The reason the core gave for a refused save. The settings page draws the section again from what the core holds
 * and puts the reason in a line under the whole section (settings-tab.ts). This takes it from there, so the reason
 * can be shown in the row that was refused. Gives '' when there is none (the save worked).
 */
function takeSectionReason(wrapper: HTMLElement | null): string {
  if (wrapper === null) return '';
  for (const child of Array.from(wrapper.children)) {
    if (child.classList.contains('ev-notice-problem') && child.getAttribute('role') === 'alert') {
      const reason = (child.textContent ?? '').trim();
      child.textContent = '';
      return reason;
    }
  }
  return '';
}

let active: Capture | null = null;
let listening = false;

/** Stops waiting for a shortcut and puts the button's label back. */
function cancelCapture(): void {
  if (active === null) return;
  active.button.textContent = active.idleLabel;
  active = null;
}

function applyStep(capture: Capture, step: CaptureStep): void {
  switch (step.kind) {
    case 'waiting':
      capture.button.textContent = step.held === '' ? 'Press a shortcut...' : `${step.held} ...`;
      return;
    case 'refused':
      // The row never took the capture's value, so it is already showing the saved shortcut.
      setProblem(capture.problem, step.reason);
      cancelCapture();
      return;
    case 'cancel':
      setProblem(capture.problem, '');
      cancelCapture();
      return;
    case 'done': {
      const finish = capture.finish;
      cancelCapture();
      finish(step.shortcut);
      return;
    }
    case 'ignore':
      return;
  }
}

function listen(): void {
  if (listening) return;
  listening = true;
  on(window, 'keydown', (e: KeyboardEvent) => {
    if (active === null) return;
    e.preventDefault();
    applyStep(active, captureKeyDown(active.state, e, active.system));
  });
  on(window, 'keyup', (e: KeyboardEvent) => {
    if (active === null) return;
    e.preventDefault();
    applyStep(active, captureKeyUp(active.state, e, active.system));
  });
  // A window that loses the keyboard mid-capture would never see the key come up.
  on(window, 'blur', () => cancelCapture());
}

/**
 * Builds the Hotkeys section: the start and stop key, the separate stop key
 * (off by default, with Clear), the paste last key, the type it out key, and the hold time slider.
 * Each key shows its shortcut and a Change button that records the next shortcut: a key with its
 * modifiers, or two or more modifiers held together and let go. It checks the shortcut with checkHotkeys,
 * shows a problem in a line under the key, or saves. A line on Wayland is shown on Linux.
 */
export function hotkeysSection(effective: Effective, save: (settings: Settings) => Promise<void>): HTMLElement {
  const system: System = currentSystem();
  let settings: Settings = effective.settings;
  const root = section('Hotkeys');
  // The section is drawn again after every save, so any capture from the last drawing is dropped here.
  cancelCapture();

  root.append(el('p', { class: 'ev-help' },
    'A tap starts and stops listening. Hold the key to talk only while it is held.'));
  root.append(el('p', { class: 'ev-help' },
    'To set a shortcut, press Change, then press a key with its modifiers (for example Control + Option + Space). '
    + 'On a Mac you can also hold two or more modifiers together and let go (for example Control + Shift). '
    + 'Modifiers on their own keep the side you pressed: left Control with left Shift does not answer to the right-hand keys. '
    + 'A shortcut with a key takes either side, because the system cannot tell them apart.'));

  // NOTE: the block shows the Wayland line when the core reports it through
  // the status attention, but this block may not import getStatus. It is shown
  // on Linux instead.
  // CHOICE: show the Wayland note on every Linux system.
  if (system === 'linux') {
    root.append(el('p', { class: 'ev-help' },
      'This desktop does not let apps set global keys. Bind the command echo-voice toggle in your desktop\'s keyboard settings.'));
  }

  // 2026-12-13 (maintainer): a shortcut of modifiers alone is watched with the Accessibility permission.
  const access = el('p', { class: 'ev-notice-problem', role: 'alert' }, ACCESS_LINE);
  const askAccess = button('Ask for the permission', () => {
    void requestAccessibility().then(() => refreshAccess());
  });
  const accessBox = el('div', { class: 'ev-row' }, access, askAccess);
  accessBox.hidden = true;
  root.append(accessBox);

  const hasChord = (): boolean => {
    const h = settings.hotkeys;
    return [h.toggle, h.stop, h.pasteLast, h.typeOut].some((k) => k !== null && k !== undefined && k !== '' && isChord(k));
  };
  const refreshAccess = (): void => {
    if (system !== 'macos' || !hasChord()) {
      accessBox.hidden = true;
      return;
    }
    accessibilityStatus().then((granted: boolean) => {
      accessBox.hidden = granted;
    }).catch(() => {
      accessBox.hidden = true;
    });
  };
  refreshAccess();

  const shown = (shortcut: string | null | undefined): string =>
    shortcut === null || shortcut === undefined || shortcut === '' ? 'Off' : displayShortcut(shortcut, system);

  /** Every row's reason line, so a successful change can clear them all. */
  const rows: KeyRow[] = [];
  const clearProblems = (): void => {
    for (const row of rows) setProblem(row.problem, '');
  };

  const applyKey = (row: KeyRow, shortcut: string | null): void => {
    const field = row.field;
    const hotkeys: Hotkeys = { ...settings.hotkeys };
    if (field === 'stop') {
      hotkeys.stop = shortcut;
    } else {
      hotkeys[field] = shortcut as string;
    }
    // The settings page keeps this section inside a wrapper; the core's reason for a refused save lands beside it.
    const wrapper = root.parentElement;
    setProblem(row.problem, '');
    // 2026-12-14 (maintainer): the row keeps showing the saved shortcut until the new one has passed the
    // check, so a refused shortcut is never shown as if it were set.
    checkHotkeys(hotkeys).then((problems: HotkeyProblem[]) => {
      const hit = problems.find((p) => p.field === field);
      if (hit) {
        setProblem(row.problem, hit.message);
        return undefined;
      }
      settings = { ...settings, hotkeys };
      row.show(shortcut);
      return save(settings).then(() => {
        if (row.value.isConnected) {
          // The save held and the page kept this row.
          clearProblems();
          refreshAccess();
          return;
        }
        // The section was drawn again from what the core holds. When the core refused, its reason is waiting
        // beside the section: show it in the new row for this key.
        const reason = takeSectionReason(wrapper);
        if (reason === '') return;
        const fresh = wrapper?.querySelector<HTMLElement>(`[data-hk-problem="${field}"]`) ?? null;
        if (fresh !== null) setProblem(fresh, reason);
      });
    }).catch((message: unknown) => {
      row.show(field === 'stop' ? settings.hotkeys.stop : settings.hotkeys[field]);
      setProblem(row.problem, message instanceof Error ? message.message : String(message));
    });
  };

  const addKeyRow = (field: KeyField): void => {
    const current = field === 'stop' ? settings.hotkeys.stop : settings.hotkeys[field];
    const shortcutText = el('span', { class: 'ev-hk-shortcut' });
    const noteText = el('span', { class: 'ev-hk-note' });
    const value = el('div', { class: 'ev-hk-value' }, shortcutText, noteText);
    const problem = el('p', { class: 'ev-notice ev-notice-problem ev-hk-message', role: 'alert', 'data-hk-problem': field });
    problem.hidden = true;
    const row: KeyRow = {
      field,
      value,
      problem,
      show: (shortcut) => {
        shortcutText.textContent = shown(shortcut);
        const present = shortcut !== null && shortcut !== undefined && shortcut !== '';
        noteText.textContent = present ? sideNote(shortcut, system) : '';
      },
    };
    row.show(current);
    rows.push(row);
    const change = button('Change', () => {
      listen();
      cancelCapture();
      setProblem(problem, '');
      change.textContent = 'Press a shortcut...';
      // Keep the keyboard off the button, so Space and Enter are the person's shortcut, not a press of Change.
      change.blur();
      active = {
        state: newCapture(),
        system,
        button: change,
        idleLabel: 'Change',
        problem,
        finish: (shortcut: string) => applyKey(row, shortcut),
      };
    });
    change.classList.add('ev-hk-change');
    const actions = el('div', { class: 'ev-hk-actions' });
    if (field === 'stop' && current !== null && current !== '') {
      actions.append(button('Clear', () => applyKey(row, null)));
    }
    actions.append(change);
    root.append(el('div', { class: 'ev-hk-row' },
      el('span', { class: 'ev-label ev-hk-label' }, FIELD_LABELS[field]), value, actions, problem));
    const help = FIELD_HELP[field];
    if (help !== undefined) root.append(el('p', { class: 'ev-help' }, help));
  };

  addKeyRow('toggle');
  addKeyRow('stop');
  addKeyRow('pasteLast');
  addKeyRow('typeOut');

  // 2026-12-13 (maintainer): the hold time named for what it does, push to talk.
  root.append(sliderRow('Hold to talk after', 200, 1000, 100, settings.hotkeys.holdMs,
    (v: number) => (v / 1000).toFixed(1) + ' s', false, (v: number) => {
      const hotkeys: Hotkeys = { ...settings.hotkeys, holdMs: v };
      settings = { ...settings, hotkeys };
      void save(settings);
    }));
  root.append(el('p', { class: 'ev-help' },
    'Tap the start key to start listening, and tap it again to stop. Hold it down longer than this '
    + 'and it becomes push to talk: listening stops when you let go. Listening starts as soon as you '
    + 'press the key either way, so nothing is lost.'));

  return root;
}
