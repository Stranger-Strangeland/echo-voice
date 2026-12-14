// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-learning.ts
// The Learning section of Settings: learning from corrections, watching the pasted field, and the times before learning.

import { el } from './dom';
import { toggleRow, sliderRow, section } from './controls';
import { isLocked } from './lock';
import type { Effective, Settings } from '../types/settings';

/** Builds the Learning section of Settings, with the locks the organisation policy sets. */
export function learningSection(effective: Effective, save: (settings: Settings) => Promise<void>): HTMLElement {
  // The latest settings this section has saved or been given; each change builds on it, so the page is not redrawn after a save.
  let settings: Settings = effective.settings;
  const learningLocked = isLocked(effective, 'learningOn');
  const watchLocked = isLocked(effective, 'watchOtherApps');

  const change = (patch: Partial<Settings>): void => {
    settings = { ...settings, ...patch };
    void save(settings);
  };
  const setLearning = (value: boolean): void => change({ learningOn: value });
  const setWatch = (value: boolean): void => change({ watchOtherApps: value });
  const setLearnAfter = (value: number): void => change({ learnAfter: value });

  const learnRow = toggleRow('Learn from my corrections', settings.learningOn, learningLocked, setLearning);

  const watchRow = toggleRow(
    'Watch the field I pasted into for 60 seconds',
    settings.watchOtherApps,
    watchLocked,
    setWatch,
  );
  // The one-line reason for the watch window.
  watchRow.appendChild(el('p', { class: 'ev-help' }, 'Only the corrected words are kept.'));

  const timesRow = sliderRow(
    'Times before learning',
    2,
    5,
    1,
    settings.learnAfter,
    (value: number) => (value === 1 ? '1 time' : `${value} times`),
    false,
    setLearnAfter,
  );

  // 2026-12-13 (maintainer): say where the learning happens. Both kinds stay on this computer; the
  // one way the words can leave is MCP, which lets a connected app read transcripts and dictionary words.
  const privacy = el('p', { class: 'ev-help' },
    'Learning from your corrections, and watching the field your text was pasted into, both happen on '
    + 'this computer only. Nothing is sent over the network. The one exception is when MCP is switched '
    + 'on: an app connected through MCP can then read your transcripts and dictionary words.');

  return section('Learning', privacy, learnRow, watchRow, timesRow);
}
