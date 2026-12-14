// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/audio/resample.rs
//! Audio sample format conversion, mono mixing and linear resampling to 16 kHz.

/// The sample rate in hertz expected by the speech models and pause detector.
pub const TARGET_RATE: u32 = 16_000;

/// Linear resampler that keeps its fractional read position between chunks.
#[derive(Debug, Clone)]
pub struct Resampler {
    from_rate: u32,
    pos: f64,
    // CHOICE: Keep the final sample of the previous chunk so boundary interpolation stays smooth.
    last_sample: Option<f32>,
}

impl Resampler {
    /// Creates a resampler that converts from `from_rate` Hz to `TARGET_RATE` Hz.
    pub fn new(from_rate: u32) -> Resampler {
        Resampler {
            from_rate,
            pos: 0.0,
            last_sample: None,
        }
    }

    /// Resamples a mono chunk of `f32` samples to `TARGET_RATE` Hz.
    pub fn process(&mut self, input: &[f32]) -> Vec<f32> {
        if self.from_rate == TARGET_RATE {
            return input.to_vec();
        }
        // CHOICE: Return an empty vector when the source rate is zero or the input is empty.
        if self.from_rate == 0 || input.is_empty() {
            return Vec::new();
        }

        let step = self.from_rate as f64 / TARGET_RATE as f64;
        let n = input.len();
        let approx_out = (((n as f64) / step).ceil() as usize).saturating_add(2);
        let mut out = Vec::with_capacity(approx_out);

        while self.pos < (n - 1) as f64 {
            let sample = if self.pos < 0.0 {
                let s0 = match self.last_sample {
                    Some(prev) => prev,
                    None => input[0],
                };
                let s1 = input[0];
                let frac = (self.pos + 1.0).clamp(0.0, 1.0) as f32;
                s0 + (s1 - s0) * frac
            } else {
                let idx = self.pos.floor() as usize;
                let s0 = input[idx];
                let s1 = match input.get(idx + 1) {
                    Some(&next) => next,
                    None => s0,
                };
                let frac = (self.pos - idx as f64).clamp(0.0, 1.0) as f32;
                s0 + (s1 - s0) * frac
            };
            out.push(sample);
            self.pos += step;
        }

        self.pos -= n as f64;
        self.last_sample = Some(input[n - 1]);
        out
    }
}

/// Mixes interleaved multi-channel `f32` audio into mono by averaging each frame.
pub fn to_mono(interleaved: &[f32], channels: u16) -> Vec<f32> {
    // CHOICE: Return an empty vector if the channel count is zero.
    if channels == 0 || interleaved.is_empty() {
        return Vec::new();
    }
    if channels == 1 {
        return interleaved.to_vec();
    }
    let ch = channels as usize;
    let divisor = ch as f32;
    interleaved
        .chunks_exact(ch)
        .map(|frame| frame.iter().sum::<f32>() / divisor)
        .collect()
}

/// Converts signed 16-bit PCM samples into `f32` values in `[-1.0, 1.0]`.
pub fn to_f32_i16(samples: &[i16]) -> Vec<f32> {
    samples.iter().map(|&s| s as f32 / 32_768.0).collect()
}

/// Converts unsigned 16-bit PCM samples into `f32` values in `[-1.0, 1.0]`.
pub fn to_f32_u16(samples: &[u16]) -> Vec<f32> {
    samples
        .iter()
        .map(|&s| (s as f32 - 32_768.0) / 32_768.0)
        .collect()
}
