//! Fixture replays (routes O/S) and algebraic properties (route P) for both float types.

mod common;

use ricemath_finite_math::{Float, annuity::*};
use ricemath_finite_math::{When, tvm};

fn assert_replay_coverage(report: &common::Report, min_rows: usize, min_errors: usize) {
    // Fixture expansion may add both value rows and expected error rows.
    assert!(report.rows >= min_rows, "too few replay rows: {report:?}");
    assert!(
        report.errors >= min_errors,
        "too few error rows: {report:?}"
    );
}

#[test]
fn replay_coverage_accepts_additional_rows_and_errors() {
    let report = replay_annuity_pv::<f64>();
    assert!(report.rows > 1 && report.errors > 1);
    assert_replay_coverage(&report, report.rows - 1, report.errors);
    assert_replay_coverage(&report, report.rows, report.errors - 1);
}

#[test]
fn replay_coverage_accepts_dense_fixture_counts() {
    // Given the reported dense replay counts, expanded coverage must pass
    // the original coverage floors without requiring a fixture-size match.
    for (rows, errors, min_rows, min_errors) in [
        (843, 39, 39, 5), // annuity_fv f32
        (853, 3, 39, 3),  // annuity_fv f64
        (852, 10, 39, 3), // annuity_pv f32
        (853, 3, 39, 3),  // annuity_pv f64
        (395, 2, 20, 2),  // growing_annuity_pv f32 and f64
        (105, 32, 6, 3),  // growing_perpetuity f32 and f64
        (187, 64, 11, 5), // perpetuity f32 and f64
        (710, 2, 32, 2),  // sinking_fund_payment f32
    ] {
        let report = common::Report {
            rows,
            errors,
            ..common::Report::default()
        };
        assert_replay_coverage(&report, min_rows, min_errors);
    }
}

fn replay_annuity_pv<T: Float>() -> common::Report {
    common::replay::<T, _>("annuity_pv", |a, w| {
        annuity_pv(a[0], a[1], a[2], w.unwrap()).map(|v| vec![v])
    })
}

#[test]
fn annuity_pv_f64() {
    let r = replay_annuity_pv::<f64>();
    assert_replay_coverage(&r, 39, 3);
}

#[test]
fn annuity_pv_f32() {
    let r = replay_annuity_pv::<f32>();
    assert_replay_coverage(&r, 39, 3);
}

fn replay_annuity_fv<T: Float>() -> common::Report {
    common::replay::<T, _>("annuity_fv", |a, w| {
        annuity_fv(a[0], a[1], a[2], w.unwrap()).map(|v| vec![v])
    })
}

#[test]
fn annuity_fv_f64() {
    let r = replay_annuity_fv::<f64>();
    assert_replay_coverage(&r, 39, 3);
}

#[test]
fn annuity_fv_f32() {
    let r = replay_annuity_fv::<f32>();
    assert_replay_coverage(&r, 39, 5);
}

fn replay_growing_annuity_pv<T: Float>() -> common::Report {
    common::replay::<T, _>("growing_annuity_pv", |a, _| {
        growing_annuity_pv(a[0], a[1], a[2], a[3]).map(|v| vec![v])
    })
}

#[test]
fn growing_annuity_pv_f64() {
    let r = replay_growing_annuity_pv::<f64>();
    assert_replay_coverage(&r, 20, 2);
}

#[test]
fn growing_annuity_pv_f32() {
    let r = replay_growing_annuity_pv::<f32>();
    assert_replay_coverage(&r, 20, 2);
}

fn replay_perpetuity<T: Float>() -> common::Report {
    common::replay::<T, _>("perpetuity", |a, w| {
        perpetuity(a[0], a[1], w.unwrap()).map(|v| vec![v])
    })
}

#[test]
fn perpetuity_f64() {
    let r = replay_perpetuity::<f64>();
    assert_replay_coverage(&r, 11, 5);
}

#[test]
fn perpetuity_f32() {
    let r = replay_perpetuity::<f32>();
    assert_replay_coverage(&r, 11, 5);
}

fn replay_growing_perpetuity<T: Float>() -> common::Report {
    common::replay::<T, _>("growing_perpetuity", |a, _| {
        growing_perpetuity(a[0], a[1], a[2]).map(|v| vec![v])
    })
}

#[test]
fn growing_perpetuity_f64() {
    let r = replay_growing_perpetuity::<f64>();
    assert_replay_coverage(&r, 6, 3);
}

#[test]
fn growing_perpetuity_f32() {
    let r = replay_growing_perpetuity::<f32>();
    assert_replay_coverage(&r, 6, 3);
}

fn replay_sinking_fund_payment<T: Float>() -> common::Report {
    common::replay::<T, _>("sinking_fund_payment", |a, w| {
        sinking_fund_payment(a[0], a[1], a[2], w.unwrap()).map(|v| vec![v])
    })
}

#[test]
fn sinking_fund_payment_f64() {
    let r = replay_sinking_fund_payment::<f64>();
    assert_replay_coverage(&r, 32, 2);
}

#[test]
fn sinking_fund_payment_f32() {
    let r = replay_sinking_fund_payment::<f32>();
    assert_replay_coverage(&r, 32, 2);
}

fn annuity_fv_from_pv<T: Float>(rate: T, nper: T, payment: T, when: When) -> T {
    if rate < T::ZERO {
        // Reverse the payments: 1 + reverse_rate = 1 / (1 + rate).
        // This values the same cash flows without an overflowing present value.
        let reverse_rate = -rate / (T::ONE + rate);
        let reverse_when = match when {
            When::End => When::Begin,
            When::Begin => When::End,
        };
        annuity_pv(reverse_rate, nper, payment, reverse_when).unwrap()
    } else {
        annuity_pv(rate, nper, payment, when).unwrap() * (nper * rate.ln_1p()).exp()
    }
}

#[test]
fn annuity_fv_property_with_overflowing_pv() {
    fn check<T: Float>() {
        let rate = T::from_f64(-0.5);
        let nper = T::from_u32(2048);
        for when in [When::End, When::Begin] {
            assert!(matches!(
                annuity_pv(rate, nper, T::ONE, when),
                Err(ricemath_finite_math::Error::NoValue { .. })
            ));
            let actual = annuity_fv(rate, nper, T::ONE, when).unwrap();
            let expected = annuity_fv_from_pv(rate, nper, T::ONE, when);
            assert!(expected.is_finite());
            assert!((actual - expected).abs() <= T::from_u32(16) * T::EPSILON * actual.abs());
        }
    }
    check::<f32>();
    check::<f64>();
}

// Each property uses successful replay rows; replay checks all error rows as well.
fn properties<T: Float>(name: &str, report: common::Report) {
    let mut checked = 0;
    for (row, y) in report.values {
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let wh = row.when.unwrap_or(When::End);
        let actual = T::from_f64(y[0]);
        let bound = 4.0 * row.k * T::EPSILON.to_f64() * row.scale_at(0);
        let expected = match name {
            "annuity_pv" => -tvm::pv(a[0], a[1], a[2], T::ZERO, wh).unwrap(),
            "annuity_fv" => annuity_fv_from_pv(a[0], a[1], a[2], wh),
            "growing_annuity_pv" if a[1] == T::ZERO => {
                annuity_pv(a[0], a[2], a[3], When::End).unwrap()
            }
            "growing_perpetuity" => {
                let zero = growing_perpetuity(a[0], T::ZERO, a[2]).unwrap();
                let level = perpetuity(a[0], a[2], When::End).unwrap();
                assert!((zero - level).abs().to_f64() <= bound);
                checked += 1;
                continue;
            }
            "perpetuity" => {
                let mut previous = T::ZERO;
                for n in [10, 100, 1000] {
                    let v = annuity_pv(a[0], T::from_u32(n), a[1], wh).unwrap();
                    assert!(v.abs() >= previous.abs());
                    assert!(v.abs().to_f64() <= actual.abs().to_f64() + bound);
                    previous = v;
                }
                checked += 1;
                continue;
            }
            "sinking_fund_payment" => {
                let back = annuity_fv(a[0], a[1], actual, wh).unwrap();
                // Propagate the payment condition scale through the linear inverse.
                let scale = row.scale_at(0) * (a[2] / actual).abs().to_f64();
                let inverse_bound = 4.0 * row.k * T::EPSILON.to_f64() * scale;
                assert!(
                    (back - a[2]).abs().to_f64() <= inverse_bound,
                    "case {}",
                    row.case
                );
                checked += 1;
                continue;
            }
            _ => continue,
        };
        assert!(
            (actual - expected).abs().to_f64() <= bound,
            "{name} case {}",
            row.case
        );
        checked += 1;
    }
    assert!(checked > 0, "{name}: no property checks");
}

macro_rules! property_test {
    ($test:ident, $replay:ident, $name:literal) => {
        #[test]
        fn $test() {
            properties::<f64>($name, $replay::<f64>());
            properties::<f32>($name, $replay::<f32>());
        }
    };
}

property_test!(annuity_pv_property, replay_annuity_pv, "annuity_pv");
property_test!(annuity_fv_property, replay_annuity_fv, "annuity_fv");
property_test!(
    growing_annuity_pv_property,
    replay_growing_annuity_pv,
    "growing_annuity_pv"
);
property_test!(perpetuity_property, replay_perpetuity, "perpetuity");
property_test!(
    growing_perpetuity_property,
    replay_growing_perpetuity,
    "growing_perpetuity"
);
property_test!(
    sinking_fund_payment_property,
    replay_sinking_fund_payment,
    "sinking_fund_payment"
);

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
