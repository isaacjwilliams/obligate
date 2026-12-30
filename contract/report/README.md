# Report

What the `obligate` command says about a project.

## Obligations

- **R1** `obligate list` lists every obligation with the tests that prove it, and where they are: the file, and the line of the `fn`. The parts are in alphabetical order, and the obligations in the order of their file. The tests of one obligation can be in any order. It's a report, so it doesn't fail when the Contract isn't met.
- **R2** `obligate`, without arguments, lists the source files that no part covers. That isn't a problem to fix. A source file is a Rust file that a library, an app or a build script is made from, or a file in a package's `templates/` folder. Tests, benchmarks, examples, files of a module with `#[cfg(test)]`, and hidden files aren't source files.
- **R3** It also fails when it can't read something, and names the file, and the line if the file isn't valid Rust or a `mod` has no file. It also fails when it doesn't know the command, and shows the ones there are.
- **R4** It says that the Contract is met, or that it isn't. It never gives a score, such as how many obligations have a test. It only counts the problems, and the source files that the Contract covers.
- **R5** The layouts of `obligate` and `obligate list` are the ones below. When there's nothing to fix, `obligate` ends with `The Contract is met.` instead. Problems are in the order of their files and lines. How a problem is worded can change, but it always starts with its file and line, and gives the ID of the obligation if it's about one. A problem with a test is at the line of its `fn`.

`obligate`:

```text
The Contract covers 1 of 5 source files.
Not covered: crates/app/build.rs
Not covered: crates/app/src/lib.rs
Not covered: crates/app/src/till.rs
Not covered: crates/app/templates/parts/menu.html

The Contract isn't met. 1 to fix:

contract/cart/README.md:2: cart/C2 has no test that runs. Add one with `// Contract: cart/C2` above it.
```

`obligate list`:

```text
cart/C1
  app::cart::a_new_cart_is_empty  crates/app/src/cart.rs:3
cart/C2
```

```covers
src/code.rs
src/main.rs
src/project.rs
```
