//! Given the COBOL folder, when its files are read, then every function with a C `_propagate` function
//! has a `-U` entry that calls it, the user page puts plain usage before the uncertainty section, and the
//! example and the build script cover the notes.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file is readable")
}

fn propagate_names() -> Vec<String> {
    let header = read("capi/include/ricemath_finite_math_uncertain.h");
    let mut names = Vec::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_finite_") else {
            continue;
        };
        if let Some((name, _)) = rest.split_once("_propagate(") {
            names.push(name.to_string());
        }
    }
    names
}

#[test]
fn given_each_propagate_function_when_cobol_copybook_is_read_then_a_u_entry_calls_it() {
    let proc_text = read("cobol/copy/rmfinite-u-proc.cpy");
    let names = propagate_names();
    assert!(names.len() >= 20, "found {} names", names.len());
    for name in names {
        let para = format!("RM-{}-U.", name.to_uppercase().replace('_', "-"));
        assert!(proc_text.contains(&para), "missing entry {para}");
        let call = format!("CALL \"rm_finite_{name}_propagate\"");
        assert!(proc_text.contains(&call), "missing call {call}");
    }
    assert!(proc_text.contains("rm_finite_math_note_text"));
}

#[test]
fn given_the_user_page_when_read_then_plain_usage_comes_before_uncertainty() {
    let page = read("cobol/README.md");
    let section = page.find("## Uncertainty").expect("uncertainty section");
    let plain = &page[..section];
    for word in ["uncertain", "std_dev", "deviation", "near_limit"] {
        assert!(!plain.contains(word), "plain part names {word}");
    }
    let rest = &page[section..];
    assert!(rest.contains("plain calls above do not change"));
    assert!(rest.contains("RMU-NOTE-TEXT"));
    assert!(rest.contains("<!-- uncertain example output -->"));
}

#[test]
fn given_the_build_script_when_read_then_it_runs_the_uncertain_test_and_example() {
    let script = read("cobol/build.sh");
    assert!(script.contains("cobol/test/uncertain.cob"));
    assert!(script.contains("cobol/example/uncertain.cob"));
    let example = read("cobol/example/uncertain.cob");
    assert!(example.contains("RMU-NOTE-TEXT"));
}
