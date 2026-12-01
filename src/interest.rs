//! Simple, compound and continuous interest, annual rate conversions, and time to a multiple.
//!
//! Formulas and input rules are in the corresponding `spec/<function>.yaml` files.
//! Sources: standard textbook formulas of finite mathematics; no textbook was read,
//! and the spec citations have `locator: missing`, `read: none`.
//! Transcendental operations use libm through [`Float`].

use crate::Float;
use crate::input::{
    Error, check_count, check_finite, check_non_negative, check_positive, check_rate, value,
};

/// Simple interest earned: `principal * rate * time`.
///
/// All inputs must be finite, and `time >= 0`. The rate may be any finite value.
/// Source: the standard textbook formula cited in `spec/simple_interest.yaml`
/// (locator missing; read none).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, or [`Error::NoValue`] on overflow.
///
/// # Example
/// ```
/// use ricemath_finite_math::interest::simple_interest;
/// assert_eq!(simple_interest(100.0_f64, 0.05, 2.0), Ok(10.0));
/// ```
pub fn simple_interest<T: Float>(principal: T, rate: T, time: T) -> Result<T, Error> {
    check_finite("principal", principal)?;
    check_finite("rate", rate)?;
    check_non_negative("time", time)?;
    value(principal * rate * time)
}

/// Principal after compound interest: `principal * exp(m * years * ln_1p(annual_rate / m))`.
///
/// All float inputs must be finite, `years >= 0`, `m = periods_per_year >= 1`,
/// and `annual_rate / m > -1`.
/// Source: the standard textbook formula cited in `spec/compound_amount.yaml`
/// (locator missing; read none).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs (the rate's name is `annual_rate`),
/// or [`Error::NoValue`] if the result is not finite.
///
/// # Example
/// ```
/// use ricemath_finite_math::interest::compound_amount;
/// let amount = compound_amount(100.0_f64, 0.1, 1, 2.0).unwrap();
/// assert!((amount - 121.0).abs() < 1e-12);
/// ```
pub fn compound_amount<T: Float>(
    principal: T,
    annual_rate: T,
    periods_per_year: u32,
    years: T,
) -> Result<T, Error> {
    check_finite("principal", principal)?;
    check_finite("annual_rate", annual_rate)?;
    check_count("periods_per_year", periods_per_year, 1, u32::MAX)?;
    check_non_negative("years", years)?;
    let m = T::from_u32(periods_per_year);
    check_rate("annual_rate", annual_rate / m)?;
    value(principal * (m * years * (annual_rate / m).ln_1p()).exp())
}

/// Principal after continuous interest: `principal * exp(annual_rate * years)`.
///
/// All inputs must be finite and `years >= 0`. Any finite annual rate is allowed.
/// Source: the standard textbook formula cited in `spec/continuous_amount.yaml`
/// (locator missing; read none).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, or [`Error::NoValue`] on overflow.
///
/// # Example
/// ```
/// use ricemath_finite_math::interest::continuous_amount;
/// assert_eq!(continuous_amount(100.0_f64, 0.0, 2.0), Ok(100.0));
/// ```
pub fn continuous_amount<T: Float>(principal: T, annual_rate: T, years: T) -> Result<T, Error> {
    check_finite("principal", principal)?;
    check_finite("annual_rate", annual_rate)?;
    check_non_negative("years", years)?;
    value(principal * (annual_rate * years).exp())
}

/// Effective annual rate: `exp_m1(m * ln_1p(nominal_rate / m))`.
///
/// The nominal rate must be finite, `m = periods_per_year >= 1`, and `nominal_rate / m > -1`.
/// Source: the standard textbook formula cited in `spec/effective_rate.yaml`
/// (locator missing; read none).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, or [`Error::NoValue`] on overflow.
///
/// # Example
/// ```
/// use ricemath_finite_math::interest::effective_rate;
/// let rate = effective_rate(0.1_f64, 2).unwrap();
/// assert!((rate - 0.1025).abs() < 1e-15);
/// ```
pub fn effective_rate<T: Float>(nominal_rate: T, periods_per_year: u32) -> Result<T, Error> {
    check_finite("nominal_rate", nominal_rate)?;
    check_count("periods_per_year", periods_per_year, 1, u32::MAX)?;
    let m = T::from_u32(periods_per_year);
    check_rate("nominal_rate", nominal_rate / m)?;
    value((m * (nominal_rate / m).ln_1p()).exp_m1())
}

/// Nominal annual rate: `m * exp_m1(ln_1p(effective_rate) / m)`.
///
/// The effective rate must be finite and greater than -1, and `periods_per_year >= 1`.
/// Source: the standard textbook formula cited in `spec/nominal_rate.yaml`
/// (locator missing; read none).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, or [`Error::NoValue`] on overflow.
///
/// # Example
/// ```
/// use ricemath_finite_math::interest::nominal_rate;
/// let rate = nominal_rate(0.1025_f64, 2).unwrap();
/// assert!((rate - 0.1).abs() < 1e-15);
/// ```
pub fn nominal_rate<T: Float>(effective_rate: T, periods_per_year: u32) -> Result<T, Error> {
    check_rate("effective_rate", effective_rate)?;
    check_count("periods_per_year", periods_per_year, 1, u32::MAX)?;
    let m = T::from_u32(periods_per_year);
    value(m * (effective_rate.ln_1p() / m).exp_m1())
}

/// Periods to reach a multiple: `ln(multiple) / ln_1p(rate)`.
///
/// The rate must be finite and greater than -1; the multiple must be finite and positive.
/// The result can be negative. A multiple of 2 gives the doubling time.
/// Source: the standard textbook formula cited in `spec/time_to_multiple.yaml`
/// (locator missing; read none).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, or [`Error::NoValue`] when
/// `rate == 0` or the result is not finite.
///
/// # Example
/// ```
/// use ricemath_finite_math::interest::time_to_multiple;
/// assert_eq!(time_to_multiple(1.0_f64, 2.0), Ok(1.0));
/// ```
pub fn time_to_multiple<T: Float>(rate: T, multiple: T) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_positive("multiple", multiple)?;
    value(multiple.ln() / rate.ln_1p())
}
