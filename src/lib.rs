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

use kills::Kills;
use project::Project;

/// Fails the test that calls it if the Contract and the tests don't agree, and says how to fix it.
#[track_caller]
pub fn check() {
    let problems = match Project::read() {
        Ok(project) => project.problems(),
        Err(error) => panic!("Can't check the Contract. {error}"),
    };
    assert!(problems.is_empty(), "\n{}", project::not_met(&problems));
}

/// Every obligation with the tests that prove it, and the source files that no part covers.
pub fn report() -> Result<String, Box<dyn Error>> {
    Ok(Project::read()?.report())
}

/// What each test caught in a mutation run. `run` is the `mutants.out` folder that cargo-mutants leaves behind.
pub fn kills(run: &Path) -> Result<String, Box<dyn Error>> {
    Ok(Kills::read(run)?.report(&Project::read()?))
}
