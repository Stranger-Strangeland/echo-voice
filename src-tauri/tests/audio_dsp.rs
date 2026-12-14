// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/audio_dsp.rs
// Tests the pure audio helpers: channel mixing, sample conversion, resampling and level metering.

use echo_voice_lib::audio::level::{dbfs, meter_level, rms};
use echo_voice_lib::audio::resample::{to_f32_i16, to_f32_u16, to_mono, Resampler};

/// Whether two values are within a tolerance of each other.
fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn to_mono_averages_channels_and_copies_one_channel() {
    // Stereo frames (1.0, 0.0) and (0.5, 0.5) give their means.
    assert_eq!(to_mono(&[1.0, 0.0, 0.5, 0.5], 2), vec![0.5, 0.5]);
    // One channel is a copy of the input.
    assert_eq!(to_mono(&[0.1, 0.2, -0.3], 1), vec![0.1, 0.2, -0.3]);
}

#[test]
fn sample_conversion_scales_i16_and_u16_to_unit_range() {
    // Divided by 32,768 for i16.
    assert_eq!(to_f32_i16(&[0, 16384, -32768]), vec![0.0, 0.5, -1.0]);
    // (value minus 32,768) divided by 32,768 for u16.
    assert_eq!(to_f32_u16(&[32768, 0]), vec![0.0, -1.0]);
}

#[test]
fn resampler_at_16k_returns_input_unchanged() {
    let input = [0.1_f32, -0.2, 0.3, 0.4];
    let mut resampler = Resampler::new(16_000);
    assert_eq!(resampler.process(&input), input.to_vec());
}

#[test]
fn resampler_from_48k_gives_a_third_of_the_samples() {
    // 4,800 samples at 48 kHz are 100 ms; at 16 kHz that is 1,600 samples.
    let mut resampler = Resampler::new(48_000);
    let out = resampler.process(&[0.0_f32; 4800]);
    assert!(
        out.len().abs_diff(1600) <= 1,
        "expected about 1,600 samples, got {}",
        out.len()
    );
}

#[test]
fn resampler_keeps_its_position_between_calls() {
    // Two calls of 2,400 should give the same count, within 1, as one call of 4,800.
    let mut split = Resampler::new(48_000);
    let first = split.process(&[0.0_f32; 2400]).len();
    let second = split.process(&[0.0_f32; 2400]).len();

    let mut whole = Resampler::new(48_000);
    let one = whole.process(&[0.0_f32; 4800]).len();

    assert!(
        (first + second).abs_diff(one) <= 1,
        "split gave {} and {}, whole gave {}",
        first,
        second,
        one
    );
}

#[test]
fn resampler_from_32k_follows_a_ramp() {
    // CHOICE: a ramp of 1,000 samples, checking the first 400 outputs.
    // At 32 kHz to 16 kHz each output sits at input position 2k, so its value is about 2k.
    let ramp: Vec<f32> = (0..1000).map(|i| i as f32).collect();
    let mut resampler = Resampler::new(32_000);
    let out = resampler.process(&ramp);
    assert!(out.len() >= 400, "expected at least 400 samples, got {}", out.len());
    for (k, value) in out.iter().take(400).enumerate() {
        let want = 2.0 * k as f32;
        assert!(
            close(*value, want, 0.01),
            "output {} was {}, expected about {}",
            k,
            value,
            want
        );
    }
}

#[test]
fn rms_of_nothing_is_zero_and_of_a_constant_is_that_constant() {
    assert_eq!(rms(&[]), 0.0);
    assert!(close(rms(&[0.5; 100]), 0.5, 1e-6));
}

#[test]
fn dbfs_maps_full_scale_to_zero_and_silence_to_minus_100() {
    assert!(close(dbfs(1.0), 0.0, 1e-6));
    assert!(close(dbfs(0.0), -100.0, 1e-6));
}

#[test]
fn meter_level_maps_full_scale_silence_and_minus_60_db() {
    // A full-scale square wave (1.0 and -1.0) has an RMS of 1.0, so the level is 1.0.
    let square: Vec<f32> = (0..100)
        .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 })
        .collect();
    assert!(close(meter_level(&square), 1.0, 1e-6));

    // Silence gives 0.0.
    assert!(close(meter_level(&[0.0; 100]), 0.0, 1e-6));

    // An RMS of 0.001 is -60 dB, the bottom of the scale, so 0.0 within 0.01.
    assert!(close(meter_level(&[0.001; 100]), 0.0, 0.01));
}
