//! Cash-flow fixture replays and route P checks for both float types.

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
    assert_eq!((r.rows, r.errors), (39, 5));
}

#[test]
fn irr_replay_f32() {
    let r = replay_irr::<f32>();
    assert_eq!((r.rows, r.errors), (39, 5));
}

#[test]
fn mirr_replay_f64() {
    let r = replay_mirr::<f64>();
    assert_eq!((r.rows, r.errors), (31, 4));
}

#[test]
fn mirr_replay_f32() {
    let r = replay_mirr::<f32>();
    assert_eq!((r.rows, r.errors), (31, 4));
}

fn check_residuals<T: Float>(r: &common::Report) {
    assert_ne!(r.values, []);
    for (row, y) in &r.values {
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let rate = T::from_f64(y[0]);
        let residual = npv(rate, &a).unwrap().abs().to_f64();
        let scale: f64 = a
            .iter()
            .enumerate()
            .map(|(t, v)| {
                (v.abs()
                    * (-T::from_f64(f64::from(u32::try_from(t).unwrap())) * rate.ln_1p()).exp())
                .to_f64()
            })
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

#[test]
fn slice_and_rate_boundaries() {
    use ricemath_finite_math::Error;
    for values in [&[][..], &[f64::NAN][..], &[f64::INFINITY][..]] {
        assert!(matches!(
            npv(0.0, values),
            Err(Error::InvalidInput { name: "values", .. })
        ));
        assert!(matches!(
            irr(values),
            Err(Error::InvalidInput { name: "values", .. })
        ));
        assert!(matches!(
            mirr(values, 0.0, 0.0),
            Err(Error::InvalidInput { name: "values", .. })
        ));
    }
    assert!(matches!(
        irr(&[0.0_f64, 0.0]),
        Err(Error::NoSolution { .. })
    ));
    assert!(matches!(
        mirr(&[0.0_f64, 0.0], 0.0, 0.0),
        Err(Error::NoSolution { .. })
    ));
}

#[test]
fn invalid_rates_and_overflow() {
    use ricemath_finite_math::Error;
    for rate in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            npv(rate, &[1.0]),
            Err(Error::InvalidInput { name: "rate", .. })
        ));
        assert!(matches!(
            mirr(&[-1.0, 1.0], rate, 0.0),
            Err(Error::InvalidInput {
                name: "finance_rate",
                ..
            })
        ));
        assert!(matches!(
            mirr(&[-1.0, 1.0], 0.0, rate),
            Err(Error::InvalidInput {
                name: "reinvest_rate",
                ..
            })
        ));
    }
    assert_eq!(npv(f64::MAX, &[7.0]), Ok(7.0));
    assert_eq!(npv(-0.5, &[f64::MAX, 0.0]), Ok(f64::MAX));
    assert!(matches!(
        npv(-0.5, &[0.0, f64::MAX]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn shared_fixture_input_contract() {
    let rows = common::rows::<f64>("fv");
    assert_ne!(rows, []);
    for row in rows {
        assert_eq!(Some(common::when(&row)), row.when);
        let length = f64::from(u32::try_from(row.args.len()).unwrap());
        assert_eq!(common::int(length), u32::try_from(row.args.len()).unwrap());
        assert_eq!(common::size(length), row.args.len());
    }
}
