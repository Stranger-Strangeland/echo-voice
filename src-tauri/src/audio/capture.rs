// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/audio/capture.rs
//! Captures mono audio samples from the selected microphone into a channel.

use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::SampleFormat;

use crate::audio::devices::find_input_device;
use crate::audio::resample::{to_f32_i16, to_f32_u16, to_mono};

/// Holds the active microphone stream until dropped, stopping capture.
pub struct Capture {
    _stream: cpal::Stream,
    sample_rate: u32,
    _channels: u16,
}

impl Capture {
    /// Returns the hardware sample rate of the active input stream in hertz.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

/// Opens the named microphone (or the system default) and sends mono f32 chunks to `sender`.
pub fn start_capture(
    name: Option<&str>,
    sender: std::sync::mpsc::Sender<Vec<f32>>,
) -> Result<Capture, String> {
    let device = find_input_device(name)?;
    // CHOICE: Plain sentence for format discovery failure, guiding the person to Settings.
    let supported = device.default_input_config().map_err(|_| {
        "Could not read the microphone's audio format. Choose another microphone in Settings."
            .to_string()
    })?;

    let format = supported.sample_format();
    let channels = supported.channels();
    // Checked against cpal 0.18.2 source: SampleRate is a plain u32.
    let sample_rate: u32 = supported.sample_rate();
    let config = supported.config();

    let on_err = move |_err| {};

    let stream = match format {
        SampleFormat::F32 => device.build_input_stream(
            config.clone(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let _ = sender.send(to_mono(data, channels));
            },
            on_err,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            config.clone(),
            move |data: &[i16], _: &cpal::InputCallbackInfo| {
                let samples = to_f32_i16(data);
                let _ = sender.send(to_mono(&samples, channels));
            },
            on_err,
            None,
        ),
        SampleFormat::U16 => device.build_input_stream(
            config.clone(),
            move |data: &[u16], _: &cpal::InputCallbackInfo| {
                let samples = to_f32_u16(data);
                let _ = sender.send(to_mono(&samples, channels));
            },
            on_err,
            None,
        ),
        _ => {
            // CHOICE: Plain sentence when a device uses a sample format other than f32, i16 or u16.
            return Err(
                "This microphone's audio format is not supported. Choose another microphone in Settings."
                    .to_string(),
            );
        }
    }
    // CHOICE: Plain sentence for stream creation failure, guiding the person to permissions or Settings.
    .map_err(|_| {
        "Could not open the microphone. Check permissions or choose another in Settings."
            .to_string()
    })?;

    // CHOICE: Plain sentence when starting the audio stream fails.
    stream.play().map_err(|_| {
        "Could not start the microphone. Check permissions or choose another in Settings."
            .to_string()
    })?;

    Ok(Capture {
        _stream: stream,
        sample_rate,
        _channels: channels,
    })
}
