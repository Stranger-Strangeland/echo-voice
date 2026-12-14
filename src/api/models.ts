// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/api/models.ts
// Calls the Rust core's model commands for the window: the model list, downloads, imports, deletes and the model in use.

import { invoke } from '@tauri-apps/api/core';
import type { ModelsView } from '../types/models';
import type { Effective } from '../types/settings';

/** Asks the core for the model cards, the models left out and the memory note. */
export function getModels(): Promise<ModelsView> {
  return invoke('get_models');
}

/** Starts downloading the model with this id, on the person's click only. */
export function downloadModel(id: string): Promise<void> {
  return invoke('download_model', { id });
}

/** Pauses the running download of the model with this id. */
export function pauseDownload(id: string): Promise<void> {
  return invoke('pause_download', { id });
}

/** Opens a file picker and imports the chosen file for the model with this id. */
export function importModel(id: string): Promise<void> {
  return invoke('import_model', { id });
}

/** Deletes the model with this id from the data folder. */
export function deleteModel(id: string): Promise<void> {
  return invoke('delete_model', { id });
}

/** Makes the model with this id the one in use, with an optional language choice, and returns the settings in force. */
export function useModel(id: string, language: string | null): Promise<Effective> {
  return invoke('use_model', { id, language });
}
