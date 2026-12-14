// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/api/events.ts
// Subscribes to the events the Rust core sends to the windows and hands their payloads on.

import { listen } from '@tauri-apps/api/event';
import type { Status, PillUpdate, ToastData, Notice } from '../types/status';
import type { TranscriptMeta } from '../types/transcript';
import type { DownloadProgress } from '../types/models';
import type { Effective } from '../types/settings';
import type { TidyRule } from '../types/tidy';

/** The names of the events the core sends. */
export const EVENTS = {
  status: 'ev-status',
  pill: 'ev-pill',
  toast: 'ev-toast',
  toastHide: 'ev-toast-hide',
  notice: 'ev-notice',
  transcript: 'ev-transcript',
  download: 'ev-download',
  settings: 'ev-settings',
  tidyRules: 'tidy-rules',
} as const;

/** Listens for `ev-status` and calls the handler with the Status. */
export function onStatus(handler: (status: Status) => void): Promise<() => void> {
  return listen<Status>(EVENTS.status, (event) => handler(event.payload));
}

/** Listens for `ev-pill` and calls the handler with the PillUpdate. */
export function onPill(handler: (update: PillUpdate) => void): Promise<() => void> {
  return listen<PillUpdate>(EVENTS.pill, (event) => handler(event.payload));
}

/** Listens for `ev-toast` and calls the handler with the ToastData. */
export function onToast(handler: (data: ToastData) => void): Promise<() => void> {
  return listen<ToastData>(EVENTS.toast, (event) => handler(event.payload));
}

/** Listens for `ev-toast-hide`, which carries no payload. */
export function onToastHide(handler: () => void): Promise<() => void> {
  return listen<null>(EVENTS.toastHide, () => handler());
}

/** Listens for `ev-notice` and calls the handler with the Notice. */
export function onNotice(handler: (notice: Notice) => void): Promise<() => void> {
  return listen<Notice>(EVENTS.notice, (event) => handler(event.payload));
}

/** Listens for `ev-transcript` and calls the handler with the TranscriptMeta. */
export function onTranscript(handler: (meta: TranscriptMeta) => void): Promise<() => void> {
  return listen<TranscriptMeta>(EVENTS.transcript, (event) => handler(event.payload));
}

/** Listens for `ev-download` and calls the handler with the DownloadProgress. */
export function onDownload(handler: (progress: DownloadProgress) => void): Promise<() => void> {
  return listen<DownloadProgress>(EVENTS.download, (event) => handler(event.payload));
}

/** Listens for `ev-settings` and calls the handler with the Effective settings. */
export function onSettings(handler: (effective: Effective) => void): Promise<() => void> {
  return listen<Effective>(EVENTS.settings, (event) => handler(event.payload));
}

/** Listens for `tidy-rules` and calls the handler with the whole list of rules, in the order they apply. */
export function onTidyRules(handler: (rules: TidyRule[]) => void): Promise<() => void> {
  return listen<TidyRule[]>(EVENTS.tidyRules, (event) => handler(event.payload));
}
