//! Given Cargo.toml names libm, when it is read, then the version is exactly `=0.2.16`.
use std::fs;
use std::path::Path;

#[test]
fn libm_version_is_exact_pin() {
    let root = env!("CARGO_MANIFEST_DIR");
    let text = fs::read_to_string(Path::new(root).join("Cargo.toml")).unwrap();
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("libm ="))
        .expect("Cargo.toml names libm");
    assert!(line.contains("\"=0.2.16\""), "libm line is: {line}");
}
