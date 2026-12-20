# dirrs

[![CI](https://github.com/rscluster/dirrs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rscluster/dirrs/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/dirrs.svg)](https://crates.io/crates/dirrs)
[![docs.rs](https://docs.rs/dirrs/badge.svg)](https://docs.rs/dirrs)
[![MSRV](https://img.shields.io/badge/MSRV-1.97.0-blue.svg)](https://www.rust-lang.org)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

Directory tree scanning and text rendering for Rust.

`dirrs` is a pure `std` library with no external dependencies and
`#![forbid(unsafe_code)]`. It reads directory entries, builds an owned tree
model and renders it with Unicode or ASCII connectors. It never writes files
or uses the network.

## Features

- Recursive directory scanning with deterministic sorting by file name.
- Configurable options: hidden entries (dot-prefixed names everywhere, plus the
  hidden attribute on Windows and the `UF_HIDDEN` flag on macOS), directories
  only, file and recursive directory sizes, portable metadata, entry limit and
  skipped directory names.
- Symbolic links are reported as entries without being followed.
- Owned `Tree` / `Entry` model with full and root-relative paths, kinds,
  sizes, portable metadata, symlink targets, recursive `Stats` and non-fatal
  `ScanError` entries.
- Portable metadata (`Metadata`) for the root and every entry: byte length,
  read-only flag and optional modified/accessed/created timestamps.
- Directory helpers and recursive totals (`Entry::stats`, `Entry::total_size`,
  `Tree::stats`, `Tree::max_depth`).
- Text rendering with Unicode box-drawing or ASCII connectors and a
  truncation marker when the entry limit is reached; metadata is returned as
  data for callers to render.
- Internal safety bound (`MAX_DEPTH = 64`) and read-only behavior.
- Bilingual documentation in English and Spanish.

## Installation

```bash
cargo add dirrs
```

Or add it to `Cargo.toml` manually:

```toml
[dependencies]
dirrs = "0.1.0"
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

Configure hidden entries, file sizes, limits and skipped directories:

```rust
use std::path::Path;

use dirrs::{Connectors, Options, render_text, scan};

fn main() -> std::io::Result<()> {
    let options = Options {
        hidden: true,
        dirs_only: false,
        include_sizes: true,
        include_metadata: true,
        max_entries: Some(500),
        skip_dirs: vec!["target".to_string(), "node_modules".to_string()],
    };
    let tree = scan(Path::new("."), &options)?;
    assert!(tree.count <= 500);
    println!("{}", render_text(&tree, Connectors::Ascii));
    let stats = tree.stats();
    println!("{} files, {} bytes", stats.files, stats.bytes.unwrap_or(0));
    Ok(())
}
```

## API

- `scan(root: &Path, options: &Options) -> io::Result<Tree>`
- `render_text(tree: &Tree, connectors: Connectors) -> String`
- `Tree { root, entries, count, truncated, metadata, errors }`
- `Entry { name, path, relative, kind, size, metadata, target, children }`
- `EntryKind::{Directory, File, Symlink}` with `as_str()`
- `Metadata { len, readonly, modified, accessed, created }`
- `Stats { files, directories, symlinks, bytes }`
- `ScanError { path, kind, message }`
- `Options { hidden, dirs_only, include_sizes, include_metadata, max_entries, skip_dirs }`
- `Connectors::{Unicode, Ascii}`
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
