// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/models/sysinfo.rs
//! Reports the computer's total memory and the free space on the disk holding a path.

use std::path::Path;

use sysinfo::{Disks, System};

/// Returns the computer's total memory in bytes, or 0 when it is unknown.
pub fn total_memory_bytes() -> u64 {
    System::new_all().map_or(0, |system| system.total_memory())
}

/// Returns the available bytes on the disk holding `path`, or 0 when unknown.
pub fn free_disk_bytes(path: &Path) -> u64 {
    let Ok(disks) = Disks::new_with_refreshed_list() else {
        return 0;
    };
    disks
        .iter()
        .filter(|disk| path.starts_with(disk.mount_point()))
        .max_by_key(|disk| disk.mount_point().as_os_str().len())
        .map_or(0, |disk| disk.available_space())
}
