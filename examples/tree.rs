// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Scans a directory and prints its tree.

use std::path::Path;

use dirrs::{Connectors, Options, render_text, scan};

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let options = Options::default();
    match scan(Path::new(&path), &options) {
        Ok(tree) => println!("{}", render_text(&tree, Connectors::Unicode)),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
}
