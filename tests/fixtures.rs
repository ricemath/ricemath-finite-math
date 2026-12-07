//! Checks of the fixture files themselves: both types hold the same functions, every function
//! of the plan has rows, and every value row has a finite scale and k >= 16.

mod common;

const FUNCTIONS: [&str; 42] = [
    "fv",
    "pv",
    "pmt",
    "nper",
    "rate",
    "ipmt",
    "ppmt",
    "npv",
    "irr",
    "mirr",
    "simple_interest",
    "compound_amount",
    "continuous_amount",
    "effective_rate",
    "nominal_rate",
    "time_to_multiple",
    "annuity_pv",
    "annuity_fv",
    "growing_annuity_pv",
    "perpetuity",
    "growing_perpetuity",
    "sinking_fund_payment",
    "schedule",
    "balance_after",
    "total_interest",
    "total_paid",
    "straight_line",
    "declining_balance",
    "double_declining_balance",
    "sum_of_years_digits",
    "add",
    "multiply",
    "power",
    "determinant",
    "solve",
    "inverse",
    "is_row_stochastic",
    "distribution_after",
    "stationary_distribution",
    "fundamental_matrix",
    "expected_steps",
    "absorption_probabilities",
];

#[test]
fn both_files_hold_the_functions_of_the_plan() {
    let mut want = FUNCTIONS.to_vec();
    want.sort_unstable();
    for (file, total) in [("finite.tsv", 3532), ("finite_f32.tsv", 3508)] {
        let rows = common::read(file);
        assert_eq!(rows.len(), total, "{file}");
        let mut names: Vec<&str> = rows.iter().map(|r| r.function.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names, want, "{file}");
        for r in &rows {
            if let Ok(o) = &r.o {
                assert!(o.iter().all(|v| v.is_finite()), "{file}: {r:?}");
                assert!(
                    r.scale.iter().all(|s| s.is_finite() && *s >= 0.0),
                    "{file}: {r:?}"
                );
                assert!(
                    r.scale.len() == 1 || r.scale.len() == o.len(),
                    "{file}: {r:?}"
                );
                assert!(r.k >= 16.0, "{file}: {r:?}");
            }
        }
    }
}

#[test]
fn every_function_has_at_least_20_cases_in_both_files() {
    // Given both generated fixture files, when the cases are counted per function,
    // then every release function has at least 20 cases (matrix and chain cases included).
    for file in ["finite.tsv", "finite_f32.tsv"] {
        let rows = common::read(file);
        for name in FUNCTIONS {
            let n = rows.iter().filter(|r| r.function == name).count();
            assert!(n >= 20, "{file}: {name} has {n} cases, fewer than 20");
        }
    }
}

#[test]
fn shared_fixture_replay_and_conversion_contract() {
    // Given timed TVM rows, replay must check values and errors and retain timing.
    let report = common::replay::<f64, _>("fv", |a, when| {
        ricemath_finite_math::fv(a[0], a[1], a[2], a[3], when.unwrap()).map(|v| vec![v])
    });
    assert!(report.rows > 0 && report.errors > 0 && !report.values.is_empty());
    for (row, _) in report.values {
        assert_eq!(Some(common::when(&row)), row.when);
    }
    for value in [0.0, -0.0, f64::from(u32::MAX)] {
        assert_eq!(
            common::size(value),
            usize::try_from(common::int(value)).unwrap()
        );
    }
}
