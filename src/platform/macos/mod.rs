// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! macOS filesystem rules.

use std::fs;
use std::os::macos::fs::MetadataExt;

/// `UF_HIDDEN` from `<sys/stat.h>`: the Finder hidden flag set by
/// `chflags hidden`.
const UF_HIDDEN: u32 = 0x0000_8000;

/// A macOS entry is hidden when its name starts with a dot or when the
/// filesystem marks it with the user hidden flag (`UF_HIDDEN`).
pub(super) fn is_hidden(name: &str, entry: &fs::DirEntry) -> bool {
    if name.starts_with('.') {
        return true;
    }
    entry
        .metadata()
        .is_ok_and(|metadata| metadata.st_flags() & UF_HIDDEN != 0)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::process::Command;

    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "dirrs-macos-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|time| time.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn detects_dot_and_flag_hidden_entries() {
        let dir = temp_dir("hidden");
        fs::write(dir.join("visible.txt"), "visible").expect("write visible");
        fs::write(dir.join(".dotfile"), "dot").expect("write dotfile");
        let flagged = dir.join("flagged.txt");
        fs::write(&flagged, "hidden").expect("write flagged");
        let status = Command::new("chflags")
            .arg("hidden")
            .arg(&flagged)
            .status()
            .expect("run chflags");
        assert!(status.success(), "chflags hidden failed");

        let mut hidden = Vec::new();
        for entry in fs::read_dir(&dir).expect("read dir").flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let flag = is_hidden(&name, &entry);
            hidden.push((name, flag));
        }
        hidden.sort_by(|left, right| left.0.cmp(&right.0));
        assert_eq!(
            hidden,
            vec![
                (".dotfile".to_string(), true),
                ("flagged.txt".to_string(), true),
                ("visible.txt".to_string(), false),
            ]
        );
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }
}
