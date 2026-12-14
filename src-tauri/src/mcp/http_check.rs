// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/http_check.rs
//! Checks each request to the MCP HTTP address before it is handled: the bearer token, the Origin header, the session id and the method.

use crate::mcp::token::tokens_match;

/// The Origin values Echo Voice accepts, before any port number.
const ALLOWED_ORIGINS: [&str; 2] = ["http://127.0.0.1", "http://localhost"];

/// True when the Origin header is absent, or is exactly `http://127.0.0.1` or `http://localhost`, optionally followed by `:` and a port number.
pub fn origin_allowed(origin: Option<&str>) -> bool {
    let Some(origin) = origin else {
        return true;
    };
    ALLOWED_ORIGINS.iter().any(|base| match origin.strip_prefix(base) {
        Some("") => true,
        Some(rest) => match rest.strip_prefix(':') {
            Some(port) => {
                // CHOICE: a port is one to five digits and must fit in a u16.
                port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok()
            }
            None => false,
        },
        None => false,
    })
}

/// True when the Authorization header is "Bearer " followed by the token, compared in constant time.
pub fn bearer_ok(authorization: Option<&str>, token: &str) -> bool {
    // CHOICE: an empty token never matches, so a missing or empty token file cannot open the address.
    if token.is_empty() {
        return false;
    }
    match authorization.and_then(|value| value.strip_prefix("Bearer ")) {
        Some(presented) => tokens_match(presented, token),
        None => false,
    }
}

/// Checks a POST in this order: the bearer token (401), the Origin (403), then the session id (400) for any message other than `initialize`.
pub fn check_post(
    authorization: Option<&str>,
    origin: Option<&str>,
    session_id: Option<&str>,
    token: &str,
    sessions: &[String],
    is_initialize: bool,
) -> Result<(), u16> {
    if !bearer_ok(authorization, token) {
        return Err(401);
    }
    if !origin_allowed(origin) {
        return Err(403);
    }
    if is_initialize {
        // CHOICE: `initialize` starts a session, so it needs no session id yet.
        return Ok(());
    }
    // CHOICE: a missing id and an id that is not a live session both give 400.
    match session_id {
        Some(id) if sessions.iter().any(|known| known.as_str() == id) => Ok(()),
        _ => Err(400),
    }
}

/// The status to answer with for an HTTP method before any other check: 405 for GET and any method other than POST and DELETE; None for POST and DELETE.
pub fn status_for_method(method: &str) -> Option<u16> {
    match method {
        "POST" | "DELETE" => None,
        _ => Some(405),
    }
}
