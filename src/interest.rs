//! Simple, compound and continuous interest, annual rate conversions, and time to a multiple.
//!
//! Formulas and input rules are in the corresponding `spec/<function>.yaml` files.
//! Sources: standard textbook formulas of finite mathematics; no textbook was read,
//! and the spec citations have `locator: missing`, `read: none`.
//! Transcendental operations use libm through [`Float`].

use crate::Float;
pub use crate::finance_u::{
    compound_amount_propagate, compound_amount_u, continuous_amount_propagate, continuous_amount_u,
    effective_rate_propagate, effective_rate_u, nominal_rate_propagate, nominal_rate_u,
    simple_interest_propagate, simple_interest_u, time_to_multiple_propagate, time_to_multiple_u,
};
use crate::input::{
    Error, check_count, check_finite, check_non_negative, check_positive, check_rate, value,
};

/// Tells you how much interest you earn when the interest is not added to the amount. Use it for
/// short loans.
///
/// Simple interest earned: `principal * rate * time`.
///
/// All inputs must be finite, and `time >= 0`. The rate may be any finite value.
/// Source: the standard textbook formula cited in `spec/simple_interest.yaml`
/// (locator missing; read none).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use when interest does not itself earn interest; use [`compound_amount`] for
/// periodic compounding. `principal` is an amount in a chosen currency, `rate` a decimal
/// per time unit, and `time >= 0` an elapsed number of those units. All must be finite;
/// principal and rate may have either sign. The result is interest alone, not the balance.
/// Match rate and time units, and pass a decimal rate rather than a percentage.
///
/// # Errors
///
/// [`Error::InvalidInput`] if any input is non-finite or `time < 0`.
/// [`Error::NoValue`] if the calculation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::simple_interest;
/// assert_eq!(simple_interest(100.0_f64, 0.05, 2.0), Ok(10.0));
/// ```
///
/// # How it fits
///
/// [`compound_amount`] is the version where interest earns interest.The function
/// `simple_interest_batch` in the `batch` module does many such calculations at once. For the
/// method, see [simple interest](https://en.wikipedia.org/wiki/Interest).
///
/// # See also
///
/// [`compound_amount`] returns a periodically compounded balance;
/// [`continuous_amount`] returns a continuously compounded balance.
///
/// # References
///
/// a definition. Method: docs/methods/interest.md#simple_interest.
pub fn simple_interest<T: Float>(principal: T, rate: T, time: T) -> Result<T, Error> {
    check_finite("principal", principal)?;
    check_finite("rate", rate)?;
    check_non_negative("time", time)?;
    value(principal * rate * time)
}

/// Tells you how much money you have after interest is added to the amount again and again.
///
/// Principal after compound interest: `principal * exp(m * years * ln_1p(annual_rate / m))`.
///
/// All float inputs must be finite, `years >= 0`, `m = periods_per_year >= 1`,
/// and `annual_rate / m > -1`.
/// Source: the standard textbook formula cited in `spec/compound_amount.yaml`
/// (locator missing; read none).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use for a balance with periodic compounding; use [`continuous_amount`] for
/// continuous compounding or [`simple_interest`] for interest without compounding.
/// `principal` is a finite signed currency amount; `annual_rate` is a finite nominal
/// annual decimal rate. `periods_per_year = m >= 1`, `annual_rate / m > -1`, and finite
/// `years >= 0` may be fractional. The result includes principal in the same currency.
/// Do not supply an effective annual rate as the nominal rate, or months as years.
///
/// # Errors
///
/// [`Error::InvalidInput`] if any float input is non-finite, `years < 0`,
/// `periods_per_year == 0`, or `annual_rate / periods_per_year <= -1`
/// (the rate error names `annual_rate`). [`Error::NoValue`] if the calculation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::compound_amount;
/// let amount = compound_amount(100.0_f64, 0.1, 1, 2.0).unwrap();
/// assert!((amount - 121.0).abs() <= 16.0 * f64::EPSILON * 121.0);
/// ```
///
/// # How it fits
///
/// [`continuous_amount`] is the limit when `m` grows without bound. [`effective_rate`] tells you
/// the yearly rate that gives the same result in one step. For the method, see [compound
/// interest](https://en.wikipedia.org/wiki/Compound_interest).
///
/// # See also
///
/// [`continuous_amount`] compounds continuously; [`simple_interest`] returns interest alone;
/// [`effective_rate`] converts the nominal annual rate to an effective annual rate.
///
/// # References
///
/// derived in this repository. Method: docs/methods/interest.md#compound_amount.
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

/// Tells you how much money you have when interest is added at every moment.
///
/// Principal after continuous interest: `principal * exp(annual_rate * years)`.
///
/// All inputs must be finite and `years >= 0`. Any finite annual rate is allowed.
/// Source: the standard textbook formula cited in `spec/continuous_amount.yaml`
/// (locator missing; read none).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use for a balance under continuous compounding; use [`compound_amount`] for
/// periodic compounding. `principal` is a finite signed currency amount, `annual_rate`
/// is any finite continuous annual decimal rate, and finite `years >= 0` is elapsed time.
/// The result includes principal in the same currency. A nominal or effective annual
/// rate is not a continuous rate; do not pass months as years.
///
/// # Errors
///
/// [`Error::InvalidInput`] if any input is non-finite or `years < 0`.
/// [`Error::NoValue`] if the calculation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::continuous_amount;
/// assert_eq!(continuous_amount(100.0_f64, 0.0, 2.0), Ok(100.0));
/// ```
///
/// # How it fits
///
/// [`compound_amount`] adds interest a fixed number of times a year. [`simple_interest`] never
/// adds interest to the amount. For the method, see [continuous
/// compounding](https://en.wikipedia.org/wiki/Compound_interest#Continuous_compounding).
///
/// # See also
///
/// [`compound_amount`] compounds periodically; [`simple_interest`] returns interest alone.
///
/// # References
///
/// derived in this repository. Method: docs/methods/interest.md#continuous_amount.
pub fn continuous_amount<T: Float>(principal: T, annual_rate: T, years: T) -> Result<T, Error> {
    check_finite("principal", principal)?;
    check_finite("annual_rate", annual_rate)?;
    check_non_negative("years", years)?;
    value(principal * (annual_rate * years).exp())
}

/// Tells you the real yearly rate that you get when interest is added several times a year.
///
/// Effective annual rate: `exp_m1(m * ln_1p(nominal_rate / m))`.
///
/// The nominal rate must be finite, `m = periods_per_year >= 1`, and `nominal_rate / m > -1`.
/// Source: the standard textbook formula cited in `spec/effective_rate.yaml`
/// (locator missing; read none).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use to compare nominal annual rates with different compounding frequencies;
/// use [`nominal_rate`] for the reverse conversion. `nominal_rate` is a finite annual
/// decimal rate and `periods_per_year = m >= 1`, with `nominal_rate / m > -1`.
/// The result is an effective annual decimal rate. Supply the annual nominal rate,
/// not the per-period rate, and do not pass a percentage as a decimal.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `nominal_rate` is non-finite, `periods_per_year == 0`,
/// or `nominal_rate / periods_per_year <= -1`.
/// [`Error::NoValue`] if the calculation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::effective_rate;
/// let rate = effective_rate(0.1_f64, 2).unwrap();
/// assert!((rate - 0.1025).abs() <= 16.0 * f64::EPSILON * 0.1025);
/// ```
///
/// # How it fits
///
/// [`nominal_rate`] goes the other way. [`compound_amount`] gives the amount, not the rate. For
/// the method, see [effective annual
/// rate](https://en.wikipedia.org/wiki/Effective_interest_rate).
///
/// # See also
///
/// [`nominal_rate`] reverses this conversion; [`compound_amount`] uses a nominal annual rate.
///
/// # References
///
/// derived in this repository. Method: docs/methods/interest.md#effective_rate.
pub fn effective_rate<T: Float>(nominal_rate: T, periods_per_year: u32) -> Result<T, Error> {
    check_finite("nominal_rate", nominal_rate)?;
    check_count("periods_per_year", periods_per_year, 1, u32::MAX)?;
    let m = T::from_u32(periods_per_year);
    check_rate("nominal_rate", nominal_rate / m)?;
    value((m * (nominal_rate / m).ln_1p()).exp_m1())
}

/// Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of
/// `effective_rate`.
///
/// Nominal annual rate: `m * exp_m1(ln_1p(effective_rate) / m)`.
///
/// The effective rate must be finite and greater than -1, and `periods_per_year >= 1`.
/// Source: the standard textbook formula cited in `spec/nominal_rate.yaml`
/// (locator missing; read none).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use to recover a nominal annual rate for a chosen compounding frequency;
/// use [`effective_rate`] for the reverse conversion. `effective_rate` is a finite
/// annual decimal rate greater than -1; `periods_per_year >= 1` counts compounding
/// periods per year. The result is an annual nominal decimal rate, not a per-period rate.
/// Do not pass a percentage as a decimal or confuse the result with its effective input.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `effective_rate` is non-finite or at most -1,
/// or `periods_per_year == 0`. [`Error::NoValue`] if the calculation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::nominal_rate;
/// let rate = nominal_rate(0.1025_f64, 2).unwrap();
/// assert!((rate - 0.1).abs() <= 16.0 * f64::EPSILON * 0.1);
/// ```
///
/// # How it fits
///
/// [`effective_rate`] is the reverse. Use both to compare two offers that add interest at
/// different times. For the method, see [nominal
/// rate](https://en.wikipedia.org/wiki/Nominal_interest_rate).
///
/// # See also
///
/// [`effective_rate`] reverses this conversion; [`compound_amount`] uses the resulting nominal rate.
///
/// # References
///
/// derived in this repository. Method: docs/methods/interest.md#nominal_rate.
pub fn nominal_rate<T: Float>(effective_rate: T, periods_per_year: u32) -> Result<T, Error> {
    check_rate("effective_rate", effective_rate)?;
    check_count("periods_per_year", periods_per_year, 1, u32::MAX)?;
    let m = T::from_u32(periods_per_year);
    value(m * (effective_rate.ln_1p() / m).exp_m1())
}

/// Tells you how long it takes for money to double, triple or grow by any other factor.
///
/// Periods to reach a multiple: `ln(multiple) / ln_1p(rate)`.
///
/// The rate must be finite and greater than -1; the multiple must be finite and positive.
/// The result can be negative. A multiple of 2 gives the doubling time.
/// Source: the standard textbook formula cited in `spec/time_to_multiple.yaml`
/// (locator missing; read none).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use to find the time for a compounded balance to reach a target factor; use
/// [`compound_amount`] when time is known and the balance is wanted. `rate` is a finite
/// decimal per period greater than -1; `multiple` is a finite positive target-to-start
/// ratio. The result counts those periods; a multiple of 2 gives doubling time.
/// A zero rate has no value here, even for multiple 1. A result can be negative:
/// check the sign before treating it as a future waiting time.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `rate` is non-finite or at most -1,
/// or `multiple` is non-finite or not positive. [`Error::NoValue`] if `rate == 0`
/// or the calculation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::time_to_multiple;
/// assert_eq!(time_to_multiple(1.0_f64, 2.0), Ok(1.0));
/// ```
///
/// # How it fits
///
/// [`compound_amount`] checks the answer: grow the money for the time that this function gives.
/// [`nper`](crate::nper) answers a similar question for loans. For the method, see
/// [logarithm](https://en.wikipedia.org/wiki/Logarithm).
///
/// # See also
///
/// [`compound_amount`] returns a balance for a known time;
/// [`effective_rate`] converts a nominal annual rate to an annual growth rate.
///
/// # References
///
/// derived in this repository. Method: docs/methods/interest.md#time_to_multiple.
pub fn time_to_multiple<T: Float>(rate: T, multiple: T) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_positive("multiple", multiple)?;
    value(multiple.ln() / rate.ln_1p())
}
