// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-mic.ts
// The Microphone section of Settings: the microphone to use and the longest recording.

import { el } from './dom';
import { selectRow, sliderRow, section } from './controls';
import { listMicrophones } from '../api/settings';
import type { Effective, Settings } from '../types/settings';
import type { MicInfo } from '../types/status';

/** Formats the longest recording slider's value as minutes. */
function minutesLabel(value: number): string {
  return value === 1 ? '1 minute' : `${value} minutes`;
}

/** Builds the note shown when the organisation has locked a setting. */
function lockNote(): HTMLElement {
  // CHOICE: lock.ts is not in this block's import list, so the note is built here.
  return el('span', { class: 'ev-lock' }, '\uD83D\uDD12', 'Set by your organisation');
}

/** True when the organisation locks the named setting. */
function isLocked(effective: Effective, name: string): boolean {
  return effective.locked.includes(name);
}

/**
 * The Microphone section: a select of "System default" and each microphone, filled
 * when the list arrives, and the longest recording slider, 1 to 60 minutes.
 */
export function microphoneSection(effective: Effective, save: (settings: Settings) => Promise<void>): HTMLElement {
  const settings = effective.settings;
  const micLocked = isLocked(effective, 'microphone');
  const limitLocked = isLocked(effective, 'maxRecordingMinutes');

  const micRow = selectRow(
    'Microphone',
    [{ value: '', label: 'System default' }],
    settings.microphone ?? '',
    micLocked,
    (value) => {
      const next: Settings = { ...settings, microphone: value === '' ? null : value };
      void save(next);
    },
  );

  const limitRow = sliderRow(
    'Longest recording',
    1,
    60,
    1,
    settings.maxRecordingMinutes,
    minutesLabel,
    limitLocked,
    (value) => {
      const next: Settings = { ...settings, maxRecordingMinutes: value };
      void save(next);
    },
  );

  const box = section('Microphone', micRow, limitRow);

  // Fill the microphone list when it arrives.
  void listMicrophones().then((mics: MicInfo[]) => {
    const select = micRow.querySelector('select');
    if (select === null) {
      return;
    }
    // CHOICE: keep the current choice in the list when it is not offered now.
    const current = settings.microphone ?? '';
    const known = new Set<string>(['']);
    for (const mic of mics) {
      known.add(mic.name);
    }
    if (current !== '' && !known.has(current)) {
      select.appendChild(el('option', { value: current }, current));
    }
    for (const mic of mics) {
      const label = mic.isDefault ? `${mic.name} (system default)` : mic.name;
      select.appendChild(el('option', { value: mic.name }, label));
    }
    select.value = current;
  }).catch(() => {
    // Design note: the core may fail to list devices; the row keeps "System default".
  });

  if (micLocked) {
    micRow.appendChild(lockNote());
  }
  if (limitLocked) {
    limitRow.appendChild(lockNote());
  }

  return box;
}
