// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Host-specific filesystem rules.
//!
//! Platform backends live in per-OS folders and expose the same helpers so the
//! scanner and renderer stay OS-independent.

use std::fs;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as imp;

#[cfg(all(unix, not(target_os = "macos")))]
mod unix;
#[cfg(all(unix, not(target_os = "macos")))]
use unix as imp;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
use windows as imp;

#[cfg(not(any(unix, target_os = "windows")))]
mod fallback;
#[cfg(not(any(unix, target_os = "windows")))]
use fallback as imp;

/// Whether an entry is hidden according to the host platform conventions.
pub(crate) fn is_hidden(name: &str, entry: &fs::DirEntry) -> bool {
    imp::is_hidden(name, entry)
}
