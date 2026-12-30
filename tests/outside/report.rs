use crate::test_project::{TestProject, test};

// Contract: check/K2, report/R1, report/R2, report/R4, report/R5
#[test]
fn the_reports_have_the_layouts_in_the_contract() {
    let project = TestProject::new("sources");
    let cart =
        "- **C1** A new cart is empty.\n- **C2** The total includes tax.\n\n```covers\ncrates/app/src/cart.rs\n```\n";
    project.write("contract/cart/README.md", cart);
    project.write("crates/app/src/lib.rs", "mod cart;\n#[cfg(test)]\nmod test_cart;\n#[cfg(unix)]\nmod till;\n");
    project.write("crates/app/src/cart.rs", &test("cart/C1", "a_new_cart_is_empty"));
    for file in ["src/test_cart.rs", "src/till.rs", "src/unused.rs", "tests/a.rs", "benches/b.rs"] {
        project.write(&format!("crates/app/{file}"), "");
    }
    for file in ["build.rs", "examples/c.rs"] {
        project.write(&format!("crates/app/{file}"), "fn main() {}\n");
    }
    for file in ["icon.svg", "templates/parts/menu.html", "templates/.DS_Store"] {
        project.write(&format!("crates/app/{file}"), "");
    }
    let list = "\
cart/C1
  app::cart::a_new_cart_is_empty  crates/app/src/cart.rs:3
cart/C2
";
    assert_eq!(project.list(), list);
    let expected = "\
The Contract covers 1 of 5 source files.
Not covered: crates/app/build.rs
Not covered: crates/app/src/lib.rs
Not covered: crates/app/src/till.rs
Not covered: crates/app/templates/parts/menu.html

The Contract isn't met. 1 to fix:

contract/cart/README.md:2: ";
    let report = project.obligate(&[]).unwrap_err();
    assert!(report.starts_with(expected), "{report}");
    let contract = include_str!("../../contract/report/README.md");
    assert!(contract.contains(list) && contract.contains(expected), "the Contract has another layout");
}

// Contract: report/R3
#[test]
fn a_command_that_cannot_work_says_why() {
    let project = TestProject::new("broken");
    let usage = project.obligate(&["mutate"]).unwrap_err();
    assert!(usage.contains("obligate kills"), "{usage}");

    project.write("crates/app/src/lib.rs", "mod gone;\n");
    let no_file = project.obligate(&[]).unwrap_err();
    assert!(no_file.contains("crates/app/src/lib.rs:1"), "{no_file}");

    project.write("crates/app/src/lib.rs", "\nfn 5() {}\n");
    let not_rust = project.obligate(&[]).unwrap_err();
    assert!(not_rust.contains("crates/app/src/lib.rs:2"), "{not_rust}");

    project.write("Cargo.toml", "[workspace\n");
    let no_workspace = project.obligate(&[]).unwrap_err();
    assert!(no_workspace.contains("Cargo.toml"), "{no_workspace}");
}
