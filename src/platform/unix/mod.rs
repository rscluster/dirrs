// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Unix hidden-file rule shared by Linux, macOS and other Unix targets.

use std::fs;

/// On Unix a hidden entry is any name that starts with a dot.
pub(super) fn is_hidden(name: &str, _entry: &fs::DirEntry) -> bool {
    name.starts_with('.')
}
