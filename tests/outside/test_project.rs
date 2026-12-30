use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A small project for a test to use. It has one package, `app`, with an empty library.
pub struct TestProject(PathBuf);

impl TestProject {
    /// Each test needs its own name, because tests run at the same time.
    pub fn new(name: &str) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if folder.exists() {
            fs::remove_dir_all(&folder).unwrap();
        }
        let project = Self(folder);
        project.write("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"3\"\n");
        project.add_package("app", "");
        project
    }

    pub fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Adds a package with an empty library.
    pub fn add_package(&self, name: &str, settings: &str) {
        let package = format!("[package]\nname = \"{name}\"\nedition = \"2024\"\n\n{settings}");
        self.write(&format!("crates/{name}/Cargo.toml"), &package);
        self.write(&format!("crates/{name}/src/lib.rs"), "");
    }

    /// What the `obligate` command prints. It's an `Err` if the command failed.
    pub fn obligate(&self, arguments: &[&str]) -> Result<String, String> {
        self.obligate_in("", arguments)
    }

    /// Runs the command in a folder of the project.
    pub fn obligate_in(&self, folder: &str, arguments: &[&str]) -> Result<String, String> {
        run(Command::new(env!("CARGO_BIN_EXE_obligate")).args(arguments).current_dir(self.0.join(folder)))
    }

    /// The report, whether the Contract is met or not.
    pub fn report(&self) -> String {
        self.obligate(&[]).unwrap_or_else(|report| report)
    }

    pub fn cargo_test(&self) -> String {
        run(Command::new(env!("CARGO")).args(["test", "--target-dir", "target"]).current_dir(&self.0)).unwrap()
    }
}

fn run(command: &mut Command) -> Result<String, String> {
    let output = command.output().unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    if output.status.success() { Ok(text(output.stdout)) } else { Err(text(output.stdout) + &text(output.stderr)) }
}

/// Checks the place of each problem, and the obligation it's about, if any. The Contract doesn't say how a problem is
/// worded, so the tests don't either.
pub fn assert_problems(text: &str, expected: &[(&str, &str)]) {
    let start = format!("The Contract isn't met. {} to fix:\n\n", expected.len());
    let (_, problems) = text.split_once(&start).unwrap_or_else(|| panic!("there aren't {}:\n{text}", expected.len()));
    for (problem, (place, obligation)) in problems.lines().zip(expected) {
        assert!(problem.starts_with(&format!("{place}: ")) && problem.contains(obligation), "{place}:\n{text}");
    }
}

/// The code of a test that proves some obligations, such as `desk/D1, desk/D2`.
pub fn test(obligations: &str, name: &str) -> String {
    format!("// Contract: {obligations}\n#[test]\nfn {name}() {{}}\n")
}
