//! Depreciation fixture replays (route O and errors) and route P properties.

mod common;

use ricemath_finite_math::{Float, depreciation::*};

fn replay_straight_line<T: Float>() -> common::Report {
    common::replay::<T, _>("straight_line", |a, _| {
        straight_line(a[0], a[1], common::int(a[2].to_f64())).map(|v| vec![v])
    })
}

fn replay_declining_balance<T: Float>() -> common::Report {
    common::replay::<T, _>("declining_balance", |a, _| {
        declining_balance(
            a[0],
            a[1],
            common::int(a[2].to_f64()),
            common::int(a[3].to_f64()),
        )
        .map(|v| vec![v])
    })
}

fn replay_double_declining_balance<T: Float>() -> common::Report {
    common::replay::<T, _>("double_declining_balance", |a, _| {
        double_declining_balance(
            a[0],
            a[1],
            common::int(a[2].to_f64()),
            common::int(a[3].to_f64()),
        )
        .map(|v| vec![v])
    })
}

fn replay_sum_of_years_digits<T: Float>() -> common::Report {
    common::replay::<T, _>("sum_of_years_digits", |a, _| {
        sum_of_years_digits(
            a[0],
            a[1],
            common::int(a[2].to_f64()),
            common::int(a[3].to_f64()),
        )
        .map(|v| vec![v])
    })
}

#[test]
fn straight_line_f64() {
    let r = replay_straight_line::<f64>();
    assert_eq!((r.rows, r.errors), (26, 3));
}
#[test]
fn straight_line_f32() {
    let r = replay_straight_line::<f32>();
    assert_eq!((r.rows, r.errors), (26, 3));
}
#[test]
fn declining_balance_f64() {
    let r = replay_declining_balance::<f64>();
    assert_eq!((r.rows, r.errors), (25, 5));
}
#[test]
fn declining_balance_f32() {
    let r = replay_declining_balance::<f32>();
    assert_eq!((r.rows, r.errors), (25, 5));
}
#[test]
fn double_declining_balance_f64() {
    let r = replay_double_declining_balance::<f64>();
    assert_eq!((r.rows, r.errors), (25, 5));
}
#[test]
fn double_declining_balance_f32() {
    let r = replay_double_declining_balance::<f32>();
    assert_eq!((r.rows, r.errors), (25, 5));
}
#[test]
fn sum_of_years_digits_f64() {
    let r = replay_sum_of_years_digits::<f64>();
    assert_eq!((r.rows, r.errors), (27, 5));
}
#[test]
fn sum_of_years_digits_f32() {
    let r = replay_sum_of_years_digits::<f32>();
    assert_eq!((r.rows, r.errors), (27, 5));
}

fn straight_line_property<T: Float>() {
    let r = replay_straight_line::<T>();
    assert_ne!(r.values, []);
    for (row, y) in &r.values {
        let error = (row.args[2] * y[0] - (row.args[0] - row.args[1])).abs();
        assert!(error <= 4.0 * row.k * T::EPSILON.to_f64() * row.scale_at(0));
    }
}

fn sum_property<T: Float>(
    r: &common::Report,
    function: impl Fn(T, T, u32, u32) -> Result<T, ricemath_finite_math::Error>,
    capped: bool,
) {
    assert_ne!(r.values, []);
    for (row, y) in &r.values {
        let cost = T::from_f64(row.args[0]);
        let salvage = T::from_f64(row.args[1]);
        let life = common::int(row.args[2]);
        let period = common::int(row.args[3]);
        let tol = 4.0 * row.k * T::EPSILON.to_f64() * f64::from(life) * row.args[0];
        let mut total = 0.0;
        for p in 1..=life {
            let dep = if p == period {
                y[0]
            } else {
                function(cost, salvage, life, p).unwrap().to_f64()
            };
            assert!(dep >= 0.0);
            total += dep;
            if capped {
                assert!(row.args[0] - total >= row.args[1] - tol);
            }
        }
        let difference = total - (row.args[0] - row.args[1]);
        if capped {
            assert!(difference <= tol);
        } else {
            assert!(difference.abs() <= tol);
        }
    }
}

#[test]
fn straight_line_route_p() {
    straight_line_property::<f64>();
    straight_line_property::<f32>();
}
#[test]
fn declining_balance_route_p() {
    sum_property(
        &replay_declining_balance::<f64>(),
        declining_balance::<f64>,
        false,
    );
    sum_property(
        &replay_declining_balance::<f32>(),
        declining_balance::<f32>,
        false,
    );
}
#[test]
fn double_declining_balance_route_p() {
    sum_property(
        &replay_double_declining_balance::<f64>(),
        double_declining_balance::<f64>,
        true,
    );
    sum_property(
        &replay_double_declining_balance::<f32>(),
        double_declining_balance::<f32>,
        true,
    );
}
#[test]
fn sum_of_years_digits_route_p() {
    sum_property(
        &replay_sum_of_years_digits::<f64>(),
        sum_of_years_digits::<f64>,
        false,
    );
    sum_property(
        &replay_sum_of_years_digits::<f32>(),
        sum_of_years_digits::<f32>,
        false,
    );
}

fn extreme_inputs<T: Float>() {
    let zero = T::ZERO;
    let max = T::MAX;
    assert_eq!(straight_line(max, zero, 1), Ok(max));
    assert_eq!(double_declining_balance(max, zero, 1, 1), Ok(max));
    assert_eq!(sum_of_years_digits(max, zero, 1, 1), Ok(max));
    assert!(
        sum_of_years_digits(max, zero, u32::MAX, u32::MAX)
            .unwrap()
            .is_finite()
    );
    let tiny = T::from_f64(1e-30);
    assert!(declining_balance(max, tiny, 2, 2).unwrap() > zero);
    for cost in [T::from_f64(f64::NAN), T::from_f64(f64::INFINITY), zero] {
        assert!(straight_line(cost, zero, 1).is_err());
        assert!(declining_balance(cost, zero, 1, 1).is_err());
        assert!(double_declining_balance(cost, zero, 1, 1).is_err());
        assert!(sum_of_years_digits(cost, zero, 1, 1).is_err());
    }
}

#[test]
fn extreme_inputs_in_both_types() {
    extreme_inputs::<f64>();
    extreme_inputs::<f32>();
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

/// Reference: the old one-step-per-period loop, kept only in this test.
fn ddb_loop_reference(cost: f64, salvage: f64, life: u32, period: u32) -> f64 {
    let rate = 2.0 / f64::from(life);
    let mut book = cost;
    let mut depreciation = 0.0;
    for _ in 0..period {
        let remaining = book - salvage;
        if remaining <= 0.0 {
            return 0.0;
        }
        depreciation = if rate >= 1.0 {
            remaining
        } else {
            (book * rate).min(remaining)
        };
        book -= depreciation;
    }
    depreciation
}

#[test]
fn double_declining_balance_huge_life_returns_quickly() {
    use ricemath_finite_math::depreciation::double_declining_balance;
    let start = std::time::Instant::now();
    let out = double_declining_balance(100.0_f64, 20.0, 4_294_967_295, 4_294_967_294);
    let elapsed = start.elapsed();
    assert!(elapsed.as_millis() < 1000, "took {elapsed:?}");
    assert!(out.is_ok());
    let out32 = double_declining_balance(100.0_f32, 20.0, 4_294_967_295, 4_294_967_294);
    assert!(out32.is_ok());
    assert!(start.elapsed().as_millis() < 1000);
}

#[test]
fn double_declining_balance_closed_form_matches_loop_for_lives_up_to_200() {
    use ricemath_finite_math::depreciation::double_declining_balance;
    for life in 1..=200_u32 {
        for &(cost, salvage) in &[
            (100.0_f64, 0.0_f64),
            (100.0, 20.0),
            (1000.0, 999.0),
            (50.0, 50.0),
        ] {
            for period in 1..=life {
                let expected = ddb_loop_reference(cost, salvage, life, period);
                let got = double_declining_balance(cost, salvage, life, period).unwrap();
                let tol = 1e-9 * cost.max(1.0);
                assert!(
                    (got - expected).abs() <= tol,
                    "life {life} period {period} cost {cost} salvage {salvage}: {got} vs {expected}"
                );
            }
        }
    }
}
