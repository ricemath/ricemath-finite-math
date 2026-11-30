mod common;

use ricemath_finite_math::{Float, cash_flows::*};

fn replay_npv<T: Float>() -> common::Report {
    common::replay::<T, _>("npv", |a, _| npv(a[0], &a[1..]).map(|v| vec![v]))
}

fn replay_irr<T: Float>() -> common::Report {
    common::replay::<T, _>("irr", |a, _| irr(a).map(|v| vec![v]))
}

fn replay_mirr<T: Float>() -> common::Report {
    common::replay::<T, _>("mirr", |a, _| mirr(&a[2..], a[0], a[1]).map(|v| vec![v]))
}

#[test]
fn npv_replay_f64() {
    let r = replay_npv::<f64>();
    assert_eq!((r.rows, r.errors), (34, 4));
}

#[test]
fn npv_replay_f32() {
    let r = replay_npv::<f32>();
    assert_eq!((r.rows, r.errors), (34, 4));
}

#[test]
fn irr_replay_f64() {
    let r = replay_irr::<f64>();
    assert_eq!((r.rows, r.errors), (17, 5));
}

#[test]
fn irr_replay_f32() {
    let r = replay_irr::<f32>();
    assert_eq!((r.rows, r.errors), (17, 5));
}

#[test]
fn mirr_replay_f64() {
    let r = replay_mirr::<f64>();
    assert_eq!((r.rows, r.errors), (11, 4));
}

#[test]
fn mirr_replay_f32() {
    let r = replay_mirr::<f32>();
    assert_eq!((r.rows, r.errors), (11, 4));
}

fn check_residuals<T: Float>(r: &common::Report) {
    assert!(!r.values.is_empty());
    for (row, y) in &r.values {
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let rate = T::from_f64(y[0]);
        let residual = npv(rate, &a).unwrap().abs().to_f64();
        let scale: f64 = a
            .iter()
            .enumerate()
            .map(|(t, v)| (v.abs() * (-T::from_f64(t as f64) * rate.ln_1p()).exp()).to_f64())
            .sum();
        assert!(
            residual <= 4.0 * row.k * T::EPSILON.to_f64() * scale,
            "case {}: residual {residual}, scale {scale}",
            row.case
        );
    }
}

#[test]
fn npv_at_irr_is_zero() {
    check_residuals::<f64>(&replay_irr::<f64>());
    check_residuals::<f32>(&replay_irr::<f32>());
}

#[test]
fn irr_solves_npv() {
    check_residuals::<f64>(&replay_irr::<f64>());
    check_residuals::<f32>(&replay_irr::<f32>());
}

fn check_mirr_identity<T: Float>() {
    let r = replay_mirr::<T>();
    let mut checked = 0;
    for (row, _) in &r.values {
        let a: Vec<T> = row.args[2..].iter().map(|&v| T::from_f64(v)).collect();
        let signs: Vec<bool> = a
            .iter()
            .filter(|&&v| v != T::ZERO)
            .map(|&v| v > T::ZERO)
            .collect();
        if signs.windows(2).filter(|s| s[0] != s[1]).count() != 1 {
            continue;
        }
        let rate = irr(&a).unwrap();
        let back = mirr(&a, rate, rate).unwrap();
        let bound = 4.0 * row.k * T::EPSILON.to_f64() * row.scale_at(0);
        assert!(
            (back - rate).abs().to_f64() <= bound,
            "case {}: {back} vs {rate}",
            row.case
        );
        checked += 1;
    }
    assert!(checked > 0);
}

#[test]
fn mirr_at_irr_returns_irr() {
    check_mirr_identity::<f64>();
    check_mirr_identity::<f32>();
}
