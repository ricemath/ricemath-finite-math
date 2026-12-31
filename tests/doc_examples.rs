//! Runs every Rust block of the documentation pages, and checks the structure of `README.md`.

use ricemath_finite_math::Error;

const README: &str = include_str!("../README.md");

#[test]
fn readme_has_the_sections_in_order() {
    let marks = [
        "# ricemath-finite-math",
        "\n**Languages:**",
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Errors",
        "\n## Number types",
        "\n## Accuracy",
        "\n## Sources",
        "\n## Release notes",
        "\n## Help",
        "\n<!-- user-page -->",
    ];
    let mut rest = README;
    for mark in marks {
        let found = rest.split_once(mark);
        assert!(found.is_some(), "missing or out of order: {mark}");
        rest = found.map_or("", |(_, after)| after);
    }
}

// The names that src/generated/ declares; their own tasks bring them to the other readers.
fn generated_names() -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/generated");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).expect("read src/generated") {
        let text = std::fs::read_to_string(entry.expect("entry").path()).expect("read file");
        names.extend(
            text.lines()
                .filter_map(|l| l.strip_prefix("pub fn "))
                .filter_map(|l| l.split(['(', '<']).next())
                .map(str::to_string),
        );
    }
    names
}

#[test]
fn readme_function_index_lists_every_root_function() {
    let root = include_str!("../src/lib.rs");
    let skip = generated_names();
    let mut count = 0;
    // Each `pub use module::...;` statement; lower-case names are the functions.
    for statement in root.split("\npub use ").skip(1) {
        let path = statement.split(';').next().unwrap_or("");
        let names = path.split_once("::").map_or("", |(_, names)| names);
        for name in names.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if name.starts_with(|c: char| c.is_ascii_lowercase()) && !skip.iter().any(|n| n == name)
            {
                let row = format!("\n- [`{name}`](#{name}):");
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

/// The README examples. Each `ex!` call holds the code between its `// @name` and `// @end`
/// lines. The test runs the code, then checks that README.md holds the same code (the plain
/// kind) or the same program (the `main` kind) and, after it, the printed result.
/// With `--nocapture`, a test prints its result for the page builder.
mod examples {
    use core::cell::RefCell;

    thread_local! {
        static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    macro_rules! println {
        ($($arg:tt)*) => {
            OUT.with(|out| {
                use core::fmt::Write as _;
                writeln!(out.borrow_mut(), $($arg)*).unwrap();
            })
        };
    }

    macro_rules! ex {
        ($kind:ident, $name:ident, $($body:tt)*) => {
            mod $name {
                use super::*;
                #[test]
                fn example() {
                    OUT.with(|out| out.borrow_mut().clear());
                    {
                        $($body)*
                    }
                    let printed = OUT.with(|out| out.borrow().clone());
                    check(stringify!($name), stringify!($kind) == "main", &printed);
                }
            }
        };
    }

    fn source_lines(name: &str) -> Vec<String> {
        let source = include_str!("doc_examples.rs");
        let start = format!("// @{name}\n");
        let (_, after) = source.split_once(&start).expect("no example start");
        let (body, _) = after.split_once("    // @end").expect("no example end");
        body.lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line).to_string())
            .collect()
    }

    fn check(name: &str, program: bool, printed: &str) {
        let lines = source_lines(name);
        let code = if program {
            let (uses, rest): (Vec<_>, Vec<_>) =
                lines.iter().partition(|line| line.starts_with("use "));
            let rest: Vec<String> = rest.iter().map(|line| format!("    {line}")).collect();
            let uses: Vec<&str> = uses.iter().map(|line| line.as_str()).collect();
            format!(
                "{}\n\nfn main() {{\n{}\n}}",
                uses.join("\n"),
                rest.join("\n")
            )
        } else {
            lines.join("\n")
        };
        // Shown only with `--nocapture`: the page builder reads these lines.
        std::eprintln!("@@{name}\n{printed}@@end");
        let expected =
            format!("```rust\n{code}\n```\n\nPrinted result:\n\n```text\n{printed}```\n");
        assert!(
            README.contains(&expected),
            "README.md lacks the example {name}"
        );
    }

    use super::README;

    ex! { main, quick_pmt,
    // @quick_pmt
    use ricemath_finite_math::{When, pmt};
    let rate = 0.075_f64 / 12.0; // per month, as a fraction
    let payment = pmt(rate, 180.0, 200_000.0, 0.0, When::End)
        .expect("valid inputs");
    println!("monthly payment: {payment}");
    // @end
    }

    ex! { main, quick_error,
    // @quick_error
    use ricemath_finite_math::irr;
    match irr(&[100.0_f64, 50.0]) {
        Ok(value) => println!("rate: {value}"),
        Err(error) => println!("error: {error}"),
    }
    // @end
    }

    ex! { plain, fv,
    // @fv
    use ricemath_finite_math::{When, fv};
    let value = fv(0.05_f64, 10.0, -100.0, 0.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, pv,
    // @pv
    use ricemath_finite_math::{When, pv};
    let value = pv(0.05_f64, 10.0, -100.0, 0.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, pmt,
    // @pmt
    use ricemath_finite_math::{When, pmt};
    let value = pmt(0.01_f64, 12.0, 1000.0, 0.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, nper,
    // @nper
    use ricemath_finite_math::{When, nper};
    let value = nper(0.01_f64, -100.0, 1000.0, 0.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, rate,
    // @rate
    use ricemath_finite_math::{When, rate};
    let value = rate(12.0_f64, -100.0, 1000.0, 0.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, ipmt,
    // @ipmt
    use ricemath_finite_math::{When, ipmt};
    let value = ipmt(0.01_f64, 1, 12.0, 1000.0, 0.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, ppmt,
    // @ppmt
    use ricemath_finite_math::{When, ppmt};
    let value = ppmt(0.01_f64, 1, 12.0, 1000.0, 0.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, npv,
    // @npv
    use ricemath_finite_math::npv;
    let value = npv(0.1_f64, &[-1000.0, 300.0, 400.0, 500.0]).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, irr,
    // @irr
    use ricemath_finite_math::irr;
    let value = irr(&[-1000.0_f64, 300.0, 400.0, 500.0]).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, mirr,
    // @mirr
    use ricemath_finite_math::mirr;
    let value =
        mirr(&[-1000.0_f64, 300.0, 400.0, 500.0], 0.08, 0.10).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, simple_interest,
    // @simple_interest
    use ricemath_finite_math::simple_interest;
    let value = simple_interest(1000.0_f64, 0.05, 2.0).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, compound_amount,
    // @compound_amount
    use ricemath_finite_math::compound_amount;
    let value = compound_amount(1000.0_f64, 0.06, 12, 1.0).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, continuous_amount,
    // @continuous_amount
    use ricemath_finite_math::continuous_amount;
    let value = continuous_amount(1000.0_f64, 0.06, 1.0).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, effective_rate,
    // @effective_rate
    use ricemath_finite_math::effective_rate;
    let value = effective_rate(0.06_f64, 12).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, nominal_rate,
    // @nominal_rate
    use ricemath_finite_math::nominal_rate;
    let value = nominal_rate(0.061_677_811_864_499_6_f64, 12).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, time_to_multiple,
    // @time_to_multiple
    use ricemath_finite_math::time_to_multiple;
    let value = time_to_multiple(0.07_f64, 2.0).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, annuity_pv,
    // @annuity_pv
    use ricemath_finite_math::{When, annuity_pv};
    let value = annuity_pv(0.05_f64, 10.0, 100.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, annuity_fv,
    // @annuity_fv
    use ricemath_finite_math::{When, annuity_fv};
    let value = annuity_fv(0.05_f64, 10.0, 100.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, growing_annuity_pv,
    // @growing_annuity_pv
    use ricemath_finite_math::growing_annuity_pv;
    let value = growing_annuity_pv(0.08_f64, 0.03, 10.0, 100.0).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, perpetuity,
    // @perpetuity
    use ricemath_finite_math::{When, perpetuity};
    let value = perpetuity(0.05_f64, 100.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, growing_perpetuity,
    // @growing_perpetuity
    use ricemath_finite_math::growing_perpetuity;
    let value = growing_perpetuity(0.08_f64, 0.03, 100.0).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, sinking_fund_payment,
    // @sinking_fund_payment
    use ricemath_finite_math::{When, sinking_fund_payment};
    let value =
        sinking_fund_payment(0.05_f64, 10.0, 10_000.0, When::End).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, schedule,
    // @schedule
    use ricemath_finite_math::schedule;
    for period in schedule(0.01_f64, 3, 1000.0).unwrap() {
        println!("{period:?}");
    }
    // @end
    }

    ex! { plain, balance_after,
    // @balance_after
    use ricemath_finite_math::balance_after;
    let value = balance_after(0.01_f64, 12, 1000.0, 6).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, total_interest,
    // @total_interest
    use ricemath_finite_math::total_interest;
    let value = total_interest(0.01_f64, 12, 1000.0).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, total_paid,
    // @total_paid
    use ricemath_finite_math::total_paid;
    let value = total_paid(0.01_f64, 12, 1000.0).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, straight_line,
    // @straight_line
    use ricemath_finite_math::straight_line;
    let value = straight_line(10_000.0_f64, 1000.0, 5).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, declining_balance,
    // @declining_balance
    use ricemath_finite_math::declining_balance;
    let value = declining_balance(10_000.0_f64, 1000.0, 5, 1).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, double_declining_balance,
    // @double_declining_balance
    use ricemath_finite_math::double_declining_balance;
    let value =
        double_declining_balance(10_000.0_f64, 1000.0, 5, 1).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, sum_of_years_digits,
    // @sum_of_years_digits
    use ricemath_finite_math::sum_of_years_digits;
    let value = sum_of_years_digits(10_000.0_f64, 1000.0, 5, 1).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, add,
    // @add
    use ricemath_finite_math::add;
    let a = [1.0_f64, 2.0, 3.0, 4.0];
    let b = [10.0, 20.0, 30.0, 40.0];
    let mut out = [0.0; 4];
    add(2, 2, &a, &b, &mut out).unwrap();
    println!("{out:?}");
    // @end
    }

    ex! { plain, multiply,
    // @multiply
    use ricemath_finite_math::multiply;
    let a = [1.0_f64, 2.0, 3.0, 4.0];
    let b = [5.0, 6.0, 7.0, 8.0];
    let mut out = [0.0; 4];
    multiply(2, 2, 2, &a, &b, &mut out).unwrap();
    println!("{out:?}");
    // @end
    }

    ex! { plain, power,
    // @power
    use ricemath_finite_math::power;
    let a = [1.0_f64, 1.0, 1.0, 0.0];
    let mut out = [0.0; 4];
    let mut work = [0.0; 8];
    power(2, &a, 10, &mut out, &mut work).unwrap();
    println!("{out:?}");
    // @end
    }

    ex! { plain, determinant,
    // @determinant
    use ricemath_finite_math::determinant;
    let a = [4.0_f64, 3.0, 6.0, 3.0];
    let mut work = [0.0; 4];
    let value = determinant(2, &a, &mut work).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, solve,
    // @solve
    use ricemath_finite_math::solve;
    let a = [2.0_f64, 1.0, 1.0, 3.0];
    let b = [3.0, 5.0];
    let mut x = [0.0; 2];
    let mut work = [0.0; 4];
    solve(2, &a, &b, &mut x, &mut work).unwrap();
    println!("{x:?}");
    // @end
    }

    ex! { plain, inverse,
    // @inverse
    use ricemath_finite_math::inverse;
    let a = [4.0_f64, 7.0, 2.0, 6.0];
    let mut out = [0.0; 4];
    let mut work = [0.0; 4];
    inverse(2, &a, &mut out, &mut work).unwrap();
    println!("{out:?}");
    // @end
    }

    ex! { plain, is_row_stochastic,
    // @is_row_stochastic
    use ricemath_finite_math::is_row_stochastic;
    let p = [0.9_f64, 0.1, 0.5, 0.5];
    let value = is_row_stochastic(2, &p, 1e-12).unwrap();
    println!("{value}");
    // @end
    }

    ex! { plain, distribution_after,
    // @distribution_after
    use ricemath_finite_math::distribution_after;
    let p = [0.9_f64, 0.1, 0.5, 0.5];
    let start = [1.0, 0.0];
    let mut out = [0.0; 2];
    let mut work = [0.0; 2];
    distribution_after(2, &p, &start, 3, &mut out, &mut work).unwrap();
    println!("{out:?}");
    // @end
    }

    ex! { plain, stationary_distribution,
    // @stationary_distribution
    use ricemath_finite_math::stationary_distribution;
    let p = [0.9_f64, 0.1, 0.5, 0.5];
    let mut out = [0.0; 2];
    let mut work = [0.0; 10];
    stationary_distribution(2, &p, &mut out, &mut work).unwrap();
    println!("{out:?}");
    // @end
    }

    ex! { plain, fundamental_matrix,
    // @fundamental_matrix
    use ricemath_finite_math::fundamental_matrix;
    let q = [0.0_f64, 0.5, 0.5, 0.0];
    let mut out = [0.0; 4];
    let mut work = [0.0; 8];
    fundamental_matrix(2, &q, &mut out, &mut work).unwrap();
    println!("{out:?}");
    // @end
    }

    ex! { plain, expected_steps,
    // @expected_steps
    use ricemath_finite_math::expected_steps;
    let q = [0.0_f64, 0.5, 0.5, 0.0];
    let mut out = [0.0; 2];
    let mut work = [0.0; 10];
    expected_steps(2, &q, &mut out, &mut work).unwrap();
    println!("{out:?}");
    // @end
    }

    ex! { plain, absorption_probabilities,
    // @absorption_probabilities
    use ricemath_finite_math::absorption_probabilities;
    let q = [0.0_f64, 0.5, 0.5, 0.0];
    let r = [0.5, 0.0, 0.0, 0.5];
    let mut out = [0.0; 4];
    let mut work = [0.0; 12];
    absorption_probabilities(2, 2, &q, &r, &mut out, &mut work).unwrap();
    println!("{out:?}");
    // @end
    }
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
    assert!(checked > 20);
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
