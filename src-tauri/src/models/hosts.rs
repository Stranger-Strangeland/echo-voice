// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/models/hosts.rs
//! Restricts model download addresses to the hosts permitted by Echo Voice.

/// The exact hosts from which model files may be downloaded.
pub const ALLOWED_HOSTS: [&str; 5] = [
    "huggingface.co",
    "cdn-lfs.huggingface.co",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];

/// Returns the lower-case host of an HTTPS address, without a port or user part.
pub fn host_of(url: &str) -> Option<String> {
    // CHOICE: Accept the URL scheme in any ASCII case, as URL schemes are case-insensitive.
    if url.len() < 8 || !url[..8].eq_ignore_ascii_case("https://") {
        return None;
    }
    let rest = &url[8..];
    let authority = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    let host_and_port = authority.rsplit('@').next().unwrap_or_default();
    if host_and_port.starts_with('[') {
        // CHOICE: Bracketed addresses are parsed only to remove their optional port.
        let end = host_and_port.find(']')?;
        return Some(host_and_port[1..end].to_ascii_lowercase());
    }
    let host = host_and_port.split(':').next().unwrap_or_default();
    if host.is_empty() {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

/// Reports whether a host is explicitly allowed or belongs to the hf.co download domain.
pub fn host_allowed(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    ALLOWED_HOSTS.contains(&host.as_str()) || host.ends_with(".hf.co")
}

/// Reports whether an address is HTTPS and its host is allowed for model downloads.
pub fn url_allowed(url: &str) -> bool {
    host_of(url).is_some_and(|host| host_allowed(&host))
}
