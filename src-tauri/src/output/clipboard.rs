// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/output/clipboard.rs
//! Reading and writing the system clipboard, with private markers for a paste.

use arboard::Clipboard;

/// Reads the clipboard's text, or None when it holds no text or cannot be read.
pub fn read_clipboard_text() -> Option<String> {
    let mut clipboard = Clipboard::new().ok()?;
    clipboard.get_text().ok()
}

/// Whether the clipboard can be read without the system asking the person first.
///
/// 2026-12-13. macOS 26 asks before a program reads the general clipboard
/// unless the person has set the program to "Always Allow" (System Settings, Privacy &
/// Security). Only that setting counts as yes; Default, Ask and Always Deny count as no.
/// Other systems never ask, so the answer there is always yes.
pub fn may_read_clipboard() -> bool {
    #[cfg(target_os = "macos")]
    {
        // Checked in objc2-app-kit 0.3.2 (generated/NSPasteboard.rs): NSPasteboard::generalPasteboard()
        // and accessBehavior() -> NSPasteboardAccessBehavior { Default 0, Ask 1, AlwaysAllow 2, AlwaysDeny 3 }.
        use objc2_app_kit::{NSPasteboard, NSPasteboardAccessBehavior};
        let board = NSPasteboard::generalPasteboard();
        board.accessBehavior() == NSPasteboardAccessBehavior::AlwaysAllow
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

/// Writes the transcript with this system's history markers, so password managers and
/// clipboard history do not keep it.
pub fn write_private_text(text: &str) -> Result<(), String> {
    let fail = |_| "The clipboard could not be used. Try again.".to_string();
    let mut clipboard = Clipboard::new().map_err(fail)?;
    // Checked in arboard 3.7.0 source: SetExtApple::exclude_from_history (platform/osx.rs),
    // SetExtWindows::{exclude_from_monitoring, exclude_from_cloud, exclude_from_history}
    // (platform/windows.rs) and SetExtLinux::exclude_from_history (platform/linux/mod.rs), all
    // re-exported at the crate root under their own cfg. Only the macOS branch compiles here;
    // the Windows and Linux branches were checked by reading the source.
    #[cfg(target_os = "windows")]
    {
        use arboard::SetExtWindows;
        clipboard
            .set()
            .exclude_from_history()
            .exclude_from_cloud()
            .exclude_from_monitoring()
            .text(text)
            .map_err(fail)?;
    }
    #[cfg(target_os = "macos")]
    {
        use arboard::SetExtApple;
        clipboard
            .set()
            .exclude_from_history()
            .text(text)
            .map_err(fail)?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use arboard::SetExtLinux;
        clipboard
            .set()
            .exclude_from_history()
            .text(text)
            .map_err(fail)?;
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", all(unix, not(target_os = "macos")))))]
    {
        clipboard.set_text(text).map_err(fail)?;
    }
    Ok(())
}

/// Writes plain text with no markers, used to put the old clipboard back after a paste.
pub fn write_plain_text(text: &str) -> Result<(), String> {
    let fail = |_| "The clipboard could not be used. Try again.".to_string();
    let mut clipboard = Clipboard::new().map_err(fail)?;
    clipboard.set_text(text).map_err(fail)?;
    Ok(())
}
