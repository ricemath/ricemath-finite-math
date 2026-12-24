//! The Ada sources and tests use `Real'Model_Epsilon`, never `Real'Epsilon`.
//!
//! The attribute `'Epsilon` is derived from the declared digits of the type: it is 8 times the
//! f32 machine epsilon and 4 times the f64 machine epsilon. `'Model_Epsilon` is the machine
//! epsilon, as Rust's `EPSILON` is. `tools/gate.sh` has the same check as a grep step.

use std::fs;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read ada directory") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            collect(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// True when `line` has the attribute `'Epsilon` (any case) that is not `'Model_Epsilon`.
fn has_epsilon_attribute(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let needle = b"'epsilon";
    let mut i = 0;
    while i + needle.len() <= bytes.len() {
        if &bytes[i..i + needle.len()] == needle {
            let next = bytes.get(i + needle.len()).copied().unwrap_or(b' ');
            if !(next.is_ascii_alphanumeric() || next == b'_') {
                return true;
            }
        }
        i += 1;
    }
    false
}

#[test]
fn ada_sources_have_no_epsilon_attribute() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("ada");
    let mut files = Vec::new();
    collect(&root, &mut files);
    let mut hits = Vec::new();
    for file in files {
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "ads" | "adb" | "gpr" | "ada") {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap_or_default();
        for (n, line) in text.lines().enumerate() {
            if has_epsilon_attribute(line) {
                hits.push(format!("{}:{}", file.display(), n + 1));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "'Epsilon used, use 'Model_Epsilon: {hits:?}"
    );
}

#[test]
fn epsilon_check_accepts_model_epsilon_and_flags_epsilon() {
    assert!(!has_epsilon_attribute(
        "Threshold := N * Real'Model_Epsilon * Max;"
    ));
    assert!(!has_epsilon_attribute(
        "Eps : constant := Long_Float'Model_Epsilon;"
    ));
    assert!(has_epsilon_attribute(
        "Bound : constant Real := 2.0 * Real'Epsilon;"
    ));
    assert!(has_epsilon_attribute("x := long_float'epsilon;"));
    assert!(!has_epsilon_attribute(
        "-- 4 * Epsilon in a comment without the attribute"
    ));
}
