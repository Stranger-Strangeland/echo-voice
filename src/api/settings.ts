// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/api/settings.ts
// Calls the Rust core for the Settings tab: reading and saving settings, hotkey checks, microphones, retention, the About page and the first run.

import { invoke } from '@tauri-apps/api/core';
import type { Effective, HotkeyProblem, Hotkeys, Settings } from '../types/settings';
import type { About, MicInfo } from '../types/status';

/** Reads the settings in force after the organisation policy. */
export function getSettings(): Promise<Effective> {
  return invoke<Effective>('get_settings');
}

/** Saves the person's settings and returns the settings in force. */
export function saveSettings(settings: Settings): Promise<Effective> {
  return invoke<Effective>('save_settings', { settings });
}

/** Checks a set of hotkeys for clashes and keys the system refuses, without saving. */
export function checkHotkeys(hotkeys: Hotkeys): Promise<HotkeyProblem[]> {
  return invoke<HotkeyProblem[]>('check_hotkeys', { hotkeys });
}

/** Lists the microphone names this computer offers, system default first. */
export function listMicrophones(): Promise<MicInfo[]> {
  return invoke<MicInfo[]>('list_microphones');
}

/** Counts the transcripts a shorter retention time would delete now. */
export function retentionChangeCount(minutes: number): Promise<number> {
  return invoke<number>('retention_change_count', { minutes });
}

/** Reads the About page's facts: version, network use, policy and licences. */
export function getAbout(): Promise<About> {
  return invoke<About>('get_about');
}

/** Opens the app's data folder in the system's file manager. */
export function openDataFolder(): Promise<void> {
  return invoke<void>('open_data_folder');
}

/** Marks the first run as done. */
export function finishFirstRun(): Promise<void> {
  return invoke<void>('finish_first_run');
}

/** Pauses or resumes learning from corrections, as the tray menu does. */
export function setLearningPaused(paused: boolean): Promise<void> {
  return invoke<void>('set_learning_paused', { paused });
}

/** Says whether the Accessibility permission is granted (macOS; false elsewhere). */
export function accessibilityStatus(): Promise<boolean> {
  return invoke<boolean>('accessibility_status');
}

/** Opens the system's Accessibility permission page and reports the new state. */
export function requestAccessibility(): Promise<boolean> {
  return invoke<boolean>('request_accessibility');
}
