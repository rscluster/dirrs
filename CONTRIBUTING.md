# Contributing to dirrs

Thanks for taking the time to improve `dirrs`.

## Development setup

- Rust 1.97.0 or newer (edition 2024).
- No external dependencies are allowed: the crate is pure `std`, performs only
  filesystem reads (no writes or network access) and uses
  `#![forbid(unsafe_code)]`.

Run the local validation before pushing:

```bash
bash scripts/ci.sh
```

It runs the same checks as the pull request workflows (format, Clippy, tests,
package verification, the dependency-free check and the RustSec audit when
`cargo-audit` is installed). The individual commands are:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo package --locked --allow-dirty
cargo install --locked cargo-audit
cargo audit
```

## Making changes

1. Keep scanning read-only, deterministic and panic-free on unusual paths.
2. Keep symbolic links unfollowed by default; `Options::follow_symlinks` is
   opt-in and must detect directory cycles without recursing forever.
3. Keep `render_text_with` and the rest of the renderer free of filesystem
   access.
4. Add tests in the module they exercise with `#[cfg(test)] mod tests`.
5. Update English and Spanish documentation together when behavior changes.
6. Update `CHANGELOG.md` when user-visible behavior changes.

## Documentation

Documentation is bilingual. English files live under `docs/en/` and Spanish
files under `docs/es/`; keep corresponding files and sections aligned. Update
`docs/README.md` if you add or rename a page.

## Pull requests

- Describe the problem, the behavior change and the public API affected.
- List the commands you ran to verify the change.
- Keep changes focused; avoid unrelated refactoring in the same pull request.
- Confirm that documentation and changelog entries are included when relevant.

By contributing, you agree that your contributions are licensed under
GPL-3.0-only, the same license as this project.
