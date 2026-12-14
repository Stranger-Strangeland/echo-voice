// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/audio/level.rs
//! Audio signal level calculations in RMS, dBFS and a normalised meter scale.

/// Computes the root mean square amplitude of `samples`, returning `0.0` when empty.
pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f64 = samples
        .iter()
        .map(|&s| {
            let v = f64::from(s);
            v * v
        })
        .sum();
    (sum_sq / samples.len() as f64).sqrt() as f32
}

/// Converts an RMS amplitude to decibels relative to full scale, floored at `-100.0`.
pub fn dbfs(rms: f32) -> f32 {
    if !rms.is_finite() || rms <= 0.0 {
        return -100.0;
    }
    (20.0 * rms.log10()).max(-100.0)
}

/// Maps the RMS level of `samples` from `-60.0` dBFS (`0.0`) to `0.0` dBFS (`1.0`), clamped.
pub fn meter_level(samples: &[f32]) -> f32 {
    let db = dbfs(rms(samples));
    ((db + 60.0) / 60.0).clamp(0.0, 1.0)
}
