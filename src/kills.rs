use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::Path;

use serde_json::Value;

use crate::project::{Project, read};

const INCOMPLETE_RUN: &str = "This mutation run can't show what each test caught, because it stopped at the first \
test program that failed. Add this line to .cargo/mutants.toml, and run cargo-mutants again:

additional_cargo_test_args = [\"--no-fail-fast\"]";

const NO_FAILED_TESTS: &str = "This mutation run has caught mutants, but none of their logs name a test that failed. \
The format of the logs may have changed, with a new version of Rust or cargo-mutants.";

/// The version of cargo-mutants that obligate was tested with. The README and mise.toml give the same one.
const TESTED_VERSION: &str = "27.1.0";

/// Which tests caught which mutants. A mutant is a copy of the code with one deliberate mistake.
#[derive(Default)]
pub struct Kills {
    /// The version of cargo-mutants that made the run.
    version: String,
    mutants: Vec<Mutant>,
    /// How many mutants timed out or didn't compile. Their logs don't show what every test would have done.
    left_out: usize,
}

/// The tests that ran on one mutant. Their names start with their program, as in `Test`.
#[derive(Default)]
struct Mutant {
    passed: BTreeSet<String>,
    failed: BTreeSet<String>,
}

#[derive(Default, Clone, Copy)]
struct Catches {
    all: usize,
    /// Mutants that no other test caught.
    alone: usize,
}

impl Kills {
    /// Reads the `mutants.out` folder that cargo-mutants leaves behind.
    pub fn read(run: &Path) -> Result<Self, Box<dyn Error>> {
        let results: Value = serde_json::from_str(&read(&run.join("outcomes.json"))?)?;
        let version = results["cargo_mutants_version"].as_str().unwrap_or("(unknown version)").to_string();
        let mut kills = Self { version, ..Self::default() };
        let mut has_caught = false;
        for result in results["outcomes"].as_array().ok_or("The mutation run has no results.")? {
            if result["scenario"] == "Baseline" {
                continue;
            }
            if result["summary"] != "CaughtMutant" && result["summary"] != "MissedMutant" {
                kills.left_out += 1;
                continue;
            }
            if !result["phase_results"].to_string().contains("--no-fail-fast") {
                return Err(INCOMPLETE_RUN.into());
            }
            let log = result["log_path"].as_str().ok_or("A result in the mutation run has no log.")?;
            kills.mutants.push(Mutant::read(&read(&run.join(log))?));
            has_caught |= result["summary"] == "CaughtMutant";
        }
        if has_caught && kills.caught() == 0 {
            return Err(NO_FAILED_TESTS.into());
        }
        Ok(kills)
    }

    /// How many mutants made at least one test fail.
    fn caught(&self) -> usize {
        self.mutants.iter().filter(|mutant| !mutant.failed.is_empty()).count()
    }

    /// What each test caught, for every test that ran on at least one mutant.
    fn by_test(&self) -> BTreeMap<String, Catches> {
        let mut tests: BTreeMap<String, Catches> = BTreeMap::new();
        for mutant in &self.mutants {
            for test in &mutant.passed {
                tests.entry(test.clone()).or_default();
            }
            for test in &mutant.failed {
                let catches = tests.entry(test.clone()).or_default();
                catches.all += 1;
                catches.alone += usize::from(mutant.failed.len() == 1);
            }
        }
        tests
    }

    pub fn report(&self, project: &Project) -> String {
        let shared = shared_names(project);
        let mut tests = self.by_test();
        tests.retain(|name, _| !shared.contains(name));

        let mut text = table(&tests, project);
        text += &format!("\nMutants caught by a test: {} of {}\n", self.caught(), self.mutants.len());
        text += &format!("Mutants left out, because they timed out or didn't compile: {}\n", self.left_out);
        text += &list("Obligations whose tests caught nothing", idle_obligations(&tests, project));
        let names = project.code.tests.iter().map(|test| test.name.clone());
        let absent = names.filter(|name| !tests.contains_key(name) && !shared.contains(name));
        text += &list("Tests that didn't run on any mutant", absent.collect());
        text += &list("Tests left out, because another has the same name and program", shared.into_iter().collect());
        if self.version != TESTED_VERSION {
            let version = &self.version;
            text += &format!(
                "\nNote: this run is from cargo-mutants {version}. obligate was tested with {TESTED_VERSION}.\n"
            );
        }
        text
    }
}

impl Mutant {
    /// Reads lines such as `test cart::it_is_empty ... ok`. A line before them says which program they are in, and
    /// `failures:` comes before whatever the failed tests printed.
    fn read(log: &str) -> Self {
        let mut mutant = Self::default();
        let mut program = String::new();
        let mut in_results = true;
        for line in log.lines() {
            if let Some(name) = program_started(line) {
                program = name;
                in_results = true;
            } else if line == "failures:" {
                in_results = false;
            } else if in_results
                && let Some((test, result)) = line.strip_prefix("test ").and_then(|test| test.split_once(" ... "))
            {
                let test = format!("{program}::{}", test.trim_end_matches(" - should panic"));
                match result {
                    "ok" => mutant.passed.insert(test),
                    "FAILED" => mutant.failed.insert(test),
                    _ => false,
                };
            }
        }
        mutant
    }
}

/// Finds `cart` in "Running `/…/deps/cart-8d85e2b9b362fbb8`".
fn program_started(line: &str) -> Option<String> {
    let command = line.trim_start().strip_prefix("Running `")?;
    // Cargo puts quotes around a path with a space in it, and arguments may follow.
    let file = command.rsplit('/').next()?.split([' ', '\'', '`']).next()?;
    let (name, _) = file.rsplit_once('-')?;
    Some(name.to_string())
}

/// The tests that caught least come first.
fn table(tests: &BTreeMap<String, Catches>, project: &Project) -> String {
    let mut rows: Vec<(&String, &Catches)> = tests.iter().collect();
    rows.sort_by_key(|(_, catches)| (catches.alone, catches.all));
    let mut text = String::from("Caught  Only by it  Test (what it proves)\n");
    for (name, Catches { all, alone }) in rows {
        let test = project.code.tests.iter().find(|test| test.name == *name);
        let proves = test.map(|test| test.proves.join(", ")).unwrap_or_default();
        text += &format!("{all:>6}  {alone:>10}  {name} ({proves})\n");
    }
    text
}

/// Obligations are only listed when all their tests ran.
fn idle_obligations(tests: &BTreeMap<String, Catches>, project: &Project) -> Vec<String> {
    let caught_nothing = |name: &String| tests.get(name).is_some_and(|catches| catches.all == 0);
    let is_idle = |id: &String| {
        let proof = project.tests_for(id);
        !proof.is_empty() && proof.iter().all(|test| caught_nothing(&test.name))
    };
    project.contract.obligations.iter().map(|obligation| obligation.id.clone()).filter(is_idle).collect()
}

/// Names that are used twice, for tests in two programs with the same name. A log doesn't say which is which.
fn shared_names(project: &Project) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    project.code.tests.iter().map(|test| test.name.clone()).filter(|name| !seen.insert(name.clone())).collect()
}

fn list(heading: &str, items: Vec<String>) -> String {
    let lines: String = items.iter().map(|item| format!("  {item}\n")).collect();
    format!("\n{heading}: {}\n{lines}", items.len())
}
