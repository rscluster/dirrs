// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Unix hidden-file rule shared by Linux and other Unix targets without a
//! dedicated backend (macOS has its own backend for the `UF_HIDDEN` flag).

use std::fs;

/// On Unix a hidden entry is any name that starts with a dot.
pub(super) fn is_hidden(name: &str, _entry: &fs::DirEntry) -> bool {
    name.starts_with('.')
}
