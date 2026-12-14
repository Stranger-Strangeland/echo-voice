// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/api/toast.ts
// Calls the core's toast commands so the toast window can read, copy, discard, hide and open the paste toast.

import { invoke } from '@tauri-apps/api/core';
import type { ToastData } from '../types/status';

/** Asks the core for the toast data now shown, or null when there is none. */
export function getToast(): Promise<ToastData | null> {
  return invoke('get_toast');
}

/** Copies the toast's transcript to the clipboard. */
export function toastCopy(id: string): Promise<void> {
  return invoke('toast_copy', { id });
}

/** Discards the toast's transcript; Undo can bring it back for a short time. */
export function toastDiscard(id: string): Promise<void> {
  return invoke('toast_discard', { id });
}

/** Hides the toast window. */
export function toastHide(): Promise<void> {
  return invoke('toast_hide');
}

/** Opens or closes the toast's Show panel; the core resizes the window to fit. */
export function toastPanel(open: boolean): Promise<void> {
  return invoke('toast_panel', { open });
}
