mod common;
use ricemath_finite_math::{Float, absorbing::*};

fn replay_fundamental_matrix<T: Float>() -> common::Report {
    common::replay::<T, _>("fundamental_matrix", |a, _| {
        let t = common::size(a[0].to_f64());
        let mut out = vec![T::ZERO; t * t];
        let mut work = vec![T::ZERO; 2 * t * t];
        fundamental_matrix(t, &a[1..], &mut out, &mut work).map(|_| out)
    })
}

fn replay_expected_steps<T: Float>() -> common::Report {
    common::replay::<T, _>("expected_steps", |a, _| {
        let t = common::size(a[0].to_f64());
        let mut out = vec![T::ZERO; t];
        let mut work = vec![T::ZERO; 2 * t * t + t];
        expected_steps(t, &a[1..], &mut out, &mut work).map(|_| out)
    })
}

fn replay_absorption_probabilities<T: Float>() -> common::Report {
    common::replay::<T, _>("absorption_probabilities", |a, _| {
        let (t, na) = (common::size(a[0].to_f64()), common::size(a[1].to_f64()));
        let (q, r) = a[2..].split_at((t * t).min(a.len() - 2));
        let mut out = vec![T::ZERO; t * na];
        let mut work = vec![T::ZERO; 3 * t * t];
        absorption_probabilities(t, na, q, r, &mut out, &mut work).map(|_| out)
    })
}

#[test]
fn fundamental_matrix_f64() {
    let r = replay_fundamental_matrix::<f64>();
    assert_eq!((r.rows, r.errors), (6, 3));
}
#[test]
fn fundamental_matrix_f32() {
    let r = replay_fundamental_matrix::<f32>();
    assert_eq!((r.rows, r.errors), (6, 3));
}
#[test]
fn expected_steps_f64() {
    let r = replay_expected_steps::<f64>();
    assert_eq!((r.rows, r.errors), (6, 3));
}
#[test]
fn expected_steps_f32() {
    let r = replay_expected_steps::<f32>();
    assert_eq!((r.rows, r.errors), (6, 3));
}
#[test]
fn absorption_probabilities_f64() {
    let r = replay_absorption_probabilities::<f64>();
    assert_eq!((r.rows, r.errors), (6, 3));
}
#[test]
fn absorption_probabilities_f32() {
    let r = replay_absorption_probabilities::<f32>();
    assert_eq!((r.rows, r.errors), (6, 3));
}

fn fundamental_residual<T: Float>() {
    let r = replay_fundamental_matrix::<T>();
    assert_eq!(r.values.len(), 3);
    for (row, y) in &r.values {
        let t = common::size(row.args[0]);
        let q = &row.args[1..];
        for i in 0..t {
            for j in 0..t {
                let mut sum = 0.0;
                let mut scale = 0.0;
                for k in 0..t {
                    let identity = f64::from(i == k);
                    sum += (identity - q[i * t + k]) * y[k * t + j];
                    scale += (identity + q[i * t + k].abs()) * y[k * t + j].abs();
                }
                assert!(
                    (sum - f64::from(i == j)).abs() <= 4.0 * row.k * T::EPSILON.to_f64() * scale,
                    "P fundamental_matrix case {} ({i},{j})",
                    row.case
                );
            }
        }
    }
}

fn steps_at_least_one<T: Float>() {
    let r = replay_expected_steps::<T>();
    assert_eq!(r.values.len(), 3);
    for (row, y) in &r.values {
        assert!(
            y.iter().all(|&v| v >= 1.0),
            "P expected_steps case {}",
            row.case
        );
    }
}

fn probability_row_sums<T: Float>() {
    let r = replay_absorption_probabilities::<T>();
    assert_eq!(r.values.len(), 3);
    let mut checked = 0;
    for (row, y) in &r.values {
        let (t, a) = (common::size(row.args[0]), common::size(row.args[1]));
        let (q, r) = row.args[2..].split_at(t * t);
        let tol = 4.0 * row.k * T::EPSILON.to_f64() * t as f64;
        if (0..t).all(|i| {
            (q[i * t..(i + 1) * t].iter().sum::<f64>() + r[i * a..(i + 1) * a].iter().sum::<f64>()
                - 1.0)
                .abs()
                <= tol
        }) {
            for b in y.chunks_exact(a) {
                assert!(
                    (b.iter().sum::<f64>() - 1.0).abs() <= tol,
                    "P absorption_probabilities case {}",
                    row.case
                );
            }
            checked += 1;
        }
    }
    assert!(checked > 0);
}

#[test]
fn fundamental_matrix_route_p() {
    fundamental_residual::<f64>();
    fundamental_residual::<f32>();
}
#[test]
fn expected_steps_route_p() {
    steps_at_least_one::<f64>();
    steps_at_least_one::<f32>();
}
#[test]
fn absorption_probabilities_route_p() {
    probability_row_sums::<f64>();
    probability_row_sums::<f32>();
}
