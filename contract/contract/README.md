# Contract

How a project writes down what its software must do. [flinch](https://github.com/tools4imps/flinch) uses the same format.

## Obligations

- **C1** A part is a folder directly inside `contract/`, at the top of the workspace, with a `README.md`. Hidden folders, and folders without one, are skipped. A project without any obligations hasn't met its Contract. That problem is at line 1 of `contract/<part>/README.md`, because there may not be a file yet.
- **C2** An obligation is a line, anywhere in that file, that starts with `- **C1**`: capital letters, then digits. Its ID is its part and number, such as `cart/C1`. Every other line is ordinary text. So is a line inside a code block, whether the block starts with backticks or tildes.
- **C3** An ID is used only once. `cart/C1` and `site/C1` are different IDs.
- **C4** A `covers` block lists the files a part is about, one on each line, from the top of the workspace. Every one is a file that exists, and not a folder. A file can be in several parts.

```covers
src/contract.rs
```
