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

#[test]
fn loan_comparison_matches_fixed_seed_monte_carlo() {
    use ricemath_finite_math::uncertain::Measured;
    use ricemath_finite_math::whole_task::{LoanTerms, loan_compare, loan_compare_u};
    let x = [10000.0_f64, 6.0, 50.0, 11000.0, 5.0, 100.0];
    let sigma = [10.0, 0.01, 2.0, 12.0, 0.015, 3.0];
    let terms = |offset: usize| LoanTerms {
        principal: Measured::new(x[offset], sigma[offset]).unwrap(),
        rate_percent_per_year: Measured::new(x[offset + 1], sigma[offset + 1]).unwrap(),
        payments_per_year: 12,
        payments: 24,
        fees: Measured::new(x[offset + 2], sigma[offset + 2]).unwrap(),
    };
    let u = loan_compare_u(terms(0), terms(3)).unwrap();
    let out = [
        u.payment_a,
        u.payment_b,
        u.total_cost_a,
        u.total_cost_b,
        u.payment_difference,
        u.cost_difference,
    ];
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut uniform = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(state >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    };
    let (mut mean, mut sum_sq) = ([0.0; 6], [0.0; 6]);
    for sample in 1..=4000 {
        let mut draw = x;
        for (i, value) in draw.iter_mut().enumerate() {
            let (a, b) = (uniform(), uniform());
            *value += sigma[i]
                * libm::sqrt(-2.0 * libm::log(a))
                * libm::cos(2.0 * core::f64::consts::PI * b);
        }
        let plain_terms = |offset: usize| LoanTerms {
            principal: draw[offset],
            rate_percent_per_year: draw[offset + 1],
            fees: draw[offset + 2],
            payments_per_year: 12,
            payments: 24,
        };
        let r = loan_compare(plain_terms(0), plain_terms(3)).unwrap();
        for (i, value) in [
            r.payment_a,
            r.payment_b,
            r.total_cost_a,
            r.total_cost_b,
            r.payment_difference,
            r.cost_difference,
        ]
        .into_iter()
        .enumerate()
        {
            let delta = value - mean[i];
            mean[i] += delta / f64::from(sample);
            sum_sq[i] += delta * (value - mean[i]);
        }
    }
    for (i, actual) in out.iter().enumerate() {
        let expected = libm::sqrt(sum_sq[i] / 3999.0);
        assert!(
            (actual.std_dev - expected).abs() <= 0.05 * expected,
            "field {i}: propagated {}, Monte Carlo {expected}",
            actual.std_dev
        );
    }
}

#[test]
fn loan_comparison_f32_values_and_equal_class_are_plain() {
    use ricemath_finite_math::uncertain::Measured;
    use ricemath_finite_math::whole_task::{Cheaper, LoanTerms, loan_compare, loan_compare_u};
    let a = LoanTerms {
        principal: 10000.0_f32,
        rate_percent_per_year: 6.0,
        payments_per_year: 12,
        payments: 24,
        fees: 50.0,
    };
    let measured = LoanTerms {
        principal: Measured::new(a.principal, 1.0).unwrap(),
        rate_percent_per_year: Measured::new(a.rate_percent_per_year, 0.01).unwrap(),
        payments_per_year: a.payments_per_year,
        payments: a.payments,
        fees: Measured::new(a.fees, 0.1).unwrap(),
    };
    let plain = loan_compare(a, a).unwrap();
    let u = loan_compare_u(measured, measured).unwrap();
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
        assert!(actual.std_dev > 0.0);
    }
    assert_eq!(u.cheaper, Cheaper::Equal);
    assert_eq!(u.cheaper, plain.cheaper);
}

#[test]
fn loan_comparison_preserves_invalid_terms_error() {
    use ricemath_finite_math::uncertain::{Measured, UncertainError};
    use ricemath_finite_math::whole_task::{LoanTerms, loan_compare, loan_compare_u};
    let a = LoanTerms {
        principal: -1.0_f64,
        rate_percent_per_year: 6.0,
        payments_per_year: 12,
        payments: 24,
        fees: 50.0,
    };
    let measured = LoanTerms {
        principal: Measured::exact(a.principal),
        rate_percent_per_year: Measured::exact(a.rate_percent_per_year),
        payments_per_year: a.payments_per_year,
        payments: a.payments,
        fees: Measured::exact(a.fees),
    };
    assert_eq!(
        loan_compare_u(measured, measured).unwrap_err(),
        UncertainError::Plain(loan_compare(a, a).unwrap_err())
    );
}
