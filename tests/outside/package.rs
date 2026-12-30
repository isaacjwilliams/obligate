use std::path::Path;
use std::process::Command;

use serde_json::Value;

/// What Cargo says about obligate itself.
fn package() -> Value {
    let mut command = Command::new(env!("CARGO"));
    command.args(["metadata", "--no-deps", "--format-version=1"]).current_dir(Path::new(env!("CARGO_MANIFEST_DIR")));
    let answer: Value = serde_json::from_slice(&command.output().unwrap().stdout).unwrap();
    answer["packages"][0].clone()
}

// Contract: package/P1
#[test]
fn it_is_built_with_the_oldest_rust_it_supports() {
    let oldest = package()["rust_version"].as_str().unwrap().to_string();
    assert_eq!(oldest, "1.99");
    let tools = include_str!("../../mise.toml");
    assert!(tools.contains(&format!("rust = {{ version = \"{oldest}.")), "mise.toml has another version of Rust");
}

// Contract: package/P2
#[test]
fn it_depends_only_on_what_was_agreed() {
    let dependencies = package()["dependencies"].as_array().unwrap().clone();
    let names: Vec<&str> = dependencies.iter().map(|dependency| dependency["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["proc-macro2", "serde_json", "syn"]);
    for dependency in &dependencies {
        assert!(dependency["req"].as_str().unwrap().starts_with('^'), "{dependency} is pinned to an exact version");
    }
}
