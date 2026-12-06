//! The replay helper rejects wrong results: each test gives it a broken function and expects
//! the panic with the list of failed rows.

mod common;

use ricemath_finite_math::tvm::{fv, pmt};
use ricemath_finite_math::{Error, When};

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_by_a_small_factor_fails() {
    common::replay::<f64, _>("fv", |a, w| {
        fv(a[0], a[1], a[2], a[3], w.unwrap()).map(|v| vec![v * (1.0 + 1e-12)])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_in_f32_fails() {
    common::replay::<f32, _>("fv", |a, w| {
        fv(a[0], a[1], a[2], a[3], w.unwrap()).map(|v| vec![v * (1.0 + 1e-5)])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn the_naive_form_fails() {
    // ((1 + r)^n - 1) / r cancels for a small rate.
    common::replay::<f64, _>("fv", |a, w| {
        let (r, n, p, v) = (a[0], a[1], a[2], a[3]);
        let c = if w == Some(When::Begin) { 1.0 + r } else { 1.0 };
        fv(r, n, p, v, w.unwrap())?;
        if r == 0.0 {
            return Ok(vec![-(v + p * n)]);
        }
        let g = libm::pow(1.0 + r, n);
        Ok(vec![-(v * g + p * c * (g - 1.0) / r)])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_missing_input_check_fails() {
    common::replay::<f64, _>("pmt", |a, w| {
        if a[1] <= 0.0 {
            return Ok(vec![0.0]);
        }
        pmt(a[0], a[1], a[2], a[3], w.unwrap()).map(|v| vec![v])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_error_kind_fails() {
    common::replay::<f64, _>("fv", |a, w| {
        fv(a[0], a[1], a[2], a[3], w.unwrap())
            .map(|v| vec![v])
            .map_err(|_| Error::Singular)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_list_value_fails() {
    // A 2 x 2 "add" that returns a + b + 1e-9 in one element; the replay of a list result.
    common::replay::<f64, _>("add", |a, _| {
        let (r, c) = (common::size(a[0]), common::size(a[1]));
        let n = r * c;
        if a.len() != 2 + 2 * n || n == 0 {
            return Err(Error::NoValue { reason: "guard" });
        }
        let mut out: Vec<f64> = (0..n).map(|i| a[2 + i] + a[2 + n + i]).collect();
        out[0] += 1e-9;
        Ok(out)
    });
}

#[test]
fn fixture_timing_helper_preserves_both_payment_timings() {
    // Given fixture rows with each timing, when timing is read, then it is preserved.
    let rows = common::rows::<f64>("fv");
    for when in [When::End, When::Begin] {
        let row = rows.iter().find(|row| row.when == Some(when)).unwrap();
        assert_eq!(common::when(row), when);
    }
}

#[test]
#[should_panic(expected = "the row has no when value")]
fn fixture_timing_helper_rejects_missing_timing() {
    // Given a row without timing, when timing is read, then it is rejected.
    let mut row = common::rows::<f64>("fv").into_iter().next().unwrap();
    row.when = None;
    common::when(&row);
}
