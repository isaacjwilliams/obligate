# Check

The check that runs in a project's own `cargo test`.

## Obligations

- **K1** Every obligation has a test that runs.
- **K2** `cargo test` fails when the Contract and the tests don't agree. It shows every problem at once, the way the report does: its file, its line and how to fix it.
- **K3** A project runs the check by calling `obligate::check()` in one of its own tests. It works from any package in the workspace, without any settings.

```covers
src/lib.rs
src/project.rs
```
