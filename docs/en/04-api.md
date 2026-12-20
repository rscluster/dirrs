# API reference

The crate root exports the `scan` and `render` modules and re-exports the most
used items:

```rust
pub mod render;
pub mod scan;

pub use render::{Connectors, render_text};
pub use scan::{
    Entry, EntryKind, MAX_DEPTH, Metadata, Options, ScanError, Stats, Tree, scan,
};
```

## Public items

| Item | Signature | Description |
| --- | --- | --- |
| `scan` | `fn(&Path, &Options) -> io::Result<Tree>` | Scans a directory recursively |
| `Options` | struct | `hidden`, `dirs_only`, `include_sizes`, `include_metadata`, `max_entries`, `skip_dirs` |
| `Metadata` | struct | `len`, `readonly`, optional `modified`, `accessed`, `created` |
| `Stats` | struct | `files`, `directories`, `symlinks`, optional `bytes`; `entries()`, `add()` |
| `ScanError` | struct | `path`, `kind`, `message`; `Display` and `Error` |
| `Tree` | struct | `root`, `entries`, `count`, `truncated`, `metadata`, `errors`; `stats()`, `max_depth()`, `is_empty()` |
| `Entry` | struct | `name`, `path`, `relative`, `kind`, `size`, `metadata`, `target`, `children`; helpers and `stats()` |
| `EntryKind` | enum | `Directory`, `File`, `Symlink`; `as_str()` |
| `render_text` | `fn(&Tree, Connectors) -> String` | Draws a tree as text |
| `Connectors` | enum | `Unicode`, `Ascii` |
| `MAX_DEPTH` | `usize` | Internal recursion safety bound (`64`) |

## `scan`

```rust
pub fn scan(root: &Path, options: &Options) -> std::io::Result<Tree>;
```

`scan` returns an error when `root` does not exist, is not a directory or
cannot be read. Child entries are sorted by file name using `OsString` order.
Hidden entries (dot-prefixed names anywhere, plus the Windows hidden file
attribute) are skipped unless `options.hidden` is true; directory names present
in `options.skip_dirs` are omitted. `options.dirs_only` keeps only
directories (files and symlinks are omitted). `options.include_sizes` reads
file metadata and fills `Entry::size` for files and recursive totals for
directories. `options.include_metadata` fills `Entry::metadata` and
`Tree::metadata` with portable `Metadata`. `options.max_entries` limits how
many entries are listed; `None` means no entry limit.

Symbolic links are not followed: they produce `EntryKind::Symlink` entries,
their `target` is populated with `read_link` when available and `children` is
empty. On Windows, directory junctions and symlinks are reported the same way
without descending into their targets. Directories beyond `MAX_DEPTH` levels and unreadable child directories
produce no children; depth truncation sets `Tree::truncated`. Non-fatal errors
(unreadable child directories, failed metadata or symlink target reads) are
collected in `Tree::errors` as `ScanError` values.

## `Options`

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Options {
    pub hidden: bool,
    pub dirs_only: bool,
    pub include_sizes: bool,
    pub include_metadata: bool,
    pub max_entries: Option<usize>,
    pub skip_dirs: Vec<String>,
}
```

The default is no hidden entries, files and directories, no sizes, no
metadata, no entry limit and no skipped directory names.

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
`Stats`. `metadata` is populated when
`Options::include_metadata` is enabled. `target` is populated for symbolic
links when `read_link` succeeds. `Tree::count` counts listed entries across
the whole tree and excludes the root.

Helpers: `Tree::is_empty()`, `Tree::stats()`, `Tree::max_depth()`;
`Entry::is_dir()`, `Entry::is_file()`, `Entry::is_symlink()`,
`Entry::child_count()`, `Entry::is_empty_dir()`, `Entry::stats()`,
`Entry::total_size()`.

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
metadata reads and failed symlink target reads are stored in `Tree::errors`
instead of aborting the scan; root errors still return `Err` from `scan`.

## `render_text`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Connectors {
    #[default]
    Unicode,
    Ascii,
}

pub fn render_text(tree: &Tree, connectors: Connectors) -> String;
```

The output starts with `tree.root.display()` followed by one line per entry.
Directory children are indented with the selected connector set; symbolic
links append ` -> target`; entries with `size` (files and, with
`include_sizes`, recursive directory totals) append a human-readable size in
bytes, KiB, MiB, GiB or TiB. When `tree.truncated` is true a final line
`... truncated at N entries` is appended. Metadata is not printed by
`render_text`; callers read `Entry::metadata` and `Tree::metadata` directly.

## Guarantees and limits

- No file writes, program execution or network access are performed.
- Only `#![forbid(unsafe_code)]` Rust standard library code is used.
- `scan` never panics on unusual file names: names and targets are converted
  lossily.
- Non-fatal child errors are collected in `Tree::errors`; the root must be
  readable.
- The library does not read file contents, print metadata or serialize JSON
  itself.
- When `max_entries` or `MAX_DEPTH` truncates a scan, sizes and `Stats` cover
  the listed entries only.
