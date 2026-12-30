//! Checks that a project's Contract and its tests agree.
//!
//! A Contract is numbered obligations in `contract/<part>/README.md`. A test says which ones it proves in a comment
//! directly above it: `// Contract: cart/C1`.

mod code;
mod contract;
mod kills;
mod project;

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use kills::Kills;
use project::Project;

const USAGE: &str = "Usage:
  obligate              Check that the Contract is met, and show the source files that it doesn't cover
  obligate list         List the obligations, and the tests that prove them
  obligate kills PATH   Show what each test caught in a mutation run. PATH is its mutants.out folder";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let result = match arguments.iter().map(String::as_str).collect::<Vec<&str>>()[..] {
        [] => check(),
        ["list"] => list(),
        ["kills", run] => kills(Path::new(run)),
        _ => Err(USAGE.into()),
    };
    result.unwrap_or_else(|error| {
        eprintln!("{error}");
        ExitCode::FAILURE
    })
}

/// Prints whether the Contract is met, and fails if it isn't.
fn check() -> Result<ExitCode, Box<dyn Error>> {
    let project = Project::read()?;
    print!("{}", project.report());
    Ok(if project.problems().is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

/// Prints the obligations and their tests. It's a report, so it doesn't fail when the Contract isn't met.
fn list() -> Result<ExitCode, Box<dyn Error>> {
    print!("{}", Project::read()?.list());
    Ok(ExitCode::SUCCESS)
}

/// Prints what each test caught in a mutation run. That never makes it fail.
fn kills(run: &Path) -> Result<ExitCode, Box<dyn Error>> {
    print!("{}", Kills::read(run)?.report(&Project::read()?));
    Ok(ExitCode::SUCCESS)
}
