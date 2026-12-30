# obligate

Checks that a Rust project's Contract and its tests agree. Start with `README.md`, which says what it does and how a project uses it.

- **Surface:** a library that projects call in `cargo test`, and a command that prints reports.
- Projects depend on it pinned to a tag, so a change here reaches them only when they choose a newer one.

## Domain words

- **Contract:** what the software must do, in `contract/`.
- **Part:** a folder in the Contract, about one piece of the software.
- **Obligation:** one numbered line in a part, such as `cart/C1`.
- **Program:** something Cargo builds that can hold tests: a library, an app or a file in `tests/`.
- **Mutant:** a copy of the code with one deliberate mistake, to see whether a test notices.
- **Kill matrix:** which tests caught which mutants.

## The code

One package, because it's too small to split:

- `src/contract.rs` reads `contract/`.
- `src/code.rs` finds the tests and source files, by following `mod` from the first file of each program.
- `src/project.rs` puts the two together: what doesn't agree, and the report.
- `src/kills.rs` reads a run of cargo-mutants.
- `src/lib.rs` is what a project can call, and `src/main.rs` is the command.

Rules:

- **Keep it small.** Anyone who uses it should be able to read all of it. Leave out options until a project needs one.
- **Keep the dependencies few.** `contract/package` lists them, and the oldest Rust that obligate supports. Agree before changing either, and say what a new dependency saves.
- A new version changes what `cargo test` accepts in other projects. Say what they have to change.

## The Contract

obligate follows [Impatient Programming](https://impatientprogramming.org/rules/), and checks itself in `tests/obligations.rs`.

- **Agree first.** A maintainer agrees to a new, changed or removed obligation before its code is finished.
- **Numbers are permanent.** Never renumber, and never reuse the number of a removed obligation.
- **Test from outside.** The tests in `tests/outside` run the command, or `cargo test` in a small project. They never use the code directly, and check only what the Contract says: the layout of a report, but not how a problem is worded. So the code can be rewritten without changing them.

## Rust style

The code should be easy to read for someone who is new to Rust.

- Prefer owned data over references in structs. Clone freely unless profiling shows it matters.
- Avoid explicit lifetime parameters and custom macros. `unsafe` is forbidden.
- Prefer plain structs, enums and functions to clever generics or trait hierarchies.
- Return `Result` for expected failures. Avoid `unwrap()` and `expect()` outside tests.

Don't hard-wrap Markdown.

## Workflow

1. For a bug, the Contract missed something. Add the obligation, write a test that fails because of the bug, and only then fix the code.
2. Break each new obligation on purpose, and see its test fail. Mutants only cover simple mistakes.
3. Run `mise run check`, then `mise run mutate`. GitHub runs both for every pull request. A mutant may only be excused in `.cargo/mutants.toml`, one at a time, with the reason that no test can catch it.
4. Every test catches a mistake that no other test does. Run `mise run kill-matrix`. For each test with 0 under "Only by it", find a realistic mistake that only it catches, because mutants are only simple ones. If there isn't one, delete the test. The exceptions are `the_contract_is_met` and the tests of `contract/package`, which check the project and not the code.
5. Start a commit message with `fix:` only for a defect in a released version, and with `refine:` for everything else.
6. Say plainly what was verified, what wasn't, and anything that failed.
