//! Fixture replay (routes O and X), properties (P), and validation for both float types.
mod common;
use ricemath_finite_math::{Float, absorbing::*};

fn replay_fundamental_matrix<T: Float>() -> common::Report {
    common::replay::<T, _>("fundamental_matrix", |a, _| {
        let t = common::size(a[0].to_f64());
        let mut out = vec![T::ZERO; t * t];
        let mut work = vec![T::ZERO; 2 * t * t];
        fundamental_matrix(t, &a[1..], &mut out, &mut work).map(|()| out)
    })
}

fn replay_expected_steps<T: Float>() -> common::Report {
    common::replay::<T, _>("expected_steps", |a, _| {
        let t = common::size(a[0].to_f64());
        let mut out = vec![T::ZERO; t];
        let mut work = vec![T::ZERO; 2 * t * t + t];
        expected_steps(t, &a[1..], &mut out, &mut work).map(|()| out)
    })
}

fn replay_absorption_probabilities<T: Float>() -> common::Report {
    common::replay::<T, _>("absorption_probabilities", |a, _| {
        let (t, na) = (common::size(a[0].to_f64()), common::size(a[1].to_f64()));
        let (q, r) = a[2..].split_at((t * t).min(a.len() - 2));
        let mut out = vec![T::ZERO; t * na];
        let mut work = vec![T::ZERO; 3 * t * t];
        absorption_probabilities(t, na, q, r, &mut out, &mut work).map(|()| out)
    })
}

// Fixture density may grow; keep the minimum coverage and replay accounting.
fn assert_fixture_coverage(r: &common::Report) {
    assert!(r.errors >= 3, "at least three validation rows");
    assert!(r.values.len() >= 3, "at least three successful rows");
    assert_eq!(r.rows, r.errors + r.values.len());
}

fn expanded_fixture_coverage<T: Float>() {
    for (mut r, copies) in [
        (replay_fundamental_matrix::<T>(), 10),
        (replay_expected_steps::<T>(), 10),
        (replay_absorption_probabilities::<T>(), 4),
    ] {
        // Given the successful-row multipliers from the reported failures,
        // when coverage is checked (33/33/15 rows with the base fixtures),
        // then all rows are accounted for without assuming the original count.
        let extra = r.values.clone();
        for _ in 1..copies {
            r.rows += extra.len();
            r.values.extend(extra.clone());
        }
        assert_fixture_coverage(&r);
    }
}

#[test]
fn fixture_coverage_accepts_additional_rows() {
    expanded_fixture_coverage::<f64>();
    expanded_fixture_coverage::<f32>();
}

#[test]
fn fundamental_matrix_f64() {
    let r = replay_fundamental_matrix::<f64>();
    assert_fixture_coverage(&r);
}
#[test]
fn fundamental_matrix_f32() {
    let r = replay_fundamental_matrix::<f32>();
    assert_fixture_coverage(&r);
}
#[test]
fn expected_steps_f64() {
    let r = replay_expected_steps::<f64>();
    assert_fixture_coverage(&r);
}
#[test]
fn expected_steps_f32() {
    let r = replay_expected_steps::<f32>();
    assert_fixture_coverage(&r);
}
#[test]
fn absorption_probabilities_f64() {
    let r = replay_absorption_probabilities::<f64>();
    assert_fixture_coverage(&r);
}
#[test]
fn absorption_probabilities_f32() {
    let r = replay_absorption_probabilities::<f32>();
    assert_fixture_coverage(&r);
}

fn fundamental_residual<T: Float>() {
    let r = replay_fundamental_matrix::<T>();
    assert_fixture_coverage(&r);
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
    assert_fixture_coverage(&r);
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
    assert_fixture_coverage(&r);
    let mut checked = 0;
    for (row, y) in &r.values {
        let (t, a) = (common::size(row.args[0]), common::size(row.args[1]));
        let (q, r) = row.args[2..].split_at(t * t);
        let tol = 4.0 * row.k * T::EPSILON.to_f64() * f64::from(u32::try_from(t).unwrap());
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

fn validation_edges<T: Float>() {
    use ricemath_finite_math::Error;
    let z = T::ZERO;
    let one = T::ONE;
    let nan = T::from_f64(f64::NAN);
    for t in [0, usize::MAX, usize::MAX / 2] {
        for result in [
            fundamental_matrix::<T>(t, &[], &mut [], &mut []),
            expected_steps::<T>(t, &[], &mut [], &mut []),
            absorption_probabilities::<T>(t, 1, &[], &[], &mut [], &mut []),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name: "t", .. })));
        }
    }
    assert!(matches!(
        absorption_probabilities::<T>(1, 0, &[], &[], &mut [], &mut []),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        absorption_probabilities::<T>(2, usize::MAX, &[], &[], &mut [], &mut []),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    // Short and oversized slices fail before any arithmetic or output write.
    for len in [0, 2] {
        let mut out = vec![nan; len];
        for result in [
            fundamental_matrix(1, &[z], &mut out, &mut [z; 2]),
            expected_steps(1, &[z], &mut out, &mut [z; 3]),
            absorption_probabilities(1, 1, &[z], &[one], &mut out, &mut [z; 3]),
        ] {
            assert!(matches!(
                result,
                Err(Error::LengthMismatch { name: "out", .. })
            ));
        }
    }
    assert!(matches!(
        fundamental_matrix(1, &[z], &mut [z], &mut [z]),
        Err(Error::LengthMismatch { name: "work", .. })
    ));
    assert!(matches!(
        absorption_probabilities(1, 1, &[z], &[], &mut [z], &mut [z; 3]),
        Err(Error::LengthMismatch { name: "r", .. })
    ));
}

fn nonfinite_edges<T: Float>() {
    use ricemath_finite_math::Error;
    let z = T::ZERO;
    let one = T::ONE;
    let nan = T::from_f64(f64::NAN);
    for bad in [nan, T::from_f64(f64::INFINITY)] {
        assert!(matches!(
            fundamental_matrix(1, &[bad], &mut [z], &mut [z; 2]),
            Err(Error::InvalidInput { name: "q", .. })
        ));
        assert!(matches!(
            expected_steps(1, &[bad], &mut [z], &mut [z; 3]),
            Err(Error::InvalidInput { name: "q", .. })
        ));
        assert!(matches!(
            absorption_probabilities(1, 1, &[z], &[bad], &mut [z], &mut [z; 3]),
            Err(Error::InvalidInput { name: "r", .. })
        ));
    }
}

fn arithmetic_edges<T: Float>() {
    use ricemath_finite_math::Error;
    let z = T::ZERO;
    let one = T::ONE;
    let nan = T::from_f64(f64::NAN);
    // Scratch and output contents are overwritten, rather than validated as inputs.
    fundamental_matrix(1, &[z], &mut [nan], &mut [nan; 2]).unwrap();
    expected_steps(1, &[z], &mut [nan], &mut [nan; 3]).unwrap();
    absorption_probabilities(1, 1, &[z], &[one], &mut [nan], &mut [nan; 3]).unwrap();
    let near = [z, z, z, one - T::EPSILON];
    assert_eq!(
        fundamental_matrix(2, &near, &mut [z; 4], &mut [z; 8]),
        Err(Error::Singular)
    );
    assert_eq!(
        expected_steps(2, &near, &mut [z; 2], &mut [z; 10]),
        Err(Error::Singular)
    );
    assert_eq!(
        absorption_probabilities(2, 1, &near, &[one; 2], &mut [z; 2], &mut [z; 12]),
        Err(Error::Singular)
    );
    let half = T::from_f64(0.5);
    assert!(matches!(
        absorption_probabilities(1, 1, &[half], &[T::MAX], &mut [z], &mut [z; 3]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn validation_and_arithmetic_edges() {
    validation_edges::<f64>();
    validation_edges::<f32>();
    nonfinite_edges::<f64>();
    nonfinite_edges::<f32>();
    arithmetic_edges::<f64>();
    arithmetic_edges::<f32>();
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
