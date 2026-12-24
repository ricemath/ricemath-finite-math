//! Examples and structure of the page "Numbers with an uncertainty", run as tests.
use ricemath_finite_math::{When, pmt, tvm::pmt_u, uncertain::Measured};

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const README: &str = include_str!("../README.md");
const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");

fn call(rate_sd: f64) -> (f64, String) {
    let plain: f64 = pmt(0.01, 12.0, 1000.0, 0.0, When::End).unwrap();
    let rate = Measured::new(0.01_f64, rate_sd).unwrap(); // page: 0.002
    let measured = pmt_u(
        rate,
        Measured::exact(12.0),
        Measured::exact(1000.0),
        Measured::exact(0.0),
        When::End,
    )
    .unwrap();
    assert_eq!(measured.value.to_bits(), plain.to_bits());
    (plain, format!("uncertain: {measured}"))
}

#[test]
fn page_example_output_equals_the_run() {
    // Given the Rust example on the page, when it runs, then it prints the lines on the page.
    let (plain, line) = call(0.002);
    assert!(PAGE.contains(&format!("plain: {plain}\n{line}\n")));
    // Given a large std_dev, when it runs, then the near_limit warning names the input.
    let (_, warned) = call(0.6);
    assert!(PAGE.contains(&warned), "warning line differs: {warned}");
}

#[test]
fn page_example_block_is_this_code() {
    // Given the Rust block on the page, when compared, then its body is in this file.
    let block = PAGE
        .split("```rust\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let body = block.split_once("fn main() {\n").unwrap().1;
    let body = body.strip_suffix("\n}").unwrap();
    let body = body.replace(
        "println!(\"plain: {plain}\");\n    println!(\"uncertain: {measured}\");",
        "",
    );
    for line in body.lines().filter(|l| !l.trim().is_empty()) {
        let src = include_str!("uncertain_guide.rs").replace("rate_sd", "0.002");
        assert!(src.contains(line.trim()), "{line}");
    }
}

#[test]
fn plain_comes_first_and_nothing_changes_is_section_two() {
    // Given README.md and the guide, when read, then the plain call comes first.
    assert!(PAGE.contains("## Without uncertainty nothing changes"));
    let h2: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(h2[1], "## Without uncertainty nothing changes");
    let section = README.find("## Numbers with an uncertainty").unwrap();
    assert!(README.find("## Quick start").unwrap() < section);
    assert!(README[..section].find("pmt(").unwrap() < section);
    assert!(!README[..section].contains("uncertain"));
    assert!(section < README.find("## Release notes").unwrap());
}

#[test]
fn every_function_names_its_uncertain_form() {
    // Given each function section of functions.md, when read, then it has the uncertainty line.
    let sections = FUNCTIONS.matches("\n### ").count();
    assert_eq!(FUNCTIONS.matches("**With uncertainty:**").count(), sections);
    assert!(FUNCTIONS.contains("`pmt_u`"));
    assert!(FUNCTIONS.contains("near_limit"));
}
