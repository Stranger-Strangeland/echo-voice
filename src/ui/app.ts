// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/app.ts
// The main window's start-up: it loads the settings, shows the first run or the four tabs, and keeps the page up to date with the core's events.

import { el, clear } from './dom';
import { button } from './controls';
import { buildTabs, selectTab } from './tabs';
import { noticeArea, showNotice } from './notices';
import { renderHome } from './home';
import { renderDictionary } from './dictionary-tab';
import { paintHeaderArt } from './header-art';
import { disposeTidy, renderTidy, updateTidySettings } from './tidy-tab';
import { renderSettings } from './settings-tab';
import { renderFirstRun } from './first-run';
import { getSettings } from '../api/settings';
import { toggleListening } from '../api/transcripts';
import { undoLearned } from '../api/dictionary';
import { onStatus, onNotice, onSettings } from '../api/events';
import type { Effective } from '../types/settings';
import type { Status } from '../types/status';

/** The words shown in the status line for each phase. */
const PHASE_WORDS: Record<string, string> = {
  ready: 'Ready',
  listening: 'Listening',
  working: 'Working',
};

// CHOICE: the tab names, in their set order. Tidy was added between Dictionary and Settings on 2026-12-14.
const TAB_NAMES = ['Home', 'Dictionary', 'Tidy', 'Settings'];

/** The previous `ev-open-settings` listener, dropped if the window is started again. */
let offOpenSettings: (() => void) | null = null;

/**
 * Starts the main window: the first run when it has not been done, otherwise the header, the notices and the four tabs.
 */
export async function startApp(root: HTMLElement): Promise<void> {
  const effective = await getSettings();
  if (!effective.settings.firstRunDone) {
    renderFirstRun(root, effective, () => {
      void startApp(root);
    });
    return;
  }

  clear(root);
  root.classList.add('ev-app');

  const notices = noticeArea();
  root.appendChild(notices);

  const statusLine = el('span', { class: 'ev-status-line' }, 'Ready');
  const startButton = button('Start', () => {
    void toggleListening();
  }, 'primary');
  // 2026-12-14 (maintainer): the ribbon (the Ember point in the middle) centred above the
  // wordmark and the tagline, then the status line and Start.
  const header = el('header', { class: 'ev-header' },
    el('div', { class: 'ev-brand' },
      headerArt(),
      el('span', { class: 'ev-wordmark' }, 'ECHO VOICE'),
      el('span', { class: 'ev-tagline' }, 'Keep your voice data nice and close.'),
    ),
    el('div', { class: 'ev-header-row' }, statusLine, startButton),
  );
  root.appendChild(header);

  const panel = el('div', { class: 'ev-panel' });
  const tabs = buildTabs(TAB_NAMES, (name) => {
    openTab = name;
    showTab(panel, name, current);
  });
  root.appendChild(tabs);
  root.appendChild(panel);

  let current: Effective = effective;
  let openTab = 'Home';

  void onStatus((status: Status) => {
    statusLine.textContent = statusLineText(status);
  });
  void onNotice((notice) => {
    showNotice(notices, notice, (id) => {
      void undoLearned(id);
    });
  });
  void onSettings((next: Effective) => {
    current = next;
    // The Tidy tab is not drawn again on a settings event: an open editor and the person's place stay as they are.
    if (openTab === 'Tidy') updateTidySettings(current);
    else showTab(panel, openTab, current);
  });

  // A link elsewhere in the window (Home's Change link) asks for Settings, opened at the named section.
  if (offOpenSettings) offOpenSettings();
  const openSettings = (e: Event): void => {
    const section = (e as CustomEvent<string>).detail;
    openTab = 'Settings';
    selectTab(tabs, 'Settings');
    clear(panel);
    disposeTidy();
    renderSettings(panel, current, typeof section === 'string' && section.length > 0 ? section : null);
  };
  window.addEventListener('ev-open-settings', openSettings);
  offOpenSettings = () => window.removeEventListener('ev-open-settings', openSettings);

  showTab(panel, openTab, current);
}

/** The sentence for the status line: the phase's word, or the attention sentence. */
function statusLineText(status: Status): string {
  if (status.phase === 'needs-attention' && status.attention !== null) {
    return status.attention;
  }
  return PHASE_WORDS[status.phase] ?? 'Ready';
}

/** Draws one tab's content into the panel. */
function showTab(panel: HTMLElement, name: string, effective: Effective): void {
  clear(panel);
  if (name !== 'Tidy') disposeTidy();
  if (name === 'Tidy') {
    renderTidy(panel, effective);
    return;
  }
  if (name === 'Dictionary') {
    void renderDictionary(panel);
    return;
  }
  if (name === 'Settings') {
    renderSettings(panel, effective, null);
    return;
  }
  void renderHome(panel, effective);
}

/** The header's ribbon, drawn at the screen's resolution and again if the window moves to another screen. */
function headerArt(): HTMLElement {
  const canvas = el('canvas', { class: 'ev-art', 'aria-hidden': 'true' }) as HTMLCanvasElement;
  const paint = (): void => paintHeaderArt(canvas);
  paint();
  const watch = (): void => {
    matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`).addEventListener('change', () => {
      paint();
      watch();
    }, { once: true });
  };
  watch();
  return canvas;
}
