# dirrs

[![CI](https://github.com/rscluster/dirrs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rscluster/dirrs/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/dirrs.svg)](https://crates.io/crates/dirrs)
[![docs.rs](https://docs.rs/dirrs/badge.svg)](https://docs.rs/dirrs)
[![MSRV](https://img.shields.io/badge/MSRV-1.97.0-blue.svg)](https://www.rust-lang.org)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

Directory tree scanning and text rendering for Rust.

`dirrs` is a pure `std` library with no external dependencies and
`#![forbid(unsafe_code)]`. It reads directory entries and builds an owned tree
model with `scan`, or streams entries with `visit`, and renders trees with
Unicode or ASCII connectors via `render_text` and `render_text_with`. It never
writes files or uses the network.

## Features

- Recursive directory scanning with deterministic sorting: file name ascending
  by default, optional size descending or modification time newest first, and
  optional directories-first grouping (`SortBy`, `dirs_first`).
- Configurable options: hidden entries (dot-prefixed names everywhere, plus the
  hidden attribute on Windows and the `UF_HIDDEN` flag on macOS), directories
  only, file and recursive directory sizes, portable metadata, limits
  (`max_entries`, `max_files`, `max_depth`), skipped directory names,
  extension and glob name filters (include/exclude), inclusive file size
  bounds and optional symlink following.
- Symbolic links are reported as entries with their targets and are not
  followed by default. With `follow_symlinks`, links are classified by their
  target, retain their target path, and directory cycles are reported as
  non-fatal `ScanError` values instead of recursing.
- Owned `Tree` / `Entry` model with full and root-relative paths, kinds,
  sizes, portable metadata, symlink targets, recursive `Stats`, non-fatal
  `ScanError` entries and truncation reasons (`truncated_by: Option<Truncation>`).
- Streaming `visit` API with pre-order `VisitEntry` callbacks and a
  `WalkSummary` (count, stats, truncation, root metadata and errors); it shares
  filtering, sorting, limits, symlink handling and error collection with
  `scan`, and does not provide recursive directory sizes.
- `Tree` helpers: `iter()` / `TreeIter`, `IntoIterator for &Tree`, `files()`,
  `directories()`, `symlinks()`, `find(relative)` and `extension_counts()`.
- Portable metadata (`Metadata`) for the root and every entry: byte length,
  read-only flag and optional modified/accessed/created timestamps.
- Directory helpers and recursive totals (`Entry::stats`, `Entry::total_size`,
  `Tree::stats`, `Tree::max_depth`).
- Text rendering with Unicode box-drawing or ASCII connectors, configurable
  root label, root/size visibility, `SizeFormat::{Human, Bytes}`, directories-
  first grouping and a truncation marker when entries were omitted; metadata
  is returned as data for callers to render.
- Default depth bound (`Options::max_depth` defaults to `Some(MAX_DEPTH)` with
  `MAX_DEPTH = 64`; `None` means unlimited) and read-only behavior.
- Bilingual documentation in English and Spanish.

## Installation

```bash
cargo add dirrs
```

Or add it to `Cargo.toml` manually:

```toml
[dependencies]
dirrs = "0.1.1"
```

## Quick start

```rust
use std::path::Path;

use dirrs::{Connectors, Options, render_text, scan};

fn main() -> std::io::Result<()> {
    let tree = scan(Path::new("."), &Options::default())?;
    println!("{}", render_text(&tree, Connectors::Unicode));
    Ok(())
}
```

Configure hidden entries, sizes, limits, filters and ordering:

```rust
use std::path::Path;

use dirrs::{Connectors, Options, SortBy, render_text, scan};

fn main() -> std::io::Result<()> {
    let options = Options {
        hidden: true,
        dirs_only: false,
        include_sizes: true,
        include_metadata: true,
        max_entries: Some(500),
        max_files: Some(200),
        max_depth: Some(8),
        skip_dirs: vec!["target".to_string(), "node_modules".to_string()],
        exclude_names: vec!["*.tmp".to_string()],
        sort: SortBy::Size,
        dirs_first: true,
        ..Options::default()
    };
    let tree = scan(Path::new("."), &options)?;
    assert!(tree.count <= 500);
    println!("{}", render_text(&tree, Connectors::Ascii));
    let stats = tree.stats();
    println!("{} files, {} bytes", stats.files, stats.bytes.unwrap_or(0));
    Ok(())
}
```

Stream entries without building a tree:

```rust
use std::path::Path;

use dirrs::{Options, visit};

fn main() -> std::io::Result<()> {
    let summary = visit(Path::new("."), &Options::default(), |entry| {
        let indent = "  ".repeat(entry.depth.saturating_sub(1));
        println!("{indent}{}", entry.name);
    })?;
    println!(
        "{} entries, truncated: {} ({:?})",
        summary.count, summary.truncated, summary.truncated_by
    );
    Ok(())
}
```

## API

- `scan(root: &Path, options: &Options) -> io::Result<Tree>`
- `visit(root: &Path, options: &Options, visitor) -> io::Result<WalkSummary>`
- `render_text(tree: &Tree, connectors: Connectors) -> String`
- `render_text_with(tree: &Tree, options: &RenderOptions) -> String`
- `format_size(bytes: u64, format: SizeFormat) -> String`
- `Tree { root, entries, count, truncated, truncated_by, metadata, errors }`
- `Entry { name, path, relative, kind, size, metadata, target, children }`
- `EntryKind::{Directory, File, Symlink}` with `as_str()`
- `SortBy::{Name, Size, Modified}`
- `Truncation::{Entries, Files, Depth}` with `as_str()`
- `VisitEntry` and `WalkSummary` for streaming traversal
- `Metadata { len, readonly, modified, accessed, created }`
- `Stats { files, directories, symlinks, bytes }`
- `ScanError { path, kind, message }`
- `Options { hidden, dirs_only, include_sizes, include_metadata, max_entries, max_files, max_depth, skip_dirs, include_extensions, exclude_extensions, include_names, exclude_names, min_size, max_size, sort, dirs_first, follow_symlinks }`
- `Connectors::{Unicode, Ascii}`
- `RenderOptions { connectors, root_label, show_root, show_sizes, size_format, dirs_first }`
- `SizeFormat::{Human, Bytes}`
- `MAX_DEPTH`

## Documentation

- [Documentation index](docs/README.md)
- English:
  [overview](docs/en/01-overview.md),
  [installation](docs/en/02-installation.md),
  [usage](docs/en/03-usage.md),
  [API reference](docs/en/04-api.md),
  [development](docs/en/05-development.md)
- Español:
  [visión general](docs/es/01-vision-general.md),
  [instalación](docs/es/02-instalacion.md),
  [uso](docs/es/03-uso.md),
  [referencia de la API](docs/es/04-api.md),
  [desarrollo](docs/es/05-desarrollo.md)

API documentation is published on [docs.rs](https://docs.rs/dirrs).

## Minimum supported Rust version

Rust 1.97.0 (edition 2024).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). For security issues, follow
[SECURITY.md](SECURITY.md).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

GPL-3.0-only. Copyright (C) 2026 xscriptor <x@xscriptor.com>. See
[LICENSE](LICENSE).
