// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/types/models.rs
//! Shared types for the speech models: their catalogue entries, download progress, and the models view the window shows.
use serde::{Deserialize, Serialize};

/// The role a model plays. Only speech to text is left: the clean-up model was removed on 2026-12-14
/// (maintainer) and replaced by the tidy rules in `tidy/`. The enum stays so the catalogue keeps its `role` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ModelRole {
    Speech,
}

/// How a model takes the dictionary before it listens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HintKind {
    None,
    Prompt,
    Vocabulary,
}

/// One file that makes up a model, with where it comes from and what it should hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelFile {
    /// The file's name on disk.
    pub name: String,
    /// The address the file is downloaded from; its host must be in the allowed list.
    pub url: String,
    /// The file's size in bytes.
    pub bytes: u64,
    /// Lower-case hex; "CHECK" until it is filled in. A file with "CHECK" cannot be downloaded or imported.
    pub sha256: String,
}

/// One model in the catalogue, as the window and the engine see it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    /// The model's identifier, for example "whisper-large-v3-turbo".
    pub id: String,
    /// The name a person reads.
    pub name: String,
    /// What the model is for (speech to text).
    pub role: ModelRole,
    /// The country or organisation that made the model.
    pub made_in: String,
    /// In words: "809 million".
    pub parameters: String,
    /// The size of the download in bytes.
    pub download_bytes: u64,
    /// The space the installed model takes on disk, in bytes.
    pub disk_bytes: u64,
    /// The memory the model needs while it runs, in bytes.
    pub memory_bytes: u64,
    /// A short note on what the model is good for.
    pub good_for: String,
    /// A short note on how fast the model is.
    pub speed: String,
    /// Word error rate on Australian English, in per cent, where published.
    pub au_wer_percent: Option<f32>,
    /// The name of the model's licence.
    pub licence: String,
    /// "English", "Swedish" or "Norwegian".
    pub language: String,
    /// Choices for `Settings::model_language`, first is the default; empty when there is no choice.
    pub languages: Vec<String>,
    /// Whether the model can work on the audio while it is still being spoken.
    pub streams: bool,
    /// How the model takes the dictionary before it listens.
    pub hint: HintKind,
    /// True for a model still in preview.
    pub preview: bool,
    /// True for the model inside the installer.
    pub bundled: bool,
    /// True once memory and speed have been measured.
    pub measured: bool,
    /// The files that make up the model.
    pub files: Vec<ModelFile>,
}

/// How well a model fits this computer's memory: easy, close, or too big.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fit {
    Easy,
    Close,
    TooBig,
}

/// Where a model download has got to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DownloadState {
    Running,
    Paused,
    Verifying,
    Done,
    Failed,
}

/// The progress of one model download, sent to the window while it runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    /// The model being downloaded.
    pub model_id: String,
    /// Bytes downloaded so far.
    pub done_bytes: u64,
    /// Bytes in the whole download.
    pub total_bytes: u64,
    /// Where the download has got to.
    pub state: DownloadState,
    /// Empty, or one sentence (the reason for Failed).
    pub message: String,
}

/// One model as a card in the window: its catalogue entry and what the person can do with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelCard {
    /// The catalogue entry for the model.
    pub info: ModelInfo,
    /// True when the model is on this computer.
    pub installed: bool,
    /// True when the model is the one that listens now.
    pub in_use: bool,
    /// How well the model fits this computer.
    pub fit: Fit,
    /// Free disk space in bytes.
    pub free_bytes: u64,
    /// True when there is enough free disk space for the download.
    pub disk_ok: bool,
    /// False when the policy's models_allowed leaves it out.
    pub allowed: bool,
    /// True when the person may download this model.
    pub download_allowed: bool,
    /// The download in progress for this model, if any.
    pub progress: Option<DownloadProgress>,
}

/// A model looked at and not offered, shown folded under the cards.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftOut {
    /// The model's name.
    pub name: String,
    /// The country or organisation that made the model.
    pub made_in: String,
    /// One sentence on why the model is not offered.
    pub reason: String,
}

/// The whole models view: the cards, the models left out, and the memory of this computer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelsView {
    /// The model cards, in the order the window shows them.
    pub cards: Vec<ModelCard>,
    /// The models looked at and not offered.
    pub left_out: Vec<LeftOut>,
    /// The memory of this computer in bytes.
    pub total_memory_bytes: u64,
    /// A note on what the parameter counts mean.
    pub parameters_note: String,
}
