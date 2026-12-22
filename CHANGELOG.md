# Changelog

All notable changes to this project are documented in this file.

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
