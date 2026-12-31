//! The second group of uncertainty decisions must have no open marks.
#![cfg(test)]

#[test]
fn named_functions_have_uncertainty_decisions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let lists = root.join("docs/number-forms");
    if !lists.is_dir() {
        eprintln!("unpacked package: number-form lists are absent");
        return;
    }
    for (module, names) in [
        (
            "absorbing",
            &[
                "absorption_probabilities",
                "expected_steps",
                "fundamental_matrix",
            ][..],
        ),
        ("cash_flows", &["irr", "mirr"][..]),
        ("dated", &["irr_dated"][..]),
        ("linsys", &["determinant", "inverse", "solve"][..]),
        (
            "markov",
            &["distribution_after", "stationary_distribution"][..],
        ),
        ("matrix", &["add", "multiply", "power"][..]),
        ("whole_task", &["loan_compare"][..]),
    ] {
        let text = std::fs::read_to_string(lists.join(format!("{module}.tsv"))).unwrap();
        let header: Vec<_> = text.lines().next().unwrap().split('\t').collect();
        let reason = header
            .iter()
            .position(|&column| column == "reason")
            .unwrap();
        for name in names {
            let row = text
                .lines()
                .skip(1)
                .find(|line| line.split('\t').next() == Some(name))
                .unwrap_or_else(|| panic!("{module}::{name}: missing number-form row"));
            let decision = row.split('\t').nth(reason).unwrap();
            assert!(!decision.contains("to do"), "{module}::{name}: {decision}");
        }
    }
}

#[test]
fn loan_comparison_exact_inputs_preserve_plain_values() {
    use ricemath_finite_math::uncertain::Measured;
    use ricemath_finite_math::whole_task::{LoanTerms, loan_compare, loan_compare_u};
    let a = LoanTerms {
        principal: 10000.0_f64,
        rate_percent_per_year: 6.0,
        payments_per_year: 12,
        payments: 24,
        fees: 50.0,
    };
    let b = LoanTerms {
        fees: 100.0,
        rate_percent_per_year: 5.0,
        ..a
    };
    let measured = |t: LoanTerms<f64>| LoanTerms {
        principal: Measured::exact(t.principal),
        rate_percent_per_year: Measured::exact(t.rate_percent_per_year),
        payments_per_year: t.payments_per_year,
        payments: t.payments,
        fees: Measured::exact(t.fees),
    };
    let plain = loan_compare(a, b).unwrap();
    let u = loan_compare_u(measured(a), measured(b)).unwrap();
    for (actual, expected) in [
        u.payment_a,
        u.payment_b,
        u.total_cost_a,
        u.total_cost_b,
        u.payment_difference,
        u.cost_difference,
    ]
    .into_iter()
    .zip([
        plain.payment_a,
        plain.payment_b,
        plain.total_cost_a,
        plain.total_cost_b,
        plain.payment_difference,
        plain.cost_difference,
    ]) {
        assert_eq!(actual.value.to_bits(), expected.to_bits());
        assert_eq!(actual.std_dev, 0.0);
    }
    assert_eq!(u.cheaper, plain.cheaper);
}
