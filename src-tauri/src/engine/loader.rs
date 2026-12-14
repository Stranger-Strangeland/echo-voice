// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/engine/loader.rs
//! Loads the selected speech model from its installed file into a speech engine.

use crate::engine::engine::SpeechEngine;
use crate::engine::tcpp::load_tcpp;
use crate::models::install::{first_file_path, ModelPlaces};
use crate::types::models::ModelInfo;

/// A loaded speech engine together with the id of the model it runs.
pub struct LoadedEngine {
    /// The catalogue id of the loaded model.
    pub model_id: String,
    /// The speech engine ready to transcribe audio.
    pub engine: Box<dyn SpeechEngine>,
}

/// Loads a model's speech engine, or explains that the model is not installed.
pub fn load_engine(places: &ModelPlaces, info: &ModelInfo) -> Result<LoadedEngine, String> {
    let path = first_file_path(places, info).ok_or_else(|| {
        "This model is not installed. Download or import it in Settings > Model.".to_string()
    })?;
    let engine = load_tcpp(&path, info.streams)?;
    Ok(LoadedEngine {
        model_id: info.id.clone(),
        engine: Box::new(engine),
    })
}
