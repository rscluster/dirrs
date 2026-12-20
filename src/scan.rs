// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Directory tree scanning.
//!
//! The scanner reads directory entries, sorts them deterministically by file
//! name, skips hidden and configured directories, and never follows symbolic
//! links. It performs no writes.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Maximum directory nesting followed by [`scan`] as a safety bound.
pub const MAX_DEPTH: usize = 64;

/// Options controlling [`scan`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Options {
    /// Include hidden entries: names starting with `.` and, on Windows, entries
    /// with the filesystem hidden attribute, or, on macOS, entries with the
    /// `UF_HIDDEN` flag.
    pub hidden: bool,
    /// List directories only, omitting files and symbolic links.
    pub dirs_only: bool,
    /// Populate [`Entry::size`] for files and recursive totals of listed
    /// files for directories.
    pub include_sizes: bool,
    /// Populate [`Entry::metadata`] and [`Tree::metadata`].
    pub include_metadata: bool,
    /// Maximum number of listed entries; `None` means no entry limit.
    pub max_entries: Option<usize>,
    /// Directory names that are not descended into or listed.
    pub skip_dirs: Vec<String>,
}

/// Portable metadata extracted from a filesystem entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata {
    /// Size in bytes as reported by the operating system (for directories this
    /// is platform metadata, not the recursive total).
    pub len: u64,
    /// Whether the permissions mark the entry as read-only.
    pub readonly: bool,
    pub modified: Option<SystemTime>,
    pub accessed: Option<SystemTime>,
    pub created: Option<SystemTime>,
}

impl Metadata {
    /// Builds portable metadata from a `std::fs::Metadata` value.
    pub fn from_std(metadata: &fs::Metadata) -> Self {
        Self {
            len: metadata.len(),
            readonly: metadata.permissions().readonly(),
            modified: metadata.modified().ok(),
            accessed: metadata.accessed().ok(),
            created: metadata.created().ok(),
        }
    }
}

/// Recursive counts and byte totals for a tree or entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub files: usize,
    pub directories: usize,
    pub symlinks: usize,
    /// Sum of file sizes when every included file has a known size; `None`
    /// when sizes were not collected or a file size is unavailable.
    pub bytes: Option<u64>,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            files: 0,
            directories: 0,
            symlinks: 0,
            bytes: Some(0),
        }
    }
}

impl Stats {
    /// Total number of entries counted.
    pub fn entries(&self) -> usize {
        self.files + self.directories + self.symlinks
    }

    /// Accumulates another stats value into this one.
    pub fn add(&mut self, other: Self) {
        self.files += other.files;
        self.directories += other.directories;
        self.symlinks += other.symlinks;
        self.bytes = match (self.bytes, other.bytes) {
            (Some(left), Some(right)) => left.checked_add(right),
            _ => None,
        };
    }
}

/// Non-fatal traversal error attached to [`Tree::errors`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError {
    pub path: PathBuf,
    pub kind: io::ErrorKind,
    pub message: String,
}

impl ScanError {
    fn from_io(path: &Path, error: &io::Error) -> Self {
        Self {
            path: path.to_path_buf(),
            kind: error.kind(),
            message: error.to_string(),
        }
    }
}

impl fmt::Display for ScanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.path.display(), self.message)
    }
}

impl std::error::Error for ScanError {}

/// Kind of entry in a scanned tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Directory,
    File,
    Symlink,
}

impl EntryKind {
    /// Stable lowercase identifier for the entry kind.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Directory => "directory",
            Self::File => "file",
            Self::Symlink => "symlink",
        }
    }
}

/// One entry in a scanned directory tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// File name (lossy UTF-8 representation).
    pub name: String,
    /// Full path of the entry as reached from the scanned root.
    pub path: PathBuf,
    /// Path relative to the scanned root, using `/` separators.
    pub relative: String,
    pub kind: EntryKind,
    /// File size in bytes, or recursive total of listed files in the subtree
    /// for a directory, when [`Options::include_sizes`] is enabled.
    pub size: Option<u64>,
    /// Portable metadata when [`Options::include_metadata`] is enabled.
    pub metadata: Option<Metadata>,
    /// Symbolic link target when [`EntryKind::Symlink`].
    pub target: Option<PathBuf>,
    /// Children for directory entries.
    pub children: Vec<Entry>,
}

impl Entry {
    pub fn is_dir(&self) -> bool {
        self.kind == EntryKind::Directory
    }

    pub fn is_file(&self) -> bool {
        self.kind == EntryKind::File
    }

    pub fn is_symlink(&self) -> bool {
        self.kind == EntryKind::Symlink
    }

    /// Number of direct children.
    pub fn child_count(&self) -> usize {
        self.children.len()
    }

    /// Whether this entry is a directory without children.
    pub fn is_empty_dir(&self) -> bool {
        self.kind == EntryKind::Directory && self.children.is_empty()
    }

    /// Recursive counts and byte total for this entry and its descendants.
    pub fn stats(&self) -> Stats {
        match self.kind {
            EntryKind::File => Stats {
                files: 1,
                bytes: self.size,
                ..Stats::default()
            },
            EntryKind::Symlink => Stats {
                symlinks: 1,
                ..Stats::default()
            },
            EntryKind::Directory => {
                let mut stats = Stats {
                    directories: 1,
                    ..Stats::default()
                };
                for child in &self.children {
                    stats.add(child.stats());
                }
                stats
            }
        }
    }

    /// Recursive byte total (`Entry::stats().bytes`).
    pub fn total_size(&self) -> Option<u64> {
        self.stats().bytes
    }
}

/// Directory tree returned by [`scan`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    /// Directory path passed to [`scan`].
    pub root: PathBuf,
    /// Top-level entries in sorted order.
    pub entries: Vec<Entry>,
    /// Number of entries listed across the whole tree (root excluded).
    pub count: usize,
    /// Whether visible entries were omitted by the entry or depth limit.
    pub truncated: bool,
    /// Metadata of the root directory when [`Options::include_metadata`] is
    /// enabled.
    pub metadata: Option<Metadata>,
    /// Non-fatal traversal errors (for example unreadable child directories).
    pub errors: Vec<ScanError>,
}

impl Tree {
    /// Whether the root has no listed entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Recursive counts and byte totals for all listed entries.
    pub fn stats(&self) -> Stats {
        let mut stats = Stats::default();
        for entry in &self.entries {
            stats.add(entry.stats());
        }
        stats
    }

    /// Maximum entry nesting level (top-level entries are depth 1; empty trees
    /// have depth 0).
    pub fn max_depth(&self) -> usize {
        fn depth(entries: &[Entry], current: usize) -> usize {
            let mut maximum = current;
            for entry in entries {
                let next = current + 1;
                maximum = maximum.max(next);
                if !entry.children.is_empty() {
                    maximum = maximum.max(depth(&entry.children, next));
                }
            }
            maximum
        }
        depth(&self.entries, 0)
    }
}

struct State<'a> {
    options: &'a Options,
    remaining: Option<usize>,
    count: usize,
    truncated: bool,
    errors: Vec<ScanError>,
}

/// Scans `root` recursively and returns its directory tree.
///
/// Entries are sorted by file name. Hidden entries are skipped unless
/// [`Options::hidden`] is set, directory names listed in
/// [`Options::skip_dirs`] are omitted, and symbolic links are reported as
/// [`EntryKind::Symlink`] without being followed. Non-fatal child errors are
/// collected in [`Tree::errors`]. Returns an error when `root` is missing, not
/// a directory or cannot be read.
pub fn scan(root: &Path, options: &Options) -> io::Result<Tree> {
    if !root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            format!("'{}' is not a directory", root.display()),
        ));
    }
    let metadata = if options.include_metadata {
        Some(Metadata::from_std(&fs::metadata(root)?))
    } else {
        None
    };
    let _ = fs::read_dir(root)?;
    let mut state = State {
        options,
        remaining: options.max_entries,
        count: 0,
        truncated: false,
        errors: Vec::new(),
    };
    let entries = scan_dir(root, "", 0, &mut state);
    Ok(Tree {
        root: root.to_path_buf(),
        entries,
        count: state.count,
        truncated: state.truncated,
        metadata,
        errors: state.errors,
    })
}

fn scan_dir(dir: &Path, relative_prefix: &str, depth: usize, state: &mut State<'_>) -> Vec<Entry> {
    if depth > MAX_DEPTH {
        state.truncated = true;
        return Vec::new();
    }
    let read_dir = match fs::read_dir(dir) {
        Ok(read_dir) => read_dir,
        Err(error) => {
            state.errors.push(ScanError::from_io(dir, &error));
            return Vec::new();
        }
    };
    let mut raw: Vec<_> = read_dir.flatten().collect();
    raw.sort_by_key(|entry| entry.file_name());
    let mut entries = Vec::new();
    for dir_entry in raw {
        if state.truncated {
            break;
        }
        let name = dir_entry.file_name().to_string_lossy().to_string();
        if !state.options.hidden && crate::platform::is_hidden(&name, &dir_entry) {
            continue;
        }
        let file_type = match dir_entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                state
                    .errors
                    .push(ScanError::from_io(&dir_entry.path(), &error));
                continue;
            }
        };
        let is_dir = file_type.is_dir();
        if is_dir && state.options.skip_dirs.iter().any(|skip| skip == &name) {
            continue;
        }
        if state.options.dirs_only && !is_dir {
            continue;
        }
        if state.remaining == Some(0) {
            state.truncated = true;
            break;
        }
        if let Some(remaining) = state.remaining.as_mut() {
            *remaining -= 1;
        }
        let relative = if relative_prefix.is_empty() {
            name.clone()
        } else {
            format!("{relative_prefix}/{name}")
        };
        let path = dir_entry.path();
        let kind = if is_dir {
            EntryKind::Directory
        } else if file_type.is_symlink() {
            EntryKind::Symlink
        } else {
            EntryKind::File
        };
        let raw_metadata = if state.options.include_sizes || state.options.include_metadata {
            match fs::symlink_metadata(&path) {
                Ok(metadata) => Some(metadata),
                Err(error) => {
                    state.errors.push(ScanError::from_io(&path, &error));
                    None
                }
            }
        } else {
            None
        };
        let mut entry = Entry {
            name,
            path: path.clone(),
            relative: relative.clone(),
            kind,
            size: None,
            metadata: if state.options.include_metadata {
                raw_metadata.as_ref().map(Metadata::from_std)
            } else {
                None
            },
            target: None,
            children: Vec::new(),
        };
        match kind {
            EntryKind::Directory => {
                state.count += 1;
                entry.children = scan_dir(&path, &relative, depth + 1, state);
                if state.options.include_sizes {
                    entry.size = directory_size(&entry.children);
                }
            }
            EntryKind::File => {
                if state.options.include_sizes {
                    entry.size = raw_metadata.as_ref().map(|metadata| metadata.len());
                }
                state.count += 1;
            }
            EntryKind::Symlink => {
                match fs::read_link(&path) {
                    Ok(target) => entry.target = Some(target),
                    Err(error) => state.errors.push(ScanError::from_io(&path, &error)),
                }
                state.count += 1;
            }
        }
        entries.push(entry);
    }
    entries
}

fn directory_size(children: &[Entry]) -> Option<u64> {
    let mut total = 0u64;
    for child in children {
        let size = match child.kind {
            EntryKind::File | EntryKind::Directory => child.size?,
            EntryKind::Symlink => 0,
        };
        total = total.checked_add(size)?;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "dirrs-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|time| time.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn sample_tree() -> PathBuf {
        let dir = temp_dir("sample");
        fs::create_dir_all(dir.join("src/nested")).expect("create dirs");
        fs::create_dir_all(dir.join(".hidden-dir")).expect("create hidden dir");
        fs::create_dir_all(dir.join("target")).expect("create target");
        fs::create_dir_all(dir.join("empty")).expect("create empty dir");
        fs::write(dir.join("a.txt"), "hello").expect("write a");
        fs::write(dir.join(".hidden"), "secret").expect("write hidden");
        fs::write(dir.join("src/main.rs"), "fn main() {}\n").expect("write main");
        fs::write(dir.join("src/nested/b.txt"), "nested").expect("write b");
        fs::write(dir.join(".hidden-dir/file"), "hidden").expect("write hidden file");
        fs::write(dir.join("target/build"), "ignored").expect("write target");
        dir
    }

    #[test]
    fn scans_nested_directories_and_skips_hidden_and_configured_dirs() {
        let dir = sample_tree();
        let options = Options {
            skip_dirs: vec!["target".to_string()],
            ..Options::default()
        };
        let tree = scan(&dir, &options).expect("scan");
        assert_eq!(tree.root, dir);
        assert!(!tree.truncated);
        assert_eq!(tree.count, 6);
        let names: Vec<&str> = tree
            .entries
            .iter()
            .map(|entry| entry.name.as_str())
            .collect();
        assert_eq!(names, vec!["a.txt", "empty", "src"]);
        assert_eq!(tree.entries[0].kind, EntryKind::File);
        assert_eq!(tree.entries[0].relative, "a.txt");
        assert_eq!(tree.entries[1].kind, EntryKind::Directory);
        assert!(tree.entries[1].is_empty_dir());
        assert_eq!(tree.entries[2].kind, EntryKind::Directory);
        assert_eq!(tree.entries[2].children.len(), 2);
        assert_eq!(tree.entries[2].children[1].relative, "src/nested");
        assert_eq!(
            tree.entries[2].children[1].children[0].relative,
            "src/nested/b.txt"
        );
        assert!(tree.errors.is_empty());
        assert_eq!(tree.max_depth(), 3);
        assert_eq!(tree.stats().entries(), 6);
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn includes_hidden_and_only_directories_when_requested() {
        let dir = sample_tree();
        let options = Options {
            hidden: true,
            dirs_only: true,
            skip_dirs: vec!["target".to_string()],
            ..Options::default()
        };
        let tree = scan(&dir, &options).expect("scan");
        let names: Vec<&str> = tree
            .entries
            .iter()
            .map(|entry| entry.name.as_str())
            .collect();
        assert_eq!(names, vec![".hidden-dir", "empty", "src"]);
        assert!(
            tree.entries
                .iter()
                .all(|entry| entry.kind == EntryKind::Directory)
        );
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn collects_sizes_and_recursive_directory_totals() {
        let dir = sample_tree();
        let options = Options {
            include_sizes: true,
            max_entries: Some(2),
            ..Options::default()
        };
        let tree = scan(&dir, &options).expect("scan");
        assert_eq!(tree.count, 2);
        assert!(tree.truncated);
        assert_eq!(tree.entries[0].size, Some(5));

        let options = Options {
            include_sizes: true,
            ..Options::default()
        };
        let full = scan(&dir, &options).expect("scan");
        assert!(!full.truncated);
        let src = full
            .entries
            .iter()
            .find(|entry| entry.name == "src")
            .expect("src");
        assert_eq!(src.child_count(), 2);
        assert_eq!(src.size, Some(19));
        assert_eq!(src.total_size(), Some(19));
        let stats = full.stats();
        assert_eq!(stats.files, 4);
        assert_eq!(stats.directories, 4);
        assert_eq!(stats.symlinks, 0);
        assert_eq!(stats.bytes, Some(31));
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn includes_portable_metadata_when_requested() {
        let dir = sample_tree();
        let options = Options {
            include_metadata: true,
            include_sizes: true,
            ..Options::default()
        };
        let tree = scan(&dir, &options).expect("scan");
        let root_metadata = tree.metadata.as_ref().expect("root metadata");
        assert!(root_metadata.modified.is_some());
        let file = tree
            .entries
            .iter()
            .find(|entry| entry.name == "a.txt")
            .expect("a.txt");
        let metadata = file.metadata.as_ref().expect("file metadata");
        assert_eq!(metadata.len, 5);
        assert_eq!(file.size, Some(5));
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn zero_limit_marks_truncated_when_entries_exist() {
        let dir = sample_tree();
        let options = Options {
            max_entries: Some(0),
            ..Options::default()
        };
        let tree = scan(&dir, &options).expect("scan");
        assert!(tree.entries.is_empty());
        assert!(tree.is_empty());
        assert_eq!(tree.count, 0);
        assert!(tree.truncated);
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn rejects_missing_or_non_directory_roots() {
        let dir = sample_tree();
        let error = scan(&dir.join("missing"), &Options::default()).expect_err("missing");
        assert_eq!(error.kind(), io::ErrorKind::NotADirectory);
        let error = scan(&dir.join("a.txt"), &Options::default()).expect_err("file");
        assert_eq!(error.kind(), io::ErrorKind::NotADirectory);
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn exposes_entry_helpers_and_scan_error_display() {
        let file = Entry {
            name: "x".to_string(),
            path: PathBuf::from("x"),
            relative: "x".to_string(),
            kind: EntryKind::File,
            size: None,
            metadata: None,
            target: None,
            children: Vec::new(),
        };
        assert!(file.is_file());
        assert!(!file.is_dir());
        assert!(!file.is_symlink());
        assert_eq!(file.child_count(), 0);
        let error = ScanError {
            path: PathBuf::from("/tmp/x"),
            kind: io::ErrorKind::PermissionDenied,
            message: "permission denied".to_string(),
        };
        assert_eq!(error.to_string(), "/tmp/x: permission denied");
    }

    #[cfg(windows)]
    #[test]
    fn skips_attribute_hidden_entries_unless_requested() {
        let dir = temp_dir("hidden-attr");
        fs::write(dir.join("visible.txt"), "visible").expect("write visible");
        let hidden = dir.join("hidden.txt");
        fs::write(&hidden, "hidden").expect("write hidden");
        let status = std::process::Command::new("attrib")
            .arg("+h")
            .arg(&hidden)
            .status()
            .expect("run attrib");
        assert!(status.success(), "attrib +h failed");

        let tree = scan(&dir, &Options::default()).expect("scan");
        let names: Vec<&str> = tree
            .entries
            .iter()
            .map(|entry| entry.name.as_str())
            .collect();
        assert_eq!(names, vec!["visible.txt"]);

        let options = Options {
            hidden: true,
            ..Options::default()
        };
        let tree = scan(&dir, &options).expect("scan hidden");
        let names: Vec<&str> = tree
            .entries
            .iter()
            .map(|entry| entry.name.as_str())
            .collect();
        assert_eq!(names, vec!["hidden.txt", "visible.txt"]);
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[cfg(windows)]
    #[test]
    fn reports_junctions_without_following_them() {
        let dir = sample_tree();
        let junction = dir.join("junction-to-src");
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&junction)
            .arg(dir.join("src"))
            .status()
            .expect("run mklink");
        assert!(status.success(), "mklink /J failed");

        let tree = scan(&dir, &Options::default()).expect("scan");
        let link = tree
            .entries
            .iter()
            .find(|entry| entry.name == "junction-to-src")
            .expect("junction entry");
        assert_eq!(link.kind, EntryKind::Symlink);
        assert!(link.is_symlink());
        assert!(link.children.is_empty());
        assert!(link.target.is_some());
        fs::remove_dir(&junction).expect("remove junction");
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[cfg(unix)]
    #[test]
    fn reports_symlinks_without_following_them() {
        let dir = sample_tree();
        std::os::unix::fs::symlink("src", dir.join("link-to-src")).expect("symlink");
        let tree = scan(&dir, &Options::default()).expect("scan");
        let link = tree
            .entries
            .iter()
            .find(|entry| entry.name == "link-to-src")
            .expect("symlink entry");
        assert_eq!(link.kind, EntryKind::Symlink);
        assert!(link.is_symlink());
        assert_eq!(link.target.as_deref(), Some(Path::new("src")));
        assert!(link.children.is_empty());
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }
}
