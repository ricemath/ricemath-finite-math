//! Fixture replay (O and X) and algebraic properties (P) for both float types.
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
        solve(n, x, y, &mut out, &mut work).map(|()| out)
    })
}

fn replay_inverse<T: Float>() -> common::Report {
    common::replay::<T, _>("inverse", |a, _| {
        let n = common::size(a[0].to_f64());
        let mut out = vec![T::ZERO; n * n];
        let mut work = vec![T::ZERO; n * n];
        inverse(n, &a[1..], &mut out, &mut work).map(|()| out)
    })
}

#[test]
fn determinant_f64() {
    let r = replay_determinant::<f64>();
    assert_eq!((r.rows, r.errors), (30, 3));
}
#[test]
fn determinant_f32() {
    let r = replay_determinant::<f32>();
    assert_eq!((r.rows, r.errors), (30, 3));
}
#[test]
fn solve_f64() {
    let r = replay_solve::<f64>();
    assert_eq!((r.rows, r.errors), (27, 5));
}
#[test]
fn solve_f32() {
    let r = replay_solve::<f32>();
    assert_eq!((r.rows, r.errors), (27, 5));
}
#[test]
fn inverse_f64() {
    let r = replay_inverse::<f64>();
    assert_eq!((r.rows, r.errors), (26, 4));
}
#[test]
fn inverse_f32() {
    let r = replay_inverse::<f32>();
    assert_eq!((r.rows, r.errors), (26, 4));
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
            // A product of two extreme matrices can overflow: no finite value to compare.
            let Ok(got) = determinant(n, &product, &mut vec![T::ZERO; n * n]) else {
                continue;
            };
            let got = got.to_f64();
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
    assert_ne!(r.values, []);
    for (row, y) in &r.values {
        let n = common::size(row.args[0]);
        let a = &row.args[1..=(n * n)];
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

fn edge_cases<T: Float>() {
    use ricemath_finite_math::Error;
    let t = T::from_f64(2.0) * T::EPSILON;
    let mut a = [T::ONE, T::ZERO, T::ZERO, t];
    let mut work = [T::ZERO; 4];
    let mut out = [T::ZERO; 4];
    let mut x = [T::ZERO; 2];
    assert_eq!(determinant(2, &a, &mut work).unwrap(), t);
    assert_eq!(
        solve(2, &a, &[T::ONE; 2], &mut x, &mut work),
        Err(Error::Singular)
    );
    assert_eq!(inverse(2, &a, &mut out, &mut work), Err(Error::Singular));
    a[3] = t * T::from_f64(2.0);
    inverse(2, &a, &mut out, &mut work).unwrap();
    solve(2, &a, &[T::ONE; 2], &mut x, &mut work).unwrap();
    a[3] = T::ZERO;
    assert_eq!(determinant(2, &a, &mut work).unwrap(), T::ZERO);
    for n in [0, usize::MAX] {
        assert!(matches!(
            determinant::<T>(n, &[], &mut []),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            solve::<T>(n, &[], &[], &mut [], &mut []),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            inverse::<T>(n, &[], &mut [], &mut []),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
    // All lengths are checked before values, and scratch values are not inputs.
    let bad = [T::from_f64(f64::NAN)];
    assert!(matches!(
        solve(1, &bad, &[], &mut [], &mut []),
        Err(Error::LengthMismatch { .. })
    ));
    assert!(matches!(
        determinant(1, &bad, &mut [T::ZERO]),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert_eq!(determinant(1, &[T::ONE], &mut [bad[0]]).unwrap(), T::ONE);
    assert!(matches!(
        inverse(1, &[t * t], &mut [T::ZERO], &mut [T::ZERO]),
        Ok(())
    ));
}

#[test]
fn validation_and_pivot_edges() {
    edge_cases::<f64>();
    edge_cases::<f32>();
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
