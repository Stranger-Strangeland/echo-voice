// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/audio/devices.rs
//! Lists audio input devices and selects the microphone to record from.

use cpal::traits::{DeviceTrait, HostTrait};

use crate::types::status::MicInfo;

// Checked against cpal 0.18.2 source: the name now comes from description().
fn device_name(device: &cpal::Device) -> Option<String> {
    device.description().ok().map(|d| d.name().to_string())
}

/// Lists every available input device sorted by name with the system default marked, or returns empty on error.
pub fn list_microphones() -> Vec<MicInfo> {
    let host = cpal::default_host();
    let default_name = host
        .default_input_device()
        .and_then(|device| device_name(&device));

    let Ok(devices) = host.input_devices() else {
        return Vec::new();
    };

    let mut microphones: Vec<MicInfo> = devices
        .filter_map(|device| device_name(&device))
        .map(|name| MicInfo {
            // CHOICE: match the default device by name since cpal::Device has no stable id.
            is_default: default_name.as_deref() == Some(name.as_str()),
            name,
        })
        .collect();

    // CHOICE: sort lexicographically by device name, with default first on ties.
    microphones.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| b.is_default.cmp(&a.is_default))
    });
    microphones
}

/// Returns the named input device, or falls back to the system default when none is named or it is missing.
pub fn find_input_device(name: Option<&str>) -> Result<cpal::Device, String> {
    let host = cpal::default_host();

    if let Some(wanted) = name {
        if let Ok(devices) = host.input_devices() {
            for device in devices {
                if device_name(&device).as_deref() == Some(wanted) {
                    return Ok(device);
                }
            }
        }
    }

    host.default_input_device()
        .ok_or_else(|| "No microphone found. Choose one in Settings.".to_string())
}
