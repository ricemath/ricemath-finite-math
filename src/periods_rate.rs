//! The number of periods and the rate per period of the time-value equation.
//!
//! Cash received is positive and cash paid out is negative. Payments occur at the end
//! or beginning of each period according to [`When`]. See `spec/nper.yaml` and
//! `spec/rate.yaml` for the equations, input rules and validation routes.

use crate::Float;
pub use crate::finance_u::{nper_propagate, nper_u, rate_propagate, rate_u};
use crate::input::{Error, When, check_finite, check_positive, check_rate, value};

/// Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a
/// given payment.
///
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
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this to solve for a period count; use [`rate`] to solve for the rate instead.
/// All float inputs must be finite. `rate > -1` is a decimal rate per payment period;
/// `pmt` is the amount each period and `pv`, `fv` are amounts in the same currency.
/// Received cash is positive and paid cash negative; `when` selects payment timing.
/// The result is a period count and can be fractional; it is not rounded to payments.
/// Match the rate's period to payments. Zero rate requires a nonzero payment.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: any input is not finite, or `rate <= -1`.
/// - [`Error::NoValue`]: the denominator is zero, the logarithm argument is at
///   or below -1, or the result is not finite. At zero rate, `pmt` must be nonzero.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::{When, nper};
/// let n = nper(0.0_f64, -100.0, 1200.0, 0.0, When::End).unwrap();
/// assert_eq!(n, 12.0);
/// ```
///
/// # How it fits
///
/// Use [`rate`] to solve for the rate instead. Use [`pmt`](crate::pmt) when you know the number
/// of periods and want the payment. For the method, see
/// [logarithm](https://en.wikipedia.org/wiki/Logarithm).
///
/// # See also
///
/// [`rate`] solves for the rate; [`crate::pmt`] solves for the payment;
/// [`crate::fv`] computes the terminal amount.
///
/// # References
///
/// NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function nper in numpy_financial/_financial.py (docstring and code) (formula; read directly); Wheeler, D. A., Rathke, E., Weir, R. (Eds.) (2009), Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12, as cited in the references of nper in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/periods_rate.md#nper.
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

/// Tells you the interest rate that a loan or a savings plan has, when you know the payments and
/// the amounts.
///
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
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this to solve for a decimal rate per payment period; use [`nper`] to
/// solve for the period count instead, or [`crate::irr`] for unequal cash flows.
/// All float inputs must be finite: `nper > 0` counts periods; `pmt` is the amount
/// per period and `pv`, `fv` are amounts in the same currency.
/// Received cash is positive and paid cash negative; `when` selects payment timing.
/// The result is greater than -1 and is not an annual rate unless payments are annual.
/// A grid search can miss roots; cash flows all of one sign can have no solution.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: any input is not finite, or `nper <= 0`.
/// - [`Error::NoSolution`]: the grid finds no root or sign change.
/// - [`Error::NoValue`]: the returned rate is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::{When, rate};
/// let r = rate(12.0_f64, -100.0, 1200.0, 0.0, When::End).unwrap();
/// assert_eq!(r, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`nper`] to solve for the number of periods instead. For payments that are not equal, use
/// [`irr`](crate::irr). For the method, see [root-finding
/// algorithm](https://en.wikipedia.org/wiki/Root-finding_algorithm).
///
/// # See also
///
/// [`nper`] solves for the period count; [`crate::pmt`] computes the payment;
/// [`crate::irr`] accepts a slice of unequal cash flows.
///
/// # References
///
/// NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function rate in numpy_financial/_financial.py (docstring and code) (formula; read directly); Wheeler, D. A., Rathke, E., Weir, R. (Eds.) (2009), Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12, as cited in the references of rate in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/periods_rate.md#rate.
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
