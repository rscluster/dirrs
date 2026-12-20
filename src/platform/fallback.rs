// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Portable fallback for targets without a dedicated backend.

use std::fs;

/// Treat dot-prefixed names as hidden on platforms without a dedicated rule.
pub(super) fn is_hidden(name: &str, _entry: &fs::DirEntry) -> bool {
    name.starts_with('.')
}
