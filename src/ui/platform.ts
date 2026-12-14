// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/platform.ts
// Tells the rest of the window which system it runs on and the local time offset.

/** The three systems Echo Voice runs on. */
export type System = 'macos' | 'windows' | 'linux';

/** The system the window runs on, read from the browser's user agent. */
export function currentSystem(): System {
  const agent = navigator.userAgent;
  if (agent.includes('Mac')) return 'macos';
  if (agent.includes('Windows')) return 'windows';
  return 'linux';
}

/** Minutes to add to UTC to get local time (positive east of Greenwich). */
export function tzOffsetMinutes(): number {
  return -new Date().getTimezoneOffset();
}
