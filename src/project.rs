use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fmt, fs};

use serde_json::Value;

use crate::code::{Code, Test};
use crate::contract::{Contract, Obligation};

/// The workspace that the command or the test was started in.
pub struct Project {
    pub contract: Contract,
    pub code: Code,
}

/// Something to fix, and where.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem {
    pub place: Place,
    pub message: String,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    /// Its path from the top folder of the project.
    pub file: String,
    pub line: usize,
}

impl Project {
    pub fn read() -> Result<Self, Box<dyn Error>> {
        let workspace = ask_cargo()?;
        let root = Path::new(workspace["workspace_root"].as_str().unwrap_or_default());
        Ok(Self { contract: Contract::read(root)?, code: Code::read(root, &workspace)? })
    }

    /// Everything to fix, in the order of the files. Empty when the Contract is met.
    pub fn problems(&self) -> Vec<Problem> {
        let mut problems = [self.contract.problems.clone(), self.code.problems.clone()].concat();
        for Obligation { id, place } in &self.contract.obligations {
            if self.tests_for(id).is_empty() {
                let message = format!("{id} has no test that runs. Add one with `// Contract: {id}` above it.");
                problems.push(Problem { place: place.clone(), message });
            }
        }
        for test in &self.code.tests {
            problems.extend(self.problems_with(test));
        }
        // A file can be part of two programs, so its problems are found twice.
        problems.sort();
        problems.dedup();
        problems
    }

    fn problems_with(&self, test: &Test) -> Vec<Problem> {
        let name = test.name.rsplit("::").next().unwrap_or_default();
        let problem = |message| Problem { place: test.place.clone(), message };
        if test.proves.is_empty() {
            let message = format!("`{name}` names no obligation. Add `// Contract: <part>/<number>` above it.");
            return vec![problem(message)];
        }
        let unknown = test.proves.iter().filter(|id| !self.contract.obligations.iter().any(|known| known.id == **id));
        unknown
            .map(|id| problem(format!("`{name}` names {id}, which isn't in the Contract. Correct it, or add {id}.")))
            .collect()
    }

    pub fn tests_for(&self, obligation: &str) -> Vec<&Test> {
        self.code.tests.iter().filter(|test| test.proves.iter().any(|id| id == obligation)).collect()
    }

    pub fn report(&self) -> String {
        let mut text = String::new();
        for Obligation { id, .. } in &self.contract.obligations {
            let tests = self.tests_for(id);
            text += &format!("{id}\n");
            text += &tests.iter().map(|test| format!("  {}  {}\n", test.name, test.place)).collect::<String>();
        }
        let sources = &self.code.sources;
        let uncovered: Vec<&String> = sources.iter().filter(|file| !self.contract.covered.contains(file)).collect();
        let covered = sources.len() - uncovered.len();
        text += &format!("\nThe Contract covers {covered} of {} source files.\n", sources.len());
        text += &uncovered.iter().map(|file| format!("Not covered: {file}\n")).collect::<String>();
        let problems = self.problems();
        text + &if problems.is_empty() {
            "\nThe Contract is met.\n".into()
        } else {
            format!("\n{}\n", not_met(&problems))
        }
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

/// Says that the Contract isn't met, and everything there is to fix.
pub fn not_met(problems: &[Problem]) -> String {
    let lines: String = problems.iter().map(|Problem { place, message }| format!("\n{place}: {message}")).collect();
    format!("The Contract isn't met. {} to fix:\n{lines}", problems.len())
}

/// The packages in the workspace, and the libraries, apps and test programs in each.
fn ask_cargo() -> Result<Value, Box<dyn Error>> {
    // Cargo says where it is when it starts a test, so the test asks the same one.
    let cargo = env::var("CARGO").unwrap_or("cargo".into());
    let answer = Command::new(cargo).args(["metadata", "--no-deps", "--format-version=1"]).output()?;
    if !answer.status.success() {
        return Err(String::from_utf8_lossy(&answer.stderr).into());
    }
    Ok(serde_json::from_slice(&answer.stdout)?)
}

/// Reads a file. If it can't, the error says which file it was.
pub fn read(path: &Path) -> Result<String, Box<dyn Error>> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()).into())
}

/// Every file in a folder and the folders inside it.
pub fn files_in(folder: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut files = Vec::new();
    for path in paths_in(folder)? {
        if path.is_dir() { files.extend(files_in(&path)?) } else { files.push(path) }
    }
    Ok(files)
}

/// What is in a folder, in alphabetical order, without hidden files. Nothing if there is no such folder.
pub fn paths_in(folder: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    if !folder.is_dir() {
        return Ok(vec![]);
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if !entry.file_name().to_string_lossy().starts_with('.') {
            paths.push(entry.path());
        }
    }
    paths.sort();
    Ok(paths)
}
