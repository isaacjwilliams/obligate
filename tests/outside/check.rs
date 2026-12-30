use crate::test_project::{TestProject, assert_problems, test};

// Contract: check/K2, tests/T1, tests/T4
#[test]
fn it_fails_and_shows_everything_there_is_to_fix() {
    let project = TestProject::new("fails");
    project.add_package("till", "");
    let contract = "- **D1** Opens.\n- **D1** Closes.\n- **D2** Waves.\n\n```covers\ncrates/app/src/gone.rs\n```\n";
    project.write("contract/desk/README.md", contract);
    project.write("crates/app/src/lib.rs", &(test("desk/D1, desk/D9", "opens") + "#[test]\nfn waves() {}\n"));
    let expected = [
        ("contract/desk/README.md:2", "desk/D1"),
        ("contract/desk/README.md:3", "desk/D2"),
        ("contract/desk/README.md:6", ""),
        ("crates/app/src/lib.rs:3", "desk/D9"),
        ("crates/app/src/lib.rs:5", ""),
    ];
    // It runs in the second package, and finds what is wrong in the first.
    assert_problems(&project.obligate_in("crates/till/src", &[]).unwrap_err(), &expected);
}

// Contract: check/K2, report/R4, report/R5
#[test]
fn it_succeeds_when_the_contract_is_met_but_does_not_cover_everything() {
    let project = TestProject::new("met");
    project.write("contract/desk/README.md", "- **D1** Opens.\n");
    project.write("crates/app/src/lib.rs", &test("desk/D1", "opens"));
    let report = project.obligate(&[]).unwrap();
    let expected = "\
The Contract covers 0 of 1 source files.
Not covered: crates/app/src/lib.rs

The Contract is met.
";
    assert_eq!(report, expected);
}
