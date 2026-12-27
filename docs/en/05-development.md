# Development

## Toolchain

- Rust 1.97.0 (edition 2024).
- Standard `cargo` commands; no external build tools or dependencies.
- The crate must remain pure `std`, without file writes, network access or
  unsafe code. `scan` and `visit` are read-only and only read filesystem
  metadata and directory entries.

## Repository layout

```text
dirrs/
├── .github/
│   ├── dependabot.yml
│   ├── ISSUE_TEMPLATE/
│   ├── pull_request_template.md
│   └── workflows/
│       ├── ci.yml
│       ├── release.yml
│       └── security.yml
├── CHANGELOG.md
├── CODE_OF_CONDUCT.md
├── CONTRIBUTING.md
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
├── SECURITY.md
├── docs/
│   ├── README.md
│   ├── en/
│   └── es/
├── examples/
│   └── tree.rs
├── scripts/
│   └── ci.sh
└── src/
    ├── lib.rs
    ├── platform/
    │   ├── mod.rs
    │   ├── unix/mod.rs
    │   ├── macos/mod.rs
    │   ├── windows/mod.rs
    │   └── fallback.rs
    ├── render.rs
    └── scan.rs
```

- `src/lib.rs` exports modules and re-exports the public API.
- `src/scan.rs` owns `Options`, `SortBy`, `Truncation`, `Metadata`, `Stats`,
  `ScanError`, `EntryKind`, `Entry`, `Tree`, `TreeIter`, `VisitEntry`,
  `WalkSummary`, `MAX_DEPTH`, `scan` and `visit`.
- `src/render.rs` owns `Connectors`, `SizeFormat`, `RenderOptions`,
  `format_size`, `render_text` and `render_text_with`; it never touches the
  filesystem.
- `src/platform/<os>/` holds OS-specific filesystem rules (hidden-entry
  detection) and exposes the same helpers per backend; `platform/mod.rs`
  selects the backend for the target OS with a portable fallback. Scanner and
  renderer stay OS-independent. Linux and other Unix targets use `unix/`
  (dot-prefixed names), macOS uses `macos/` (dot-prefixed names and the
  `UF_HIDDEN` flag set by `chflags hidden`), and Windows uses `windows/`
  (dot-prefixed names and `FILE_ATTRIBUTE_HIDDEN`).
- Unit tests live in inline `#[cfg(test)] mod tests` blocks in the module they
  exercise; macOS- and Windows-specific behavior is tested inside their
  platform modules under the matching target gate. Scan, filtering, sorting,
  limits, streaming and symlink behavior are covered in `src/scan.rs`; rendering
  options and formatting are covered in `src/render.rs`.

## Local checks

Run the local validation script before publishing:

```bash
bash scripts/ci.sh
```

It runs formatting, Clippy, tests, package verification, the zero-dependency
check and the RustSec audit when `cargo-audit` is installed. The individual
commands are:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo package --locked --allow-dirty
```

Additional useful commands:

```bash
cargo run --example tree -- .
cargo doc --no-deps --open
```

## Conventions

- Keep `scan` and `visit` read-only: never write files, use the network or read
  file contents. Symbolic links are followed only when
  `Options::follow_symlinks` is enabled, and directory cycles must remain
  non-fatal `ScanError` values.
- Keep entry ordering deterministic: file name ascending by default, plus the
  selected `SortBy` ordering and `dirs_first` stable grouping within each
  group.
- Keep `scan` and `visit` aligned for filtering, sorting, limits, symlink
  handling and error collection; streaming mode does not expose recursive
  directory sizes.
- Keep `render_text` and `render_text_with` free of IO so they can be reused
  with owned trees; `render_text` remains a compatibility wrapper around
  `render_text_with`.
- Keep the crate dependency-free and panic-free on unusual file names.
- Update English and Spanish documentation together.
- Add unit tests for new options and edge cases in the owning module.
