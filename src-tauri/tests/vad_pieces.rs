// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/vad_pieces.rs
// Tests how speech is cut into pieces and how the energy detector tells speech from quiet.

use echo_voice_lib::vad::detector::{SpeechDetector, FRAME_SAMPLES};
use echo_voice_lib::vad::energy::EnergyDetector;
use echo_voice_lib::vad::pieces::PieceCutter;

// CHOICE: silence is an all-zero frame; the cutter reads only the speech flag.
const SILENCE: f32 = 0.0;
// CHOICE: a speech level of -20 dBFS, well above the energy threshold.
const SPEECH: f32 = 0.1;

/// A frame of `FRAME_SAMPLES` samples, all at one level.
fn frame(level: f32) -> Vec<f32> {
    vec![level; FRAME_SAMPLES]
}

#[test]
fn silence_only_gives_no_piece() {
    let mut cutter = PieceCutter::new();
    for _ in 0..100 {
        assert!(cutter.push(&frame(SILENCE), false).is_none());
    }
    assert!(cutter.flush().is_none());
    assert!(!cutter.heard_speech());
}

#[test]
fn pause_after_speech_cuts_one_piece_with_pre_roll() {
    let mut cutter = PieceCutter::new();
    // 10 frames of 480 samples are the 300 ms pre-roll (4,800 samples).
    for _ in 0..10 {
        assert!(cutter.push(&frame(SILENCE), false).is_none());
    }
    for _ in 0..30 {
        assert!(cutter.push(&frame(SPEECH), true).is_none());
    }
    let mut cut_at = Vec::new();
    for silent in 1..=20 {
        if let Some(piece) = cutter.push(&frame(SILENCE), false) {
            cut_at.push((silent, piece));
        }
    }
    assert_eq!(cut_at.len(), 1, "exactly one piece is expected");
    let (silent, piece) = &cut_at[0];
    // 600 ms of silence is 20 frames; the piece may end at the 19th or 20th.
    assert!(*silent == 19 || *silent == 20, "cut at silent frame {silent}");
    assert!(
        piece.len() >= 4_800 + 30 * 480 && piece.len() <= 4_800 + 50 * 480,
        "piece length {} is out of range",
        piece.len()
    );
}

#[test]
fn speech_under_400_ms_is_dropped() {
    let mut cutter = PieceCutter::new();
    // 10 speech frames are 300 ms, under 400 ms (14 frames), so no piece is kept.
    for _ in 0..10 {
        assert!(cutter.push(&frame(SPEECH), true).is_none());
    }
    for _ in 0..20 {
        assert!(cutter.push(&frame(SILENCE), false).is_none());
    }
}

#[test]
fn long_speech_is_cut_before_448000_samples() {
    let mut cutter = PieceCutter::new();
    let mut first_cut_at: Option<usize> = None;
    let mut pieces = Vec::new();
    for n in 1..=1000 {
        if let Some(piece) = cutter.push(&frame(SPEECH), true) {
            if first_cut_at.is_none() {
                first_cut_at = Some(n);
            }
            pieces.push(piece);
        }
    }
    assert!(!pieces.is_empty(), "a piece is expected while speech goes on");
    // 934 frames hold 448,320 samples, the first count at or above 448,000.
    assert!(first_cut_at.unwrap_or(usize::MAX) <= 934);
    for piece in &pieces {
        assert!(piece.len() <= 448_000 + 480, "piece length {}", piece.len());
    }
}

#[test]
fn flush_returns_held_speech() {
    let mut cutter = PieceCutter::new();
    for _ in 0..30 {
        assert!(cutter.push(&frame(SPEECH), true).is_none());
    }
    let piece = cutter.flush();
    assert!(piece.is_some());
    assert!(cutter.heard_speech());
}

#[test]
fn energy_noise_floor_starts_at_minus_50() {
    let detector = EnergyDetector::new();
    assert_eq!(detector.noise_floor(), -50.0);
}

#[test]
fn energy_detector_tells_speech_from_quiet() {
    let mut detector = EnergyDetector::new();
    // An amplitude of 0.001 is -60 dBFS: quiet.
    assert!(!detector.is_speech(&frame(0.001)));
    // An amplitude of 0.1 is -20 dBFS: speech, well over 12 dB above the floor.
    assert!(detector.is_speech(&frame(0.1)));
}

#[test]
fn noise_floor_rises_after_200_quiet_frames() {
    let mut detector = EnergyDetector::new();
    // An amplitude of 0.01 is -40 dBFS: quiet against the starting floor of -50.
    for _ in 0..200 {
        assert!(!detector.is_speech(&frame(0.01)));
    }
    assert!(
        detector.noise_floor() > -45.0,
        "noise floor is {}",
        detector.noise_floor()
    );
}
