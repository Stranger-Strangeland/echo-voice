// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-keep.ts
// What each Settings section owns, so a save changes only that section's fields and the page need not be redrawn.
// 2026-12-13 (maintainer's test on macOS 26: ticking a box redrew every section and jumped to the top).
import type { Effective, Settings } from '../types/settings';

/** The settings fields each section writes. A section's save changes these and nothing else. */
export const SECTION_FIELDS: Readonly<Record<string, readonly (keyof Settings)[]>> = {
  hotkeys: ['hotkeys'],
  microphone: ['microphone', 'maxRecordingMinutes'],
  // The model section changes the speech model through its own commands and writes no setting.
  model: [],
  // The Tidy tab's switch (2026-12-14). The rules themselves are saved through their own commands.
  tidy: ['tidyOn'],
  output: ['autoPaste', 'pasteMethod', 'restoreClipboard', 'toastSeconds', 'spelling'],
  learning: ['learningOn', 'watchOtherApps', 'learnAfter'],
  storage: ['retentionMinutes'],
  mcp: [],
  general: ['startAtLogin', 'alwaysInDock', 'pillPlace'],
  about: [],
};

/** Extra fields a section reads but never writes; a change in one of them redraws that section. */
const SECTION_READS: Readonly<Record<string, readonly (keyof Settings)[]>> = {
  output: ['modelId'],
};

/** Sections that look after their own redraw (they listen for settings events), so a settings change never redraws them. */
const SELF_MANAGED: ReadonlySet<string> = new Set(['model', 'about']);

/** A partial set of settings: the fields a section changed. */
export type Patch = Partial<Settings>;

/** The fields of `settings` that section `id` owns. */
export function pickOwned(id: string, settings: Settings): Patch {
  const fields = SECTION_FIELDS[id] ?? [];
  const out: Record<string, unknown> = {};
  for (const field of fields) {
    out[field] = settings[field];
  }
  return out as Patch;
}

/** The settings with every patch laid over them, oldest first. */
export function applyPatches(settings: Settings, patches: readonly Patch[]): Settings {
  let next = settings;
  for (const patch of patches) {
    next = { ...next, ...patch };
  }
  return next;
}

/**
 * A short text that changes exactly when section `id` would look different: what it owns, what it reads and the locks.
 * Two equal keys mean the section on the page is already right and must not be redrawn.
 */
export function sectionKey(id: string, effective: Effective): string {
  if (SELF_MANAGED.has(id)) return 'self';
  const fields = [...(SECTION_FIELDS[id] ?? []), ...(SECTION_READS[id] ?? [])];
  const values = fields.map((field) => effective.settings[field]);
  return JSON.stringify([values, effective.locked, effective.retentionChoices]);
}
