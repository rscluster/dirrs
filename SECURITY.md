# Security policy

## Reporting a vulnerability

Use [Report a vulnerability](https://github.com/rscluster/dirrs/security/advisories/new)
to contact the maintainer privately. If the private form is unavailable,
contact the maintainer privately and ask for a secure reporting channel.

Include the affected version, a minimal directory layout that reproduces the
issue, the observed behavior and the expected behavior. Avoid attaching
sensitive filesystem contents; reduce them to the smallest reproducer that
still triggers the problem.

## Supported versions

Security reports are investigated against the latest published release and the
current `main` branch. Development branches and unreleased builds are intended
for review and testing.

## Threat model

`dirrs` reads directory entries and optional file metadata from
caller-provided paths. It performs no writes, does not execute programs, uses
no network access, has no external dependencies and forbids unsafe code.

Relevant security concerns are therefore limited to the traversal and model
code:

- panics, integer overflows or out-of-bounds indexing triggered by unusual
  paths, names or symlink targets;
- symlink loops or traversal outside the requested root (symbolic links are
  reported without being followed by default; `Options::follow_symlinks` is
  opt-in, classifies entries by target and reports directory cycles without
  recursing);
- excessive CPU, memory or output consumption on large or deep trees
  (`Options::max_entries`, `Options::max_files`, `Options::max_depth` and
  `MAX_DEPTH` provide opt-in bounds; unlimited settings are explicit caller
  choices);
- incorrect tree results relied on by callers that need stricter guarantees.

The crate is a directory tree inspection library, not a sandbox or access
control mechanism. Callers remain responsible for filesystem permissions and
for handling untrusted tree data.
