//! Given Cargo.toml names libm, when it is read, then the version is exactly `=0.2.16`.
//! The flat form `libm = "..."` is read from the repository manifest. `cargo package` rewrites
//! the manifest as a `[dependencies.libm]` table with a `version = "..."` line, so that form is
//! read too; both must carry exactly `=0.2.16`.
use std::fs;
use std::path::Path;

fn libm_version(text: &str) -> Option<String> {
    let mut in_libm_table = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_libm_table = t == "[dependencies.libm]";
            continue;
        }
        if let Some(rest) = t.strip_prefix("libm") {
            let rest = rest.trim_start();
            if let Some(v) = rest.strip_prefix('=') {
                return Some(v.trim().trim_matches('"').to_string());
            }
        }
        if in_libm_table {
            if let Some(rest) = t.strip_prefix("version") {
                if let Some(v) = rest.trim_start().strip_prefix('=') {
                    return Some(v.trim().trim_matches('"').to_string());
                }
            }
        }
    }
    None
}

#[test]
fn libm_version_is_exact_pin() {
    let root = env!("CARGO_MANIFEST_DIR");
    let text = fs::read_to_string(Path::new(root).join("Cargo.toml")).unwrap();
    let version = libm_version(&text).expect("Cargo.toml names libm");
    assert_eq!(version, "=0.2.16", "libm version is not the exact pin");
}
