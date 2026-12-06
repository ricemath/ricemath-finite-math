//! Fixture replay (route O), expected errors, and spec properties (route P).
//! Route S is checked independently by the fixture generator.

mod common;

use ricemath_finite_math::{Float, interest::*};
use ricemath_finite_math::{When, tvm::fv};

fn replay_simple_interest<T: Float>() -> common::Report {
    common::replay::<T, _>("simple_interest", |a, _| {
        simple_interest(a[0], a[1], a[2]).map(|v| vec![v])
    })
}
fn replay_compound_amount<T: Float>() -> common::Report {
    common::replay::<T, _>("compound_amount", |a, _| {
        compound_amount(a[0], a[1], common::int(a[2].to_f64()), a[3]).map(|v| vec![v])
    })
}
fn replay_continuous_amount<T: Float>() -> common::Report {
    common::replay::<T, _>("continuous_amount", |a, _| {
        continuous_amount(a[0], a[1], a[2]).map(|v| vec![v])
    })
}
fn replay_effective_rate<T: Float>() -> common::Report {
    common::replay::<T, _>("effective_rate", |a, _| {
        effective_rate(a[0], common::int(a[1].to_f64())).map(|v| vec![v])
    })
}
fn replay_nominal_rate<T: Float>() -> common::Report {
    common::replay::<T, _>("nominal_rate", |a, _| {
        nominal_rate(a[0], common::int(a[1].to_f64())).map(|v| vec![v])
    })
}
fn replay_time_to_multiple<T: Float>() -> common::Report {
    common::replay::<T, _>("time_to_multiple", |a, _| {
        time_to_multiple(a[0], a[1]).map(|v| vec![v])
    })
}

macro_rules! replay_tests {
    ($f64:ident, $f32:ident, $replay:ident, $rows:expr, $errors64:expr, $errors32:expr) => {
        #[test]
        fn $f64() {
            let r = $replay::<f64>();
            assert!(r.rows >= $rows && r.errors >= $errors64);
        }
        #[test]
        fn $f32() {
            let r = $replay::<f32>();
            assert!(r.rows >= $rows && r.errors >= $errors32);
        }
    };
}
replay_tests!(simple_f64, simple_f32, replay_simple_interest, 26, 2, 2);
replay_tests!(compound_f64, compound_f32, replay_compound_amount, 99, 3, 7);
replay_tests!(
    continuous_f64,
    continuous_f32,
    replay_continuous_amount,
    22,
    2,
    3
);
replay_tests!(
    effective_f64,
    effective_f32,
    replay_effective_rate,
    37,
    2,
    2
);
replay_tests!(nominal_f64, nominal_f32, replay_nominal_rate, 37, 2, 2);
replay_tests!(time_f64, time_f32, replay_time_to_multiple, 23, 3, 3);

fn properties<T: Float>(name: &str, r: common::Report) {
    let mut checked = 0;
    for (row, y) in r.values {
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let y = T::from_f64(y[0]);
        let bound = row.k * T::EPSILON.to_f64() * row.scale_at(0);
        let (got, want, tol) = match name {
            "simple_interest" => (
                simple_interest(a[0], a[1], a[2] + a[2]).unwrap(),
                (y + y).to_f64(),
                4.0 * bound,
            ),
            "compound_amount" => {
                if a[2] != T::ONE {
                    continue;
                }
                (
                    -fv(a[1], a[3], T::ZERO, a[0], When::End).unwrap(),
                    y.to_f64(),
                    bound,
                )
            }
            "continuous_amount" => {
                // The spec's first-order bound applies to nonnegative rates. For negative
                // rates, -ln(1 + r/m) exceeds -r/m + r*r/(2*m*m).
                if a[1] < T::ZERO {
                    continue;
                }
                (
                    compound_amount(a[0], a[1], 8760, a[2]).unwrap(),
                    y.to_f64(),
                    (a[1] * a[1] * a[2]).abs().to_f64() / (2.0 * 8760.0) * y.abs().to_f64() + bound,
                )
            }
            "effective_rate" => {
                // Rounding to -1 loses the information needed by the inverse.
                if y == -T::ONE {
                    assert_eq!(T::from_f64(row.o.as_ref().unwrap()[0]), -T::ONE);
                    continue;
                }
                (
                    nominal_rate(y, common::int(a[1].to_f64())).unwrap(),
                    a[0].to_f64(),
                    row.p_tol.unwrap_or(4.0 * bound),
                )
            }
            "nominal_rate" => (
                effective_rate(y, common::int(a[1].to_f64())).unwrap(),
                a[0].to_f64(),
                4.0 * bound,
            ),
            "time_to_multiple" => {
                // Negative times are valid outputs, but compound_amount requires years >= 0.
                if y < T::ZERO {
                    continue;
                }
                (
                    compound_amount(T::ONE, a[0], 1, y).unwrap(),
                    a[1].to_f64(),
                    4.0 * row.k
                        * T::EPSILON.to_f64()
                        * a[1].to_f64()
                        * (1.0 + (y * a[0].ln_1p()).abs().to_f64()),
                )
            }
            _ => panic!("unknown interest property: {name}"),
        };
        assert!(
            (got.to_f64() - want).abs() <= tol,
            "{name} case {}: {got} vs {want}, bound {tol}",
            row.case
        );
        checked += 1;
    }
    assert!(checked > 0, "{name}: no property checks");
}

macro_rules! property_test {
    ($test:ident, $replay:ident, $name:literal) => {
        #[test]
        fn $test() {
            properties::<f64>($name, $replay::<f64>());
            properties::<f32>($name, $replay::<f32>());
        }
    };
}
property_test!(simple_linearity, replay_simple_interest, "simple_interest");
property_test!(
    compound_matches_fv,
    replay_compound_amount,
    "compound_amount"
);
property_test!(
    continuous_limit,
    replay_continuous_amount,
    "continuous_amount"
);
property_test!(effective_inverse, replay_effective_rate, "effective_rate");
property_test!(nominal_inverse, replay_nominal_rate, "nominal_rate");
property_test!(time_residual, replay_time_to_multiple, "time_to_multiple");

fn input_edges<T: Float>() {
    use ricemath_finite_math::Error;
    let zero = T::ZERO;
    let one = T::ONE;
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    let invalid = [
        (simple_interest(nan, zero, one), "principal"),
        (simple_interest(one, inf, one), "rate"),
        (simple_interest(one, zero, -one), "time"),
        (compound_amount(one, inf, 1, one), "annual_rate"),
        (compound_amount(one, -one, 1, one), "annual_rate"),
        (compound_amount(one, zero, 0, one), "periods_per_year"),
        (compound_amount(one, zero, 1, -one), "years"),
        (continuous_amount(nan, zero, one), "principal"),
        (continuous_amount(one, inf, one), "annual_rate"),
        (continuous_amount(one, zero, -one), "years"),
        (effective_rate(inf, 1), "nominal_rate"),
        (effective_rate(-one, 1), "nominal_rate"),
        (effective_rate(zero, 0), "periods_per_year"),
        (nominal_rate(nan, 1), "effective_rate"),
        (nominal_rate(-one, 1), "effective_rate"),
        (nominal_rate(zero, 0), "periods_per_year"),
        (time_to_multiple(inf, one), "rate"),
        (time_to_multiple(-one, one), "rate"),
        (time_to_multiple(one, zero), "multiple"),
        (time_to_multiple(one, nan), "multiple"),
    ];
    for (result, want) in invalid {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == want));
    }
    assert!(matches!(
        time_to_multiple(zero, one),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(compound_amount(one, zero, u32::MAX, zero), Ok(one));
    assert_eq!(simple_interest(one, -one - one, one), Ok(-one - one));
    assert_eq!(continuous_amount(one, -one - one, zero), Ok(one));
}

#[test]
fn input_boundaries_both_types() {
    input_edges::<f64>();
    input_edges::<f32>();
}

#[test]
fn effective_inverse_near_minus_one() {
    // Given the dense input, when replayed, then the conditioned inverse passes for both types.
    let r = replay_effective_rate::<f64>();
    assert!(
        r.values
            .iter()
            .any(|(row, _)| row.args == [-11.004_166_666_666_666, 12.0])
    );
    properties::<f64>("effective_rate", r);
    let y = effective_rate(-11.004_167_f32, 12).unwrap();
    assert_eq!(y, -1.0);
    assert!(nominal_rate(y, 12).is_err());
    properties::<f32>("effective_rate", replay_effective_rate::<f32>());
}

#[test]
#[should_panic(expected = "the row has no when value")]
fn untimed_fixture_rejects_timing_access() {
    // Given an untimed fixture, requesting payment timing must report its absence.
    let row = common::rows::<f64>("simple_interest").remove(0);
    common::when(&row);
}

#[test]
fn fixture_integer_conversion_boundaries() {
    // Given valid integer inputs, both fixture conversion types preserve the endpoints.
    for value in [0.0, -0.0, f64::from(u32::MAX)] {
        assert_eq!(
            common::size(value),
            usize::try_from(common::int(value)).unwrap()
        );
    }
}
