// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/vad/silero.rs
//! Silero VAD speech detector using transcribe.cpp with energy-detector fallback.

use std::path::Path;

use transcribe_cpp::{Model, VadSession};

use crate::vad::detector::SpeechDetector;
use crate::vad::energy::EnergyDetector;

const SPEECH_THRESHOLD: f32 = 0.5;

/// Speech detector backed by the Silero VAD model and its session.
pub struct SileroDetector {
    _model: Model,
    // Checked against transcribe-cpp 0.6.0: VadSession is Send and holds its own reference to the model.
    session: VadSession,
    last_probability: f32,
}

/// Loads a Silero VAD model from `path` and opens a streaming VAD session.
pub fn load_silero(path: &Path) -> Result<SileroDetector, String> {
    let model = Model::load(path)
        .map_err(|err| format!("Could not load the Silero VAD model: {err}."))?;
    // Checked against transcribe-cpp 0.6.0: vad_session() gives Result<VadSession>; Error implements Display.
    let session = model
        .vad_session()
        .map_err(|err| format!("Could not open the Silero VAD session: {err}."))?;
    Ok(SileroDetector {
        _model: model,
        session,
        last_probability: 0.0,
    })
}

impl SpeechDetector for SileroDetector {
    fn is_speech(&mut self, frame: &[f32]) -> bool {
        if frame.is_empty() {
            return false;
        }
        // Checked against transcribe-cpp 0.6.0: stream_feed gives Result<VadResult>, whose `probs` holds
        // one probability for each frame it completed.
        match self.session.stream_feed(frame) {
            Ok(result) => {
                let probabilities = result.probs;
                // CHOICE: retain the latest probability when a frame completes no new VAD window,
                // preventing false-negative gaps between 480-sample frames and 512-sample windows.
                if let Some(&latest) = probabilities.last() {
                    self.last_probability = latest;
                }
                self.last_probability >= SPEECH_THRESHOLD
            }
            Err(_) => {
                self.last_probability = 0.0;
                false
            }
        }
    }
}

/// Returns a Silero detector when the bundled model loads, or the energy detector otherwise.
pub fn best_detector(resource_dir: Option<&Path>) -> Box<dyn SpeechDetector> {
    if let Some(dir) = resource_dir {
        // The file transcribe.cpp publishes (handy-computer/silero-vad-v6.2-gguf), checked 2026-12-12.
        let model_path = dir.join("models").join("silero-vad").join("silero-vad-v6.2-F32.gguf");
        if let Ok(detector) = load_silero(&model_path) {
            return Box::new(detector);
        }
    }
    Box::new(EnergyDetector::new())
}
