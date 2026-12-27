# Usage

## Scan and print a directory

```rust
use std::path::Path;

use dirrs::{Connectors, Options, render_text, scan};

fn main() -> std::io::Result<()> {
    let tree = scan(Path::new("src"), &Options::default())?;
    println!("{}", render_text(&tree, Connectors::Unicode));
    Ok(())
}
```

`scan` sorts entries by file name at every level by default, skips hidden
entries by default and enforces the default `max_depth` of `MAX_DEPTH` (`64`).
`render_text` prints the root path followed by one line per entry:

```text
src
├── lib.rs
└── scan.rs
```

## Options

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
        include_extensions: vec!["rs".to_string(), ".toml".to_string()],
        exclude_extensions: vec!["lock".to_string()],
        include_names: Vec::new(),
        exclude_names: vec!["*.tmp".to_string()],
        min_size: Some(1),
        max_size: Some(1_048_576),
        sort: SortBy::Size,
        dirs_first: true,
        follow_symlinks: false,
    };
    let tree = scan(Path::new("."), &options)?;
    println!(
        "{} entries, truncated: {} ({:?})",
        tree.count, tree.truncated, tree.truncated_by
    );
    println!("{}", render_text(&tree, Connectors::Ascii));
    let stats = tree.stats();
    println!(
        "{} files, {} directories, {} symlinks, bytes: {:?}",
        stats.files, stats.directories, stats.symlinks, stats.bytes
    );
    Ok(())
}
```

- `hidden` includes names that start with `.` and, on Windows, entries marked
  with the filesystem hidden attribute, and, on macOS, entries with the
  `UF_HIDDEN` flag.
- `dirs_only` lists directories only; files and symlinks are omitted.
- `include_sizes` populates `Entry::size` with file bytes and recursive totals
  of listed files for directories.
- `include_metadata` populates `Entry::metadata` and `Tree::metadata` with
  portable `Metadata` (`len`, `readonly`, optional timestamps). Metadata is
  returned as data; the library does not print it.
- `max_entries` limits listed entries (`None` means no limit); `Some(0)` lists
  no entries and sets `truncated` when visible entries exist.
- `max_files` limits listed regular/followed files (`None` means no limit).
- `max_depth` limits entry depth, where top-level entries are depth `1`
  (`None` means no depth limit). It defaults to `Some(MAX_DEPTH)` (`Some(64)`).
- `skip_dirs` omits directories whose names match an entry; matching applies
  to directory names at any depth.
- `include_extensions` keeps only non-directory entries whose extension matches
  one of the listed values; matching is case-insensitive and a leading dot is
  optional. An empty list disables the filter.
- `exclude_extensions` omits non-directory entries whose extension matches one
  of the listed values, with the same case-insensitive, optional-dot matching.
- `include_names` keeps only non-directory entries whose names match at least
  one glob pattern when the list is non-empty. Patterns support `*` and `?`
  and are matched against entry names.
- `exclude_names` omits files and symlinks whose names match any pattern and
  prunes matching directories; patterns support `*` and `?` and are matched
  against entry names.
- `min_size` and `max_size` are inclusive file byte bounds applied to
  `EntryKind::File` entries. Directories are unaffected; unfollowed symlinks
  are omitted when either bound is set. `None` disables a bound.
- `sort` chooses `SortBy::Name` (ascending, the default), `SortBy::Size`
  (descending) or `SortBy::Modified` (newest first). `Size` sorting uses
  platform metadata size for directories before recursive totals are computed;
  `Size` and `Modified` break ties by file name ascending.
- `dirs_first` places directories before files at each level, preserving the
  selected ordering inside each group.
- `follow_symlinks` is off by default. When off, symbolic links are reported
  as `EntryKind::Symlink` with their target and are not expanded. When on,
  links are classified by their target (directory or file), retain `target`,
  and directory cycles are reported as non-fatal `ScanError` entries instead
  of recursing. On Windows, junctions are reported as symlinks when not
  followed.

When a limit omits visible entries, `Tree::truncated` is true and
`Tree::truncated_by` records the first reason as `Truncation::{Entries, Files,
Depth}` (with lowercase `as_str()` values `"entries"`, `"files"` and
`"depth"`).

## Working with the model

`Tree` holds the root path, top-level `entries`, the total listed `count`, the
`truncated` flag and optional `truncated_by`, optional root `metadata` and
non-fatal `errors`. Each `Entry` has:

- `name`, full `path` and `relative` (`/`-separated) path;
- `kind` as `EntryKind::{Directory, File, Symlink}`;
- optional `size` (file bytes or recursive directory total) and optional
  `metadata`;
- optional `target` for symlinks, retained when a followed link is classified
  by its target;
- `children` for directories.

```rust
use std::path::Path;

use dirrs::{Options, scan};

fn main() -> std::io::Result<()> {
    let tree = scan(
        Path::new("."),
        &Options {
            include_sizes: true,
            include_metadata: true,
            ..Options::default()
        },
    )?;
    let stats = tree.stats();
    println!("depth {}: {} files", tree.max_depth(), stats.files);
    for entry in &tree.entries {
        if entry.is_dir() {
            println!(
                "{} -> {} children, {} bytes",
                entry.relative,
                entry.child_count(),
                entry.total_size().unwrap_or(0)
            );
        }
        if let Some(metadata) = &entry.metadata {
            println!("{}: readonly={}", entry.name, metadata.readonly);
        }
    }
    for error in &tree.errors {
        eprintln!("{error}");
    }
    Ok(())
}
```

`Tree` also provides traversal and lookup helpers over every listed entry:

- `iter()` returns a pre-order `TreeIter`, and `for entry in &tree` yields the
  same pre-order sequence through `IntoIterator for &Tree`.
- `files()`, `directories()` and `symlinks()` filter that pre-order traversal
  by entry kind.
- `find(relative)` looks up an entry by root-relative path using `/`
  separators; backslashes are normalized, leading `./` and surrounding `/`
  are trimmed, and an empty path returns `None`.
- `extension_counts()` returns a `BTreeMap<String, usize>` of listed files by
  lowercase extension; files without an extension are skipped.

```rust
use std::path::Path;

use dirrs::{Options, scan};

fn main() -> std::io::Result<()> {
    let tree = scan(Path::new("."), &Options::default())?;
    println!("{} entries, {} files", tree.count, tree.files().count());
    if let Some(entry) = tree.find("src/main.rs") {
        println!("found {} at relative path {}", entry.name, entry.relative);
    }
    let extensions = tree.extension_counts();
    println!("rust files: {}", extensions.get("rs").copied().unwrap_or(0));
    Ok(())
}
```

## Streaming with `visit`

`visit` delivers each listed entry to a callback in pre-order without building
an owned `Tree`. It shares filtering, sorting, limits, symlink handling and
error collection with `scan`, performs filesystem reads only, and returns a
`WalkSummary`.

```rust
use std::path::Path;

use dirrs::{EntryKind, Options, visit};

fn main() -> std::io::Result<()> {
    let options = Options {
        include_sizes: true,
        ..Options::default()
    };
    let summary = visit(Path::new("."), &options, |entry| {
        let indent = "  ".repeat(entry.depth.saturating_sub(1));
        if entry.kind == EntryKind::Directory {
            println!("{indent}{}/", entry.name);
        } else {
            println!("{indent}{}", entry.name);
        }
    })?;
    println!(
        "{} entries, truncated: {} ({:?})",
        summary.count, summary.truncated, summary.truncated_by
    );
    for error in &summary.errors {
        eprintln!("{error}");
    }
    Ok(())
}
```

Each `VisitEntry` carries `name`, `path`, `relative`, `kind`, `depth`
(top-level entries have depth `1`), `is_last` (last child of its parent),
`ancestors_last` (for each ancestor from outermost to immediate parent,
whether it was the last child of its own parent), optional file `size` when
`include_sizes` is enabled, optional `metadata` and optional symlink `target`.
Directory recursive sizes are not available in streaming mode.
`WalkSummary` contains `count`, `stats`, `truncated`, `truncated_by`, optional
root `metadata` and `errors`.

## Rendering

`render_text` supports `Connectors::Unicode` (`├──`, `└──`, `│`) and
`Connectors::Ascii` (`|--`, `` `-- ``, `|`) and remains a compatibility
wrapper around `render_text_with` with default `RenderOptions`.
`render_text_with` accepts:

- `connectors`: `Connectors::Unicode` (default) or `Connectors::Ascii`.
- `root_label`: custom root label; `None` uses `tree.root.display()`.
- `show_root`: print the root label line before entries; default `true`.
- `show_sizes`: print sizes for entries that carry one; default `true`.
- `size_format`: `SizeFormat::Human` (default: `B`, `KiB`, `MiB`, `GiB`,
  `TiB`) or `SizeFormat::Bytes` (raw bytes with a `B` suffix).
- `dirs_first`: show directories before files at every level, preserving the
  existing order inside each group; default `false`.

```rust
use std::path::Path;

use dirrs::{Connectors, Options, RenderOptions, SizeFormat, render_text_with, scan};

fn main() -> std::io::Result<()> {
    let tree = scan(Path::new("."), &Options::default())?;
    let rendered = render_text_with(
        &tree,
        &RenderOptions {
            connectors: Connectors::Ascii,
            root_label: Some("project".to_string()),
            show_root: true,
            show_sizes: true,
            size_format: SizeFormat::Bytes,
            dirs_first: true,
        },
    );
    println!("{rendered}");
    Ok(())
}
```

`format_size(bytes, format)` formats a byte count with the selected
`SizeFormat`. Trees are limited by `max_entries`, `max_files` and `max_depth`
(which defaults to `MAX_DEPTH = 64`; `None` is unlimited and filtering options
can omit entries independently of limits). When visible entries are omitted,
`Tree::truncated` is true, `Tree::truncated_by` reports the reason, and text
rendering appends `... truncated at N entries`.

Symbolic links are shown as `name -> target`; by default they are not
expanded, while `follow_symlinks` follows links to directories and files and
reports directory cycles as non-fatal errors. Metadata is not included in
rendered text; callers can use it from the tree model in their own output or
serialization.

See the [API reference](04-api.md) for every field and function.
