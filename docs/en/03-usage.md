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

`scan` sorts entries by file name at every level and skips hidden entries by
default. `render_text` prints the root path followed by one line per entry:

```text
src
├── lib.rs
└── scan.rs
```

## Options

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
    println!(
        "{} entries, truncated: {}",
        tree.count, tree.truncated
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
  with the filesystem hidden attribute.
- `dirs_only` lists directories only; files and symlinks are omitted.
- `include_sizes` populates `Entry::size` with file bytes and recursive totals
  for directories.
- `include_metadata` populates `Entry::metadata` and `Tree::metadata` with
  portable `Metadata` (`len`, `readonly`, optional timestamps). Metadata is
  returned as data; the library does not print it.
- `max_entries` limits listed entries; `Some(0)` lists no entries and sets
  `truncated` when visible entries exist.
- `skip_dirs` omits directories whose names match an entry; matching applies
  to directory names at any depth.

## Working with the model

`Tree` holds the root path, top-level `entries`, the total listed `count`, the
`truncated` flag, optional root `metadata` and non-fatal `errors`. Each `Entry`
has:

- `name`, full `path` and `relative` (`/`-separated) path;
- `kind` as `EntryKind::{Directory, File, Symlink}`;
- optional `size` (file bytes or recursive directory total) and optional
  `metadata`;
- optional `target` for symlinks;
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

## Rendering

`render_text` supports `Connectors::Unicode` (`├──`, `└──`, `│`) and
`Connectors::Ascii` (`|--`, `` `-- ``, `|`). Trees are limited by
`Options::max_entries` and the internal `MAX_DEPTH = 64` safety bound; when
visible entries are omitted, `Tree::truncated` is true and text rendering
appends `... truncated at N entries`.

Symbolic links are shown as `name -> target` and never expanded. Metadata is
not included in `render_text` output; callers can use it from the tree model in
their own output or serialization.

See the [API reference](04-api.md) for every field and function.
