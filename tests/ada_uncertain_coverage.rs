//! Coverage gate: each function with an uncertainty form (`_u` or `_propagate`; the `_f32` form
//! counts with its `f64` form) in the C header has a `Measured` overload in `ada/src`, or is in
//! `NO_FORM` with a reason. Reads the header and the Ada sources only. Run by `cargo test`
//! in `tools/gate.sh`.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// (C base name, reason). A function that cannot have an Ada uncertainty form. "Not written
/// yet" is not a reason. Every function of the header has a form today, so the list is empty.
const NO_FORM: [(&str, &str); 0] = [];

const HEADER: &str = "capi/include/ricemath_finite_math_uncertain.h";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Base names of the functions that have a `_u` or `_propagate` form.
fn header_functions(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_finite_") else {
            continue;
        };
        let rest = rest.strip_prefix("math_").unwrap_or(rest);
        let Some(base) = rest
            .strip_suffix("_propagate")
            .or_else(|| rest.strip_suffix("_u"))
        else {
            continue;
        };
        out.insert(base.strip_suffix("_f32").unwrap_or(base).to_string());
    }
    out
}

/// Lower-case text of all `.ads` files in a directory.
fn ada_specs(dir: &Path) -> String {
    let mut text = String::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "ads") {
            text.push_str(&fs::read_to_string(&path).unwrap().to_lowercase());
            text.push('\n');
        }
    }
    text
}

fn has_measured_overload(specs: &str, name: &str) -> bool {
    let key = format!("function {name}");
    specs.match_indices(&key).any(|(i, _)| {
        let tail = &specs[i + key.len()..];
        tail.starts_with(|c: char| c.is_whitespace() || c == '(')
            && tail.split(';').next().unwrap_or("").contains("measured")
    })
}

/// Functions of the header with no Ada form and no entry in `NO_FORM`.
fn missing(header: &str, ada_dir: &Path) -> Vec<String> {
    let specs = ada_specs(ada_dir);
    header_functions(header)
        .into_iter()
        .filter(|f| !NO_FORM.iter().any(|(n, _)| n == f))
        .filter(|f| !has_measured_overload(&specs, f))
        .collect()
}

fn header() -> String {
    fs::read_to_string(root().join(HEADER)).unwrap()
}

#[test]
fn coverage_passes() {
    let m = missing(&header(), &root().join("ada/src"));
    assert!(m.is_empty(), "no Ada uncertainty form for: {m:?}");
    assert!(header_functions(&header()).len() >= 26);
}

#[test]
fn removed_form_fails() {
    let tmp = std::env::temp_dir().join(format!("ada_cov_copy_{}", std::process::id()));
    fs::create_dir_all(&tmp).unwrap();
    for entry in fs::read_dir(root().join("ada/src")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_owned();
        let mut text = fs::read_to_string(&path).unwrap();
        if name == "ricemath_finite_math-amortization.ads" {
            // Remove the word `Measured` from every Total_Paid declaration of the copy.
            let mut out = String::new();
            for (n, chunk) in text.split("function Total_Paid").enumerate() {
                if n == 0 {
                    out.push_str(chunk);
                } else {
                    out.push_str("function Total_Paid");
                    out.push_str(&chunk.replacen("Measured", "Plain", 1));
                }
            }
            text = out;
        }
        fs::write(tmp.join(name), text).unwrap();
    }
    let m = missing(&header(), &tmp);
    fs::remove_dir_all(&tmp).unwrap();
    assert!(m.contains(&"total_paid".to_string()), "got {m:?}");
}

#[test]
fn exceptions_have_reasons() {
    let known = header_functions(&header());
    for (name, reason) in NO_FORM {
        assert!(known.contains(name), "{name} is not in the header");
        let r = reason.trim().to_lowercase();
        assert!(!r.is_empty() && !r.contains("not written yet"), "{name}");
    }
}

#[test]
fn gate_runs_coverage() {
    let gate = fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    assert!(gate.contains("cargo test --offline --locked $J --test ada_uncertain_coverage"));
    assert!(gate.contains("cargo test --offline --locked $J --workspace"));
}
