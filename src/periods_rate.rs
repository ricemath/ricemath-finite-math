//! The number of periods and the rate per period of the time-value equation.
//!
//! Cash received is positive and cash paid out is negative. Payments occur at the end
//! or beginning of each period according to [`When`]. See `spec/nper.yaml` and
//! `spec/rate.yaml` for the equations, input rules and validation routes.

use crate::Float;
use crate::input::{Error, When, check_finite, check_positive, check_rate, value};

/// The number of periods required to reach `fv` from `pv` with payment `pmt`.
///
/// With `w = when.factor()`, the stable formula is
/// `ln_1p(-rate * (fv + pv) / (pmt * (1 + rate*w) + pv*rate)) / ln_1p(rate)`.
/// At zero rate it is `-(fv + pv) / pmt`.
///
/// Source: `spec/nper.yaml` cites numpy-financial (BSD-3-Clause), function `nper`
/// in `numpy_financial/_financial.py` (docstring and code), for the equation and
/// sign and payment timing conventions.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: any input is not finite, or `rate <= -1`.
/// - [`Error::NoValue`]: the denominator is zero, the logarithm argument is at
///   or below -1, or the result is not finite. At zero rate, `pmt` must be nonzero.
///
/// # Example
///
/// ```
/// use ricemath_finite_math::{When, periods_rate::nper};
/// let n = nper(0.0_f64, -100.0, 1200.0, 0.0, When::End).unwrap();
/// assert_eq!(n, 12.0);
/// ```
pub fn nper<T: Float>(rate: T, pmt: T, pv: T, fv: T, when: When) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_finite("pmt", pmt)?;
    check_finite("pv", pv)?;
    check_finite("fv", fv)?;
    if rate == T::ZERO {
        return value(-(fv + pv) / pmt);
    }
    let denominator = pmt * (T::ONE + rate * when.factor::<T>()) + pv * rate;
    if denominator == T::ZERO {
        return Err(Error::NoValue {
            reason: "the period formula has a zero denominator",
        });
    }
    let argument = -rate * (fv + pv) / denominator;
    if argument <= -T::ONE {
        return Err(Error::NoValue {
            reason: "the period formula has no real logarithm",
        });
    }
    value(argument.ln_1p() / rate.ln_1p())
}

/// The rate per period that takes `pv` to `fv` with `nper` payments of `pmt`.
///
/// Solves `fv + pv*g + pmt*(1 + r*w)*A = 0`, where `w = when.factor()`,
/// `g = exp(nper*ln_1p(r))` and `A = exp_m1(nper*ln_1p(r))/r` (`A = nper` at zero).
/// The shared solver searches a grid in `ln(1+r)` from -40 to 14 and returns the
/// root with the smallest absolute rate among the first sign changes on either side
/// of zero. Two roots in one grid cell may not be found.
///
/// Source: `spec/rate.yaml` cites numpy-financial (BSD-3-Clause), function `rate`
/// in `numpy_financial/_financial.py` (docstring and code), for the equation and
/// sign and payment timing conventions. The grid selection rule differs from its
/// Newton iteration starting at 0.1.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: any input is not finite, or `nper <= 0`.
/// - [`Error::NoSolution`]: the grid finds no root or sign change.
/// - [`Error::NoValue`]: the returned rate is not finite.
///
/// # Example
///
/// ```
/// use ricemath_finite_math::{When, periods_rate::rate};
/// let r = rate(12.0_f64, -100.0, 1200.0, 0.0, When::End).unwrap();
/// assert_eq!(r, 0.0);
/// ```
pub fn rate<T: Float>(nper: T, pmt: T, pv: T, fv: T, when: When) -> Result<T, Error> {
    check_positive("nper", nper)?;
    check_finite("pmt", pmt)?;
    check_finite("pv", pv)?;
    check_finite("fv", fv)?;
    let root = crate::solver::nearest_root(|r: T| {
        let x = nper * r.ln_1p();
        let annuity = if r == T::ZERO { nper } else { x.exp_m1() / r };
        fv + pv * x.exp() + pmt * (T::ONE + r * when.factor::<T>()) * annuity
    })
    .map_err(|_| Error::NoSolution {
        reason: "the equation has no sign change on the search grid",
    })?;
    value(root)
}
