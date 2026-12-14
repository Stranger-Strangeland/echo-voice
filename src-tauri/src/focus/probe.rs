// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/focus/probe.rs
//! Chooses the focus probe for the system this program was built for.

use crate::focus::kind::{FocusProbe, UnknownProbe};

/// The probe for this system: the accessibility probe of the system's own file, or `UnknownProbe` on any other system.
pub fn system_probe() -> Box<dyn FocusProbe> {
    #[cfg(target_os = "macos")]
    {
        crate::focus::macos::new_probe()
    }
    #[cfg(target_os = "windows")]
    {
        crate::focus::windows::new_probe()
    }
    #[cfg(target_os = "linux")]
    {
        crate::focus::linux::new_probe()
    }
    // CHOICE: the fallback arm is written as a plain expression so that exactly
    // one arm is compiled on any target; the cfg attributes above pick the arm.
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Box::new(UnknownProbe)
    }
}
