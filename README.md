# obligate

Checks that a Rust project's Contract and its tests agree.

A Contract, in [Impatient Programming](https://impatientprogramming.org/rules/), says what the software must do, as numbered obligations in Markdown. Each one is proved by at least one test that names it. `obligate` fails when:

- there are no obligations
- an obligation has no test that runs
- a test names no obligation, or one that doesn't exist
- an obligation's ID is used twice
- the Contract lists a file that doesn't exist

## Start using it

You need Rust 1.99 or later. These steps work in an empty workspace.

**1. Install the `obligate` command.** With [mise](https://mise.jdx.dev), add it to the project's `mise.toml`, and run `mise install`:

```toml
[tools]
"cargo:https://github.com/isaacjwilliams/obligate" = "tag:v0.3.0"
```

Without mise, run `cargo install --locked --git https://github.com/isaacjwilliams/obligate --tag v0.3.0`.

**2. Write the first obligation**, in a folder for one part of the software, such as `contract/cart/README.md` at the top of the workspace:

```markdown
# Cart

- **C1** An empty cart costs nothing.
```

**3. Name it above the test that proves it:**

```rust
fn total(prices: &[u32]) -> u32 {
    prices.iter().sum()
}

// Contract: cart/C1
#[test]
fn an_empty_cart_costs_nothing() {
    assert_eq!(total(&[]), 0);
}
```

If `cargo new --lib` wrote an example test, `it_works`, delete it: it names no obligation.

**4. Run `obligate` wherever you run `cargo test`**, such as a check command, a commit hook or CI. It works from any folder in the workspace. It reads the tests but doesn't run them, so you need both:

```toml
[tasks.check]
run = ["cargo test", "obligate"]
```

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

**`obligate`** also shows the source files that no part covers. Those are the Rust files the software is made from, and anything in a package's `templates/` folder. An uncovered file doesn't make it fail.

**`obligate list`** shows every obligation with the tests that prove it.

**`obligate kills target/mutants.out`** shows what each test caught in a run of [cargo-mutants](https://mutants.rs), starting with the tests that caught least. It never fails because of what they caught:

- "Caught" is 0: the test caught nothing.
- "Only by it" is 0: it caught nothing that another test didn't.

It also lists the obligations whose tests caught nothing.

With mise, add cargo-mutants to `mise.toml`. This is the version that obligate was tested with. Another one often works too, and the report says when a run came from one:

```toml
"cargo:cargo-mutants" = "27.1.0"
```

It needs a full run, with every test run on every mutant, so add this to `.cargo/mutants.toml`:

```toml
additional_cargo_test_args = ["--no-fail-fast"]
```

A run with `--in-diff` only breaks some of the code, so most tests will look useless. Give it a different `--output` folder, so that it doesn't replace the full run.

## What it can't see

- Whether a test really proves what it names. Break the obligation on purpose, and see its test fail.
- Tests written by a macro, such as `proptest!`, and examples in documentation.
- Tests that `#[cfg(...)]` turns off on this computer. They count as if they ran.
- That a test program has `harness = false`. Its tests count as if they ran.
- Modules with a `#[path]`. It stops and says it can't find the file.
- That a line starting with `// Contract:` is inside a string of several lines. It's treated as a comment.

## Switch from an older version

**From v0.2.0:** change the tag in `mise.toml` to `v0.3.0`, and run `mise install`. `obligate` no longer lists the obligations, so use `obligate list` where you want them.

**From v0.1.0**, where a test ran the check:

1. Change the tag in `mise.toml` to `v0.3.0`, and run `mise install`.
2. Add `obligate` to your check command.
3. Delete the test that calls `obligate::check()`, and `obligate` from every `Cargo.toml`.
4. Delete the obligations that only that test proved. They were about the check, not your software. If that leaves a part empty, delete the part.

## Work on obligate

`mise install`, and then `mise run check`. See [AGENTS.md](AGENTS.md).

## License

[MIT](LICENSE)
