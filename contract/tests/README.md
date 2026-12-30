# Tests

How tests are found, and how they say what they prove.

## Obligations

- **T1** Tests are found in every package of the workspace, in the files that `cargo test` compiles. A test is a function with `#[test]`, or an attribute that ends in `::test`, such as `#[tokio::test]`. Its name is its program, with `_` for every `-`, and then the name that `cargo test` prints: `my_app::cart::it_is_empty`.
- **T2** An ignored test doesn't count. Neither does one in a program that Cargo doesn't test, such as an example, or a library with `test = false`.
- **T3** A test names its obligations in a comment directly above it, or between its attributes: `// Contract: cart/C1, site/S1`. They can be from any part, and several of these lines add up. Other comments can be there too, but an empty line above the test separates it from what comes before.
- **T4** Every test names at least one obligation, and only ones that exist.
- **T5** A line that starts with `// Contract:`, after any spaces, and isn't directly above a test that runs is a problem, because it looks like proof and isn't. That includes one in a file in `src/` or `tests/` that no `mod` includes, because Cargo never compiles it.

```covers
src/code.rs
```
