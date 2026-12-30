//! Prints reports about the Contract. The check itself runs in `cargo test`.

use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "Usage:
  obligate              List the obligations, their tests, and the source files that no part covers
  obligate kills PATH   Show what each test caught in a mutation run. PATH is its mutants.out folder";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let report = match arguments.iter().map(String::as_str).collect::<Vec<&str>>()[..] {
        [] => obligate::report(),
        ["kills", run] => obligate::kills(Path::new(run)),
        _ => Err(USAGE.into()),
    };
    match report {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
