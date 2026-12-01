//! Runs every Rust block of the documentation pages, and checks the structure of `README.md`.

use ricemath_finite_math::{Error, When, irr, pmt};

const README: &str = include_str!("../README.md");

#[test]
fn readme_compute_a_monthly_loan_payment() -> Result<(), Error> {
    let rate = 0.075_f64 / 12.0; // per month, as a fraction
    let months = 180.0;
    let payment = pmt(rate, months, 200_000.0, 0.0, When::End)?;
    assert!((payment + 1_854.024_720_005_461_9).abs() < 1e-9);
    Ok(())
}

#[test]
fn readme_handle_errors_and_input_rules() {
    // All cash flows have one sign, so there is no internal rate of return.
    let result = irr(&[100.0_f64, 50.0]);
    assert!(matches!(result, Err(Error::NoSolution { .. })));
}

#[test]
fn readme_has_the_eight_sections_in_order() {
    let marks = [
        "# ricemath-finite-math",
        "\n## What you can compute",
        "\n## Install the crate",
        "\n## Function index",
        "\n## Handle errors and input rules",
        "\n## Check accuracy and validation",
        "\n## Use from other languages",
        "\n## Citations and licence",
    ];
    let mut rest = README;
    for mark in marks {
        let found = rest.split_once(mark);
        assert!(found.is_some(), "missing or out of order: {mark}");
        rest = found.map_or("", |(_, after)| after);
    }
}

#[test]
fn readme_function_index_lists_every_root_function() {
    let root = include_str!("../src/lib.rs");
    let mut count = 0;
    // Each `pub use module::...;` statement; lower-case names are the functions.
    for statement in root.split("\npub use ").skip(1) {
        let path = statement.split(';').next().unwrap_or("");
        let names = path.split_once("::").map_or("", |(_, names)| names);
        for name in names.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if name.starts_with(|c: char| c.is_ascii_lowercase()) {
                let row = format!("\n| `{name}` |");
                assert!(README.contains(&row), "no index row for {name}");
                count += 1;
            }
        }
    }
    assert_eq!(count, 42);
}

#[test]
fn guide_pages_have_required_sections_and_tested_blocks() {
    // Given each guide, when read, then its sections and runnable block are present.
    for page in [
        "loan-payment-future-value-present-value",
        "interest-rate-and-number-of-periods",
        "loan-amortization-schedule",
        "net-present-value-and-irr",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let doc = std::fs::read_to_string(path).unwrap();
        for section in ["## Compute", "## Inputs", "## Handle errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(doc.contains(section), "{page}: missing {section}");
        }
        assert!(doc.lines().count() <= 70, "{page}: too long");
        let mut blocks = doc.split("```rust\n").skip(1);
        let block = blocks.next().unwrap().split("\n```").next().unwrap();
        assert!(blocks.next().is_none(), "{page}: unexpected extra Rust block");
        let body = block.split_once("fn main() -> Result<(), Error> {\n").unwrap().1;
        let body = body.strip_suffix("\n}").unwrap();
        assert!(include_str!("doc_examples.rs").contains(body), "{page}: example differs from its test");
    }
}
