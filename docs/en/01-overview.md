# Overview

`dirrs` is a Rust library for scanning directory trees and rendering them as
text. It separates filesystem collection (`scan`) from the owned tree model
(`Tree`, `Entry`) and from rendering (`render_text`).

The crate is a pure `std` library:

- It has no external dependencies.
- It performs only filesystem reads: no writes, program execution or network
  access.
- It forbids unsafe code with `#![forbid(unsafe_code)]`.
- It never follows symbolic links; links are reported as `EntryKind::Symlink`
  with their target when available.

## What it does

- Recursively scans a directory into an owned `Tree` whose entries are sorted
  deterministically by file name.
- Supports hidden entries (dot-prefixed names, plus the hidden attribute on
  Windows and the `UF_HIDDEN` flag on macOS), directories-only mode, file and
  recursive directory sizes, portable metadata, a maximum entry count and
  caller-provided directory names to skip through `Options`.
- Stores for each entry its name, full path, `/`-separated path relative to
  the root, kind, optional size, optional portable metadata, optional symlink
  target and directory children.
- Exposes recursive `Stats` (`files`, `directories`, `symlinks`, optional
  `bytes`), directory helpers, `Tree::max_depth()` and non-fatal `ScanError`
  entries in `Tree::errors`.
- Marks the tree as `truncated` when visible entries are omitted by the entry
  limit or the internal `MAX_DEPTH = 64` safety bound.
- Renders the tree with Unicode box-drawing or ASCII connectors and appends a
  truncation marker when needed; metadata is returned as data so callers
  choose how to print or serialize it.

## Design principles

- **Read-only and bounded.** Scanning reads directory entries and optional
  filesystem metadata only; it never reads file contents, writes files or
  follows symlinks. `max_entries` and `MAX_DEPTH` protect callers from
  unbounded output.
- **Deterministic.** Entries are sorted by file name at every level.
- **Model and presentation separated.** `scan` builds an owned `Tree` model;
  `render_text` produces text without touching the filesystem.
- **Zero dependencies.** The library builds with the Rust standard library
  only.

## Limits

- Unreadable child directories and failed child metadata or symlink reads are
  collected in `Tree::errors`; only an inaccessible or non-directory root
  returns an error.
- File names and symlink targets are exposed as lossy UTF-8 strings
  (`to_string_lossy`).
- Directory `Entry::size` is the recursive total of contained file sizes when
  `Options::include_sizes` is enabled; the raw directory `Metadata::len` is
  OS-specific and is not a recursive total.
- `Entry::relative` always uses `/` separators regardless of the platform.
- The library does not serialize JSON or print metadata; callers map the
  public tree model to their own format.

## Entry points

| Item | Purpose |
| --- | --- |
| `scan` | Scans a root directory into a `Tree` |
| `Options` | Hidden entries, directories only, sizes, metadata, entry limit and skipped directories |
| `Tree` | Root path, top-level entries, listed count, truncation, root metadata and errors |
| `Entry` | Name, paths, kind, size, metadata, symlink target and children |
| `EntryKind` | `Directory`, `File` or `Symlink` with `as_str()` |
| `Metadata` | Portable byte length, read-only flag and optional timestamps |
| `Stats` | Recursive file/directory/symlink counts and optional byte total |
| `ScanError` | Non-fatal path, error kind and message |
| `render_text` | Draws a tree with `Connectors::Unicode` or `Connectors::Ascii` |
| `MAX_DEPTH` | Internal safety depth bound (`64`) |

## Documentation map

- [Installation](02-installation.md): requirements and adding the dependency.
- [Usage](03-usage.md): practical scanning and rendering examples.
- [API reference](04-api.md): types, fields, functions and error behavior.
- [Development](05-development.md): local checks, repository layout and CI.
