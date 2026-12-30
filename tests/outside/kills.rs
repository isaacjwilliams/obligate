use crate::test_project::{TestProject, test};

/// A project with a mutation run in `mutants.out`. Each mutant has a result, such as `CaughtMutant`, and a log.
fn project_with_run(name: &str, mutants: &[(&str, &str)]) -> TestProject {
    let project = TestProject::new(name);
    project.write("contract/cart/README.md", "- **C1** a\n- **C2** b\n- **C3** c\n");
    let mut outcomes = vec![r#"{"scenario": "Baseline", "summary": "Success", "log_path": "none.log"}"#.to_string()];
    for (index, (result, log)) in mutants.iter().enumerate() {
        project.write(&format!("mutants.out/log/{index}.log"), log);
        outcomes.push(format!(
            r#"{{"scenario": {{"Mutant": {{}}}}, "summary": "{result}", "log_path": "log/{index}.log",
                "phase_results": [{{"phase": "Test", "argv": ["cargo", "test", "--no-fail-fast"]}}]}}"#
        ));
    }
    let version = tested_version();
    let run = format!(r#"{{"cargo_mutants_version": "{version}", "outcomes": [{}]}}"#, outcomes.join(","));
    project.write("mutants.out/outcomes.json", &run);
    project
}

/// The lines of a real log that say what ran: the programs that were built, and then the results of each. A result
/// is a test and what happened to it, such as `it_adds ... ok`.
fn log(programs: &[(&str, &[&str])]) -> String {
    let mut text = "     Running `/bin/rustc --crate-name app /tmp/app.rs`\n".to_string();
    for (path, _) in programs {
        text += &format!("  Executable `{path}`\n");
    }
    text += "\n*** result: Success\n\n";
    for (path, results) in programs {
        // Cargo puts quotes around a path with a space in it.
        let command = if path.contains(' ') { format!("'{path}'") } else { path.to_string() };
        text += &format!("     Running `{command} --quiet`\n\nrunning {} tests\n", results.len());
        text += &results.iter().map(|result| format!("test {result}\n")).collect::<String>();
        text += "\ntest result: see above\n\n";
    }
    text
}

/// The version of cargo-mutants that obligate uses on itself.
fn tested_version() -> String {
    let tools = include_str!("../../mise.toml");
    let line = tools.lines().find_map(|line| line.strip_prefix("\"cargo:cargo-mutants\" = ")).unwrap();
    line.trim_matches('"').to_string()
}

fn kills(project: &TestProject) -> String {
    project.obligate(&["kills", "mutants.out"]).unwrap()
}

// Contract: kills/M1, kills/M2, kills/M3, kills/M4, kills/M6, kills/M10
#[test]
fn the_matrix_shows_what_each_test_caught() {
    // Rust 1.99 and earlier say `deps/api-1a`. Later versions say `build/app/1a/out/api-1a`.
    let app = ["it_adds ... FAILED", "it_removes ... ok", "it_refuses_zero - should panic ... ok", "slow ... ignored"];
    let first =
        log(&[("/tmp/target/debug/deps/app-1a", &app), ("/tmp/target/debug/deps/api-2b", &["it_adds ... FAILED"])]);
    let second = log(&[
        ("/tmp/my target/debug/build/app/1a/out/app-1a", &["it_adds ... FAILED", "it_removes ... ok"]),
        ("/tmp/my target/debug/build/app/2b/out/api-2b", &["it_adds ... ok"]),
    ]);
    let missed = log(&[("/tmp/target/debug/deps/api-2b", &["shows_the_total ... ok"])]);
    let run = [
        ("CaughtMutant", first.as_str()),
        ("CaughtMutant", &second),
        ("MissedMutant", &missed),
        ("Timeout", &first),
        ("Unviable", ""),
    ];
    let project = project_with_run("matrix", &run);
    let code = test("cart/C1", "it_adds")
        + &test("cart/C2", "it_removes")
        + "// Contract: cart/C2\n#[test]\n#[should_panic]\nfn it_refuses_zero() {}\n"
        + "// Contract: cart/C3\n#[test]\nfn added_later() {}\n";
    project.write("crates/app/src/lib.rs", &code);
    project
        .write("crates/app/tests/api.rs", &(test("cart/C1, cart/C3", "it_adds") + &test("cart/C1", "shows_the_total")));
    let expected = "\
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
";
    assert_eq!(kills(&project), expected);
    assert!(include_str!("../../contract/kills/README.md").contains(expected), "the Contract has another layout");
}

// Contract: kills/M2, kills/M3
#[test]
fn an_obligation_is_not_blamed_for_a_test_that_did_not_run() {
    let log = log(&[("/tmp/target/debug/deps/app-1a", &["it_removes ... ok", "from_a_macro ... FAILED"])]);
    let project = project_with_run("blame", &[("CaughtMutant", &log)]);
    let code = test("cart/C1", "it_removes") + &test("cart/C1, cart/C2", "added_later");
    project.write("crates/app/src/lib.rs", &code);
    let report = kills(&project);
    assert!(report.contains("     1           1  app::from_a_macro"), "{report}");
    assert!(report.contains("Obligations whose tests caught nothing: 0\n"), "{report}");
    assert!(report.contains("Tests that didn't run on any mutant: 1\n  app::added_later\n"), "{report}");
}

// Contract: kills/M6
#[test]
fn tests_that_the_log_cannot_tell_apart_are_not_judged() {
    let log = log(&[("/tmp/target/debug/deps/api-1a", &["it_adds ... ok", "it_removes ... ok"])]);
    let project = project_with_run("same-names", &[("MissedMutant", &log)]);
    project.add_package("till", "");
    project.write("crates/app/tests/api.rs", &(test("cart/C1", "it_adds") + &test("cart/C2", "it_removes")));
    project.write("crates/till/tests/api.rs", &test("cart/C3", "it_adds"));
    let expected = "\
Caught  Only by it  Test (what it proves)
     0           0  api::it_removes (cart/C2)

Mutants caught by a test: 0 of 1
Mutants left out, because they timed out or didn't compile: 0

Obligations whose tests caught nothing: 1
  cart/C2

Tests that didn't run on any mutant: 0

Tests left out, because another has the same name and program: 1
  api::it_adds
";
    assert_eq!(kills(&project), expected);
}

// Contract: kills/M7
#[test]
fn what_a_failed_test_printed_is_not_a_result() {
    let results = ["it_removes ... ok", "it_adds ... FAILED"];
    let log =
        log(&[("/tmp/target/debug/deps/app-1a", &results), ("/tmp/target/debug/deps/api-1a", &["it_pays ... ok"])]);
    let printed = "\
test it_adds ... FAILED

failures:

---- it_adds stdout ----
test it_removes ... FAILED
test something_else ... FAILED
";
    let log = log.replace("test it_adds ... FAILED\n", printed);
    let project = project_with_run("printed", &[("CaughtMutant", &log)]);
    project.write("crates/app/src/lib.rs", &(test("cart/C1", "it_adds") + &test("cart/C2", "it_removes")));
    project.write("crates/app/tests/api.rs", &test("cart/C3", "it_pays"));
    let expected = "\
Caught  Only by it  Test (what it proves)
     0           0  api::it_pays (cart/C3)
     0           0  app::it_removes (cart/C2)
     1           1  app::it_adds (cart/C1)

";
    assert!(kills(&project).starts_with(expected), "{}", kills(&project));
}

// Contract: kills/M8
#[test]
fn a_run_from_another_version_of_cargo_mutants_is_noted() {
    let log = log(&[("/tmp/target/debug/deps/app-1a", &["it_adds ... FAILED"])]);
    let project = project_with_run("version", &[("CaughtMutant", &log)]);
    let tested = tested_version();
    assert!(!kills(&project).contains(&tested), "{}", kills(&project));
    let readme = include_str!("../../README.md");
    assert!(readme.contains(&format!("\"cargo:cargo-mutants\" = \"{tested}\"\n")), "the README gives another version");

    let run = r#"{"cargo_mutants_version": "99.0.0", "outcomes": []}"#;
    project.write("mutants.out/outcomes.json", run);
    let report = kills(&project);
    assert!(report.contains("99.0.0") && report.contains(&tested), "{report}");
}

// Contract: kills/M9
#[test]
fn logs_without_a_failed_test_are_refused() {
    let known = log(&[("/tmp/target/debug/deps/app-1a", &["it_adds ... FAILED"])]);
    let unknown = known.replace("test it_adds ... FAILED", "it_adds: failed");
    let project = project_with_run("new-format", &[("CaughtMutant", &unknown), ("CaughtMutant", &unknown)]);
    let error = project.obligate(&["kills", "mutants.out"]).unwrap_err();
    assert!(error.contains("format"), "{error}");

    // A test program that crashes doesn't say which test failed, so one such log is no reason to refuse the run.
    let project = project_with_run("one-crash", &[("CaughtMutant", &unknown), ("CaughtMutant", &known)]);
    assert!(kills(&project).contains("Mutants caught by a test: 1 of 2\n"), "{}", kills(&project));
}

// Contract: kills/M5
#[test]
fn a_run_that_stopped_early_is_refused() {
    let project = project_with_run("stopped-early", &[]);
    let outcomes = r#"{"cargo_mutants_version": "27.1.0", "outcomes": [{"scenario": {"Mutant": {}},
        "summary": "CaughtMutant", "log_path": "log/0.log",
        "phase_results": [{"phase": "Test", "argv": ["cargo", "test"]}]}]}"#;
    project.write("mutants.out/outcomes.json", outcomes);
    let error = project.obligate(&["kills", "mutants.out"]).unwrap_err();
    assert!(error.contains("additional_cargo_test_args = [\"--no-fail-fast\"]"), "{error}");
}

// Contract: report/R3
#[test]
fn a_run_that_is_not_there_is_named() {
    let project = TestProject::new("no-run");
    let error = project.obligate(&["kills", "mutants.out"]).unwrap_err();
    assert!(error.contains("mutants.out/outcomes.json"), "{error}");
}
