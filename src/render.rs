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
    let glyphs = match connectors {
        Connectors::Unicode => &UNICODE,
        Connectors::Ascii => &ASCII,
    };
    let mut output = tree.root.display().to_string();
    render_entries(&tree.entries, "", glyphs, &mut output);
    if tree.truncated {
        output.push_str(&format!("\n... truncated at {} entries", tree.count));
    }
    output
}

fn render_entries(entries: &[Entry], prefix: &str, glyphs: &Glyphs, output: &mut String) {
    for (index, entry) in entries.iter().enumerate() {
        let last = index + 1 == entries.len();
        let connector = if last { glyphs.last } else { glyphs.branch };
        output.push('\n');
        output.push_str(prefix);
        output.push_str(connector);
        output.push_str(&entry.name);
        if let Some(target) = &entry.target {
            output.push_str(&format!(" -> {}", target.display()));
        }
        if let Some(size) = entry.size {
            output.push_str(&format!("  ({})", human_bytes(size)));
        }
        if !entry.children.is_empty() {
            let child_prefix = if last {
                format!("{prefix}{}", glyphs.space)
            } else {
                format!("{prefix}{}", glyphs.vertical)
            };
            render_entries(&entry.children, &child_prefix, glyphs, output);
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
            metadata: None,
            errors: Vec::new(),
        };
        assert_eq!(
            render_text(&tree, Connectors::Unicode),
            "/tmp/demo\n... truncated at 0 entries"
        );
    }

    #[test]
    fn scans_and_renders_a_real_directory() {
        let dir = std::env::temp_dir().join(format!(
            "dirrs-render-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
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
