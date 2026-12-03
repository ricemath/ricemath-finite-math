//! Boundary tests for `pmt` where `x = nper * ln_1p(rate)` is exactly zero.

use ricemath_finite_math::{Error, When, pmt};

#[test]
fn pmt_with_x_underflowing_to_zero_has_no_value() {
    // rate * nper underflows to 0, so the denominator (1+rate*w)*expm1(x) is 0.
    for (pv, fv) in [(1.0_f64, 0.0), (1.0, -1.0), (0.0, 0.0)] {
        let r = pmt(1e-300_f64, 1e-300, pv, fv, When::End);
        assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
    }
}

#[test]
fn pmt_just_above_and_below_the_boundary_is_finite() {
    // x slightly positive and slightly negative both give a finite payment.
    let up = pmt(1e-6_f64, 10.0, 100.0, 0.0, When::End).unwrap();
    let down = pmt(-1e-6_f64, 10.0, 100.0, 0.0, When::End).unwrap();
    assert!(up.is_finite() && up < 0.0);
    assert!(down.is_finite() && down < 0.0);
}
