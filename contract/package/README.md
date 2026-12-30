# Package

What a project takes on when it adds obligate.

## Obligations

- **P1** It works with Rust 1.99 and later. obligate's own `mise.toml` has 1.99, so every check of obligate runs on it, and nothing newer can slip in.
- **P2** It depends only on `syn` to read Rust, `proc-macro2` for its line numbers, and `serde_json` for what Cargo and cargo-mutants say. None is pinned to an exact version, because that would clash with a project that has pinned another one.

```covers
src/lib.rs
```
