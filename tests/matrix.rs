//! Matrix fixture replay (routes O and X), route P properties, and input edge cases.

mod common;
use ricemath_finite_math::Error;
use ricemath_finite_math::{Float, matrix::*};

fn replay_add<T: Float>() -> common::Report {
    common::replay::<T, _>("add", |a, _| {
        let (r, c) = (common::size(a[0].to_f64()), common::size(a[1].to_f64()));
        let (x, y) = a[2..].split_at((r * c).min(a.len() - 2));
        let mut out = vec![T::ZERO; r * c];
        add(r, c, x, y, &mut out).map(|()| out)
    })
}

fn replay_multiply<T: Float>() -> common::Report {
    common::replay::<T, _>("multiply", |a, _| {
        let (m, k, p) = (
            common::size(a[0].to_f64()),
            common::size(a[1].to_f64()),
            common::size(a[2].to_f64()),
        );
        let (x, y) = a[3..].split_at((m * k).min(a.len() - 3));
        let mut out = vec![T::ZERO; m * p];
        multiply(m, k, p, x, y, &mut out).map(|()| out)
    })
}

fn replay_power<T: Float>() -> common::Report {
    common::replay::<T, _>("power", |a, _| {
        let n = common::size(a[0].to_f64());
        let mut out = vec![T::ZERO; n * n];
        let mut work = vec![T::ZERO; 2 * n * n];
        power(n, &a[2..], common::int(a[1].to_f64()), &mut out, &mut work).map(|()| out)
    })
}

#[test]
fn add_f64() {
    let r = replay_add::<f64>();
    assert_eq!((r.rows, r.errors), (26, 4));
}
#[test]
fn add_f32() {
    let r = replay_add::<f32>();
    assert_eq!((r.rows, r.errors), (26, 4));
}
#[test]
fn multiply_f64() {
    let r = replay_multiply::<f64>();
    assert_eq!((r.rows, r.errors), (28, 2));
}
#[test]
fn multiply_f32() {
    let r = replay_multiply::<f32>();
    assert_eq!((r.rows, r.errors), (28, 2));
}
#[test]
fn power_f64() {
    let r = replay_power::<f64>();
    assert_eq!((r.rows, r.errors), (31, 2));
}
#[test]
fn power_f32() {
    let r = replay_power::<f32>();
    assert_eq!((r.rows, r.errors), (31, 2));
}

fn commutative<T: Float>() {
    let r = replay_add::<T>();
    assert_ne!(r.values, []);
    for (row, values) in r.values {
        let (m, n) = (common::size(row.args[0]), common::size(row.args[1]));
        let a: Vec<T> = row.args[2..].iter().map(|&v| T::from_f64(v)).collect();
        let (a, b) = a.split_at(m * n);
        let mut out = vec![T::ZERO; m * n];
        add(m, n, b, a, &mut out).unwrap();
        assert_eq!(out.iter().map(|v| v.to_f64()).collect::<Vec<_>>(), values);
    }
}

#[test]
fn addition_is_commutative() {
    commutative::<f64>();
    commutative::<f32>();
}

fn identity<T: Float>() {
    let r = replay_multiply::<T>();
    assert_ne!(r.values, []);
    for (row, values) in r.values {
        let (m, p) = (common::size(row.args[0]), common::size(row.args[2]));
        let a: Vec<T> = values.iter().map(|&v| T::from_f64(v)).collect();
        let mut id = vec![T::ZERO; p * p];
        for i in 0..p {
            id[i * p + i] = T::ONE;
        }
        let mut out = vec![T::ZERO; m * p];
        multiply(m, p, p, &a, &id, &mut out).unwrap();
        assert_eq!(out, a);
    }
}

#[test]
fn multiplication_preserves_identity() {
    identity::<f64>();
    identity::<f32>();
}

fn stochastic<T: Float>() {
    let r = replay_power::<T>();
    let mut checked = 0;
    for (row, values) in r.values {
        let n = common::size(row.args[0]);
        let eps = T::EPSILON.to_f64();
        if row.args[2..].chunks(n).all(|r| {
            r.iter().all(|&v| v >= 0.0)
                && (r.iter().sum::<f64>() - 1.0).abs() <= eps * f64::from(u32::try_from(n).unwrap())
        }) {
            for result_row in values.chunks(n) {
                assert!(
                    (result_row.iter().sum::<f64>() - 1.0).abs()
                        <= 4.0 * row.k * eps * f64::from(u32::try_from(n).unwrap())
                );
            }
            checked += 1;
        }
    }
    assert!(checked > 0);
}

#[test]
fn powers_preserve_row_sums() {
    stochastic::<f64>();
    stochastic::<f32>();
}

#[test]
fn checks_precede_writes_and_arithmetic_overflow_is_reported() {
    let mut out = [f64::NAN];
    assert!(matches!(
        add(0, 1, &[], &[], &mut out),
        Err(Error::InvalidInput { name: "rows", .. })
    ));
    assert!(matches!(
        add(1, 1, &[f64::NAN], &[], &mut out),
        Err(Error::LengthMismatch { name: "b", .. })
    ));
    assert!(out[0].is_nan());
    assert!(matches!(
        multiply(1, 1, 1, &[f64::MAX], &[2.0], &mut out),
        Err(Error::NoValue { .. })
    ));
    let mut work = [f64::NAN; 2];
    power(1, &[f64::MAX], 1, &mut out, &mut work).unwrap();
    assert_eq!(out[0], f64::MAX);
    assert!(matches!(
        power(1, &[f64::MAX], 2, &mut out, &mut work),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        power(1, &[f64::NAN], 0, &mut out, &mut work),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        power(1, &[1.0], 0, &mut out, &mut []),
        Err(Error::LengthMismatch { name: "work", .. })
    ));
    assert!(matches!(
        add::<f64>(usize::MAX, 2, &[], &[], &mut []),
        Err(Error::InvalidInput { .. })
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
