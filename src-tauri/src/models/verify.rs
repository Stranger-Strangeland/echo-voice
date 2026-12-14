// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/models/verify.rs
//! Calculates and checks SHA-256 sums for model files.

use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Returns the SHA-256 sum of `bytes` as lower-case hexadecimal.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Reads a file in 1 MB pieces and returns its SHA-256 sum as lower-case hexadecimal.
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path)
        .map_err(|error| format!("The model file could not be opened: {error}."))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 1024 * 1024];

    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|error| format!("The model file could not be read: {error}."))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }

    let digest = hasher.finalize();
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Checks a model file against its expected SHA-256 sum.
pub fn verify_file(path: &Path, expected: &str) -> Result<(), String> {
    if expected == "CHECK" {
        return Err("This model's checksum is not known yet, so it cannot be checked.".to_string());
    }

    let actual = sha256_file(path)?;
    if actual == expected {
        Ok(())
    } else {
        Err("The download did not match its checksum and was deleted. Try again.".to_string())
    }
}
