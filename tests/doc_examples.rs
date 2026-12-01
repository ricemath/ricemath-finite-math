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
fn compound_interest_and_effective_rate_block_1() -> Result<(), Error> {
    use ricemath_finite_math::{
        compound_amount, effective_rate, nominal_rate, simple_interest, time_to_multiple,
    };
    let principal = 1000.0_f64; // currency units
    let apr = 0.06; // nominal rate per year, as a fraction
    let amount = compound_amount(principal, apr, 12, 1.0)?; // monthly, one year
    let ear = effective_rate(apr, 12)?;
    let back = nominal_rate(ear, 12)?;
    let doubling = time_to_multiple(0.07, 2.0)?; // periods (years) at 7 % per period
    let earned = simple_interest(principal, apr, 2.0)?; // interest only, two years
    println!("Balance: {amount}; EAR: {ear}; doubling time: {doubling}; simple: {earned}");
    assert!((amount - principal * (1.0 + ear)).abs() <= 64.0 * f64::EPSILON * amount);
    assert!((back - apr).abs() <= 64.0 * f64::EPSILON * apr);
    assert!(doubling > 10.0 && doubling < 11.0);
    assert!(matches!(
        effective_rate(apr, 0),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}

#[test]
fn annuity_and_perpetuity_block_1() -> Result<(), Error> {
    use ricemath_finite_math::{When, annuity_fv, annuity_pv, perpetuity, sinking_fund_payment};
    let rate = 0.005_f64; // per month, as a fraction
    let months = 360.0;
    let payment = 1000.0; // currency units per month
    let ordinary = annuity_pv(rate, months, payment, When::End)?;
    let due = annuity_pv(rate, months, payment, When::Begin)?;
    let target = annuity_fv(rate, months, payment, When::End)?;
    let deposit = sinking_fund_payment(rate, months, target, When::End)?;
    let forever = perpetuity(rate, payment, When::End)?;
    println!("PV: {ordinary}; due: {due}; deposit: {deposit}; perpetuity: {forever}");
    assert!((due - ordinary * (1.0 + rate)).abs() <= 256.0 * f64::EPSILON * due);
    assert!((deposit - payment).abs() <= 256.0 * f64::EPSILON * payment);
    assert!(forever > ordinary);
    assert!(matches!(
        perpetuity(0.0_f64, payment, When::End),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}

#[test]
fn depreciation_block_1() -> Result<(), Error> {
    use ricemath_finite_math::{
        declining_balance, double_declining_balance, straight_line, sum_of_years_digits,
    };
    let cost = 10_000.0_f64; // currency units
    let salvage = 1_000.0;
    let life = 5; // periods
    let level = straight_line(cost, salvage, life)?;
    let mut syd_total = 0.0;
    let mut ddb_total = 0.0;
    for period in 1..=life {
        syd_total += sum_of_years_digits(cost, salvage, life, period)?;
        ddb_total += double_declining_balance(cost, salvage, life, period)?;
    }
    let first = declining_balance(cost, salvage, life, 1)?;
    println!("SL: {level}; DB first: {first}; SYD total: {syd_total}; DDB total: {ddb_total}");
    assert!((level * 5.0 - 9_000.0).abs() <= 16.0 * f64::EPSILON * cost);
    assert!((syd_total - 9_000.0).abs() <= 256.0 * f64::EPSILON * cost);
    assert!(ddb_total <= 9_000.0 + 256.0 * f64::EPSILON * cost);
    assert!(matches!(
        straight_line(cost, salvage, 0),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}

#[test]
fn matrix_solve_determinant_inverse_block_1() -> Result<(), Error> {
    use ricemath_finite_math::{determinant, inverse, multiply, solve};
    let a = [2.0_f64, 1.0, 1.0, 3.0]; // 2 x 2, row-major
    let b = [3.0, 5.0];
    let mut x = [0.0; 2];
    let mut work = [0.0; 4]; // n * n scratch values
    solve(2, &a, &b, &mut x, &mut work)?;
    let det = determinant(2, &a, &mut work)?;
    let mut inv = [0.0; 4];
    inverse(2, &a, &mut inv, &mut work)?;
    let mut product = [0.0; 4];
    multiply(2, 2, 2, &a, &inv, &mut product)?;
    println!("x: {x:?}; det: {det}; A * inverse: {product:?}");
    assert!((2.0 * x[0] + x[1] - 3.0).abs() <= 64.0 * f64::EPSILON * 3.0);
    assert!((x[0] + 3.0 * x[1] - 5.0).abs() <= 64.0 * f64::EPSILON * 5.0);
    assert!((det - 5.0).abs() <= 64.0 * f64::EPSILON * 5.0);
    assert!((product[0] - 1.0).abs() <= 64.0 * f64::EPSILON);
    let singular = [1.0_f64, 2.0, 2.0, 4.0];
    assert!(matches!(
        solve(2, &singular, &b, &mut x, &mut work),
        Err(Error::Singular)
    ));
    Ok(())
}

#[test]
fn markov_chain_stationary_and_absorbing_block_1() -> Result<(), Error> {
    use ricemath_finite_math::{
        absorption_probabilities, expected_steps, is_row_stochastic, stationary_distribution,
    };
    let p = [0.9_f64, 0.1, 0.5, 0.5]; // 2 states, row-major, rows sum to 1
    assert!(is_row_stochastic(2, &p, 1e-12)?);
    let mut pi = [0.0; 2];
    let mut work = [0.0; 10]; // 2 * n * n + n scratch values
    stationary_distribution(2, &p, &mut pi, &mut work)?;
    // Random walk on 0..3 with absorbing ends: transient states 1 and 2.
    let q = [0.0, 0.5, 0.5, 0.0]; // transient to transient
    let r = [0.5, 0.0, 0.0, 0.5]; // transient to absorbing
    let mut steps = [0.0_f64; 2];
    expected_steps(2, &q, &mut steps, &mut [0.0; 10])?;
    let mut b = [0.0_f64; 4];
    absorption_probabilities(2, 2, &q, &r, &mut b, &mut [0.0; 12])?;
    println!("pi: {pi:?}; steps: {steps:?}; absorption: {b:?}");
    assert!((pi[0] - 5.0 / 6.0).abs() <= 64.0 * f64::EPSILON);
    assert!((pi[0] + pi[1] - 1.0).abs() <= 64.0 * f64::EPSILON);
    assert!((steps[0] - 2.0).abs() <= 64.0 * f64::EPSILON * 2.0);
    assert!((b[0] - 2.0 / 3.0).abs() <= 64.0 * f64::EPSILON);
    assert!(matches!(
        expected_steps(1, &[1.0_f64], &mut [0.0], &mut [0.0; 3]),
        Err(Error::Singular)
    ));
    Ok(())
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given README.md and every guide page, when each relative link is followed,
    // then the target file exists in the repository.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "md") {
            files.push(path);
        }
    }
    let mut checked = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let dir = file.parent().unwrap();
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap();
            if target.contains("://") || target.starts_with('#') || target.starts_with("mailto:") {
                continue;
            }
            let path = target.split('#').next().unwrap();
            assert!(
                dir.join(path).exists(),
                "{}: broken link {target}",
                file.display()
            );
            checked += 1;
        }
    }
    assert!(checked > 40);
}

#[test]
fn guide_index_lists_every_page() {
    // Given docs/guide/index.md, when read, then every other guide page is linked
    // and the question map is present.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    let index = std::fs::read_to_string(root.join("index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    assert!(index.contains("## Pages still to write"));
    for entry in std::fs::read_dir(&root).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        let is_page = std::path::Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
        if name != "index.md" && is_page {
            assert!(index.contains(&format!("]({name})")), "index lacks {name}");
        }
    }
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
