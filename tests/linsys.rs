mod common;
use ricemath_finite_math::{Float, linsys::*};

fn replay_determinant<T: Float>() -> common::Report {
    common::replay::<T, _>("determinant", |a, _| {
        let n = common::size(a[0].to_f64());
        let mut work = vec![T::ZERO; n * n];
        determinant(n, &a[1..], &mut work).map(|v| vec![v])
    })
}

fn replay_solve<T: Float>() -> common::Report {
    common::replay::<T, _>("solve", |a, _| {
        let n = common::size(a[0].to_f64());
        let (x, y) = a[1..].split_at((n * n).min(a.len() - 1));
        let mut out = vec![T::ZERO; n];
        let mut work = vec![T::ZERO; n * n];
        solve(n, x, y, &mut out, &mut work).map(|_| out)
    })
}

fn replay_inverse<T: Float>() -> common::Report {
    common::replay::<T, _>("inverse", |a, _| {
        let n = common::size(a[0].to_f64());
        let mut out = vec![T::ZERO; n * n];
        let mut work = vec![T::ZERO; n * n];
        inverse(n, &a[1..], &mut out, &mut work).map(|_| out)
    })
}

#[test]
fn determinant_f64() {
    let r = replay_determinant::<f64>();
    assert_eq!((r.rows, r.errors), (10, 3));
}
#[test]
fn determinant_f32() {
    let r = replay_determinant::<f32>();
    assert_eq!((r.rows, r.errors), (10, 3));
}
#[test]
fn solve_f64() {
    let r = replay_solve::<f64>();
    assert_eq!((r.rows, r.errors), (10, 5));
}
#[test]
fn solve_f32() {
    let r = replay_solve::<f32>();
    assert_eq!((r.rows, r.errors), (10, 5));
}
#[test]
fn inverse_f64() {
    let r = replay_inverse::<f64>();
    assert_eq!((r.rows, r.errors), (9, 4));
}
#[test]
fn inverse_f32() {
    let r = replay_inverse::<f32>();
    assert_eq!((r.rows, r.errors), (9, 4));
}

fn determinant_product<T: Float>() {
    let r = replay_determinant::<T>();
    for (row, y) in &r.values {
        let n = common::size(row.args[0]);
        let a: Vec<T> = row.args[1..].iter().map(|&v| T::from_f64(v)).collect();
        // Pair every matrix with every other valid matrix of the same dimension.
        for (other, z) in &r.values {
            if common::size(other.args[0]) != n {
                continue;
            }
            let b: Vec<T> = other.args[1..].iter().map(|&v| T::from_f64(v)).collect();
            let mut product = vec![T::ZERO; n * n];
            for i in 0..n {
                for j in 0..n {
                    for k in 0..n {
                        product[i * n + j] = product[i * n + j] + a[i * n + k] * b[k * n + j];
                    }
                }
            }
            let got = determinant(n, &product, &mut vec![T::ZERO; n * n])
                .unwrap()
                .to_f64();
            let tol =
                4.0 * row.k.max(other.k) * T::EPSILON.to_f64() * row.scale[0] * other.scale[0];
            assert!(
                (got - y[0] * z[0]).abs() <= tol,
                "P determinant {} {}",
                row.case,
                other.case
            );
        }
    }
}

fn residual<T: Float>(inverse_check: bool) {
    let r = if inverse_check {
        replay_inverse::<T>()
    } else {
        replay_solve::<T>()
    };
    assert!(!r.values.is_empty());
    for (row, y) in &r.values {
        let n = common::size(row.args[0]);
        let a = &row.args[1..1 + n * n];
        for i in 0..n {
            for j in 0..if inverse_check { n } else { 1 } {
                let mut sum = 0.0;
                let mut scale = 0.0;
                for k in 0..n {
                    let term = a[i * n + k] * y[if inverse_check { k * n + j } else { k }];
                    sum += term;
                    scale += term.abs();
                }
                let target = if inverse_check {
                    f64::from(i == j)
                } else {
                    row.args[1 + n * n + i]
                };
                if !inverse_check {
                    scale += target.abs();
                }
                let tol = 4.0 * row.k * T::EPSILON.to_f64() * scale;
                assert!(
                    (sum - target).abs() <= tol,
                    "P {} case {} ({i},{j})",
                    row.function,
                    row.case
                );
            }
        }
    }
}

#[test]
fn determinant_route_p() {
    determinant_product::<f64>();
    determinant_product::<f32>();
}
#[test]
fn solve_route_p() {
    residual::<f64>(false);
    residual::<f32>(false);
}
#[test]
fn inverse_route_p() {
    residual::<f64>(true);
    residual::<f32>(true);
}
