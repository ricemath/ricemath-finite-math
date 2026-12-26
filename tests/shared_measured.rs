//! The `_u` functions take the shared measured-value type of ricemath-core with no conversion.

use num_core::Fraction;
use num_core::measured::Measured as CoreMeasured;
use ricemath_finite_math::interest::simple_interest_u;
use ricemath_finite_math::uncertain::{Measured, UncertainError};

#[test]
fn core_measured_goes_into_u_function() {
    let p: CoreMeasured<f64> = CoreMeasured::new(1000.0, 0.001).unwrap();
    let r: CoreMeasured<f64> = CoreMeasured::exact(0.05);
    let t = CoreMeasured::exact(2.0);
    let out = simple_interest_u(p, r, t).unwrap();
    assert_eq!(out.value, 100.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let m = Measured::<f64>::from_fraction(Fraction::new(1, 4).unwrap()).unwrap();
    assert_eq!(m.value(), 0.25);
    assert_eq!(m.std_dev(), 0.0);
}

fn make() -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0, -1.0)?)
}

#[test]
fn bad_std_dev_text_is_unchanged() {
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
