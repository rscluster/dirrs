## Summary

Describe the problem and the change.

## Affected API

List the public API items affected, if any.

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --locked --all-targets -- -D warnings`
- [ ] `cargo test --locked`
- [ ] `cargo package --locked`

## Checklist

- [ ] Tests cover the valid and invalid cases.
- [ ] English and Spanish documentation are updated when behavior changes.
- [ ] `CHANGELOG.md` is updated when user-visible behavior changes.
