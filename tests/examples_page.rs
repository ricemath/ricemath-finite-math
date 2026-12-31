//! Runs the worked examples of docs/pages/examples.md and checks each printed result on the page.

use std::path::PathBuf;

fn page() -> Option<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/pages/examples.md");
    if !root.join("docs/pages").is_dir() {
        println!("docs/pages is not in this copy of the crate: examples page not checked");
        return None;
    }
    Some(std::fs::read_to_string(path).expect("docs/pages/examples.md is missing"))
}

fn car_loan_monthly_payment() -> Result<(), ricemath_finite_math::Error> {
    use ricemath_finite_math::{When, pmt};
    let principal = 20_000.0_f64; // currency units
    let monthly_rate = 0.005_f64; // 6 % a year, as a fraction per month
    let months = 60.0_f64;
    let payment = -pmt(monthly_rate, months, principal, 0.0, When::End)?;
    println!("Payment per month: {payment:.2}");
    Ok(())
}

fn van_straight_line_depreciation() -> Result<(), ricemath_finite_math::Error> {
    use ricemath_finite_math::straight_line;
    let cost = 30_000.0_f64; // currency units
    let salvage = 3_000.0_f64; // currency units
    let life = 6_u32; // years
    let per_year = straight_line(cost, salvage, life)?;
    println!("Depreciation per year: {per_year:.2}");
    Ok(())
}

fn savings_compound_growth() -> Result<(), ricemath_finite_math::Error> {
    use ricemath_finite_math::compound_amount;
    let principal = 1_000.0_f64; // currency units
    let apr = 0.05_f64; // nominal rate per year, as a fraction
    let balance = compound_amount(principal, apr, 12, 3.0)?;
    println!("Balance after 3 years: {balance:.2}");
    Ok(())
}

fn card_effective_annual_rate() -> Result<(), ricemath_finite_math::Error> {
    use ricemath_finite_math::effective_rate;
    let apr = 0.06_f64; // nominal rate per year, compounded monthly
    let ear = effective_rate(apr, 12)?;
    println!("Effective annual rate: {:.2} %", ear * 100.0);
    Ok(())
}

#[test]
fn each_example_runs() -> Result<(), ricemath_finite_math::Error> {
    car_loan_monthly_payment()?;
    van_straight_line_depreciation()?;
    savings_compound_growth()?;
    card_effective_annual_rate()
}

#[test]
fn each_printed_result_is_on_the_page() {
    let Some(text) = page() else { return };
    for line in [
        "Payment per month: 386.66",
        "Depreciation per year: 4500.00",
        "Balance after 3 years: 1161.47",
        "Effective annual rate: 6.17 %",
    ] {
        assert!(
            text.contains(line),
            "examples page lacks printed result: {line}"
        );
    }
}

#[test]
fn each_rust_block_is_a_function_of_this_file() {
    let Some(text) = page() else { return };
    let source = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/examples_page.rs"),
    )
    .expect("tests/examples_page.rs is missing");
    let blocks: Vec<&str> = text.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 4, "the page needs four Rust blocks");
    for block in blocks {
        let body = block.split("\n```").next().unwrap_or("");
        assert!(
            source.contains(body),
            "Rust block differs from its test: {body:.40}"
        );
    }
}
