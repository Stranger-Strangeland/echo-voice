// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/mcp_http_token.rs
// Tests MCP HTTP request checks and bearer token creation, comparison and storage.

use echo_voice_lib::mcp::http_check::{bearer_ok, check_post, origin_allowed, status_for_method};
use echo_voice_lib::mcp::token::{load_or_make_token, random_hex, tokens_match};
use std::path::PathBuf;

fn token() -> String {
    "ab".repeat(32)
}

fn temp_folder(test_name: &str) -> PathBuf {
    // CHOICE: The prefix makes Echo Voice test folders easy to recognise.
    let folder = std::env::temp_dir().join(format!(
        "echo-voice-{test_name}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn bearer_ok_accepts_only_the_expected_bearer_token() {
    let token = token();
    let wrong = format!("{}ac", "ab".repeat(31));
    assert!(bearer_ok(Some(&format!("Bearer {token}")), &token));
    assert!(!bearer_ok(Some(&format!("Bearer {wrong}")), &token));
    assert!(!bearer_ok(Some("bearer"), &token));
    assert!(!bearer_ok(None, &token));
}

#[test]
fn origin_allowed_accepts_only_local_origins() {
    assert!(origin_allowed(None));
    assert!(origin_allowed(Some("http://127.0.0.1:5173")));
    assert!(origin_allowed(Some("http://localhost")));
    assert!(!origin_allowed(Some("https://example.com")));
    assert!(!origin_allowed(Some("http://127.0.0.1.example.com")));
    assert!(!origin_allowed(Some("http://localhost.evil.com")));
}

#[test]
fn check_post_requires_authorisation_before_checking_origin() {
    let token = token();
    let authorisation = format!("Bearer {token}");
    assert_eq!(
        check_post(None, None, None, &token, &[], true),
        Err(401)
    );
    assert_eq!(
        check_post(
            Some(&authorisation),
            Some("https://example.com"),
            None,
            &token,
            &[],
            true,
        ),
        Err(403)
    );
}

#[test]
fn check_post_requires_a_session_for_non_initialize_requests() {
    let token = token();
    let authorisation = format!("Bearer {token}");
    let sessions = vec!["known-session".to_string()];
    assert_eq!(
        check_post(Some(&authorisation), None, None, &token, &sessions, false),
        Err(400)
    );
    assert_eq!(
        check_post(
            Some(&authorisation),
            None,
            Some("unknown-session"),
            &token,
            &sessions,
            false,
        ),
        Err(400)
    );
    assert_eq!(
        check_post(
            Some(&authorisation),
            None,
            Some("known-session"),
            &token,
            &sessions,
            false,
        ),
        Ok(())
    );
    assert_eq!(
        check_post(Some(&authorisation), None, None, &token, &sessions, true),
        Ok(())
    );
}

#[test]
fn status_for_method_allows_only_post_and_delete() {
    assert_eq!(status_for_method("GET"), Some(405));
    assert_eq!(status_for_method("PUT"), Some(405));
    assert_eq!(status_for_method("POST"), None);
    assert_eq!(status_for_method("DELETE"), None);
}

#[test]
fn tokens_match_compares_value_and_length() {
    let token = token();
    let different = format!("{}ac", "ab".repeat(31));
    assert!(tokens_match(&token, &token));
    assert!(!tokens_match(&token, &different));
    assert!(!tokens_match(&token, "ab"));
}

#[test]
fn random_hex_makes_lowercase_tokens_that_differ() {
    let first = random_hex(32).unwrap();
    let second = random_hex(32).unwrap();
    assert_eq!(first.len(), 64);
    assert!(first
        .chars()
        .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
    assert_ne!(first, second);
}

#[test]
fn load_or_make_token_reuses_valid_tokens_and_replaces_short_ones() {
    let folder = temp_folder("load_or_make_token_reuses_valid_tokens_and_replaces_short_ones");
    let path = folder.join("mcp.token");

    let first = load_or_make_token(&path).unwrap();
    assert_eq!(first.len(), 64);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), first);
    assert_eq!(load_or_make_token(&path).unwrap(), first);

    std::fs::write(&path, "short").unwrap();
    let replacement = load_or_make_token(&path).unwrap();
    assert_eq!(replacement.len(), 64);
    assert_ne!(replacement, "short");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), replacement);

    std::fs::remove_dir_all(&folder).unwrap();
}
