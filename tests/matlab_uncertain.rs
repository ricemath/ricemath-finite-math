//! Given the MATLAB binding, the scope document and the C header, every in-scope scalar function
//! with a MATLAB wrapper has a generated measured path, and the page explains the call.
use std::fs;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).expect("read file")
}

fn in_scope_names() -> Vec<String> {
    let mut names = Vec::new();
    for line in read("docs/uncertainty-scope.md").lines() {
        let Some(rest) = line.strip_prefix("| `") else {
            continue;
        };
        let Some((path, tail)) = rest.split_once("` |") else {
            continue;
        };
        if !tail.trim_start().starts_with("in scope") || path.ends_with("_u") {
            continue;
        }
        names.push(path.rsplit("::").next().unwrap_or(path).to_string());
    }
    names
}

#[test]
fn every_in_scope_function_with_a_wrapper_has_a_measured_path() {
    let table = read("matlab/generated/ricemath_finitemath_mex_table.h");
    let mut covered = 0;
    for name in in_scope_names() {
        let wrapper = format!("matlab/generated/+ricemath/+finitemath/{name}.m");
        if !root().join(wrapper).is_file() {
            continue;
        }
        assert!(
            table.contains(&format!("rm_finite_{name}_propagate(")),
            "no path: {name}"
        );
        assert!(
            table.contains(&format!("rm_finite_{name}_propagate_f32(")),
            "no f32: {name}"
        );
        covered += 1;
    }
    assert!(covered >= 26, "too few functions covered: {covered}");
}

#[test]
fn page_explains_plain_first_then_measured_calls() {
    let page = read("docs/matlab.md");
    let measured = page.find("## Measured inputs").expect("measured section");
    let quick = page.find("## Quick start").expect("quick start");
    assert!(quick < measured);
    assert!(!page[..measured].contains("std_dev"));
    for text in [
        "Plain calls do not change",
        "independent",
        "ricemath:finitemath:near_limit",
        "RiceMath Uncertain handle",
        "r(i, j)",
        "struct array",
    ] {
        assert!(page[measured..].contains(text), "missing: {text}");
    }
}

#[test]
fn records_are_inspected_only_where_the_numeric_check_fails() {
    let call = read("matlab/src/ricemath_finitemath_call.m");
    let numeric = call.find("if ~isnumeric(value)").expect("numeric check");
    let record = call.find("if isstruct(value)").expect("record check");
    assert!(numeric < record);
    assert!(call[numeric..record].lines().count() <= 2);
}
