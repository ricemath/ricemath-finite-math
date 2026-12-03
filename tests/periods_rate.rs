//! Fixture replays and inverse properties for period counts and rates, for both float types.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_finite_math::{Float, periods_rate::*};
use ricemath_finite_math::{When, tvm};

fn replay_nper<T: Float>() -> common::Report {
    common::replay::<T, _>("nper", |a, w| {
        nper(a[0], a[1], a[2], a[3], w.unwrap()).map(|v| vec![v])
    })
}

fn replay_rate<T: Float>() -> common::Report {
    common::replay::<T, _>("rate", |a, w| {
        rate(a[0], a[1], a[2], a[3], w.unwrap()).map(|v| vec![v])
    })
}

#[test]
fn nper_replays_f64() {
    let r = replay_nper::<f64>();
    assert_eq!((r.rows, r.errors), (67, 11));
}

#[test]
fn nper_replays_f32() {
    let r = replay_nper::<f32>();
    assert_eq!((r.rows, r.errors), (67, 11));
}

#[test]
fn rate_replays_f64() {
    let r = replay_rate::<f64>();
    assert_eq!((r.rows, r.errors), (22, 6));
}

#[test]
fn rate_replays_f32() {
    let r = replay_rate::<f32>();
    assert_eq!((r.rows, r.errors), (22, 6));
}

fn nper_property<T: Float>() {
    let r = replay_nper::<T>();
    for (row, y) in &r.values {
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let back = tvm::fv(a[0], T::from_f64(y[0]), a[1], a[2], common::when(row))
            .unwrap_or_else(|err| panic!("nper P case {} {:?} {:?}: {err}", row.case, row.when, row.args))
            .to_f64();
        let rate = row.args[0];
        let x = y[0] * libm::log1p(rate);
        let annuity = if rate == 0.0 {
            y[0]
        } else {
            libm::expm1(x) / rate
        };
        let c = 1.0 + rate * common::when(row).factor::<f64>();
        let scale = row.args[3].abs()
            + (row.args[2] * libm::exp(x)).abs()
            + (row.args[1] * c * annuity).abs();
        let bound = 4.0 * row.k * T::EPSILON.to_f64() * scale;
        assert!(
            (back - row.args[3]).abs() <= bound,
            "nper P case {}: {back} vs {}, bound {bound}",
            row.case,
            row.args[3]
        );
    }
    assert_eq!(r.values.len(), 56);
}

// Differentiate pmt = -(fv + pv*g)/(c*A) to propagate the rate row's bound.
fn payment_sensitivity(n: f64, r: f64, pv: f64, fv: f64, when: When) -> (f64, f64) {
    let w = when.factor::<f64>();
    let l = libm::log1p(r);
    let g = libm::exp(n * l);
    let (a, da, an) = if r == 0.0 {
        (n, n * (n - 1.0) / 2.0, 1.0)
    } else {
        let a = libm::expm1(n * l) / r;
        (a, (n * g / (1.0 + r) - a) / r, g * l / r)
    };
    let c = 1.0 + r * w;
    let h = c * a;
    let p = -(fv + pv * g) / h;
    let dr = -(pv * n * g / (1.0 + r) + p * (w * a + c * da)) / h;
    let dn = -(pv * g * l + p * c * an) / h;
    let scale = p.abs() + (r * dr).abs() + (n * dn).abs() + (pv * g / h).abs() + (fv / h).abs();
    (dr.abs(), scale)
}

fn rate_property<T: Float>() {
    let r = replay_rate::<T>();
    for (row, y) in &r.values {
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let wh = common::when(row);
        let back = tvm::pmt(T::from_f64(y[0]), a[0], a[2], a[3], wh)
            .unwrap()
            .to_f64();
        let oracle = row.o.as_ref().unwrap()[0];
        let (derivative, scale) =
            payment_sensitivity(row.args[0], oracle, row.args[2], row.args[3], wh);
        // pmt's spec has k_min = 16; include its route O evaluation bound.
        let bound =
            T::EPSILON.to_f64() * (4.0 * row.k * row.scale_at(0) * derivative + 16.0 * scale);
        assert!(
            (back - row.args[1]).abs() <= bound,
            "rate P case {}: {back} vs {}, bound {bound}",
            row.case,
            row.args[1]
        );
    }
    assert_eq!(r.values.len(), 16);
}

#[test]
fn nper_recovers_future_value() {
    nper_property::<f64>();
    nper_property::<f32>();
}

#[test]
fn rate_recovers_payment() {
    rate_property::<f64>();
    rate_property::<f32>();
}

#[test]
fn undefined_period_counts_report_no_value() {
    use ricemath_finite_math::Error;
    for wh in [When::End, When::Begin] {
        assert!(matches!(
            nper(0.0_f64, 0.0, 0.0, 0.0, wh),
            Err(Error::NoValue { .. })
        ));
        // Choose a payment that exactly cancels interest in the denominator.
        let payment = -2.0 / (1.0 + wh.factor::<f64>());
        assert!(matches!(
            nper(1.0_f64, payment, 2.0, 1.0, wh),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn nonfinite_inputs_are_rejected_before_evaluation() {
    use ricemath_finite_math::Error;
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (index, name) in ["pmt", "pv", "fv"].into_iter().enumerate() {
            let mut a = [-100.0, 1200.0, 0.0];
            a[index] = bad;
            for result in [
                nper(0.0, a[0], a[1], a[2], When::End),
                rate(12.0, a[0], a[1], a[2], When::End),
            ] {
                assert!(matches!(result, Err(Error::InvalidInput { name: n, .. }) if n == name));
            }
        }
        assert!(matches!(
            nper(bad, -100.0, 1200.0, 0.0, When::End),
            Err(Error::InvalidInput { name: "rate", .. })
        ));
        assert!(matches!(
            rate(bad, -100.0, 1200.0, 0.0, When::End),
            Err(Error::InvalidInput { name: "nper", .. })
        ));
    }
}

#[test]
fn negative_nper_has_a_valid_time_value_residual() {
    // Given the first negative solution from density-10 interpolation, when
    // nper is evaluated, then its time-value residual meets the property bound.
    for when in [When::End, When::Begin] {
        let periods = nper(0.0_f64, 20.0, -640.0, 6277.1720000000005, when).unwrap();
        assert!(periods < 0.0);
        tvm::fv(0.0, periods, 20.0, -640.0, when).unwrap();
    }
}
