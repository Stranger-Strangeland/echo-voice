// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-general.ts
// General settings for login, the Dock, the recording pill and macOS Accessibility.
import { el } from './dom';
import { button, section, selectRow, toggleRow } from './controls';
import { currentSystem } from './platform';
import { accessibilityStatus, requestAccessibility } from '../api/settings';
import type { Effective, Settings } from '../types/settings';

function errorText(error: unknown): string {
  return typeof error === 'string' ? error : String(error);
}

/** Builds the General settings section. */
export function generalSection(
  effective: Effective,
  save: (settings: Settings) => Promise<void>,
): HTMLElement {
  const problem = el('p', { class: 'ev-help', role: 'alert' });
  const report = (error: unknown): void => {
    problem.textContent = errorText(error);
  };
  const change = (settings: Settings): void => {
    problem.textContent = '';
    void save(settings).catch(report);
  };
  const children: Node[] = [
    toggleRow('Start at login', effective.settings.startAtLogin, false, (value) => {
      change({ ...effective.settings, startAtLogin: value });
    }),
  ];
  const mac = currentSystem() === 'macos';
  if (mac) {
    children.push(toggleRow('Always show in the Dock', effective.settings.alwaysInDock, false, (value) => {
      change({ ...effective.settings, alwaysInDock: value });
    }));
  }
  children.push(selectRow(
    'Recording pill',
    [
      { value: 'bottom', label: 'Bottom' },
      { value: 'top', label: 'Top' },
      { value: 'off', label: 'Off' },
    ],
    effective.settings.pillPlace,
    false,
    (value) => {
      if (value === 'bottom' || value === 'top' || value === 'off') {
        change({ ...effective.settings, pillPlace: value });
      }
    },
  ));
  if (mac) {
    // CHOICE: Short permission states explain the effect of declining access.
    const state = el('p', { class: 'ev-help' }, 'Checking Accessibility permission...');
    const ask = button('Ask for it', () => {
      ask.disabled = true;
      problem.textContent = '';
      void requestAccessibility().then((granted) => {
        state.textContent = granted
          ? 'Accessibility permission is on.'
          : 'Accessibility permission is off. Transcripts will use the paste toast.';
        ask.disabled = granted;
      }).catch((error: unknown) => {
        ask.disabled = false;
        report(error);
      });
    });
    const update = (granted: boolean): void => {
      state.textContent = granted
        ? 'Accessibility permission is on.'
        : 'Accessibility permission is off. Transcripts will use the paste toast.';
      ask.disabled = granted;
    };
    children.push(section('Accessibility', state, ask));
    void accessibilityStatus().then(update).catch(report);
  }
  children.push(problem);
  return section('General', ...children);
}
