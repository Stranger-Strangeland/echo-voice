// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/tabs.ts
// The tab list of the main window: buttons with role tab, arrow keys to move between them.

import { el } from './dom';

/** The tab names in order, kept on the tab list element so arrow keys can move around. */
const TAB_NAMES = 'data-ev-tab-names';

/** Marks the named tab as selected and the rest as not, and returns the selected button. */
function markSelected(tabs: HTMLElement, name: string): HTMLButtonElement | null {
  const buttons = Array.from(tabs.querySelectorAll<HTMLButtonElement>('[role="tab"]'));
  let chosen: HTMLButtonElement | null = null;
  for (const b of buttons) {
    const isChosen = b.dataset.evTab === name;
    b.setAttribute('aria-selected', isChosen ? 'true' : 'false');
    b.tabIndex = isChosen ? 0 : -1;
    if (isChosen) {
      chosen = b;
    }
  }
  return chosen;
}

/** Selects the tab at the given place in the list and reports the pick. */
function pickAt(tabs: HTMLElement, at: number, onPick: (name: string) => void): void {
  const names = (tabs.getAttribute(TAB_NAMES) ?? '').split('\u0000').filter((n) => n.length > 0);
  if (names.length === 0) {
    return;
  }
  // CHOICE: wrap around at the ends, so an arrow always lands on a tab.
  const next = names[(at + names.length) % names.length];
  selectTab(tabs, next);
  onPick(next);
}

/**
 * Builds the tab list: one button per name, with role tab and aria-selected,
 * and arrow keys that move between the tabs.
 */
export function buildTabs(names: string[], onPick: (name: string) => void): HTMLElement {
  const tabs = el('div', { class: 'ev-tabs', role: 'tablist' });
  tabs.setAttribute(TAB_NAMES, names.join('\u0000'));
  for (const name of names) {
    const tab = el('button', {
      class: 'ev-tab',
      role: 'tab',
      type: 'button',
      'aria-selected': 'false',
      tabindex: '-1',
    }, name);
    tab.dataset.evTab = name;
    tab.addEventListener('click', () => {
      selectTab(tabs, name);
      onPick(name);
    });
    tab.addEventListener('keydown', (e: KeyboardEvent) => {
      if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
        e.preventDefault();
        pickAt(tabs, currentIndex(tabs) + 1, onPick);
      } else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
        e.preventDefault();
        pickAt(tabs, currentIndex(tabs) - 1, onPick);
      } else if (e.key === 'Home') {
        e.preventDefault();
        pickAt(tabs, 0, onPick);
      } else if (e.key === 'End') {
        e.preventDefault();
        pickAt(tabs, -1, onPick);
      }
    });
    tabs.appendChild(tab);
  }
  if (names.length > 0) {
    markSelected(tabs, names[0]);
  }
  return tabs;
}

/** The place in the list of the tab now selected, or 0 when none is. */
function currentIndex(tabs: HTMLElement): number {
  const names = (tabs.getAttribute(TAB_NAMES) ?? '').split('\u0000').filter((n) => n.length > 0);
  const current = tabs.querySelector<HTMLButtonElement>('[role="tab"][aria-selected="true"]');
  const at = current ? names.indexOf(current.dataset.evTab ?? '') : 0;
  return at < 0 ? 0 : at;
}

/** Selects the tab with the given name, or the first tab when the name is not there. */
export function selectTab(tabs: HTMLElement, name: string): void {
  const chosen = markSelected(tabs, name);
  if (chosen === null) {
    const first = tabs.querySelector<HTMLButtonElement>('[role="tab"]');
    if (first !== null) {
      first.setAttribute('aria-selected', 'true');
      first.tabIndex = 0;
    }
  } else {
    chosen.focus();
  }
}
