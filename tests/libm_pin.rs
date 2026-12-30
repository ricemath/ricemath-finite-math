//! Given Cargo.toml names libm, when it is read, then the version is exactly `=0.2.16`.
//! The flat form `libm = "..."`, the inline form `libm = { version = "...", ... }`, and the
//! table form `[dependencies.libm]` with a `version = "..."` line are all read. `cargo package`
//! rewrites the manifest into the table form, so that form must carry exactly `=0.2.16` too.
use std::fs;
use std::path::Path;

fn quoted_value(s: &str) -> Option<String> {
    let s = s.trim();
    let s = s.strip_prefix('=')?.trim();
    let q = s.chars().next()?;
    if q != '"' && q != '\'' {
        return None;
    }
    let end = s[1..].find(q)? + 1;
    Some(s[1..end].to_string())
}

fn version_in_inline(text: &str) -> Option<String> {
    let idx = text.find("version")?;
    quoted_value(text[idx + "version".len()..].trim_start())
}

fn libm_version(text: &str) -> Option<String> {
    let mut in_libm_table = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_libm_table = t
                .trim_start_matches('[')
                .trim_end_matches(']')
                .ends_with("dependencies.libm");
            continue;
        }
        if in_libm_table {
            if let Some(rest) = t.strip_prefix("version") {
                if let Some(v) =
                    quoted_value(&format!("={}", rest.trim_start().trim_start_matches('=')))
                {
                    return Some(v);
                }
            }
        }
        if let Some(rest) = t.strip_prefix("libm") {
            let rest = rest.trim_start();
            if let Some(after) = rest.strip_prefix('=') {
                let value = after.trim();
                if value.starts_with('{') {
                    if let Some(v) = version_in_inline(value) {
                        return Some(v);
                    }
                } else if let Some(v) = quoted_value(rest) {
                    return Some(v);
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

#[test]
fn libm_version_parser_reads_all_forms() {
    assert_eq!(
        libm_version("libm = \"=0.2.16\"\n").as_deref(),
        Some("=0.2.16")
    );
    assert_eq!(
        libm_version("libm=\"=0.2.16\"\n").as_deref(),
        Some("=0.2.16")
    );
    assert_eq!(
        libm_version("libm = { version = \"=0.2.16\", default-features = false }\n").as_deref(),
        Some("=0.2.16")
    );
    assert_eq!(
        libm_version("[dependencies.libm]\nversion = \"=0.2.16\"\n").as_deref(),
        Some("=0.2.16")
    );
    assert_eq!(
        libm_version("[dependencies]\nlibm = \"0.2.16\"\n").as_deref(),
        Some("0.2.16")
    );
    assert_eq!(
        libm_version("[dependencies.other]\nversion = \"1\"\n"),
        None
    );
}
