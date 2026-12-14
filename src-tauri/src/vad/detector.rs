// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/vad/detector.rs
//! Voice activity detection trait and audio frame length at 16 kHz.

/// Number of 16 kHz mono samples in one 30 ms voice activity detection frame.
pub const FRAME_SAMPLES: usize = 480;

/// Detects whether an audio frame contains speech.
pub trait SpeechDetector: Send {
    /// Examines one frame of `FRAME_SAMPLES` samples at 16 kHz and returns true if it contains speech.
    fn is_speech(&mut self, frame: &[f32]) -> bool;
}
