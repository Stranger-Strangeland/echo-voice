// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/types/transcript.ts
// Shared TypeScript types for transcripts and handover outcomes.

/** One finished transcript as listed in index.jsonl. */
export interface TranscriptMeta {
  id: string;
  createdUtc: string;
  createdMs: number;
  seconds: number;
  words: number;
  modelId: string;
  tidied: boolean;
  firstLine: string;
}

/** A transcript with its speech text and optional tidied text. */
export interface Transcript { meta: TranscriptMeta; text: string; tidyText: string | null }

/** How a finished transcript was handed over. */
export type Handover = 'pasted' | 'typed' | 'toast' | 'nothing';
