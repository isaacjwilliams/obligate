// Contract: package/P1
#[test]
fn it_is_built_with_the_oldest_rust_it_supports() {
    let oldest = env!("CARGO_PKG_RUST_VERSION");
    assert_eq!(oldest, "1.99");
    let tools = include_str!("../../mise.toml");
    assert!(tools.contains(&format!("rust = {{ version = \"{oldest}.")), "mise.toml has another version of Rust");
}
