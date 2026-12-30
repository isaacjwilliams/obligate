# obligate

Checks that a Rust project's Contract and its tests agree.

A Contract, in [Impatient Programming](https://impatientprogramming.org/rules/), says what the software must do, as numbered obligations in Markdown. Each one is proved by at least one test that names it. With obligate, `cargo test` fails when:

- there are no obligations
- an obligation has no test that runs
- a test names no obligation, or one that doesn't exist
- an obligation's ID is used twice
- the Contract lists a file that doesn't exist

## Start using it

You need Rust 1.99 or later. These steps work in an empty workspace.

**1. Add obligate** to the `Cargo.toml` of any one package:

```toml
[dev-dependencies]
obligate = { git = "https://github.com/isaacjwilliams/obligate", tag = "v0.1.0" }
```

**2. Write the first obligation**, in `contract/contract/README.md` at the top of the workspace:

```markdown
# Contract

- **K1** Every obligation has a test, and every test names an obligation.
```

**3. Add the test that checks it**, in `tests/obligations.rs` of the same package:

```rust
// Contract: contract/K1
#[test]
fn the_contract_is_met() {
    obligate::check();
}
```

`cargo test` now checks the whole workspace. If `cargo new --lib` wrote an example test, `it_works`, delete it: it names no obligation.

A failure looks like this:

```text
The Contract isn't met. 2 to fix:

contract/cart/README.md:8: cart/C3 has no test that runs. Add one with `// Contract: cart/C3` above it.
crates/core/tests/cart.rs:41: `the_total_includes_tax` names no obligation. Add `// Contract: <part>/<number>` above it.
```

## Write the Contract

Each part of the software has a folder with a `README.md`, such as `contract/cart/README.md`:

````markdown
# Cart

What someone has picked out, but not paid for yet.

## Obligations

- **C1** A new cart is empty.
- **C2** The total includes tax.

```covers
crates/core/src/cart.rs
```
````

- An obligation starts with `- **C1**`: capital letters, then digits. Tests call it `cart/C1`.
- The `covers` block lists the files the part is about, from the top of the workspace. A file can be in several parts.
- Never renumber, and never reuse the number of an obligation that was removed. obligate can't check this.

A test names what it proves in a comment directly above it. It can prove several obligations, from any part:

```rust
// Contract: cart/C1, site/S3
#[test]
fn the_page_of_a_new_cart_is_empty() {
```

`#[tokio::test]` and others that end in `::test` work too. An ignored test doesn't count, so it proves nothing.

## Reports

The reports need the `obligate` command. With [mise](https://mise.jdx.dev), add it to `mise.toml`, with the same tag as in `Cargo.toml`. The second line is only for `obligate kills`, and is the version of cargo-mutants that obligate was tested with:

```toml
[tools]
"cargo:https://github.com/isaacjwilliams/obligate" = "tag:v0.1.0"
"cargo:cargo-mutants" = "27.1.0"
```

**`obligate`** says whether the Contract is met. It also lists every obligation with its tests, and the source files that no part covers. Those are the Rust files the software is made from, and anything in a package's `templates/` folder.

**`obligate kills target/mutants.out`** shows what each test caught in a run of [cargo-mutants](https://mutants.rs), starting with the tests that caught least:

- "Caught" is 0: the test caught nothing.
- "Only by it" is 0: it caught nothing that another test didn't.

It also lists the obligations whose tests caught nothing. `the_contract_is_met` is usually one of the tests with 0, because it tests the project's Contract and not its code.

It needs a full run, with every test run on every mutant, so add this to `.cargo/mutants.toml`:

```toml
additional_cargo_test_args = ["--no-fail-fast"]
```

Another version of cargo-mutants often works too. The report says when a run came from one.

A run with `--in-diff` only breaks some of the code, so most tests will look useless. Give it a different `--output` folder, so that it doesn't replace the full run.

## What it can't see

- Whether a test really proves what it names. Break the obligation on purpose, and see its test fail.
- Tests written by a macro, such as `proptest!`, and examples in documentation.
- Tests that `#[cfg(...)]` turns off on this computer. They count as if they ran.
- That a test program has `harness = false`. Its tests count as if they ran.
- Modules with a `#[path]`. It stops and says it can't find the file.
- That a line starting with `// Contract:` is inside a string of several lines. It's treated as a comment.

## Work on obligate

`mise install`, and then `mise run check`. See [AGENTS.md](AGENTS.md).

## License

[MIT](LICENSE)
