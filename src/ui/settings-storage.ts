// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-storage.ts
// The Storage section of Settings: how long transcripts are kept, the data folder, and deleting them.

import { el } from './dom';
import { button, selectRow, confirmAction, section } from './controls';
import { isLocked } from './lock';
import { retentionLabel } from './retention-steps';
import { retentionChangeCount, openDataFolder, getAbout } from '../api/settings';
import { deleteAllTranscripts } from '../api/transcripts';
import type { Effective, Settings } from '../types/settings';

/** The one line on SSDs and full-disk encryption. */
const SSD_LINE =
  'On a solid state drive a deleted file may stay readable to special tools until the drive reuses the space. Full-disk encryption (BitLocker, FileVault or LUKS) is the answer to that, and it is your organisation\'s to set.';

/** Builds the Storage section: retention, the data folder, and deleting transcripts. */
export function storageSection(effective: Effective, save: (settings: Settings) => Promise<void>): HTMLElement {
  const root = section('Storage');

  const locked = isLocked(effective, 'retentionMinutes');
  const choices = effective.retentionChoices;
  const current = effective.settings.retentionMinutes;

  const retentionRow = selectRow(
    'Keep transcripts for',
    choices.map((minutes) => ({ value: String(minutes), label: retentionLabel(minutes) })),
    String(current),
    locked,
    async (value) => {
      const minutes = Number(value);
      if (minutes >= current) {
        await saveWithRetention(minutes);
        return;
      }
      // CHOICE: the count is asked only when the person shortens the time.
      let count = 0;
      try {
        count = await retentionChangeCount(minutes);
      } catch (error) {
        showProblem(root, errorText(error));
        return;
      }
      if (count > 0) {
        const yes = await confirmAction(`This deletes ${count} transcripts now.`, 'Delete them');
        if (!yes) {
          setSelectValue(retentionRow, String(current));
          return;
        }
      }
      await saveWithRetention(minutes);
    },
  );
  root.appendChild(retentionRow);

  if (locked) {
    root.appendChild(el('p', { class: 'ev-help' }, 'Set by your organisation.'));
  }

  // The data folder: its path and an Open button.
  const folderLine = el('p', { class: 'ev-help' }, 'Looking for the data folder...');
  const folderRow = el(
    'div',
    { class: 'ev-row' },
    folderLine,
    button('Open', () => openDataFolder().catch((error) => showProblem(root, errorText(error))), 'plain'),
  );
  root.appendChild(folderRow);
  getAbout()
    .then((about) => {
      folderLine.textContent = about.dataFolder;
    })
    .catch(() => {
      // CHOICE: without the path the Open button still works, so the line just says so.
      folderLine.textContent = 'The data folder holds your transcripts, dictionary and settings.';
    });

  // Delete all transcripts now, with one confirmation.
  const deleteRow = el(
    'div',
    { class: 'ev-row' },
    button(
      'Delete all transcripts now',
      async () => {
        const yes = await confirmAction('This deletes every transcript now. This cannot be undone.', 'Delete all');
        if (!yes) return;
        try {
          const count = await deleteAllTranscripts();
          showProblem(root, count === 1 ? 'Deleted 1 transcript.' : `Deleted ${count} transcripts.`);
        } catch (error) {
          showProblem(root, errorText(error));
        }
      },
      'danger',
    ),
  );
  root.appendChild(deleteRow);

  root.appendChild(el('p', { class: 'ev-help' }, SSD_LINE));
  return root;

  async function saveWithRetention(minutes: number): Promise<void> {
    try {
      await save({ ...effective.settings, retentionMinutes: minutes });
    } catch (error) {
      showProblem(root, errorText(error));
    }
  }
}

/** Puts a select back to a value by finding its select element. */
function setSelectValue(row: HTMLElement, value: string): void {
  const select = row.querySelector('select');
  if (select instanceof HTMLSelectElement) select.value = value;
}

/** Shows one problem line under the section. */
function showProblem(root: HTMLElement, message: string): void {
  const old = root.querySelector('.ev-notice-problem');
  if (old !== null) old.remove();
  root.appendChild(el('p', { class: 'ev-notice-problem', role: 'alert' }, message));
}

/** Turns a thrown value into the sentence a person reads. */
function errorText(error: unknown): string {
  return typeof error === 'string' ? error : 'That did not work. Try again.';
}
