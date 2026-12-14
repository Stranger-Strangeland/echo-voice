// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/api/transcripts.ts
// Thin wrappers that call the Rust core's transcript commands from the window.

import { invoke } from '@tauri-apps/api/core';
import type { Transcript, TranscriptMeta } from '../types/transcript';
import type { Status } from '../types/status';
import type { LearnedNote } from '../types/dictionary';

/** Asks the core for the current status: phase, model, retention and held count. */
export function getStatus(): Promise<Status> {
  return invoke<Status>('get_status');
}

/** Lists the transcripts still held, newest first, filtered by a case-ignored search over the text. */
export function listTranscripts(query: string | null): Promise<TranscriptMeta[]> {
  return invoke<TranscriptMeta[]>('list_transcripts', { query });
}

/** Reads one transcript in full, with its text and tidied text when there is one. */
export function getTranscript(id: string): Promise<Transcript> {
  return invoke<Transcript>('get_transcript', { id });
}

/** Copies one transcript's text to the clipboard, the tidied text when tidy is true. */
export function copyTranscript(id: string, tidy: boolean): Promise<void> {
  return invoke<void>('copy_transcript', { id, tidy });
}

/** Copies any text to the clipboard. */
export function copyText(text: string): Promise<void> {
  return invoke<void>('copy_text', { text });
}

/** Deletes one transcript's files and its index line, keeping it in memory briefly for Undo. */
export function discardTranscript(id: string): Promise<void> {
  return invoke<void>('discard_transcript', { id });
}

/** Writes a discarded transcript back after a discard. */
export function undoDiscard(id: string): Promise<void> {
  return invoke<void>('undo_discard', { id });
}

/** Saves an edit to one transcript and returns the words learned from it. */
export function editTranscript(id: string, edited: string): Promise<LearnedNote[]> {
  return invoke<LearnedNote[]>('edit_transcript', { id, edited });
}

/** Starts listening when ready, stops when listening. */
export function toggleListening(): Promise<void> {
  return invoke<void>('toggle_listening');
}

/** Cancels the current recording and drops its audio and text. */
export function cancelListening(): Promise<void> {
  return invoke<void>('cancel_listening');
}

/** Pastes the latest transcript held at the cursor. */
export function pasteLast(): Promise<void> {
  return invoke<void>('paste_last');
}

/** Deletes every transcript held and returns how many were deleted. */
export function deleteAllTranscripts(): Promise<number> {
  return invoke<number>('delete_all_transcripts');
}
