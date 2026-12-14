// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/models/cards.rs
//! Builds the model cards and complete model view from the catalogue, machine capacity and organisation policy.

use crate::models::catalogue::{catalogue, left_out, PARAMETERS_NOTE};
use crate::models::fit::{disk_ok, fit_for};
use crate::settings::effective::model_allowed;
use crate::types::models::{DownloadProgress, ModelCard, ModelsView};
use crate::types::policy::{Allow, Policy};

/// Builds one card for each catalogue model, retaining catalogue order and attaching any current download progress.
pub fn build_cards(
    installed: &[String],
    in_use: &str,
    total_memory_bytes: u64,
    free_bytes: u64,
    policy: &Policy,
    progress: &[DownloadProgress],
) -> Vec<ModelCard> {
    catalogue()
        .into_iter()
        .map(|info| {
            let allowed = model_allowed(policy, &info.id, installed);
            let download_allowed = policy.model_download != Some(Allow::Off);
            let current_progress = progress
                .iter()
                .find(|item| item.model_id == info.id)
                .cloned();
            ModelCard {
                installed: installed.iter().any(|id| id == &info.id),
                in_use: in_use == info.id,
                fit: fit_for(info.memory_bytes, total_memory_bytes),
                free_bytes,
                disk_ok: disk_ok(info.download_bytes, free_bytes),
                allowed,
                download_allowed,
                progress: current_progress,
                info,
            }
        })
        .collect()
}

/// Combines model cards with the excluded-model notes, machine memory and the shared parameters explanation.
pub fn models_view(cards: Vec<ModelCard>, total_memory_bytes: u64) -> ModelsView {
    ModelsView {
        cards,
        left_out: left_out(),
        total_memory_bytes,
        parameters_note: PARAMETERS_NOTE.to_string(),
    }
}
