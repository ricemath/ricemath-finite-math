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

pub use crate::finance_u::{fv_propagate, fv_u, pmt_propagate, pmt_u, pv_propagate, pv_u};
use crate::float::Float;
use crate::input::{
    Error, When, check_finite, check_non_negative, check_positive, check_rate, value,
};

/// Tells you how much money you will have at the end, when you save a fixed amount each period.
/// It also works for a loan that you pay back.
///
/// The future value after `nper` periods.
///
/// `fv = -(pv * (1 + rate)^nper + pmt * (1 + rate * w) * ((1 + rate)^nper - 1) / rate)`, and
/// `fv = -(pv + pmt * nper)` for `rate = 0`.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this for a terminal balance; use [`pv`] for today's value or [`pmt`]
/// for the recurring payment needed to reach a target.
/// All float inputs must be finite: `rate > -1` is a decimal rate per payment period,
/// `nper >= 0` counts periods, `pmt` is the amount per period and `pv` is today's amount.
/// Amounts share one currency; received cash is positive and paid cash negative.
/// `when` selects beginning or end payments. Match rate units to payment periods.
/// Zero rate is supported; zero periods returns `-pv`, not `pv`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `rate` is not finite or `rate <= -1` (name `"rate"`); `nper` is
///   not finite or `nper < 0` (`"nper"`); `pmt` or `pv` is not finite.
/// - [`Error::NoValue`]: the result is not finite in the type (an overflow).
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::{When, fv};
/// let amount = fv(0.0_f64, 12.0, -100.0, 0.0, When::End).unwrap();
/// assert_eq!(amount, 1200.0);
/// ```
///
/// # How it fits
///
/// Call [`pv`] to go the other way, from the future to today. Call [`pmt`] to find the payment
/// that reaches a given `fv`. For payments that all have the same sign,
/// [`annuity_fv`](crate::annuity_fv) is the same idea. For the method, see [future
/// value](https://en.wikipedia.org/wiki/Future_value).
///
/// # See also
///
/// [`pv`] solves for present value; [`pmt`] solves for payment;
/// [`crate::annuity_fv`] uses the positive-amount annuity convention.
///
/// # References
///
/// Method: `docs/methods/tvm.md#fv`.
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

/// Tells you what a series of future payments is worth today. Use it to ask how much you can
/// borrow for a given payment.
///
/// The present value of `nper` payments `pmt` and a future value `fv`.
///
/// `pv = -(fv + pmt * (1 + rate * w) * ((1 + rate)^nper - 1) / rate) / (1 + rate)^nper`, and
/// `pv = -(fv + pmt * nper)` for `rate = 0`.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this for today's value of future cash flows; use [`fv`] for a terminal
/// balance or [`pmt`] for the recurring payment.
/// All float inputs must be finite: `rate > -1` is a decimal rate per payment period,
/// `nper >= 0` counts periods, `pmt` is the amount per period and `fv` the terminal amount.
/// Amounts share one currency; received cash is positive and paid cash negative.
/// `when` selects beginning or end payments. Match rate units to payment periods.
/// Zero rate is supported; zero periods returns `-fv`, not `fv`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `rate` is not finite or `rate <= -1` (name `"rate"`); `nper` is
///   not finite or `nper < 0` (`"nper"`); `pmt` or `fv` is not finite.
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::{When, pv};
/// let loan = pv(0.0_f64, 12.0, -100.0, 0.0, When::End).unwrap();
/// assert_eq!(loan, 1200.0);
/// ```
///
/// # How it fits
///
/// Call [`fv`] for the amount at the end. Call [`pmt`] to turn a loan amount into a payment.
/// [`annuity_pv`](crate::annuity_pv) is the same idea with positive amounts. For the method, see
/// [present value](https://en.wikipedia.org/wiki/Present_value).
///
/// # See also
///
/// [`fv`] solves for future value; [`pmt`] solves for payment;
/// [`crate::annuity_pv`] uses the positive-amount annuity convention.
///
/// # References
///
/// Method: `docs/methods/tvm.md#pv`.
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

/// Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
///
/// The level payment that takes a present value `pv` to a future value `fv` in `nper` periods.
///
/// `pmt = -(fv + pv * (1 + rate)^nper) * rate / ((1 + rate * w) * ((1 + rate)^nper - 1))`, and
/// `pmt = -(fv + pv) / nper` for `rate = 0`.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this for a fixed periodic payment; use [`crate::ipmt`] or [`crate::ppmt`]
/// for its interest or principal portion, or [`fv`] to solve for the terminal amount.
/// All float inputs must be finite: `rate > -1` is a decimal rate per payment period,
/// `nper > 0` counts periods, and `pv`, `fv` are present and terminal amounts.
/// Amounts share one currency; received cash is positive and paid cash negative.
/// `when` selects beginning or end payments. Match rate units to payment periods.
/// Zero rate is supported, but zero periods is invalid; a positive loan has negative repayments.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `rate` is not finite or `rate <= -1` (name `"rate"`); `nper` is
///   not finite or `nper <= 0` (`"nper"`); `pv` or `fv` is not finite.
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::{When, pmt};
/// let payment = pmt(0.0_f64, 12.0, 1200.0, 0.0, When::End).unwrap();
/// assert_eq!(payment, -100.0);
/// ```
///
/// # How it fits
///
/// Use [`ipmt`](crate::ipmt) and [`ppmt`](crate::ppmt) to split the payment into interest and
/// principal. Use [`nper`](crate::nper) to find how long a payment takes to pay off the loan.
/// [`sinking_fund_payment`](crate::sinking_fund_payment) is the same question for a target with
/// positive amounts. For the method, see [time value of
/// money](https://en.wikipedia.org/wiki/Time_value_of_money).
///
/// # See also
///
/// [`pv`] solves for present value; [`fv`] solves for future value;
/// [`crate::ipmt`] and [`crate::ppmt`] split a payment into its components.
///
/// # References
///
/// Method: `docs/methods/tvm.md#pmt`.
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
    if x == T::ZERO {
        // The exponent underflowed: rate / expm1(x) tends to 1 / nper.
        value(-(fv + pv) / (c * nper))
    } else if x > T::ZERO {
        value(-(fv * (-x).exp() + pv) * rate / (c * -(-x).exp_m1()))
    } else {
        value(-(fv + pv * x.exp()) * rate / (c * x.exp_m1()))
    }
}

#[rustfmt::skip]
#[path = "generated/tvm.rs"]
mod forms;
pub use forms::*;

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
