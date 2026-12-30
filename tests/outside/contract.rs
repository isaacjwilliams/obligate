use crate::test_project::{TestProject, assert_problems, test};

// Contract: contract/C1
#[test]
fn each_folder_with_a_readme_is_a_part() {
    let project = TestProject::new("parts");
    project.write("contract/desk/README.md", "- **D1** Opens.\n");
    project.write("contract/till/README.md", "- **T1** Counts.\n");
    project.write("contract/README.md", "- **A1** Not in a part.\n");
    project.write("contract/.draft/README.md", "- **B1** Hidden.\n");
    project.write("contract/desk/more/README.md", "- **E1** Too deep.\n");
    project.write("contract/notes/ideas.md", "- **N1** Not in a README.\n");
    let expected = "desk/D1\ntill/T1\n\nThe Contract covers";
    assert!(project.report().starts_with(expected), "{}", project.report());
}

// Contract: contract/C1, check/K2
#[test]
fn a_project_without_obligations_has_something_to_fix() {
    let project = TestProject::new("empty");
    assert_problems(&project.obligate(&[]).unwrap_err(), &[("contract/<part>/README.md:1", "")]);
}

// Contract: contract/C2
#[test]
fn an_obligation_starts_with_capitals_and_digits_in_bold() {
    let project = TestProject::new("numbers");
    let lines = [
        "- **D1** Opens.",
        "- **ABC20** Several of each.",
        "- **Bold** words.",
        "- **2026** has no letters.",
        "- **D** has no digits.",
        "- **D1a** has something after.",
        "- **d3** isn't a capital.",
        "- D4 isn't bold.",
        "**D5** isn't in a list.",
        "```",
        "- **D6** An example.",
        "```",
        "~~~text",
        "- **D7** An example.",
        "```",
        "- **D8** Still inside, because the block started with tildes.",
        "~~~",
        "````markdown",
        "```covers",
        "gone.rs",
        "```",
        "- **D9** Still inside, because the block started with four.",
        "````",
        "- **D10** After the examples.",
    ];
    project.write("contract/desk/README.md", &lines.join("\n"));
    assert!(project.report().starts_with("desk/D1\ndesk/ABC20\ndesk/D10\n\n"), "{}", project.report());
}

// Contract: contract/C3
#[test]
fn an_id_is_used_only_once() {
    let project = TestProject::new("twice");
    project.write("contract/desk/README.md", "- **D1** Opens.\n\n- **D1** Closes.\n");
    project.write("contract/till/README.md", "- **D1** Counts. This is till/D1, so it's fine.\n");
    project.write("crates/app/src/lib.rs", &test("desk/D1, till/D1", "opens"));
    assert_problems(&project.obligate(&[]).unwrap_err(), &[("contract/desk/README.md:3", "desk/D1")]);
}

// Contract: contract/C4
#[test]
fn every_covered_file_exists_and_can_be_in_several_parts() {
    let project = TestProject::new("covers");
    let desk = "- **D1** Opens.\n\n```covers\ncrates/app/src/lib.rs\n\ncrates/app/src/gone.rs\n```\n";
    project.write("contract/desk/README.md", desk);
    project.write("crates/app/src/lib.rs", &test("desk/D1", "opens"));
    project.write("contract/till/README.md", "```covers\ncrates/app/src/lib.rs\ncrates/app/src\n```\n");
    project.write("contract/yard/README.md", "```text\ncrates/app/src/example.rs\n```\n");
    let report = project.obligate(&[]).unwrap_err();
    assert_problems(&report, &[("contract/desk/README.md:6", ""), ("contract/till/README.md:3", "")]);
    assert!(report.contains("The Contract covers 1 of 1 source files."), "{report}");
}
