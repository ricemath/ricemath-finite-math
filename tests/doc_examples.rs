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
        "compound-interest-and-effective-rate",
        "annuity-and-perpetuity",
        "depreciation",
        "matrix-solve-determinant-inverse",
        "markov-chain-stationary-and-absorbing",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let doc = std::fs::read_to_string(path).unwrap();
        for section in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(doc.contains(section), "{page}: missing {section}");
        }
        assert!(doc.lines().count() <= 70, "{page}: too long");
        let mut blocks = doc.split("```rust\n").skip(1);
        let block = blocks.next().unwrap().split("\n```").next().unwrap();
        assert!(
            blocks.next().is_none(),
            "{page}: unexpected extra Rust block"
        );
        let body = block
            .split_once("fn main() -> Result<(), Error> {\n")
            .unwrap()
            .1;
        let body = body.strip_suffix("\n}").unwrap();
        assert!(
            include_str!("doc_examples.rs").contains(body),
            "{page}: example differs from its test"
        );
    }
}

#[test]
fn interest_rate_and_number_of_periods_block_1() -> Result<(), Error> {
    use ricemath_finite_math::{When, nper, pmt, rate};
    let monthly = 0.01_f64; // fraction per month
    let months = 12.0;
    let principal = 1000.0; // currency units
    let payment = pmt(monthly, months, principal, 0.0, When::End)?;
    let solved_rate = rate(months, payment, principal, 0.0, When::End)?;
    let periods = nper(monthly, payment, principal, 0.0, When::End)?;
    println!("Rate/month: {solved_rate}; months: {periods}");
    assert!((periods - months).abs() <= 64.0 * f64::EPSILON * months);
    assert!(solved_rate > 0.0);
    Ok(())
}

#[test]
fn loan_amortization_schedule_block_1() -> Result<(), Error> {
    use ricemath_finite_math::{balance_after, schedule, total_interest, total_paid};
    let rate = 0.01_f64; // fraction per month
    let months = 12; // integer payment count
    let principal = 1000.0; // currency units
    for period in schedule(rate, months, principal)? {
        println!("{period:?}"); // number, payment, interest, principal, balance
    }
    let remaining = balance_after(rate, months, principal, months)?;
    let interest = total_interest(rate, months, principal)?;
    let paid = total_paid(rate, months, principal)?;
    println!("Final balance: {remaining}; total interest: {interest}; total paid: {paid}");
    assert_eq!(remaining.to_bits(), 0.0_f64.to_bits());
    assert!(paid > principal);
    Ok(())
}

#[test]
fn loan_payment_future_value_present_value_block_1() -> Result<(), Error> {
    use ricemath_finite_math::{When, fv, pmt, pv};
    let rate = 0.01_f64; // fraction per month
    let months = 12.0;
    let principal = 1000.0; // currency units received
    let payment = pmt(rate, months, principal, 0.0, When::End)?;
    let present = pv(rate, months, payment, 0.0, When::End)?;
    let future = fv(rate, months, payment, principal, When::End)?;
    println!("Payment/month: {payment}; present: {present}; future: {future}");
    assert!(payment < 0.0);
    assert!((present - principal).abs() <= 64.0 * f64::EPSILON * principal);
    Ok(())
}

#[test]
fn net_present_value_and_irr_block_1() -> Result<(), Error> {
    use ricemath_finite_math::{irr, mirr, npv};
    let values = [-200.0_f64, 220.0]; // currency units at years 0 and 1
    let discount = 0.01; // fraction per year
    let value = npv(discount, &values)?;
    let internal = irr(&values)?;
    let modified = mirr(&values, discount, discount)?;
    println!("NPV: {value}; IRR/year: {internal}; MIRR/year: {modified}");
    assert!(value > 0.0);
    assert!(npv(internal, &values)?.abs() <= 256.0 * f64::EPSILON * 220.0);
    assert!(matches!(
        irr(&[100.0_f64, 50.0]),
        Err(Error::NoSolution { .. })
    ));
    Ok(())
}
