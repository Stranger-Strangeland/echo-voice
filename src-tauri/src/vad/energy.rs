// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/vad/energy.rs
//! Energy-based voice activity detector with an adaptive noise floor.

use crate::audio::level::{dbfs, rms};
use crate::vad::detector::SpeechDetector;

const INITIAL_NOISE_FLOOR_DBFS: f32 = -50.0;
const SPEECH_MARGIN_DB: f32 = 12.0;
const NOISE_FLOOR_WEIGHT: f32 = 0.05;

/// Detects speech by comparing each frame's RMS level against an adaptive noise floor in dBFS.
#[derive(Debug, Clone)]
pub struct EnergyDetector {
    noise_floor_dbfs: f32,
}

impl EnergyDetector {
    /// Creates an energy detector with the noise floor starting at -50 dBFS.
    pub fn new() -> EnergyDetector {
        EnergyDetector {
            noise_floor_dbfs: INITIAL_NOISE_FLOOR_DBFS,
        }
    }

    /// Returns the current noise floor estimate in dBFS.
    pub fn noise_floor(&self) -> f32 {
        self.noise_floor_dbfs
    }
}

impl SpeechDetector for EnergyDetector {
    fn is_speech(&mut self, frame: &[f32]) -> bool {
        // CHOICE: treat an empty slice as non-speech without shifting the noise floor.
        if frame.is_empty() {
            return false;
        }

        let level_dbfs = dbfs(rms(frame));
        // CHOICE: ignore non-finite levels rather than poisoning the noise floor.
        if !level_dbfs.is_finite() {
            return false;
        }

        let speech = level_dbfs >= self.noise_floor_dbfs + SPEECH_MARGIN_DB;
        if !speech {
            self.noise_floor_dbfs = self.noise_floor_dbfs * (1.0 - NOISE_FLOOR_WEIGHT)
                + level_dbfs * NOISE_FLOOR_WEIGHT;
        }
        speech
    }
}
