// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/types/settings.ts
// TypeScript mirrors of the shared settings and hotkey types.

/** How auto-paste inserts finished transcript text. */
export type PasteMethod = 'paste' | 'type';

/** Spelling preference applied to English transcripts. */
export type Spelling = 'australian' | 'british' | 'as-model';

/** Where the listening pill appears on screen. */
export type PillPlace = 'bottom' | 'top' | 'off';

/** Keyboard shortcuts and hold duration for recording and pasting. */
/**
 * Each shortcut is written like "Control+Alt+Space". Modifiers on their own (macOS only) may name a hand:
 * "LeftControl+LeftShift", "RightShift+RightSuper". A plain "Control" means either hand, so "Control+Shift" from an
 * older settings file still works. A shortcut with a key keeps no sides (the system cannot tell them apart).
 */
export interface Hotkeys { toggle: string; stop: string | null; pasteLast: string; typeOut: string; holdMs: number }

/** Saved settings for Echo Voice. */
export interface Settings {
  hotkeys: Hotkeys;
  microphone: string | null;
  maxRecordingMinutes: number;
  modelId: string;
  modelLanguage: string | null;
  /** Whether the tidy rules tidy the text after the speech model (replaces the clean-up model's cleanupOn, 2026-12-14). */
  tidyOn: boolean;
  autoPaste: boolean;
  pasteMethod: PasteMethod;
  restoreClipboard: boolean;
  toastSeconds: number;
  spelling: Spelling;
  learningOn: boolean;
  learningPaused: boolean;
  watchOtherApps: boolean;
  learnAfter: number;
  retentionMinutes: number;
  mcpOn: boolean;
  mcpHttpOn: boolean;
  mcpDictionaryAdd: boolean;
  /** Connected apps may add, change, move and remove tidy rules. Off to begin with. */
  mcpTidyEdit: boolean;
  startAtLogin: boolean;
  alwaysInDock: boolean;
  pillPlace: PillPlace;
  firstRunDone: boolean;
}

/** Settings in force after the organisation policy, with the names of locked fields. */
export interface Effective {
  settings: Settings;
  locked: string[];
  retentionChoices: number[];
  downloadAllowed: boolean;
  /** False when the organisation policy (cleanup_model: off) switches the tidy rules off. */
  tidyAllowed: boolean;
}

/** A hotkey that cannot be used, and why. */
export interface HotkeyProblem { field: 'toggle' | 'stop' | 'pasteLast' | 'typeOut'; message: string }
