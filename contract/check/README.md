# Check

Whether the Contract and the tests agree.

## Obligations

- **K1** Every obligation has a test that runs.
- **K2** `obligate` fails when the Contract isn't met, so it can be a step in a check command, a commit hook or CI. It shows every problem at once: its file, its line and how to fix it. When the Contract is met it succeeds, even if some source files aren't covered. It works from any folder in the workspace, without any settings.

```covers
src/main.rs
src/project.rs
```
