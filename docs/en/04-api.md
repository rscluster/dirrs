# API reference

The crate root exports the `scan` and `render` modules and re-exports the most
used items:

```rust
pub mod render;
pub mod scan;

pub use render::{
    Connectors, RenderOptions, SizeFormat, format_size, render_text, render_text_with,
};
pub use scan::{
    Entry, EntryKind, MAX_DEPTH, Metadata, Options, ScanError, SortBy, Stats, Tree, Truncation,
    VisitEntry, WalkSummary, scan, visit,
};
```

`TreeIter` is public in `dirrs::scan` (returned by `Tree::iter`) and is not
re-exported at the crate root.

## Public items

| Item | Signature | Description |
| --- | --- | --- |
| `scan` | `fn(&Path, &Options) -> io::Result<Tree>` | Scans a directory recursively into an owned tree |
| `visit` | `fn(&Path, &Options, F) -> io::Result<WalkSummary>` | Streams entries in pre-order to a callback |
| `Options` | struct | Scan/visit configuration including filters, limits, sorting and symlink behavior |
| `SortBy` | enum | `Name`, `Size`, `Modified` |
| `Truncation` | enum | `Entries`, `Files`, `Depth`; `as_str()` |
| `Metadata` | struct | `len`, `readonly`, optional `modified`, `accessed`, `created` |
| `Stats` | struct | `files`, `directories`, `symlinks`, optional `bytes`; `entries()`, `add()` |
| `ScanError` | struct | `path`, `kind`, `message`; `Display` and `Error` |
| `Tree` | struct | `root`, `entries`, `count`, `truncated`, `truncated_by`, `metadata`, `errors`; helpers and iterators |
| `TreeIter` | struct | Pre-order iterator over listed entries (`dirrs::scan::TreeIter`) |
| `Entry` | struct | `name`, `path`, `relative`, `kind`, `size`, `metadata`, `target`, `children`; helpers and `stats()` |
| `EntryKind` | enum | `Directory`, `File`, `Symlink`; `as_str()` |
| `VisitEntry` | struct | Borrowed entry delivered by `visit` |
| `WalkSummary` | struct | `count`, `stats`, `truncated`, `truncated_by`, `metadata`, `errors` |
| `render_text` | `fn(&Tree, Connectors) -> String` | Compatibility wrapper around `render_text_with` |
| `render_text_with` | `fn(&Tree, &RenderOptions) -> String` | Draws a tree with configurable rendering options |
| `RenderOptions` | struct | `connectors`, `root_label`, `show_root`, `show_sizes`, `size_format`, `dirs_first` |
| `SizeFormat` | enum | `Human`, `Bytes` |
| `format_size` | `fn(u64, SizeFormat) -> String` | Formats a byte count |
| `Connectors` | enum | `Unicode`, `Ascii` |
| `MAX_DEPTH` | `usize` | Default recursion depth bound (`64`) |

## `scan`

```rust
pub fn scan(root: &Path, options: &Options) -> std::io::Result<Tree>;
```

`scan` returns an error when `root` does not exist, is not a directory or
cannot be read. Entries are sorted at each directory level according to
`options.sort` (`SortBy::Name` ascending by default), optionally with
`options.dirs_first` grouping directories before files. Hidden entries
(dot-prefixed names anywhere, plus the Windows hidden file attribute and the
macOS `UF_HIDDEN` flag) are skipped unless `options.hidden` is true; directory
names present in `options.skip_dirs` are omitted.

`options.dirs_only` keeps only directories (files and symlinks are omitted).
`options.include_sizes` reads file metadata and fills `Entry::size` for files
and recursive totals of listed files for directories. `options.include_metadata`
fills `Entry::metadata` and `Tree::metadata` with portable `Metadata`.
`options.max_entries` limits how many entries are listed (`None` means no entry
limit), `options.max_files` limits how many entries classified as files are
listed (`None` means no file limit), and `options.max_depth` limits entry depth
where top-level entries are depth `1` (`None` means no depth limit; it defaults
to `Some(MAX_DEPTH)`). Directories beyond `max_depth` are not descended into;
when entries would be omitted at that depth, `Tree::truncated` is set and
`Tree::truncated_by` records `Truncation::Depth`.

`options.include_extensions` and `options.exclude_extensions` filter
non-directory entries by case-insensitive extension with an optional leading
dot. `options.include_names` keeps only matching non-directory entries and
`options.exclude_names` omits matching files and symlinks while pruning
matching directories; both use glob patterns supporting `*` and `?` matched
against entry names. `options.min_size` and `options.max_size` are inclusive
byte bounds for file entries; directories are unaffected and unfollowed
symlinks are omitted when either bound is set.

Symbolic links are not followed by default: they produce `EntryKind::Symlink`
entries, their `target` is populated with `read_link` when available and
`children` is empty. On Windows, directory junctions and symlinks are reported
the same way without descending into their targets. When
`options.follow_symlinks` is enabled, links are classified by their target
(`Directory` or `File` when the target resolves), retain their `target`, and
directory links have their children scanned; directory cycles are detected
against canonicalized ancestors and recorded as non-fatal `ScanError` values
instead of recursing. Links whose target cannot be resolved remain
`EntryKind::Symlink`. Unreadable child directories, failed child metadata or
symlink target reads, and symlink cycles are collected in `Tree::errors` as
`ScanError` values.

## `visit`

```rust
pub fn visit<F>(root: &Path, options: &Options, visitor: F) -> std::io::Result<WalkSummary>
where
    F: FnMut(&VisitEntry<'_>);
```

`visit` is the streaming companion to `scan`. It validates `root` the same way
(`Err` for a missing, non-directory or unreadable root), shares filtering,
sorting, limits, symlink handling and error collection with `scan`, performs
filesystem reads only, and delivers each listed entry to `visitor` in
pre-order without building an owned `Tree`.

```rust
use std::path::Path;

use dirrs::{Options, visit};

fn main() -> std::io::Result<()> {
    let summary = visit(Path::new("."), &Options::default(), |entry| {
        println!("{}{}", "  ".repeat(entry.depth.saturating_sub(1)), entry.name);
    })?;
    println!("{} entries, truncated: {}", summary.count, summary.truncated);
    Ok(())
}
```

`VisitEntry` fields:

```rust
pub struct VisitEntry<'a> {
    pub name: &'a str,
    pub path: &'a Path,
    pub relative: &'a str,
    pub kind: EntryKind,
    pub depth: usize,
    pub is_last: bool,
    pub ancestors_last: &'a [bool],
    pub size: Option<u64>,
    pub metadata: Option<&'a Metadata>,
    pub target: Option<&'a Path>,
}
```

- `depth` is the entry depth; top-level entries have depth `1`.
- `is_last` is true when the entry is the last child of its parent.
- `ancestors_last` contains, for each ancestor from the outermost to the
  immediate parent, whether that ancestor was the last child of its own
  parent.
- `size` carries file bytes when `Options::include_sizes` is enabled.
  Directory recursive totals are not available in streaming mode.
- `metadata` is populated when `Options::include_metadata` is enabled.
- `target` is populated for symbolic links when the target can be read and is
  retained when a followed link is classified by its target.

`WalkSummary` fields:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkSummary {
    pub count: usize,
    pub stats: Stats,
    pub truncated: bool,
    pub truncated_by: Option<Truncation>,
    pub metadata: Option<Metadata>,
    pub errors: Vec<ScanError>,
}
```

`count` is the number of entries delivered to the visitor, `stats` covers the
delivered entries, `truncated` / `truncated_by` report entry, file or depth
limits, `metadata` is the root metadata when enabled and `errors` collects
non-fatal traversal errors.

## `Options`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub hidden: bool,
    pub dirs_only: bool,
    pub include_sizes: bool,
    pub include_metadata: bool,
    pub max_entries: Option<usize>,
    pub max_files: Option<usize>,
    pub max_depth: Option<usize>,
    pub skip_dirs: Vec<String>,
    pub include_extensions: Vec<String>,
    pub exclude_extensions: Vec<String>,
    pub include_names: Vec<String>,
    pub exclude_names: Vec<String>,
    pub min_size: Option<u64>,
    pub max_size: Option<u64>,
    pub sort: SortBy,
    pub dirs_first: bool,
    pub follow_symlinks: bool,
}
```

`Options::default()` sets:

- `hidden: false`, `dirs_only: false`;
- `include_sizes: false`, `include_metadata: false`;
- `max_entries: None`, `max_files: None`, `max_depth: Some(MAX_DEPTH)`;
- empty `skip_dirs`, `include_extensions`, `exclude_extensions`,
  `include_names` and `exclude_names`;
- `min_size: None`, `max_size: None`;
- `sort: SortBy::Name`, `dirs_first: false`, `follow_symlinks: false`.

Filter details:

- `include_extensions` / `exclude_extensions` apply to non-directory entries.
  Matching is case-insensitive and a leading dot is optional in configured
  values. A non-empty `include_extensions` rejects entries without a matching
  extension, including entries without an extension.
- `include_names` / `exclude_names` match against entry names (not full
  paths) using glob patterns where `*` matches any sequence and `?` matches any
  single character. `include_names` applies to non-directory entries when
  non-empty; `exclude_names` omits matching files and symlinks and prunes
  matching directories.
- `min_size` / `max_size` are inclusive file byte bounds. They apply to
  `EntryKind::File` entries; directories are unaffected and unfollowed
  symlinks are omitted when either bound is set. `None` disables a bound.
- `max_files` counts entries classified as `EntryKind::File`; `max_entries`
  counts all listed entries; `max_depth` counts entry levels with top-level
  entries at depth `1`. `Some(0)` limits list no entries (or files) and mark
  truncation when visible entries would otherwise be listed.
- `follow_symlinks` is off by default. See `scan` for the classification and
  cycle behavior when enabled.

## `SortBy` and `Truncation`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortBy {
    /// Ascending file name (the default).
    #[default]
    Name,
    /// Descending size; directories use their platform metadata size before
    /// any recursive total is computed.
    Size,
    /// Newest modification time first.
    Modified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Truncation {
    /// `max_entries` was reached.
    Entries,
    /// `max_files` was reached.
    Files,
    /// `max_depth` was reached.
    Depth,
}

impl Truncation {
    pub fn as_str(self) -> &'static str;
}
```

`SortBy::Name` is the default ascending name order. `SortBy::Size` sorts
descending and uses each entry's platform metadata size; for directories this
is their metadata size before any recursive total is computed. `SortBy::Modified`
sorts newest modification time first. `Size` and `Modified` break ties by file
name ascending.

`Truncation::as_str()` returns the stable lowercase identifiers `"entries"`,
`"files"` and `"depth"`. `Tree::truncated_by` and `WalkSummary::truncated_by`
record the first limit that caused truncation.

## `Metadata` and `Stats`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata {
    pub len: u64,
    pub readonly: bool,
    pub modified: Option<SystemTime>,
    pub accessed: Option<SystemTime>,
    pub created: Option<SystemTime>,
}

impl Metadata {
    pub fn from_std(metadata: &std::fs::Metadata) -> Self;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub files: usize,
    pub directories: usize,
    pub symlinks: usize,
    pub bytes: Option<u64>,
}

impl Stats {
    pub fn entries(&self) -> usize;
    pub fn add(&mut self, other: Self);
}
```

`Metadata` contains portable fields only; `len` is the raw OS byte length (for
directories it is platform metadata, not a recursive total), `readonly` comes
from `Permissions::readonly()` and the three timestamps are `None` when the
platform or filesystem does not provide them. `Stats::default()` starts with
`bytes: Some(0)`; `bytes` becomes `None` when sizes were not collected or any
included file size is unavailable. `Stats::add` accumulates counts and checked
byte sums.

## `Tree` and `Entry`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    pub root: PathBuf,
    pub entries: Vec<Entry>,
    pub count: usize,
    pub truncated: bool,
    pub truncated_by: Option<Truncation>,
    pub metadata: Option<Metadata>,
    pub errors: Vec<ScanError>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub relative: String,
    pub kind: EntryKind,
    pub size: Option<u64>,
    pub metadata: Option<Metadata>,
    pub target: Option<PathBuf>,
    pub children: Vec<Entry>,
}
```

`name` and `relative` use lossy UTF-8 (`to_string_lossy`). `relative` uses `/`
separators on every platform. `size` is populated when
`Options::include_sizes` is enabled: file bytes for files and the recursive
total of listed file sizes for directories. Hidden, skipped or filtered-out
entries (for example files with `dirs_only`) do not contribute to sizes or
`Stats`. `metadata` is populated when `Options::include_metadata` is enabled.
`target` is populated for symbolic links when `read_link` succeeds and is
retained when a followed link is classified as a directory or file.
`Tree::count` counts listed entries across the whole tree and excludes the
root. `Tree::truncated` is true when visible entries were omitted by an entry,
file or depth limit; `Tree::truncated_by` holds the first `Truncation` reason
or `None`. `Tree::max_depth()` reports the maximum entry nesting level
(top-level entries are depth `1`; empty trees have depth `0`).

`Tree` helpers:

- `is_empty()`, `stats()`, `max_depth()`;
- `iter() -> TreeIter<'_>` for pre-order traversal of every listed entry;
- `IntoIterator for &Tree`, yielding `&Entry` in the same pre-order sequence;
- `files()`, `directories()` and `symlinks()` iterators filtered by kind;
- `find(relative: &str) -> Option<&Entry>` finds an entry by root-relative
  path using `/` separators; it normalizes backslashes to `/`, trims leading
  `./` and surrounding `/`, and returns `None` for an empty path;
- `extension_counts() -> BTreeMap<String, usize>` counts listed files by
  lowercase extension, skipping files without an extension.

`Entry` helpers: `is_dir()`, `is_file()`, `is_symlink()`, `child_count()`,
`is_empty_dir()`, `stats()`, `total_size()`.

`TreeIter` is a pre-order iterator returned by `Tree::iter()`:

```rust
pub struct TreeIter<'a> { /* private fields */ }

impl<'a> Iterator for TreeIter<'a> {
    type Item = &'a Entry;
}
```

## `ScanError`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError {
    pub path: PathBuf,
    pub kind: std::io::ErrorKind,
    pub message: String,
}
```

`ScanError` implements `Display` (`<path>: <message>`) and
`std::error::Error`. Errors from unreadable child directories, failed child
metadata reads, failed symlink target reads and directory cycles reported when
`Options::follow_symlinks` is enabled (with `io::ErrorKind::Other` and message
`symbolic link cycle detected`) are stored in `Tree::errors` (or
`WalkSummary::errors`) instead of aborting the scan; root errors still return
`Err` from `scan` and `visit`.

## `render_text`, `render_text_with` and formatting

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Connectors {
    #[default]
    Unicode,
    Ascii,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SizeFormat {
    #[default]
    Human,
    Bytes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderOptions {
    pub connectors: Connectors,
    pub root_label: Option<String>,
    pub show_root: bool,
    pub show_sizes: bool,
    pub size_format: SizeFormat,
    pub dirs_first: bool,
}

pub fn render_text(tree: &Tree, connectors: Connectors) -> String;
pub fn render_text_with(tree: &Tree, options: &RenderOptions) -> String;
pub fn format_size(bytes: u64, format: SizeFormat) -> String;
```

`RenderOptions::default()` uses `Connectors::Unicode`,
`root_label: None`, `show_root: true`, `show_sizes: true`,
`size_format: SizeFormat::Human` and `dirs_first: false`. `render_text(tree,
connectors)` is a compatibility wrapper that calls `render_text_with` with the
given connectors and default values for the other fields.

`render_text_with` prints the root label line when `show_root` is true, using
`root_label` when provided or `tree.root.display()` otherwise, followed by
one line per entry with the selected connectors. Symbolic links append
` -> target`. Entries that carry a `size` append a size formatted by
`format_size` when `show_sizes` is true. `dirs_first` shows directories before
files at every level while preserving the tree's existing order inside each
group (stable grouping). When `tree.truncated` is true, a final line
`... truncated at N entries` is appended, where `N` is `tree.count`;
`tree.truncated_by` reports the underlying reason. When `show_root` is false
the root line is omitted and no leading newline is emitted. Metadata is not
printed by the renderers; callers read `Entry::metadata` and `Tree::metadata`
directly.

`format_size` formats `bytes` as binary units (`B`, `KiB`, `MiB`, `GiB`,
`TiB`) for `SizeFormat::Human`, or as raw bytes with a `B` suffix
(`"<bytes> B"`) for `SizeFormat::Bytes`.

## Guarantees and limits

- No file writes, program execution or network access are performed.
- `scan` and `visit` perform filesystem reads only, including when
  `Options::follow_symlinks` is enabled (link targets and metadata are read
  but never modified).
- Only `#![forbid(unsafe_code)]` Rust standard library code is used; the crate
  has no external dependencies.
- `scan` and `visit` never panic on unusual file names: names and targets are
  converted lossily.
- Non-fatal child errors are collected in `Tree::errors` /
  `WalkSummary::errors`; the root must be readable. Directory cycles under
  `follow_symlinks` are non-fatal errors rather than infinite recursion.
- The library does not read file contents, print metadata or serialize JSON
  itself.
- `max_entries`, `max_files`, `max_depth` and filters bound output; when a
  limit truncates a scan, `truncated` and `truncated_by` describe it and sizes
  and `Stats` cover the listed entries only. In streaming mode directory
  recursive sizes are unavailable.
- Entry ordering is deterministic: `SortBy::Name` ascending by default and
  `dirs_first` preserves the selected order within each group.
