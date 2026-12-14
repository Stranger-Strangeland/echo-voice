// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/token.rs
//! Makes, stores and checks the bearer token that guards the MCP socket and the HTTP address.
use std::path::Path;

use crate::util::atomic::{read_text, write_atomic};

/// Number of random bytes in a token; written as 64 hex characters.
const TOKEN_BYTES: usize = 32;

/// Fills `bytes` random bytes from the system's random source and returns them as lower-case hex.
pub fn random_hex(bytes: usize) -> Result<String, String> {
    let mut buffer = vec![0u8; bytes];
    // Checked against getrandom 0.4.4 src/lib.rs: `pub fn fill(dest: &mut [u8]) -> Result<(), Error>`.
    getrandom::fill(&mut buffer).map_err(|_| {
        "The system's random source is not available. Try again.".to_string()
    })?;
    let mut hex = String::with_capacity(bytes * 2);
    for byte in buffer {
        hex.push_str(&format!("{:02x}", byte));
    }
    Ok(hex)
}

/// Makes a new token of 32 random bytes (64 hex characters) and writes it to `path`, readable by this user only.
pub fn make_token(path: &Path) -> Result<String, String> {
    let token = random_hex(TOKEN_BYTES)?;
    // write_atomic writes the file through a temporary file and sets it to 0600 on Unix.
    write_atomic(path, token.as_bytes())?;
    Ok(token)
}

/// Returns the token in `path` when it is 64 hex characters, otherwise makes and stores a new one.
pub fn load_or_make_token(path: &Path) -> Result<String, String> {
    // CHOICE: a file that cannot be read, or that holds anything other than a token, is replaced by a new token.
    match read_text(path) {
        Ok(Some(text)) if is_token(text.trim()) => Ok(text.trim().to_string()),
        _ => make_token(path),
    }
}

/// Compares two tokens in constant time over the longer length; tokens of different lengths never match.
pub fn tokens_match(a: &str, b: &str) -> bool {
    let x = a.as_bytes();
    let y = b.as_bytes();
    let longer = x.len().max(y.len());
    let mut diff: u8 = u8::from(x.len() != y.len());
    for i in 0..longer {
        let p = x.get(i).copied().unwrap_or(0);
        let q = y.get(i).copied().unwrap_or(0);
        diff |= p ^ q;
    }
    diff == 0
}

/// True when the text is exactly 64 hex characters.
fn is_token(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}
