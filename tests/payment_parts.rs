//! Fixture replays and payment decomposition properties for both float types.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_finite_math::{Error, When, tvm};
use ricemath_finite_math::{Float, payment_parts::*};

fn replay_ipmt<T: Float>() -> common::Report {
    common::replay::<T, _>("ipmt", |a, w| {
        ipmt(
            a[0],
            common::int(a[1].to_f64()),
            a[2],
            a[3],
            a[4],
            w.unwrap(),
        )
        .map(|v| vec![v])
    })
}

fn replay_ppmt<T: Float>() -> common::Report {
    common::replay::<T, _>("ppmt", |a, w| {
        ppmt(
            a[0],
            common::int(a[1].to_f64()),
            a[2],
            a[3],
            a[4],
            w.unwrap(),
        )
        .map(|v| vec![v])
    })
}

#[test]
fn ipmt_replays_f64() {
    let r = replay_ipmt::<f64>();
    assert_eq!((r.rows, r.errors), (68, 4));
}

#[test]
fn ipmt_replays_f32() {
    let r = replay_ipmt::<f32>();
    assert_eq!((r.rows, r.errors), (68, 4));
}

#[test]
fn ppmt_replays_f64() {
    let r = replay_ppmt::<f64>();
    assert_eq!((r.rows, r.errors), (68, 4));
}

#[test]
fn ppmt_replays_f32() {
    let r = replay_ppmt::<f32>();
    assert_eq!((r.rows, r.errors), (68, 4));
}

fn check_parts_sum<T: Float>() {
    let interest = replay_ipmt::<T>();
    let principal = replay_ppmt::<T>();
    let mut checked = 0;
    for (row, y) in &interest.values {
        let (other, z) = principal
            .values
            .iter()
            .find(|(r, _)| r.case == row.case)
            .unwrap();
        assert_eq!(row.args, other.args);
        assert_eq!(row.when, other.when);
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let payment = tvm::pmt(a[0], a[2], a[3], a[4], common::when(row)).unwrap();
        let sum = T::from_f64(y[0]) + T::from_f64(z[0]);
        let bound =
            4.0 * row.k.max(other.k) * T::EPSILON.to_f64() * (row.scale_at(0) + other.scale_at(0));
        assert!((sum - payment).abs().to_f64() <= bound, "case {}", row.case);
        checked += 1;
    }
    assert_eq!(checked, 64);
}

#[test]
fn interest_and_principal_sum_to_payment() {
    check_parts_sum::<f64>();
    check_parts_sum::<f32>();
}

fn check_principal_sum<T: Float>() {
    let r = replay_ppmt::<T>();
    let mut checked = 0;
    for (row, _) in &r.values {
        if row.args[4] != 0.0 {
            continue;
        }
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let n = common::int(row.args[2]);
        let wh = common::when(row);
        let payment = tvm::pmt(a[0], a[2], a[3], a[4], wh).unwrap();
        let sum = principal_sum(a[0], n, a[3], wh);
        let bound = 4.0 * row.k * T::EPSILON.to_f64() * row.args[2] * payment.abs().to_f64();
        assert!((sum + a[3]).abs().to_f64() <= bound, "case {}", row.case);
        checked += 1;
    }
    assert!(checked > 0);
}

#[test]
fn principal_payments_repay_present_value() {
    check_principal_sum::<f64>();
    check_principal_sum::<f32>();
}

#[test]
fn principal_payments_repay_present_value_dense_negative_rate() {
    // Given dense case 894, when all principal payments are added, then the
    // repayment residual meets the existing route P bound.
    check_dense_negative_rate::<f64>();
    check_dense_negative_rate::<f32>();
}

fn check_dense_negative_rate<T: Float>() {
    // Reuse k from the existing twelve-period ppmt fixture family.
    let row = common::read(common::fixture_file::<T>())
        .into_iter()
        .find(|row| row.function == "ppmt" && common::int(row.args[2]) == 12 && row.o.is_ok())
        .unwrap();
    let rate = T::from_f64(-0.394);
    let nper = T::from_f64(12.0);
    let pv = T::from_f64(1000.0);
    let payment = tvm::pmt(rate, nper, pv, T::ZERO, When::End).unwrap();
    let sum = principal_sum(rate, 12, pv, When::End);
    let error =
        (sum + pv).abs().to_f64() / (T::EPSILON.to_f64() * nper.to_f64() * payment.abs().to_f64());
    assert!(
        error <= 4.0 * row.k,
        "error {error} eps*scale, k = {}",
        4.0 * row.k
    );
}

fn principal_sum<T: Float>(rate: T, n: u32, pv: T, when: When) -> T {
    let mut sum = T::ZERO;
    for per in 1..=n {
        let principal = ppmt(rate, per, T::from_u32(n), pv, T::ZERO, when).unwrap();
        sum = sum + principal;
    }
    sum
}

#[test]
fn exact_growth_principal_matches_payment_decomposition() {
    // Given exact growth factors and fractional terms, when principal is
    // evaluated, then both timings preserve payment decomposition.
    check_exact_growth::<f64>();
    check_exact_growth::<f32>();
}

#[test]
fn exact_growth_preserves_small_principal() {
    // Given a tiny loan and an exact growth factor near one, when principal
    // is calculated, then intermediate underflow does not erase repayment.
    check_small_principal(f64::MIN_POSITIVE);
    check_small_principal(f32::MIN_POSITIVE);
}

fn check_small_principal<T: Float>(pv: T) {
    let rate = -T::EPSILON / T::from_u32(2);
    let principal = ppmt(rate, 1, T::from_u32(2), pv, T::ZERO, When::End).unwrap();
    assert!(principal < T::ZERO);
    assert!((principal + pv / T::from_u32(2)).abs() <= pv * T::EPSILON);
}

fn check_exact_growth<T: Float>() {
    let row = common::read(common::fixture_file::<T>())
        .into_iter()
        .find(|row| row.function == "ppmt" && row.o.is_ok())
        .unwrap();
    for rate in [-0.25, -0.394, -0.5, -0.75] {
        let rate = T::from_f64(rate);
        for nper in [1.0, 2.0, 3.0, 12.5, 33.0] {
            let nper = T::from_f64(nper);
            for per in [1, 2, 3, 12, 33] {
                if f64::from(per) > nper.to_f64() {
                    continue;
                }
                for when in [When::Begin, When::End] {
                    for (pv, fv) in [(1000.0, 0.0), (-1000.0, 200.0), (0.0, 1000.0)] {
                        let pv = T::from_f64(pv);
                        let fv = T::from_f64(fv);
                        let principal = ppmt(rate, per, nper, pv, fv, when).unwrap();
                        let interest = ipmt(rate, per, nper, pv, fv, when).unwrap();
                        let payment = tvm::pmt(rate, nper, pv, fv, when).unwrap();
                        let scale = principal.abs() + interest.abs() + payment.abs();
                        let bound = 4.0 * row.k * T::EPSILON.to_f64() * scale.to_f64();
                        assert!(
                            (principal + interest - payment).abs().to_f64() <= bound,
                            "rate {rate}, per {per}, nper {nper}, {when:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn inputs_are_checked_before_beginning_payment_shortcut() {
    for function in [ipmt::<f64>, ppmt::<f64>] {
        for (rate, per, nper, pv, fv, name) in [
            (f64::NAN, 0, 0.0, f64::NAN, f64::NAN, "rate"),
            (0.1, 0, 0.0, f64::NAN, f64::NAN, "nper"),
            (0.1, 0, 2.0, f64::NAN, f64::NAN, "pv"),
            (0.1, 0, 2.0, 100.0, f64::NAN, "fv"),
            (0.1, 0, 2.0, 100.0, 0.0, "per"),
            (0.1, 3, 2.5, 100.0, 0.0, "per"),
            (0.1, 1, 2.0, f64::INFINITY, 0.0, "pv"),
        ] {
            assert!(matches!(
                function(rate, per, nper, pv, fv, When::Begin),
                Err(Error::InvalidInput { name: actual, .. }) if actual == name
            ));
        }
    }
}
