# Changelog

All notable changes to this project are documented in this file.

## [0.1.2] - 2026-12-27

### Added

- New `Options` fields: `max_files` (regular/followed file limit),
  `max_depth` (defaults to `Some(MAX_DEPTH)`; `None` means unlimited),
  `include_extensions` / `exclude_extensions` (case-insensitive, optional
  leading dot), `include_names` / `exclude_names` (glob `*` and `?`;
  `include_names` applies to non-directory entries and `exclude_names` prunes
  matching directories), inclusive file byte bounds `min_size` / `max_size`,
  `sort: SortBy` (`Name` default, `Size` descending, `Modified` newest first),
  `dirs_first` (stable grouping within each level) and `follow_symlinks` (off
  by default).
- `SortBy` and `Truncation` enums; `Truncation::{Entries, Files, Depth}`
  exposes `as_str()`. `Tree::truncated_by: Option<Truncation>` records the
  first limit that caused truncation.
- Streaming API `visit(root, options, visitor) -> io::Result<WalkSummary>`
  with pre-order `VisitEntry` (`name`, `path`, `relative`, `kind`, `depth`,
  `is_last`, `ancestors_last`, `size`, `metadata`, `target`), `WalkSummary`
  (`count`, `stats`, `truncated`, `truncated_by`, `metadata`, `errors`) and
  the same filtering, sorting, limits, symlink handling and error collection
  as `scan`. Directory recursive sizes are not available in streaming mode.
- `Tree` helpers `iter()` / `TreeIter`, `IntoIterator for &Tree`, `files()`,
  `directories()`, `symlinks()`, `find(relative)` and `extension_counts()`.
- Rendering API `render_text_with(tree, &RenderOptions)` with `RenderOptions`
  (`connectors`, `root_label`, `show_root`, `show_sizes`, `size_format`,
  `dirs_first`), `SizeFormat::{Human, Bytes}` and `format_size(bytes, format)`.
  `render_text` remains a compatibility wrapper around `render_text_with`.

### Changed

- `scan` now bounds depth through `Options::max_depth`, which defaults to
  `Some(MAX_DEPTH)` (`64`). Depth is entry depth with top-level entries at
  depth `1`; `None` removes the depth limit.
- `Options::sort` selects per-level ordering and `dirs_first` places
  directories before files while preserving the selected order within each
  group. Size sorting uses platform metadata for directories before recursive
  totals are computed, and `Size` / `Modified` break ties by file name.
- Symbolic links are still reported without being followed by default, but can
  be followed with `Options::follow_symlinks`. Followed links are classified by
  their target, retain `target`, and directory cycles are reported as
  non-fatal `ScanError` values instead of recursing.
- `render_text_with` supports configurable root labels, root/size visibility,
  size formatting and stable directories-first rendering; truncation rendering
  still appends `... truncated at N entries`.
- Documentation was updated for the new options, limits, streaming API, tree
  helpers and rendering API in English and Spanish.

## [0.1.1] - 2026-12-22

### Changed

- Platform-specific filesystem rules now live under `src/platform/<os>/`
  (`unix`, `macos`, `windows` and a portable fallback). On Windows, entries
  with the filesystem hidden attribute are skipped unless `Options::hidden` is
  set, and directory junctions are reported as symlinks without being followed.
  On macOS, entries with the `UF_HIDDEN` flag (`chflags hidden`) are skipped
  unless `Options::hidden` is set; dot-prefixed names remain hidden on all
  platforms.

## [0.1.0] - 2026-12-18

### Added

- Initial release of `dirrs`, a dependency-free `std` Rust library for
  directory tree scanning and text rendering with no file writes or network
  access.
- `scan(root, options)` returns an owned `Tree` with nested `Entry` values
  (`name`, `path`, `relative`, `kind`, `size`, `metadata`, `target`,
  `children`), entry count, truncation flag, root metadata and non-fatal
  `ScanError` entries. Entries are sorted by file name; hidden entries,
  directories-only mode, file and recursive directory sizes, portable
  metadata, entry limits and skipped directory names are controlled through
  `Options`.
- `EntryKind` (`Directory`, `File`, `Symlink`) with `EntryKind::as_str`;
  symbolic links are reported without being followed.
- Portable `Metadata` (`len`, `readonly`, optional `modified`, `accessed` and
  `created` timestamps) via `Options::include_metadata` and
  `Metadata::from_std`; metadata is returned as data instead of being printed.
- Recursive `Stats` (`files`, `directories`, `symlinks`, optional `bytes`) and
  helpers `Tree::stats`, `Tree::max_depth`, `Tree::is_empty`,
  `Entry::stats`, `Entry::total_size`, `Entry::child_count`,
  `Entry::is_empty_dir`, `Entry::is_dir`, `Entry::is_file` and
  `Entry::is_symlink`. Directory `Entry::size` holds the recursive total when
  `Options::include_sizes` is enabled.
- `ScanError` (`path`, `kind`, `message`) implementing `Display` and
  `std::error::Error`, collected in `Tree::errors` for unreadable children,
  metadata failures and symlink target failures.
- `render_text(tree, connectors)` with `Connectors::{Unicode, Ascii}` and
  human-readable file and directory sizes, plus a truncation marker for
  limited trees.
- `MAX_DEPTH = 64` internal safety bound and `Options::default()`.
- Bilingual documentation (English and Spanish), README, example, local CI
  script and GitHub Actions workflow.
