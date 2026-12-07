//! Fixture replay (O and X), properties (P), and input edges for both float types.
mod common;
use ricemath_finite_math::{Float, markov::*};

fn replay_is_row_stochastic<T: Float>() -> common::Report {
    common::replay::<T, _>("is_row_stochastic", |a, _| {
        let n = common::size(a[0].to_f64());
        is_row_stochastic(n, &a[2..], a[1]).map(|b| vec![if b { T::ONE } else { T::ZERO }])
    })
}
fn replay_distribution_after<T: Float>() -> common::Report {
    common::replay::<T, _>("distribution_after", |a, _| {
        let n = common::size(a[0].to_f64());
        let (p, s) = a[2..].split_at((n * n).min(a.len() - 2));
        let mut out = vec![T::ZERO; n];
        let mut work = vec![T::ZERO; n];
        distribution_after(n, p, s, common::int(a[1].to_f64()), &mut out, &mut work).map(|()| out)
    })
}
fn replay_stationary_distribution<T: Float>() -> common::Report {
    common::replay::<T, _>("stationary_distribution", |a, _| {
        let n = common::size(a[0].to_f64());
        let mut out = vec![T::ZERO; n];
        let mut work = vec![T::ZERO; 2 * n * n + n];
        stationary_distribution(n, &a[1..], &mut out, &mut work).map(|()| out)
    })
}
#[test]
fn is_row_stochastic_f64() {
    let r = replay_is_row_stochastic::<f64>();
    assert_eq!((r.rows, r.errors), (30, 2));
}
#[test]
fn is_row_stochastic_f32() {
    let r = replay_is_row_stochastic::<f32>();
    assert_eq!((r.rows, r.errors), (30, 2));
}
#[test]
fn distribution_after_f64() {
    let r = replay_distribution_after::<f64>();
    assert_eq!((r.rows, r.errors), (29, 2));
}
#[test]
fn distribution_after_f32() {
    let r = replay_distribution_after::<f32>();
    assert_eq!((r.rows, r.errors), (29, 2));
}
#[test]
fn stationary_distribution_f64() {
    let r = replay_stationary_distribution::<f64>();
    assert_eq!((r.rows, r.errors), (27, 3));
}
#[test]
fn stationary_distribution_f32() {
    let r = replay_stationary_distribution::<f32>();
    assert_eq!((r.rows, r.errors), (27, 3));
}
fn stochastic_property<T: Float>() {
    let r = replay_is_row_stochastic::<T>();
    for (row, y) in &r.values {
        if y[0] == 0.0 {
            continue;
        }
        let n = common::size(row.args[0]);
        let tol = T::from_f64(row.args[1]);
        let mut p: Vec<T> = row.args[2..].iter().map(|&v| T::from_f64(v)).collect();
        // Increase an entry in the row with largest sum so the perturbation cannot cancel.
        let i = (0..n)
            .max_by(|&i, &j| {
                row.args[2 + i * n..2 + (i + 1) * n]
                    .iter()
                    .sum::<f64>()
                    .total_cmp(&row.args[2 + j * n..2 + (j + 1) * n].iter().sum::<f64>())
            })
            .unwrap();
        p[i * n] = p[i * n] + T::from_f64(2.0) * tol;
        assert!(
            !is_row_stochastic(n, &p, tol).unwrap(),
            "P case {}",
            row.case
        );
    }
}
fn mass_property<T: Float>() {
    let r = replay_distribution_after::<T>();
    for (row, y) in &r.values {
        let n = common::size(row.args[0]);
        let p: Vec<T> = row.args[2..2 + n * n]
            .iter()
            .map(|&v| T::from_f64(v))
            .collect();
        if !is_row_stochastic(n, &p, T::from_f64(4.0) * T::EPSILON).unwrap() {
            continue;
        }
        let start = row.args[2 + n * n..].iter().sum::<f64>();
        let tol = 4.0 * row.k * T::EPSILON.to_f64() * f64::from(u32::try_from(n).unwrap());
        assert!(
            (y.iter().sum::<f64>() - start).abs() <= tol,
            "P case {}",
            row.case
        );
    }
}
fn stationary_property<T: Float>() {
    let r = replay_stationary_distribution::<T>();
    for (row, y) in &r.values {
        let n = common::size(row.args[0]);
        let max = y.iter().copied().fold(0.0_f64, f64::max);
        let tol = 4.0 * row.k * T::EPSILON.to_f64() * f64::from(u32::try_from(n).unwrap()) * max;
        for j in 0..n {
            let sum = (0..n).map(|i| y[i] * row.args[1 + i * n + j]).sum::<f64>();
            assert!((sum - y[j]).abs() <= tol, "P case {} column {j}", row.case);
        }
        assert!((y.iter().sum::<f64>() - 1.0).abs() <= tol);
    }
}
#[test]
fn is_row_stochastic_route_p() {
    stochastic_property::<f64>();
    stochastic_property::<f32>();
}
#[test]
fn distribution_after_route_p() {
    mass_property::<f64>();
    mass_property::<f32>();
}
#[test]
fn stationary_distribution_route_p() {
    stationary_property::<f64>();
    stationary_property::<f32>();
}

fn dimension_edges<T: Float>() {
    use ricemath_finite_math::Error;
    for n in [0, usize::MAX] {
        assert!(matches!(
            is_row_stochastic::<T>(n, &[], T::ZERO),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            distribution_after::<T>(n, &[], &[], 0, &mut [], &mut []),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            stationary_distribution::<T>(n, &[], &mut [], &mut []),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
}

fn edges<T: Float>() {
    use ricemath_finite_math::Error;
    dimension_edges::<T>();
    let nan = T::from_f64(f64::NAN);
    let mut out = [nan];
    let mut work = [nan; 3];
    assert_eq!(is_row_stochastic(1, &[T::ONE], T::ZERO), Ok(true));
    assert_eq!(
        is_row_stochastic(1, &[-T::ONE], T::from_f64(4.0)),
        Ok(false)
    );
    assert!(matches!(
        is_row_stochastic(1, &[nan], T::ZERO),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        is_row_stochastic(1, &[T::ONE], nan),
        Err(Error::InvalidInput { name: "tol", .. })
    ));
    distribution_after(
        1,
        &[-T::ONE],
        &[T::from_f64(2.0)],
        0,
        &mut out,
        &mut work[..1],
    )
    .unwrap();
    assert_eq!(out, [T::from_f64(2.0)]);
    distribution_after(
        1,
        &[-T::ONE],
        &[T::from_f64(2.0)],
        1,
        &mut out,
        &mut work[..1],
    )
    .unwrap();
    assert_eq!(out, [-T::from_f64(2.0)]);
    assert!(matches!(
        distribution_after(1, &[T::ONE], &[nan], 0, &mut out, &mut work[..1]),
        Err(Error::InvalidInput { name: "start", .. })
    ));
    assert!(matches!(
        distribution_after(1, &[T::MAX], &[T::MAX], 1, &mut out, &mut work[..1]),
        Err(Error::NoValue { .. })
    ));
    stationary_distribution(1, &[T::ONE], &mut out, &mut work).unwrap();
    assert_eq!(out, [T::ONE]);
    assert!(matches!(
        stationary_distribution(1, &[nan], &mut out, &mut work),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        stationary_distribution(1, &[T::ONE], &mut out, &mut work[..2]),
        Err(Error::LengthMismatch { name: "work", .. })
    ));
    assert!(matches!(
        distribution_after(1, &[T::ONE], &[T::ONE], 0, &mut out, &mut []),
        Err(Error::LengthMismatch { name: "work", .. })
    ));
}
#[test]
fn input_and_arithmetic_edges() {
    edges::<f64>();
    edges::<f32>();
}

#[test]
#[should_panic(expected = "the row has no when value")]
fn untimed_fixture_rejects_timing_access() {
    // Given an untimed fixture, requesting payment timing must report its absence.
    let row = common::rows::<f64>("is_row_stochastic").remove(0);
    common::when(&row);
}
