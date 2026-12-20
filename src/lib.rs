// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Directory tree scanning and rendering.
//!
//! Callers pass a directory path to [`scan()`] and receive an owned [`Tree`]
//! with nested [`Entry`] values; [`render_text`] draws that tree with Unicode
//! or ASCII connectors. The crate performs only filesystem reads: it never
//! writes files or uses the network.
#![forbid(unsafe_code)]

mod platform;
pub mod render;
pub mod scan;

pub use render::{Connectors, render_text};
pub use scan::{Entry, EntryKind, MAX_DEPTH, Metadata, Options, ScanError, Stats, Tree, scan};
