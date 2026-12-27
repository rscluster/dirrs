# Overview

`dirrs` is a Rust library for scanning directory trees and rendering them as
text. It separates filesystem collection (`scan`, or streaming `visit`) from
the owned tree model (`Tree`, `Entry`) and from rendering (`render_text`,
`render_text_with`).

The crate is a pure `std` library:

- It has no external dependencies.
- It performs only filesystem reads: no writes, program execution or network
  access.
- It forbids unsafe code with `#![forbid(unsafe_code)]`.
- Symbolic links are reported as `EntryKind::Symlink` with their target when
  available and are not followed by default. With `Options::follow_symlinks`,
  links are classified by their target and directory cycles are reported as
  non-fatal `ScanError` values.

## What it does

- Recursively scans a directory into an owned `Tree` whose entries are sorted
  deterministically at each level according to `Options::sort` (`Name`
  ascending by default, `Size` descending or `Modified` newest first), with
  optional `dirs_first` grouping.
- Supports hidden entries (dot-prefixed names, plus the hidden attribute on
  Windows and the `UF_HIDDEN` flag on macOS), directories-only mode, file and
  recursive directory sizes, portable metadata, skipped directory names,
  extension and glob name filters (include/exclude), inclusive file size
  bounds, limits (`max_entries`, `max_files`, `max_depth`) and optional
  symlink following through `Options`.
- Streams entries without building a tree through `visit`, delivering
  pre-order `VisitEntry` values and returning a `WalkSummary`; filtering,
  sorting, limits, symlink handling and error collection match `scan`, while
  recursive directory sizes are unavailable in streaming mode.
- Stores for each entry its name, full path, `/`-separated path relative to
  the root, kind, optional size, optional portable metadata, optional symlink
  target and directory children.
- Exposes recursive `Stats` (`files`, `directories`, `symlinks`, optional
  `bytes`), directory helpers, `Tree::max_depth()`, `Tree` iteration/lookup
  helpers (`iter`, `IntoIterator for &Tree`, `files`, `directories`,
  `symlinks`, `find`, `extension_counts`) and non-fatal `ScanError` entries.
- Marks the tree as `truncated` when visible entries are omitted and records
  the first reason in `truncated_by` (`Truncation::{Entries, Files, Depth}`);
  `max_depth` defaults to `Some(MAX_DEPTH)` (`64`) and `None` means unlimited.
- Renders the tree with Unicode box-drawing or ASCII connectors and
  configurable options (root label, root/size visibility, `SizeFormat`, stable
  directories-first grouping), appending a truncation marker when needed;
  metadata is returned as data so callers choose how to print or serialize it.

## Design principles

- **Read-only and bounded.** Scanning and streaming read directory entries and
  optional filesystem metadata only; they never read file contents, write
  files or use the network. `max_entries`, `max_files`, `max_depth` (default
  `Some(MAX_DEPTH)`), filters and the opt-in `follow_symlinks` mode protect
  callers from unbounded output and directory cycles.
- **Deterministic.** Entries are sorted according to the selected `SortBy`
  (`Name` ascending by default); `dirs_first` preserves the selected order
  within each group.
- **Model, streaming and presentation separated.** `scan` builds an owned
  `Tree` model, `visit` streams entries to a callback, and `render_text` /
  `render_text_with` produce text without touching the filesystem.
- **Zero dependencies.** The library builds with the Rust standard library
  only.

## Limits

- Unreadable child directories, failed child metadata or symlink reads and
  directory cycles under `follow_symlinks` are collected in `Tree::errors` (or
  `WalkSummary::errors`); only an inaccessible or non-directory root returns
  an error.
- File names and symlink targets are exposed as lossy UTF-8 strings
  (`to_string_lossy`).
- Directory `Entry::size` is the recursive total of contained listed file
  sizes when `Options::include_sizes` is enabled; the raw directory
  `Metadata::len` is OS-specific and is not a recursive total, and streaming
  mode does not compute recursive directory sizes.
- `Entry::relative` always uses `/` separators regardless of the platform.
- Under `follow_symlinks`, a followed link is classified by its target and
  retains its `target`; directory cycles do not recurse.
- `max_entries`, `max_files`, `max_depth` and filters bound the result;
  truncation sizes and `Stats` cover only listed entries.
- The library does not serialize JSON or print metadata; callers map the
  public model to their own format.

## Entry points

| Item | Purpose |
| --- | --- |
| `scan` | Scans a root directory into a `Tree` |
| `visit` | Streams entries in pre-order to a callback and returns a `WalkSummary` |
| `Options` | Hidden entries, directories only, sizes, metadata, filters, limits, sorting and symlink behavior |
| `SortBy` | `Name`, `Size` or `Modified` per-level ordering |
| `Truncation` | Reason for early stop: `Entries`, `Files` or `Depth`, with `as_str()` |
| `Tree` | Root path, top-level entries, listed count, truncation flags, root metadata, errors and helpers |
| `Entry` | Name, paths, kind, size, metadata, symlink target and children |
| `EntryKind` | `Directory`, `File` or `Symlink` with `as_str()` |
| `VisitEntry` / `WalkSummary` | Streaming callback entry and traversal summary |
| `Metadata` | Portable byte length, read-only flag and optional timestamps |
| `Stats` | Recursive file/directory/symlink counts and optional byte total |
| `ScanError` | Non-fatal path, error kind and message |
| `render_text` | Compatibility wrapper that draws a tree with `Connectors` |
| `render_text_with` | Draws a tree with `RenderOptions` |
| `RenderOptions` / `SizeFormat` | Connectors, root label, root/size visibility, size format and `dirs_first` |
| `format_size` | Formats bytes as human-readable binary units or raw bytes |
| `Connectors` | `Unicode` or `Ascii` connectors |
| `MAX_DEPTH` | Default recursion depth bound (`64`) |

## Documentation map

- [Installation](02-installation.md): requirements and adding the dependency.
- [Usage](03-usage.md): practical scanning, streaming and rendering examples.
- [API reference](04-api.md): types, fields, functions and error behavior.
- [Development](05-development.md): local checks, repository layout and CI.
