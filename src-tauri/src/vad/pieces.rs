// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/vad/pieces.rs
//! Cuts 16 kHz audio frames into speech pieces for the engine, keeping a short pre-roll.

use crate::vad::detector::FRAME_SAMPLES;

// CHOICE: 300 ms of audio kept from before the first speech frame.
const PRE_ROLL_SAMPLES: usize = 4_800;
// 600 ms of non-speech after speech ends a piece.
const SILENCE_FRAMES: usize = 20;
// A piece never runs past 28 s of audio.
const MAX_PIECE_SAMPLES: usize = 448_000;
// 400 ms of speech, rounded up to whole 30 ms frames.
const MIN_SPEECH_FRAMES: usize = 14;

/// The pre-roll, the audio of the piece being built, and counts of speech and silence.
pub struct PieceCutter {
    pre_roll: Vec<f32>,
    piece: Vec<f32>,
    speech_frames: usize,
    silence_frames: usize,
    heard: bool,
}

impl PieceCutter {
    /// Starts a cutter with an empty pre-roll and no piece under way.
    pub fn new() -> PieceCutter {
        PieceCutter {
            pre_roll: Vec::new(),
            piece: Vec::new(),
            speech_frames: 0,
            silence_frames: 0,
            heard: false,
        }
    }

    /// Feeds one frame; returns a finished piece when 600 ms of silence or 28 s ends it.
    pub fn push(&mut self, frame: &[f32], speech: bool) -> Option<Vec<f32>> {
        if speech {
            self.heard = true;
        }
        if self.speech_frames == 0 {
            if speech {
                self.piece.append(&mut self.pre_roll);
                self.piece.extend_from_slice(frame);
                self.speech_frames = 1;
                self.silence_frames = 0;
            } else {
                self.pre_roll.extend_from_slice(frame);
                if self.pre_roll.len() > PRE_ROLL_SAMPLES {
                    let extra = self.pre_roll.len() - PRE_ROLL_SAMPLES;
                    self.pre_roll.drain(..extra);
                }
            }
            return None;
        }
        self.piece.extend_from_slice(frame);
        if speech {
            self.speech_frames += 1;
            self.silence_frames = 0;
        } else {
            self.silence_frames += 1;
        }
        if self.silence_frames >= SILENCE_FRAMES || self.piece.len() >= MAX_PIECE_SAMPLES {
            return self.take_piece();
        }
        None
    }

    /// Ends the recording: returns the piece held when it holds speech.
    pub fn flush(&mut self) -> Option<Vec<f32>> {
        if self.speech_frames == 0 {
            self.pre_roll.clear();
            return None;
        }
        self.take_piece()
    }

    /// True once any frame of the recording was speech.
    pub fn heard_speech(&self) -> bool {
        self.heard
    }

    fn take_piece(&mut self) -> Option<Vec<f32>> {
        let speech = self.speech_frames;
        let audio = std::mem::take(&mut self.piece);
        self.speech_frames = 0;
        self.silence_frames = 0;
        self.pre_roll.clear();
        if speech < MIN_SPEECH_FRAMES {
            return None;
        }
        Some(audio)
    }
}

impl Default for PieceCutter {
    fn default() -> Self {
        Self::new()
    }
}
