//! Future value, present value and payment: the time value of money with the sign rule and
//! the `when` rule of numpy-financial.
//!
//! Written in the seed of the crate (design point M5 of `PLAN.md`). The three functions solve
//! the one equation
//!
//! ```text
//! fv + pv * (1 + rate)^nper + pmt * (1 + rate * w) / rate * ((1 + rate)^nper - 1) = 0
//! fv + pv + pmt * nper = 0                                    (rate = 0)
//! ```
//!
//! with `w = 0` for [`When::End`] and `w = 1` for [`When::Begin`]. Sign rule: cash received is
//! positive and cash paid out is negative (a loan to a borrower: `pv > 0`, `pmt < 0`).
//!
//! Stable forms: `(1 + rate)^nper = exp(x)` and `((1 + rate)^nper - 1) / rate =
//! exp_m1(x) / rate` with `x = nper * ln_1p(rate)`, so a rate near 0 has no cancellation. When
//! `x > 0`, `pv` and `pmt` divide by `exp(x)` in the form `exp(-x)`, so a large `x` does not
//! overflow an intermediate value.
//!
//! Source: numpy-financial (BSD-3-Clause), `numpy_financial/_financial.py`, functions `fv`,
//! `pv` and `pmt` (the equation, the sign rule and the `when` rule); the code here is written
//! from the equation, not translated.

use crate::float::Float;
use crate::input::{
    Error, When, check_finite, check_non_negative, check_positive, check_rate, value,
};

/// The future value after `nper` periods.
///
/// `fv = -(pv * (1 + rate)^nper + pmt * (1 + rate * w) * ((1 + rate)^nper - 1) / rate)`, and
/// `fv = -(pv + pmt * nper)` for `rate = 0`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `rate` is not finite or `rate <= -1` (name `"rate"`); `nper` is
///   not finite or `nper < 0` (`"nper"`); `pmt` or `pv` is not finite.
/// - [`Error::NoValue`]: the result is not finite in the type (an overflow).
///
/// # Example
///
/// The numpy-financial example: save 100 now and 100 each month for 10 years at 5 % a year,
/// compounded monthly.
///
/// ```
/// use ricemath_finite_math::{When, tvm::fv};
/// let v = fv(0.05_f64 / 12.0, 120.0, -100.0, -100.0, When::End).unwrap();
/// assert!((v - 15692.92889433575).abs() < 1e-9);
/// ```
pub fn fv<T: Float>(rate: T, nper: T, pmt: T, pv: T, when: When) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_non_negative("nper", nper)?;
    check_finite("pmt", pmt)?;
    check_finite("pv", pv)?;
    if rate == T::ZERO {
        return value(-(pv + pmt * nper));
    }
    let c = T::ONE + rate * when.factor::<T>();
    let x = nper * rate.ln_1p();
    value(-(pv * x.exp() + pmt * c * (x.exp_m1() / rate)))
}

/// The present value of `nper` payments `pmt` and a future value `fv`.
///
/// `pv = -(fv + pmt * (1 + rate * w) * ((1 + rate)^nper - 1) / rate) / (1 + rate)^nper`, and
/// `pv = -(fv + pmt * nper)` for `rate = 0`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `rate` is not finite or `rate <= -1` (name `"rate"`); `nper` is
///   not finite or `nper < 0` (`"nper"`); `pmt` or `fv` is not finite.
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Example
///
/// ```
/// use ricemath_finite_math::{When, tvm::pv};
/// let v = pv(0.05_f64 / 12.0, 120.0, -100.0, 15692.93, When::End).unwrap();
/// assert!((v + 100.00067131625819).abs() < 1e-9);
/// ```
pub fn pv<T: Float>(rate: T, nper: T, pmt: T, fv: T, when: When) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_non_negative("nper", nper)?;
    check_finite("pmt", pmt)?;
    check_finite("fv", fv)?;
    if rate == T::ZERO {
        return value(-(fv + pmt * nper));
    }
    let c = T::ONE + rate * when.factor::<T>();
    let x = nper * rate.ln_1p();
    if x > T::ZERO {
        value(-(fv * (-x).exp()) + pmt * c * ((-x).exp_m1() / rate))
    } else {
        value(-(fv + pmt * c * (x.exp_m1() / rate)) / x.exp())
    }
}

/// The level payment that takes a present value `pv` to a future value `fv` in `nper` periods.
///
/// `pmt = -(fv + pv * (1 + rate)^nper) * rate / ((1 + rate * w) * ((1 + rate)^nper - 1))`, and
/// `pmt = -(fv + pv) / nper` for `rate = 0`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `rate` is not finite or `rate <= -1` (name `"rate"`); `nper` is
///   not finite or `nper <= 0` (`"nper"`); `pv` or `fv` is not finite.
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Example
///
/// The numpy-financial example: the monthly payment of a loan of 200 000 over 15 years at
/// 7.5 % a year.
///
/// ```
/// use ricemath_finite_math::{When, tvm::pmt};
/// let p = pmt(0.075_f64 / 12.0, 180.0, 200_000.0, 0.0, When::End).unwrap();
/// assert!((p + 1854.0247200054619).abs() < 1e-9);
/// ```
pub fn pmt<T: Float>(rate: T, nper: T, pv: T, fv: T, when: When) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_positive("nper", nper)?;
    check_finite("pv", pv)?;
    check_finite("fv", fv)?;
    if rate == T::ZERO {
        return value(-(fv + pv) / nper);
    }
    let c = T::ONE + rate * when.factor::<T>();
    let x = nper * rate.ln_1p();
    if x > T::ZERO {
        value(-(fv * (-x).exp() + pv) * rate / (c * -(-x).exp_m1()))
    } else {
        value(-(fv + pv * x.exp()) * rate / (c * x.exp_m1()))
    }
}

#[cfg(test)]
mod tests {
    use super::{fv, pmt, pv};
    use crate::input::{Error, When};

    #[test]
    fn zero_rate_and_errors() {
        assert_eq!(fv(0.0_f64, 10.0, -8.0, 100.0, When::End), Ok(-20.0));
        assert_eq!(pmt(0.0_f64, 10.0, 100.0, -20.0, When::Begin), Ok(-8.0));
        assert_eq!(pv(0.0_f32, 4.0, 1.0, 1.0, When::End), Ok(-5.0));
        assert!(matches!(
            fv(-1.0_f64, 1.0, 1.0, 1.0, When::End),
            Err(Error::InvalidInput { name: "rate", .. })
        ));
        assert!(matches!(
            pmt(0.01_f64, 0.0, 1.0, 1.0, When::End),
            Err(Error::InvalidInput { name: "nper", .. })
        ));
        assert!(matches!(
            fv(1.0_f64, 2000.0, -1.0, -1.0, When::End),
            Err(Error::NoValue { .. })
        ));
    }
}
