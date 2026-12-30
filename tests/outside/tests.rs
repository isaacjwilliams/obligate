use crate::test_project::{TestProject, assert_problems, test};

/// One string for each line, because a line that starts with `// Contract:` would count as a comment of this file.
fn lines(lines: &[&str]) -> String {
    lines.join("\n")
}

// Contract: tests/T1
#[test]
fn tests_have_the_names_that_cargo_test_prints() {
    let project = TestProject::new("names");
    let inside =
        format!("mod entry;\nmod log;\n\n#[cfg(test)]\nmod tests {{\n{}\nmod deep;\n}}\n", test("a/A1", "inline"));
    project.write("crates/app/src/lib.rs", &inside);
    project.write("crates/app/src/tests/deep.rs", &test("a/A1", "in_a_file_of_an_inline_module"));
    project.write("crates/app/src/entry.rs", &format!("mod form;\n{}", test("a/A1", "in_a_file")));
    project.write("crates/app/src/entry/form.rs", &test("a/A1", "in_a_folder"));
    project.write("crates/app/src/log/mod.rs", &test("a/A1", "in_mod_rs"));
    project.write("crates/app/src/bin/my-tool.rs", &(test("a/A1", "in_an_app") + "fn main() {}\n"));
    project.write("crates/app/src/never_compiled.rs", "#[test]\nfn stray() {}\n");
    project.write("crates/app/tests/one-file.rs", &test("a/A1", "outside"));
    project.write("crates/app/tests/folder/main.rs", "mod inner;\n");
    project.write("crates/app/tests/folder/inner.rs", &test("a/A1", "in_a_test_folder"));
    project.write("contract/a/README.md", "- **A1** Works.\n");

    let report = project.report();
    let mut found: Vec<&str> = report.lines().filter_map(|line| line.strip_prefix("  ")?.split("  ").next()).collect();
    found.sort();
    let expected = [
        "app::entry::form::in_a_folder",
        "app::entry::in_a_file",
        "app::log::in_mod_rs",
        "app::tests::deep::in_a_file_of_an_inline_module",
        "app::tests::inline",
        "folder::inner::in_a_test_folder",
        "my_tool::in_an_app",
        "one_file::outside",
    ];
    assert_eq!(found, expected);

    let printed = project.cargo_test("app").unwrap();
    let mut ran: Vec<&str> =
        printed.lines().filter_map(|line| line.strip_prefix("test ")?.strip_suffix(" ... ok")).collect();
    ran.sort();
    let mut without_program: Vec<&str> = found.iter().filter_map(|name| Some(name.split_once("::")?.1)).collect();
    without_program.sort();
    assert_eq!(ran, without_program);
}

// Contract: tests/T1, tests/T3, report/R1, report/R4, report/R5
#[test]
fn a_test_can_have_other_attributes_and_comments() {
    let project = TestProject::new("attributes");
    let obligations = "- **A1** a\n- **A2** b\n- **A3** c\n- **A4** d\n- **A5** e\n";
    project.write("contract/a/README.md", obligations);
    project.write("contract/b/README.md", "- **B1** f\n- **B2** g\n");
    let code = lines(&[
        "// Contract: a/A1, b/B1",
        "#[tokio::test(flavor = \"multi_thread\")]",
        "async fn with_tokio() {}",
        "",
        "// Contract: a/A2",
        "// Contract: b/B2",
        "// Why this matters.",
        "#[test]",
        "#[should_panic]",
        "fn on_two_lines() {}",
        "",
        "/// Contract tests can have docs.",
        "// Contract: a/A3",
        "#[test]",
        "fn after_docs() {}",
        "",
        "mod inner {",
        "    #[test]",
        "    // Contract: a/A4,a/A5,",
        "    fn below_the_attribute() {}",
        "}",
    ]);
    project.write("crates/app/src/lib.rs", &code);
    let expected = "\
a/A1
  app::with_tokio  crates/app/src/lib.rs:3
a/A2
  app::on_two_lines  crates/app/src/lib.rs:10
a/A3
  app::after_docs  crates/app/src/lib.rs:15
a/A4
  app::inner::below_the_attribute  crates/app/src/lib.rs:20
a/A5
  app::inner::below_the_attribute  crates/app/src/lib.rs:20
b/B1
  app::with_tokio  crates/app/src/lib.rs:3
b/B2
  app::on_two_lines  crates/app/src/lib.rs:10

The Contract covers";
    assert!(project.report().starts_with(expected), "{}", project.report());
    assert!(project.report().ends_with("\n\nThe Contract is met.\n"), "{}", project.report());
}

// Contract: tests/T2, tests/T5, check/K1, report/R3, report/R5
#[test]
fn a_test_that_does_not_run_proves_nothing() {
    let project = TestProject::new("ignored");
    project.add_package("till", "[lib]\ntest = false\n");
    project.write("contract/a/README.md", "- **A1** a\n- **A2** b\n");
    let code = lines(&[
        "// Contract: a/A1",
        "#[test]",
        "#[ignore = \"slow\"]",
        "fn ignored() {}",
        "",
        "#[test]",
        "#[ignore]",
        "fn ignored_without_an_obligation() {}",
    ]);
    project.write("crates/app/src/lib.rs", &code);
    project.write("crates/till/src/lib.rs", &test("a/A2", "never_run"));
    project.write("crates/app/tests/api/forgotten.rs", &test("a/A2", "never_compiled"));
    project.write("crates/app/src/forgotten.rs", &test("a/A2", "never_compiled"));
    let expected = [
        ("contract/a/README.md:1", "a/A1"),
        ("contract/a/README.md:2", "a/A2"),
        ("crates/app/src/forgotten.rs:1", ""),
        ("crates/app/src/lib.rs:1", ""),
        ("crates/app/tests/api/forgotten.rs:1", ""),
        ("crates/till/src/lib.rs:1", ""),
    ];
    assert_problems(&project.report(), &expected);
}

// Contract: tests/T3, tests/T5
#[test]
fn a_comment_has_to_be_directly_above_its_test() {
    let project = TestProject::new("stray-comments");
    project.write("contract/a/README.md", "- **A1** a\n");
    let code = lines(&[
        "// Contract: a/A1",
        "",
        "#[test]",
        "fn after_a_gap() {}",
        "",
        "// Contract: a/A1",
        "fn helper() {}",
        "",
        "// Contract: a/A1",
        "#[test]",
        "fn opens() {",
        "    // Contract: a/A1",
        "}",
    ]);
    project.write("crates/app/src/lib.rs", &code);
    let places =
        ["crates/app/src/lib.rs:1", "crates/app/src/lib.rs:4", "crates/app/src/lib.rs:6", "crates/app/src/lib.rs:12"];
    assert_problems(&project.report(), &places.map(|place| (place, "")));
}
