# Kills

What `obligate kills` says about a run of [cargo-mutants](https://mutants.rs), which puts deliberate mistakes in the code to see whether a test notices. It's a report: a test that caught nothing may still be worth keeping.

## Obligations

- **M1** `obligate kills PATH` reads a run from PATH, the `mutants.out` folder that cargo-mutants makes. It shows each test that ran, even one that isn't found in the code, such as a test written by a macro. It gives how many mutants it caught, how many only it caught, and the obligations it proves. The tests that caught the fewest alone come first, then the ones that caught the fewest, and then it's alphabetical.
- **M2** It lists the obligations whose tests all ran and caught nothing.
- **M3** Tests in the project that didn't run on any mutant are listed separately, because nothing is known about them. A mutant that was left out doesn't count.
- **M4** Mutants that timed out or didn't compile are left out and counted, because their logs don't show what every test would have done.
- **M5** A run without `--no-fail-fast` is refused, with the setting to add. It stops at the first test program that fails, so its matrix would be wrong.
- **M6** Tests with the same name are told apart by their program. When two programs have the same name too, the log doesn't say which test is which, so those tests are listed instead of judged.
- **M7** Only the results of the tests themselves count. A failed test's own output is printed after them, and may look like more results.
- **M8** It says when a run came from a different version of cargo-mutants than the one obligate was tested with, and gives both versions. That's a note, because another version often works too. The README gives the tested version, which is also the one in obligate's own `mise.toml`.
- **M9** It refuses a run that has caught mutants if it can't find a failed test in any of their logs, and says that the format of the logs may have changed. If only some logs have none, the run is fine, because a test program that crashes doesn't name the test. Those mutants don't count as caught by a test. Rust prints those results, so a new version of Rust could change them.
- **M10** Its layout is the one below. A list that's empty is still there, with a 0.

```text
Caught  Only by it  Test (what it proves)
     0           0  api::shows_the_total (cart/C1)
     0           0  app::it_refuses_zero (cart/C2)
     0           0  app::it_removes (cart/C2)
     1           0  api::it_adds (cart/C1, cart/C3)
     2           1  app::it_adds (cart/C1)

Mutants caught by a test: 2 of 3
Mutants left out, because they timed out or didn't compile: 2

Obligations whose tests caught nothing: 1
  cart/C2

Tests that didn't run on any mutant: 1
  app::added_later

Tests left out, because another has the same name and program: 0
```

```covers
src/kills.rs
src/main.rs
```
