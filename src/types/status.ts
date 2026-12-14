// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/types/status.ts
// TypeScript mirror of the shared status types the Rust core sends to the window.

import type { PolicyReport } from './policy';

/** How far a recording has got. */
export type Phase = 'ready' | 'listening' | 'working' | 'needs-attention';

/** The app's state at a moment, sent whenever it changes. */
export interface Status {
  phase: Phase;
  modelId: string;
  modelName: string;
  retentionMinutes: number;
  /** Transcripts still held. */
  held: number;
  /** One sentence when the phase is needs-attention. */
  attention: string | null;
  mcpOn: boolean;
  learningPaused: boolean;
}

/** Sent to the recording pill about ten times a second while listening. */
export interface PillUpdate {
  /** The last two lines of live text. */
  liveText: string;
  /** 0 to 1. */
  level: number;
  seconds: number;
  /** A one-line note: the time limit, falling behind. */
  note: string | null;
}

/** Why the paste toast appeared instead of a paste. */
export type ToastReason = 'no-field' | 'password' | 'auto-paste-off' | 'paste-refused' | 'no-permission';

/** The paste toast's contents. */
export interface ToastData {
  transcriptId: string;
  text: string;
  heading: string;
  reason: ToastReason;
  /** 0 means stay until the person chooses. */
  hideAfterSeconds: number;
}

/** What sort of notice a line in the notice area is. */
export type NoticeKind = 'info' | 'learned' | 'problem';

/** One line in the notice area. */
export interface Notice {
  kind: NoticeKind;
  text: string;
  /** The learned entry's id, for Undo. */
  undoId: string | null;
}

/** One microphone the system offers. */
export interface MicInfo {
  name: string;
  isDefault: boolean;
}

/** One model download, as recorded in network.jsonl. */
export interface NetworkUse {
  utc: string;
  host: string;
  modelId: string;
}

/** One licence in the About list. */
export interface LicenceLine {
  name: string;
  licence: string;
}

/** What the About page shows. */
export interface About {
  version: string;
  network: NetworkUse[];
  policy: PolicyReport;
  dataFolder: string;
  licences: LicenceLine[];
}
