// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/lock.ts
// Shows the padlock note for settings the organisation has locked, and tells whether a setting is locked.
import { el } from './dom';
import type { Effective } from '../types/settings';

/** The padlock symbol with the words "Set by your organisation", shown beside a locked control. */
export function lockNote(): HTMLElement {
  const padlock = el('span', { 'aria-hidden': 'true' }, '🔒');
  // CHOICE: a space between the symbol and the words, so the eye and a screen reader both get a gap.
  return el('span', { class: 'ev-lock' }, padlock, ' ', 'Set by your organisation');
}

/** True when the organisation policy locks the setting with this window name, such as "autoPaste". */
export function isLocked(effective: Effective, name: string): boolean {
  return effective.locked.includes(name);
}
