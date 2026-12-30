use crate::test_project::{TestProject, assert_problems, test};

// Contract: check/K2, check/K3, tests/T1, tests/T4
#[test]
fn cargo_test_shows_everything_there_is_to_fix() {
    let project = TestProject::new("fails");
    // The check runs in the second package, and finds what is wrong in the first.
    let obligate = format!("[dev-dependencies]\nobligate = {{ path = {:?} }}\n", env!("CARGO_MANIFEST_DIR"));
    project.add_package("till", &obligate);
    let check = "// Contract: contract/K1\n#[test]\nfn the_contract_is_met() {\n    obligate::check();\n}\n";
    project.write("crates/till/tests/obligations.rs", check);
    project.write("contract/contract/README.md", "- **K1** The Contract and the tests agree.\n");

    let contract = "- **D1** Opens.\n- **D1** Closes.\n- **D2** Waves.\n\n```covers\ncrates/app/src/gone.rs\n```\n";
    project.write("contract/desk/README.md", contract);
    project.write("crates/app/src/lib.rs", &(test("desk/D1, desk/D9", "opens") + "#[test]\nfn waves() {}\n"));
    let output = project.cargo_test("till").unwrap_err();
    let expected = [
        ("contract/desk/README.md:2", "desk/D1"),
        ("contract/desk/README.md:3", "desk/D2"),
        ("contract/desk/README.md:6", ""),
        ("crates/app/src/lib.rs:3", "desk/D9"),
        ("crates/app/src/lib.rs:5", ""),
    ];
    assert_problems(&output, &expected);
}
