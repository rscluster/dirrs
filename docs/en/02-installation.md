# Installation

## Requirements

- Rust 1.97.0 or newer (edition 2024).
- Standard `cargo` toolchain; no system libraries or external programs.

## Adding the dependency

```bash
cargo add dirrs
```

Or add it to `Cargo.toml` manually:

```toml
[dependencies]
dirrs = "0.1.1"
```

## Local development

When working with a local checkout next to another repository, patch
crates.io in a local `.cargo/config.toml`:

```toml
[patch.crates-io]
dirrs = { path = "../dirrs" }
```

The crate has no external dependencies, so no other configuration is needed.
