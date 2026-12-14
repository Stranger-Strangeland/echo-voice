// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/types/models.ts
// The model catalogue types the window uses to list, download and choose the speech models.

/** What a model is used for: speech to text. (The clean-up model was removed on 2026-12-14; the tidy rules replace it.) */
export type ModelRole = 'speech';

/** How a model takes the dictionary before it listens. */
export type HintKind = 'none' | 'prompt' | 'vocabulary';

/** One file of a model: its name, download address, size in bytes and checksum. */
export interface ModelFile { name: string; url: string; bytes: number; sha256: string }

/** Everything the window knows about one model in the catalogue. */
export interface ModelInfo {
  id: string;
  name: string;
  role: ModelRole;
  madeIn: string;
  parameters: string;
  downloadBytes: number;
  diskBytes: number;
  memoryBytes: number;
  goodFor: string;
  speed: string;
  auWerPercent: number | null;
  licence: string;
  language: string;
  languages: string[];
  streams: boolean;
  hint: HintKind;
  preview: boolean;
  bundled: boolean;
  measured: boolean;
  files: ModelFile[];
}

/** How well a model fits the memory of this machine. */
export type Fit = 'easy' | 'close' | 'too-big';

/** Where a model download stands right now. */
export type DownloadState = 'running' | 'paused' | 'verifying' | 'done' | 'failed';

/** Progress of one model download, sent to the window while it runs. */
export interface DownloadProgress {
  modelId: string;
  doneBytes: number;
  totalBytes: number;
  state: DownloadState;
  message: string;
}

/** One model card in Settings, with the model's state on this machine. */
export interface ModelCard {
  info: ModelInfo;
  installed: boolean;
  inUse: boolean;
  fit: Fit;
  freeBytes: number;
  diskOk: boolean;
  allowed: boolean;
  downloadAllowed: boolean;
  progress: DownloadProgress | null;
}

/** A model looked at and not offered, shown folded under the cards. */
export interface LeftOut { name: string; madeIn: string; reason: string }

/** The whole model page: the cards, the models left out and the totals. */
export interface ModelsView {
  cards: ModelCard[];
  leftOut: LeftOut[];
  totalMemoryBytes: number;
  parametersNote: string;
}
