// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Directory tree scanning.
//!
//! The scanner reads directory entries, sorts them deterministically, skips
//! hidden and configured directories, applies optional filters, and performs
//! no writes. Symbolic links are reported as links unless
//! [`Options::follow_symlinks`] is enabled.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Maximum directory nesting followed by [`scan`] as a safety bound.
pub const MAX_DEPTH: usize = 64;

/// Ordering applied to entries at each directory level.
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

/// Reason a traversal stopped early.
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
    /// Stable lowercase identifier for the truncation reason.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Entries => "entries",
            Self::Files => "files",
            Self::Depth => "depth",
        }
    }
}

/// Options controlling [`scan`] and [`visit`].
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// Maximum number of listed regular files; `None` means no file limit.
    pub max_files: Option<usize>,
    /// Maximum entry depth (top-level entries are depth 1); `None` means no
    /// depth limit. Defaults to `Some(MAX_DEPTH)`.
    pub max_depth: Option<usize>,
    /// Directory names that are not descended into or listed.
    pub skip_dirs: Vec<String>,
    /// When non-empty, only non-directory entries with one of these case-
    /// insensitive extensions are listed. A leading dot is optional.
    pub include_extensions: Vec<String>,
    /// Non-directory entries with one of these case-insensitive extensions
    /// are omitted. A leading dot is optional.
    pub exclude_extensions: Vec<String>,
    /// Glob patterns (`*`, `?`) matched against non-directory entry names.
    /// When non-empty, only matching non-directory entries are listed.
    pub include_names: Vec<String>,
    /// Glob patterns (`*`, `?`) matched against entry names. Matching files
    /// and symbolic links are omitted; matching directories are pruned.
    pub exclude_names: Vec<String>,
    /// Minimum size in bytes for regular/followed files (inclusive).
    pub min_size: Option<u64>,
    /// Maximum size in bytes for regular/followed files (inclusive).
    pub max_size: Option<u64>,
    /// Entry ordering at each directory level.
    pub sort: SortBy,
    /// Place directories before files at each level, preserving the selected
    /// ordering inside each group.
    pub dirs_first: bool,
    /// Follow symbolic links to directories and files. Directory cycles are
    /// detected and reported as non-fatal errors.
    pub follow_symlinks: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            hidden: false,
            dirs_only: false,
            include_sizes: false,
            include_metadata: false,
            max_entries: None,
            max_files: None,
            max_depth: Some(MAX_DEPTH),
            skip_dirs: Vec::new(),
            include_extensions: Vec::new(),
            exclude_extensions: Vec::new(),
            include_names: Vec::new(),
            exclude_names: Vec::new(),
            min_size: None,
            max_size: None,
            sort: SortBy::Name,
            dirs_first: false,
            follow_symlinks: false,
        }
    }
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

    fn cycle(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            kind: io::ErrorKind::Other,
            message: "symbolic link cycle detected".to_string(),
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
    /// Symbolic link target when the entry was reached through a link and the
    /// target can be read.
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
    /// Whether visible entries were omitted by an entry, file or depth limit.
    pub truncated: bool,
    /// First limit that caused truncation.
    pub truncated_by: Option<Truncation>,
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

    /// Pre-order iterator over every listed entry.
    pub fn iter(&self) -> TreeIter<'_> {
        TreeIter::new(&self.entries)
    }

    /// Iterator over listed regular/followed files.
    pub fn files(&self) -> impl Iterator<Item = &Entry> + '_ {
        self.iter().filter(|entry| entry.is_file())
    }

    /// Iterator over listed directories.
    pub fn directories(&self) -> impl Iterator<Item = &Entry> + '_ {
        self.iter().filter(|entry| entry.is_dir())
    }

    /// Iterator over listed symbolic links.
    pub fn symlinks(&self) -> impl Iterator<Item = &Entry> + '_ {
        self.iter().filter(|entry| entry.is_symlink())
    }

    /// Finds an entry by root-relative path using `/` separators.
    pub fn find(&self, relative: &str) -> Option<&Entry> {
        let normalized = relative
            .replace('\\', "/")
            .trim_start_matches("./")
            .trim_matches('/')
            .to_string();
        if normalized.is_empty() {
            return None;
        }
        self.iter().find(|entry| entry.relative == normalized)
    }

    /// Counts listed files by lowercase extension; files without an extension
    /// are skipped.
    pub fn extension_counts(&self) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for entry in self.files() {
            if let Some(extension) = Path::new(&entry.name)
                .extension()
                .and_then(|value| value.to_str())
            {
                let extension = extension.to_ascii_lowercase();
                *counts.entry(extension).or_insert(0) += 1;
            }
        }
        counts
    }
}

impl<'a> IntoIterator for &'a Tree {
    type Item = &'a Entry;
    type IntoIter = TreeIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Pre-order iterator returned by [`Tree::iter`].
pub struct TreeIter<'a> {
    stack: Vec<&'a Entry>,
}

impl<'a> TreeIter<'a> {
    fn new(entries: &'a [Entry]) -> Self {
        let mut stack = Vec::with_capacity(entries.len());
        for entry in entries.iter().rev() {
            stack.push(entry);
        }
        Self { stack }
    }
}

impl<'a> Iterator for TreeIter<'a> {
    type Item = &'a Entry;

    fn next(&mut self) -> Option<Self::Item> {
        let entry = self.stack.pop()?;
        for child in entry.children.iter().rev() {
            self.stack.push(child);
        }
        Some(entry)
    }
}

/// One entry delivered by [`visit`] in pre-order.
#[derive(Debug)]
pub struct VisitEntry<'a> {
    pub name: &'a str,
    pub path: &'a Path,
    pub relative: &'a str,
    pub kind: EntryKind,
    /// Entry depth; top-level entries have depth 1.
    pub depth: usize,
    /// Whether this entry is the last child of its parent.
    pub is_last: bool,
    /// For each ancestor from the outermost to the immediate parent, whether
    /// that ancestor was the last child of its own parent.
    pub ancestors_last: &'a [bool],
    /// Size in bytes for regular/followed files when
    /// [`Options::include_sizes`] is enabled. Directory recursive totals are
    /// not available while streaming.
    pub size: Option<u64>,
    pub metadata: Option<&'a Metadata>,
    pub target: Option<&'a Path>,
}

/// Summary returned by [`visit`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkSummary {
    /// Number of entries delivered to the visitor.
    pub count: usize,
    /// Counts and byte totals of delivered entries.
    pub stats: Stats,
    /// Whether an entry, file or depth limit omitted visible entries.
    pub truncated: bool,
    /// First limit that caused truncation.
    pub truncated_by: Option<Truncation>,
    /// Metadata of the root when [`Options::include_metadata`] is enabled.
    pub metadata: Option<Metadata>,
    /// Non-fatal traversal errors.
    pub errors: Vec<ScanError>,
}

struct Candidate {
    name: String,
    path: PathBuf,
    relative: String,
    kind: EntryKind,
    is_dir: bool,
    size: Option<u64>,
    metadata: Option<Metadata>,
    target: Option<PathBuf>,
    raw_metadata: Option<fs::Metadata>,
}

struct State<'a> {
    options: &'a Options,
    remaining_entries: Option<usize>,
    remaining_files: Option<usize>,
    count: usize,
    stats: Stats,
    truncated: bool,
    truncated_by: Option<Truncation>,
    stop: bool,
    errors: Vec<ScanError>,
    ancestors: Vec<PathBuf>,
    ancestors_last: Vec<bool>,
}

impl<'a> State<'a> {
    fn new(options: &'a Options, root: &Path) -> Self {
        let ancestors = if options.follow_symlinks {
            vec![fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf())]
        } else {
            Vec::new()
        };
        Self {
            options,
            remaining_entries: options.max_entries,
            remaining_files: options.max_files,
            count: 0,
            stats: Stats::default(),
            truncated: false,
            truncated_by: None,
            stop: false,
            errors: Vec::new(),
            ancestors,
            ancestors_last: Vec::new(),
        }
    }

    fn mark(&mut self, reason: Truncation) {
        self.truncated = true;
        if self.truncated_by.is_none() {
            self.truncated_by = Some(reason);
        }
    }

    fn accept(&mut self, kind: EntryKind, size: Option<u64>) {
        self.count += 1;
        match kind {
            EntryKind::Directory => self.stats.directories += 1,
            EntryKind::Symlink => self.stats.symlinks += 1,
            EntryKind::File => {
                self.stats.files += 1;
                self.stats.bytes = match (self.stats.bytes, size) {
                    (Some(total), Some(size)) => total.checked_add(size),
                    _ => None,
                };
            }
        }
    }

    fn limits_reached(&mut self, kind: EntryKind) -> bool {
        if self.remaining_entries == Some(0) {
            self.mark(Truncation::Entries);
            self.stop = true;
            return true;
        }
        if kind == EntryKind::File && self.remaining_files == Some(0) {
            self.mark(Truncation::Files);
            self.stop = true;
            return true;
        }
        if let Some(remaining) = self.remaining_entries.as_mut() {
            *remaining -= 1;
        }
        if kind == EntryKind::File
            && let Some(remaining) = self.remaining_files.as_mut()
        {
            *remaining -= 1;
        }
        false
    }
}

/// Scans `root` recursively and returns its directory tree.
///
/// Entries are sorted according to [`Options::sort`] (by default, file name).
/// Hidden entries are skipped unless [`Options::hidden`] is set, directory
/// names listed in [`Options::skip_dirs`] are omitted, optional filters are
/// applied, and symbolic links are reported as [`EntryKind::Symlink`] without
/// being followed unless [`Options::follow_symlinks`] is set. Non-fatal child
/// errors are collected in [`Tree::errors`]. Returns an error when `root` is
/// missing, not a directory or cannot be read.
pub fn scan(root: &Path, options: &Options) -> io::Result<Tree> {
    validate_root(root)?;
    let metadata = if options.include_metadata {
        Some(Metadata::from_std(&fs::metadata(root)?))
    } else {
        None
    };
    let mut state = State::new(options, root);
    let entries = scan_dir(root, "", 1, &mut state);
    Ok(Tree {
        root: root.to_path_buf(),
        entries,
        count: state.count,
        truncated: state.truncated,
        truncated_by: state.truncated_by,
        metadata,
        errors: state.errors,
    })
}

/// Visits `root` in pre-order without building an owned [`Tree`].
///
/// This is the streaming companion to [`scan`]: it shares filtering, sorting,
/// limits, symlink handling and error collection, and delivers each listed
/// entry to `visitor` as it is discovered. Directory recursive sizes are not
/// available in streaming mode; [`VisitEntry::size`] carries file sizes when
/// [`Options::include_sizes`] is enabled.
pub fn visit<F>(root: &Path, options: &Options, mut visitor: F) -> io::Result<WalkSummary>
where
    F: FnMut(&VisitEntry<'_>),
{
    validate_root(root)?;
    let metadata = if options.include_metadata {
        Some(Metadata::from_std(&fs::metadata(root)?))
    } else {
        None
    };
    let mut state = State::new(options, root);
    visit_dir(root, "", 1, &mut state, &mut visitor);
    Ok(WalkSummary {
        count: state.count,
        stats: state.stats,
        truncated: state.truncated,
        truncated_by: state.truncated_by,
        metadata,
        errors: state.errors,
    })
}

fn validate_root(root: &Path) -> io::Result<()> {
    if !root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            format!("'{}' is not a directory", root.display()),
        ));
    }
    let _ = fs::read_dir(root)?;
    Ok(())
}

fn scan_dir(dir: &Path, relative_prefix: &str, depth: usize, state: &mut State<'_>) -> Vec<Entry> {
    if state.options.max_depth.is_some_and(|max| depth > max) {
        if dir_has_candidate(dir, state.options) {
            state.mark(Truncation::Depth);
        }
        return Vec::new();
    }
    let candidates = prepare_dir(dir, relative_prefix, state.options, &mut state.errors);
    let mut entries = Vec::new();
    for candidate in candidates {
        if state.stop {
            break;
        }
        if state.limits_reached(candidate.kind) {
            break;
        }
        let path = candidate.path.clone();
        let relative = candidate.relative.clone();
        let kind = candidate.kind;
        let size = candidate.size;
        let target = candidate.target.clone();
        let metadata = candidate.metadata.clone();
        state.accept(kind, size);
        let mut entry = Entry {
            name: candidate.name,
            path: path.clone(),
            relative: relative.clone(),
            kind,
            size: if state.options.include_sizes && kind == EntryKind::File {
                size
            } else {
                None
            },
            metadata,
            target,
            children: Vec::new(),
        };
        if kind == EntryKind::Directory {
            entry.children = descend_scan(&path, &relative, depth + 1, state);
            if state.options.include_sizes {
                entry.size = directory_size(&entry.children);
            }
        }
        entries.push(entry);
    }
    entries
}

fn visit_dir<F>(
    dir: &Path,
    relative_prefix: &str,
    depth: usize,
    state: &mut State<'_>,
    visitor: &mut F,
) where
    F: FnMut(&VisitEntry<'_>),
{
    if state.options.max_depth.is_some_and(|max| depth > max) {
        if dir_has_candidate(dir, state.options) {
            state.mark(Truncation::Depth);
        }
        return;
    }
    let candidates = prepare_dir(dir, relative_prefix, state.options, &mut state.errors);
    let total = candidates.len();
    for (index, candidate) in candidates.into_iter().enumerate() {
        if state.stop {
            break;
        }
        if state.limits_reached(candidate.kind) {
            break;
        }
        let is_last = index + 1 == total;
        state.accept(candidate.kind, candidate.size);
        {
            let entry = VisitEntry {
                name: &candidate.name,
                path: &candidate.path,
                relative: &candidate.relative,
                kind: candidate.kind,
                depth,
                is_last,
                ancestors_last: &state.ancestors_last,
                size: if state.options.include_sizes && candidate.kind == EntryKind::File {
                    candidate.size
                } else {
                    None
                },
                metadata: candidate.metadata.as_ref(),
                target: candidate.target.as_deref(),
            };
            visitor(&entry);
        }
        if candidate.kind == EntryKind::Directory {
            state.ancestors_last.push(is_last);
            descend_visit(
                &candidate.path,
                &candidate.relative,
                depth + 1,
                state,
                visitor,
            );
            state.ancestors_last.pop();
        }
    }
}

fn descend_scan(
    path: &Path,
    relative: &str,
    next_depth: usize,
    state: &mut State<'_>,
) -> Vec<Entry> {
    if state.options.follow_symlinks {
        let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if state
            .ancestors
            .iter()
            .any(|ancestor| ancestor == &canonical)
        {
            state.errors.push(ScanError::cycle(path));
            return Vec::new();
        }
        state.ancestors.push(canonical);
        let children = scan_dir(path, relative, next_depth, state);
        state.ancestors.pop();
        children
    } else {
        scan_dir(path, relative, next_depth, state)
    }
}

fn descend_visit<F>(
    path: &Path,
    relative: &str,
    next_depth: usize,
    state: &mut State<'_>,
    visitor: &mut F,
) where
    F: FnMut(&VisitEntry<'_>),
{
    if state.options.follow_symlinks {
        let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if state
            .ancestors
            .iter()
            .any(|ancestor| ancestor == &canonical)
        {
            state.errors.push(ScanError::cycle(path));
            return;
        }
        state.ancestors.push(canonical);
        visit_dir(path, relative, next_depth, state, visitor);
        state.ancestors.pop();
    } else {
        visit_dir(path, relative, next_depth, state, visitor);
    }
}

fn prepare_dir(
    dir: &Path,
    relative_prefix: &str,
    options: &Options,
    errors: &mut Vec<ScanError>,
) -> Vec<Candidate> {
    let read_dir = match fs::read_dir(dir) {
        Ok(read_dir) => read_dir,
        Err(error) => {
            errors.push(ScanError::from_io(dir, &error));
            return Vec::new();
        }
    };
    let mut raw = Vec::new();
    for item in read_dir {
        match item {
            Ok(entry) => raw.push(entry),
            Err(error) => errors.push(ScanError::from_io(dir, &error)),
        }
    }
    raw.sort_by_key(|entry| entry.file_name());
    let needs_metadata = options.include_sizes
        || options.include_metadata
        || options.sort != SortBy::Name
        || options.min_size.is_some()
        || options.max_size.is_some();
    let mut candidates = Vec::new();
    for dir_entry in raw {
        let name = dir_entry.file_name().to_string_lossy().to_string();
        if !options.hidden && crate::platform::is_hidden(&name, &dir_entry) {
            continue;
        }
        let file_type = match dir_entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                errors.push(ScanError::from_io(&dir_entry.path(), &error));
                continue;
            }
        };
        let path = dir_entry.path();
        let relative = if relative_prefix.is_empty() {
            name.clone()
        } else {
            format!("{relative_prefix}/{name}")
        };
        let raw_symlink = file_type.is_symlink();
        let mut target = None;
        let mut followed_metadata = None;
        if raw_symlink {
            match fs::read_link(&path) {
                Ok(value) => target = Some(value),
                Err(error) => errors.push(ScanError::from_io(&path, &error)),
            }
            if options.follow_symlinks
                && let Ok(metadata) = fs::metadata(&path)
            {
                followed_metadata = Some(metadata);
            }
        }
        let kind = if let Some(metadata) = &followed_metadata {
            if metadata.is_dir() {
                EntryKind::Directory
            } else if metadata.is_file() {
                EntryKind::File
            } else {
                EntryKind::Symlink
            }
        } else if file_type.is_dir() {
            EntryKind::Directory
        } else if raw_symlink {
            EntryKind::Symlink
        } else {
            EntryKind::File
        };
        let raw_metadata = if needs_metadata {
            if let Some(metadata) = followed_metadata {
                Some(metadata)
            } else {
                match fs::symlink_metadata(&path) {
                    Ok(metadata) => Some(metadata),
                    Err(error) => {
                        errors.push(ScanError::from_io(&path, &error));
                        None
                    }
                }
            }
        } else {
            None
        };
        let is_dir = kind == EntryKind::Directory;
        if is_dir {
            if options.skip_dirs.iter().any(|skip| skip == &name) {
                continue;
            }
            if matches_any(&options.exclude_names, &name) {
                continue;
            }
        } else {
            if options.dirs_only {
                continue;
            }
            if matches_any(&options.exclude_names, &name) {
                continue;
            }
            if !options.include_names.is_empty() && !matches_any(&options.include_names, &name) {
                continue;
            }
            if !extension_allowed(&name, options) {
                continue;
            }
            if options.min_size.is_some() || options.max_size.is_some() {
                if kind != EntryKind::File {
                    continue;
                }
                let Some(size) = raw_metadata.as_ref().map(|metadata| metadata.len()) else {
                    continue;
                };
                if options.min_size.is_some_and(|minimum| size < minimum) {
                    continue;
                }
                if options.max_size.is_some_and(|maximum| size > maximum) {
                    continue;
                }
            }
        }
        let size = if options.include_sizes && kind == EntryKind::File {
            raw_metadata.as_ref().map(|metadata| metadata.len())
        } else {
            None
        };
        let metadata = if options.include_metadata {
            raw_metadata.as_ref().map(Metadata::from_std)
        } else {
            None
        };
        candidates.push(Candidate {
            name,
            path,
            relative,
            kind,
            is_dir,
            size,
            metadata,
            target,
            raw_metadata: if options.sort != SortBy::Name {
                raw_metadata
            } else {
                None
            },
        });
    }
    if options.sort != SortBy::Name || options.dirs_first {
        candidates.sort_by(|left, right| compare_candidates(left, right, options));
    }
    candidates
}

fn compare_candidates(
    left: &Candidate,
    right: &Candidate,
    options: &Options,
) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    if options.dirs_first {
        let order = right.is_dir.cmp(&left.is_dir);
        if order != Ordering::Equal {
            return order;
        }
    }
    match options.sort {
        SortBy::Name => left.name.cmp(&right.name),
        SortBy::Size => {
            let left_size = left
                .raw_metadata
                .as_ref()
                .map_or(0, |metadata| metadata.len());
            let right_size = right
                .raw_metadata
                .as_ref()
                .map_or(0, |metadata| metadata.len());
            right_size
                .cmp(&left_size)
                .then_with(|| left.name.cmp(&right.name))
        }
        SortBy::Modified => {
            let left_time = left
                .raw_metadata
                .as_ref()
                .and_then(|meta| meta.modified().ok());
            let right_time = right
                .raw_metadata
                .as_ref()
                .and_then(|meta| meta.modified().ok());
            right_time
                .cmp(&left_time)
                .then_with(|| left.name.cmp(&right.name))
        }
    }
}

fn dir_has_candidate(dir: &Path, options: &Options) -> bool {
    let Ok(read_dir) = fs::read_dir(dir) else {
        return false;
    };
    for item in read_dir.flatten() {
        let name = item.file_name().to_string_lossy().to_string();
        if !options.hidden && crate::platform::is_hidden(&name, &item) {
            continue;
        }
        let Ok(file_type) = item.file_type() else {
            continue;
        };
        let is_dir = file_type.is_dir();
        if is_dir {
            if options.skip_dirs.iter().any(|skip| skip == &name) {
                continue;
            }
            if matches_any(&options.exclude_names, &name) {
                continue;
            }
        } else {
            if options.dirs_only {
                continue;
            }
            if matches_any(&options.exclude_names, &name) {
                continue;
            }
            if !options.include_names.is_empty() && !matches_any(&options.include_names, &name) {
                continue;
            }
            if !extension_allowed(&name, options) {
                continue;
            }
        }
        return true;
    }
    false
}

fn extension_allowed(name: &str, options: &Options) -> bool {
    let extension = Path::new(name)
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase);
    if !options.include_extensions.is_empty() {
        let Some(extension) = extension.as_deref() else {
            return false;
        };
        if !options
            .include_extensions
            .iter()
            .any(|wanted| normalize_extension(wanted) == extension)
        {
            return false;
        }
    }
    if let Some(extension) = extension.as_deref()
        && options
            .exclude_extensions
            .iter()
            .any(|excluded| normalize_extension(excluded) == extension)
    {
        return false;
    }
    true
}

fn normalize_extension(value: &str) -> String {
    value.trim().trim_start_matches('.').to_ascii_lowercase()
}

fn matches_any(patterns: &[String], text: &str) -> bool {
    patterns.iter().any(|pattern| glob_matches(pattern, text))
}

fn glob_matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let mut pattern_index = 0;
    let mut text_index = 0;
    let mut star = None;
    let mut star_text = 0;
    while text_index < text.len() {
        if pattern_index < pattern.len()
            && (pattern[pattern_index] == '?' || pattern[pattern_index] == text[text_index])
        {
            pattern_index += 1;
            text_index += 1;
        } else if pattern_index < pattern.len() && pattern[pattern_index] == '*' {
            star = Some(pattern_index);
            pattern_index += 1;
            star_text = text_index;
        } else if let Some(star_index) = star {
            pattern_index = star_index + 1;
            star_text += 1;
            text_index = star_text;
        } else {
            return false;
        }
    }
    while pattern_index < pattern.len() && pattern[pattern_index] == '*' {
        pattern_index += 1;
    }
    pattern_index == pattern.len()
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
        assert_eq!(tree.truncated_by, None);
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
        assert_eq!(tree.truncated_by, Some(Truncation::Entries));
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
        assert_eq!(tree.truncated_by, Some(Truncation::Entries));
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

    #[test]
    fn filters_by_extension_name_and_size() {
        let dir = sample_tree();
        let options = Options {
            include_extensions: vec![".RS".to_string(), "txt".to_string()],
            exclude_names: vec!["b.*".to_string()],
            min_size: Some(5),
            skip_dirs: vec!["target".to_string(), ".hidden-dir".to_string()],
            ..Options::default()
        };
        let tree = scan(&dir, &options).expect("scan");
        assert!(tree.find("a.txt").is_some());
        assert!(tree.find("src/main.rs").is_some());
        assert!(tree.find("src/nested/b.txt").is_none());
        assert!(tree.stats().bytes.is_none());
        let file_names: Vec<&str> = tree.files().map(|entry| entry.name.as_str()).collect();
        assert_eq!(file_names, vec!["a.txt", "main.rs"]);
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn sorts_by_size_and_modified_with_dirs_first() {
        let dir = sample_tree();
        let options = Options {
            include_sizes: true,
            sort: SortBy::Size,
            dirs_first: true,
            skip_dirs: vec!["target".to_string(), ".hidden-dir".to_string()],
            ..Options::default()
        };
        let tree = scan(&dir, &options).expect("scan");
        assert!(tree.entries[0].is_dir());
        let last_dir = tree
            .entries
            .iter()
            .rposition(|entry| entry.is_dir())
            .expect("directory entries");
        let first_file = tree
            .entries
            .iter()
            .position(|entry| entry.is_file())
            .expect("file entries");
        assert!(last_dir < first_file);
        let modified = Options {
            sort: SortBy::Modified,
            skip_dirs: vec!["target".to_string(), ".hidden-dir".to_string()],
            ..Options::default()
        };
        let tree = scan(&dir, &modified).expect("scan");
        assert_eq!(tree.count, 6);
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn limits_files_and_depth_and_supports_helpers() {
        let dir = sample_tree();
        let options = Options {
            max_files: Some(1),
            skip_dirs: vec!["target".to_string(), ".hidden-dir".to_string()],
            ..Options::default()
        };
        let tree = scan(&dir, &options).expect("scan");
        assert!(tree.truncated);
        assert_eq!(tree.truncated_by, Some(Truncation::Files));
        assert_eq!(tree.stats().files, 1);

        let shallow = scan(
            &dir,
            &Options {
                max_depth: Some(1),
                skip_dirs: vec!["target".to_string(), ".hidden-dir".to_string()],
                ..Options::default()
            },
        )
        .expect("scan");
        assert!(shallow.truncated);
        assert_eq!(shallow.truncated_by, Some(Truncation::Depth));
        assert_eq!(shallow.max_depth(), 1);
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn provides_iterators_find_and_extension_counts() {
        let dir = sample_tree();
        let tree = scan(
            &dir,
            &Options {
                skip_dirs: vec!["target".to_string(), ".hidden-dir".to_string()],
                ..Options::default()
            },
        )
        .expect("scan");
        assert_eq!(tree.iter().count(), tree.count);
        assert_eq!(tree.directories().count(), 3);
        assert_eq!(tree.files().count(), 3);
        assert_eq!(
            tree.find("src/main.rs").map(|entry| entry.name.as_str()),
            Some("main.rs")
        );
        assert_eq!(tree.find("missing"), None);
        let counts = tree.extension_counts();
        assert_eq!(counts.get("txt"), Some(&2));
        assert_eq!(counts.get("rs"), Some(&1));
        assert_eq!((&tree).into_iter().count(), tree.count);
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn streams_entries_like_scan() {
        let dir = sample_tree();
        let options = Options {
            include_sizes: true,
            skip_dirs: vec!["target".to_string(), ".hidden-dir".to_string()],
            ..Options::default()
        };
        let mut entries = Vec::new();
        let summary = visit(&dir, &options, |entry| {
            entries.push((
                entry.name.to_string(),
                entry.relative.to_string(),
                entry.kind,
                entry.depth,
                entry.is_last,
            ));
        })
        .expect("visit");
        let tree = scan(&dir, &options).expect("scan");
        assert_eq!(summary.count, tree.count);
        assert_eq!(summary.stats, tree.stats());
        assert_eq!(entries.len(), tree.count);
        assert_eq!(entries[0].0, "a.txt");
        assert_eq!(entries[0].3, 1);
        assert_eq!(summary.truncated, tree.truncated);
        fs::remove_dir_all(&dir).expect("remove temp dir");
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

    #[cfg(unix)]
    #[test]
    fn follows_symlinks_and_reports_cycles() {
        let dir = sample_tree();
        std::os::unix::fs::symlink("src", dir.join("link-to-src")).expect("symlink");
        std::os::unix::fs::symlink("..", dir.join("src/loop")).expect("loop");
        let options = Options {
            follow_symlinks: true,
            skip_dirs: vec!["target".to_string(), ".hidden-dir".to_string()],
            ..Options::default()
        };
        let tree = scan(&dir, &options).expect("scan");
        let link = tree
            .entries
            .iter()
            .find(|entry| entry.name == "link-to-src")
            .expect("symlink entry");
        assert_eq!(link.kind, EntryKind::Directory);
        assert_eq!(link.children.len(), 3);
        assert!(
            tree.errors
                .iter()
                .any(|error| error.message.contains("cycle"))
        );
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }
}
