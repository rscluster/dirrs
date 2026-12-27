// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Text rendering for directory trees.

use crate::scan::{Entry, Tree};

/// Connector glyphs used by [`render_text`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Connectors {
    /// Unicode box-drawing connectors (`├──`, `└──`, `│`).
    #[default]
    Unicode,
    /// ASCII connectors (`|--`, `` `-- ``, `|`).
    Ascii,
}

/// Size formatting used by [`RenderOptions`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SizeFormat {
    /// Binary units (`B`, `KiB`, `MiB`, `GiB`, `TiB`).
    #[default]
    Human,
    /// Raw bytes with a `B` suffix.
    Bytes,
}

/// Options controlling [`render_text_with`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderOptions {
    pub connectors: Connectors,
    /// Custom root label; `None` uses the scanned root path.
    pub root_label: Option<String>,
    /// Print the root label line before the entries.
    pub show_root: bool,
    /// Print sizes for entries that carry a size.
    pub show_sizes: bool,
    pub size_format: SizeFormat,
    /// Show directories before files at every level, preserving the existing
    /// order inside each group.
    pub dirs_first: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            connectors: Connectors::Unicode,
            root_label: None,
            show_root: true,
            show_sizes: true,
            size_format: SizeFormat::Human,
            dirs_first: false,
        }
    }
}

struct Glyphs {
    branch: &'static str,
    last: &'static str,
    vertical: &'static str,
    space: &'static str,
}

const UNICODE: Glyphs = Glyphs {
    branch: "├── ",
    last: "└── ",
    vertical: "│   ",
    space: "    ",
};

const ASCII: Glyphs = Glyphs {
    branch: "|-- ",
    last: "`-- ",
    vertical: "|   ",
    space: "    ",
};

/// Renders `tree` as text starting with the root path followed by one line per
/// entry. File sizes are included when populated by [`crate::scan()`] and a
/// truncation marker is appended when the tree was truncated.
pub fn render_text(tree: &Tree, connectors: Connectors) -> String {
    render_text_with(
        tree,
        &RenderOptions {
            connectors,
            ..RenderOptions::default()
        },
    )
}

/// Renders `tree` using configurable labels, sizes and directory ordering.
pub fn render_text_with(tree: &Tree, options: &RenderOptions) -> String {
    let glyphs = match options.connectors {
        Connectors::Unicode => &UNICODE,
        Connectors::Ascii => &ASCII,
    };
    let mut output = String::new();
    if options.show_root {
        output.push_str(
            &options
                .root_label
                .clone()
                .unwrap_or_else(|| tree.root.display().to_string()),
        );
    }
    render_entries(&tree.entries, "", glyphs, options, &mut output);
    if !options.show_root && output.starts_with('\n') {
        output.remove(0);
    }
    if tree.truncated {
        output.push_str(&format!("\n... truncated at {} entries", tree.count));
    }
    output
}

/// Formats a byte count according to [`SizeFormat`].
pub fn format_size(bytes: u64, format: SizeFormat) -> String {
    match format {
        SizeFormat::Human => human_bytes(bytes),
        SizeFormat::Bytes => format!("{bytes} B"),
    }
}

fn render_entries(
    entries: &[Entry],
    prefix: &str,
    glyphs: &Glyphs,
    options: &RenderOptions,
    output: &mut String,
) {
    let mut ordered: Vec<&Entry> = entries.iter().collect();
    if options.dirs_first {
        ordered.sort_by_key(|entry| !entry.is_dir());
    }
    for (index, entry) in ordered.iter().enumerate() {
        let last = index + 1 == ordered.len();
        let connector = if last { glyphs.last } else { glyphs.branch };
        output.push('\n');
        output.push_str(prefix);
        output.push_str(connector);
        output.push_str(&entry.name);
        if let Some(target) = &entry.target {
            output.push_str(&format!(" -> {}", target.display()));
        }
        if options.show_sizes
            && let Some(size) = entry.size
        {
            output.push_str(&format!("  ({})", format_size(size, options.size_format)));
        }
        if !entry.children.is_empty() {
            let child_prefix = if last {
                format!("{prefix}{}", glyphs.space)
            } else {
                format!("{prefix}{}", glyphs.vertical)
            };
            render_entries(&entry.children, &child_prefix, glyphs, options, output);
        }
    }
}

fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::{EntryKind, Options, scan};

    fn node(
        name: &str,
        relative: &str,
        kind: EntryKind,
        size: Option<u64>,
        children: Vec<Entry>,
    ) -> Entry {
        Entry {
            name: name.to_string(),
            path: std::path::PathBuf::from(relative),
            relative: relative.to_string(),
            kind,
            size,
            metadata: None,
            target: None,
            children,
        }
    }

    #[test]
    fn renders_unicode_and_ascii_trees() {
        let tree = Tree {
            root: std::path::PathBuf::from("/tmp/demo"),
            entries: vec![
                node("a.txt", "a.txt", EntryKind::File, Some(5), Vec::new()),
                node(
                    "src",
                    "src",
                    EntryKind::Directory,
                    None,
                    vec![
                        node("main.rs", "src/main.rs", EntryKind::File, None, Vec::new()),
                        node(
                            "nested",
                            "src/nested",
                            EntryKind::Directory,
                            None,
                            Vec::new(),
                        ),
                    ],
                ),
            ],
            count: 4,
            truncated: false,
            truncated_by: None,
            metadata: None,
            errors: Vec::new(),
        };
        let unicode = render_text(&tree, Connectors::Unicode);
        assert!(unicode.starts_with("/tmp/demo\n"), "{unicode}");
        assert!(unicode.contains("├── a.txt  (5 B)"), "{unicode}");
        assert!(unicode.contains("└── src"), "{unicode}");
        assert!(unicode.contains("    ├── main.rs"), "{unicode}");
        assert!(unicode.contains("    └── nested"), "{unicode}");
        let ascii = render_text(&tree, Connectors::Ascii);
        assert!(ascii.contains("|-- a.txt  (5 B)"), "{ascii}");
        assert!(ascii.contains("`-- src"), "{ascii}");
    }

    #[test]
    fn renders_truncation_marker_and_empty_tree() {
        let tree = Tree {
            root: std::path::PathBuf::from("/tmp/demo"),
            entries: Vec::new(),
            count: 0,
            truncated: true,
            truncated_by: None,
            metadata: None,
            errors: Vec::new(),
        };
        assert_eq!(
            render_text(&tree, Connectors::Unicode),
            "/tmp/demo\n... truncated at 0 entries"
        );
    }

    #[test]
    fn supports_render_options() {
        let tree = Tree {
            root: std::path::PathBuf::from("/tmp/demo"),
            entries: vec![
                node("z.txt", "z.txt", EntryKind::File, Some(5), Vec::new()),
                node("dir", "dir", EntryKind::Directory, None, Vec::new()),
            ],
            count: 2,
            truncated: false,
            truncated_by: None,
            metadata: None,
            errors: Vec::new(),
        };
        let rendered = render_text_with(
            &tree,
            &RenderOptions {
                connectors: Connectors::Ascii,
                root_label: Some("demo".to_string()),
                show_root: true,
                show_sizes: true,
                size_format: SizeFormat::Bytes,
                dirs_first: true,
            },
        );
        assert!(rendered.starts_with("demo\n"), "{rendered}");
        assert!(rendered.contains("|-- dir"), "{rendered}");
        assert!(rendered.contains("`-- z.txt  (5 B)"), "{rendered}");

        let hidden_root = render_text_with(
            &tree,
            &RenderOptions {
                show_root: false,
                show_sizes: false,
                ..RenderOptions::default()
            },
        );
        assert!(!hidden_root.starts_with('\n'), "{hidden_root}");
        assert!(!hidden_root.contains("(5 B)"), "{hidden_root}");
    }

    #[test]
    fn scans_and_renders_a_real_directory() {
        let dir = std::env::temp_dir().join(format!(
            "dirrs-render-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::SystemTime::UNIX_EPOCH)
                .map(|time| time.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(dir.join("sub")).expect("create dir");
        std::fs::write(dir.join("sub/file.txt"), "content").expect("write file");
        let tree = scan(&dir, &Options::default()).expect("scan");
        let rendered = render_text(&tree, Connectors::Unicode);
        assert!(rendered.contains("└── sub"), "{rendered}");
        assert!(rendered.contains("    └── file.txt"), "{rendered}");
        std::fs::remove_dir_all(&dir).expect("remove temp dir");
    }
}
