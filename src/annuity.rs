//! Ordinary and due annuities, growing annuities, perpetuities and sinking funds.
//!
//! Results have the sign of the payment or target amount. All transcendental operations
//! use `Float` (libm), with `ln_1p` and `exp_m1` to preserve accuracy near zero rates.
//! Sources: the standard textbook formulas recorded in `spec/annuity_pv.yaml`,
//! `spec/annuity_fv.yaml`, `spec/growing_annuity_pv.yaml`, `spec/perpetuity.yaml`,
//! `spec/growing_perpetuity.yaml` and `spec/sinking_fund_payment.yaml`.
//! No textbook was read; each citation has `read: none` and locator `missing`.

use crate::Float;
pub use crate::annuity_u::{
    annuity_fv_propagate, annuity_fv_u, annuity_pv_propagate, annuity_pv_u,
    growing_annuity_pv_propagate, growing_annuity_pv_u, growing_perpetuity_propagate,
    growing_perpetuity_u, perpetuity_propagate, perpetuity_u, sinking_fund_payment_propagate,
    sinking_fund_payment_u,
};
use crate::input::{
    Error, When, check_finite, check_non_negative, check_positive, check_rate, value,
};

/// Tells you what a series of equal payments is worth today.
///
/// Present value: `payment * (1 + rate*w) * (1 - (1+rate)^-nper) / rate`.
/// At zero rate the value is `payment * nper`; `w` is 1 for Begin, 0 for End.
/// Source: `spec/annuity_pv.yaml`, textbook formula (not read; locator missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this to value level payments today; use [`annuity_fv`] for their final
/// value or [`growing_annuity_pv`] when payments grow each period.
/// `rate > -1` is a finite decimal discount rate per payment period; finite
/// `nper >= 0` counts periods and finite `payment` is an amount per period.
/// Positive payments give positive values; negative payments are also accepted.
/// [`When::End`] means period-end payments; [`When::Begin`] means period-start.
/// Match rate and payment periods; unlike [`crate::pv`], no cash-flow sign reversal occurs.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs, `rate <= -1`, or `nper < 0`;
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{annuity_pv, When};
/// assert_eq!(annuity_pv(0.0_f64, 10.0, 5.0, When::End).unwrap(), 50.0);
/// ```
///
/// # How it fits
///
/// [`annuity_fv`] gives the value at the end. [`growing_annuity_pv`] is for payments that grow.
/// [`perpetuity`] is for payments that never stop. For the method, see
/// [annuity](https://en.wikipedia.org/wiki/Annuity).
///
/// # See also
/// [`annuity_fv`] values payments at the end; [`growing_annuity_pv`] allows payment growth.
///
/// # References
///
/// derived in this repository. Method: docs/methods/annuity.md#annuity_pv.
pub fn annuity_pv<T: Float>(rate: T, nper: T, payment: T, when: When) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_non_negative("nper", nper)?;
    check_finite("payment", payment)?;
    if rate == T::ZERO {
        return value(payment * nper);
    }
    let c = T::ONE + rate * when.factor::<T>();
    value(payment * c * (-(-nper * rate.ln_1p()).exp_m1() / rate))
}

/// Tells you how much a series of equal payments grows to by the end.
///
/// Future value: `payment * (1 + rate*w) * ((1+rate)^nper - 1) / rate`.
/// At zero rate the value is `payment * nper`; `w` is 1 for Begin, 0 for End.
/// Source: `spec/annuity_fv.yaml`, textbook formula (not read; locator missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this for the accumulated value of level payments; use [`annuity_pv`]
/// for today's value or [`sinking_fund_payment`] to find the required payment.
/// `rate > -1` is a finite decimal rate per payment period; finite `nper >= 0`
/// counts periods and finite `payment` is an amount per period.
/// Positive payments give positive values; negative payments are also accepted.
/// [`When::End`] means period-end payments; [`When::Begin`] means period-start.
/// Match rate and payment periods; large rates or terms can overflow.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs, `rate <= -1`, or `nper < 0`;
/// [`Error::NoValue`] for a nonfinite result, including overflow.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{annuity_fv, When};
/// assert_eq!(annuity_fv(0.0_f32, 10.0, 5.0, When::Begin).unwrap(), 50.0);
/// ```
///
/// # How it fits
///
/// [`annuity_pv`] discounts the same payments to today. [`sinking_fund_payment`] solves for the
/// payment. For the method, see [future value](https://en.wikipedia.org/wiki/Future_value).
///
/// # See also
/// [`annuity_pv`] discounts to today; [`sinking_fund_payment`] solves for the payment.
///
/// # References
///
/// derived in this repository. Method: docs/methods/annuity.md#annuity_fv.
pub fn annuity_fv<T: Float>(rate: T, nper: T, payment: T, when: When) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_non_negative("nper", nper)?;
    check_finite("payment", payment)?;
    if rate == T::ZERO {
        return value(payment * nper);
    }
    let c = T::ONE + rate * when.factor::<T>();
    value(payment * c * ((nper * rate.ln_1p()).exp_m1() / rate))
}

/// Tells you what a series of payments is worth today when each payment is larger than the one
/// before.
///
/// Present value: `payment * (1 - ((1+growth)/(1+rate))^nper) / (rate-growth)`.
/// The first payment is at period 1. At equal rates this is
/// `payment * nper / (1+rate)`.
/// Source: `spec/growing_annuity_pv.yaml`, textbook formula (not read; locator missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this for a finite stream of growing payments; use [`annuity_pv`] for
/// level payments or [`growing_perpetuity`] for payments continuing forever.
/// Finite decimal `rate, growth > -1` apply per payment period; finite `nper >= 0`
/// counts periods. Finite `payment` is the first period-end amount, not a value at time zero.
/// Amounts use the payment's sign. Growth and discount rates must use the same period.
/// Equal rates are supported; they do not cause division by zero.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs, either rate at or below -1, or `nper < 0`;
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_finite_math::growing_annuity_pv;
/// assert_eq!(growing_annuity_pv(0.0_f64, 0.0, 10.0, 5.0).unwrap(), 50.0);
/// ```
///
/// # How it fits
///
/// [`annuity_pv`] is the case without growth. [`growing_perpetuity`] is the case with no end. For
/// the method, see [growing
/// annuity](https://en.wikipedia.org/wiki/Time_value_of_money#Present_value_of_a_growing_annuity).
///
/// # See also
/// [`annuity_pv`] uses level payments; [`growing_perpetuity`] has no finite term.
///
/// # References
///
/// derived in this repository. Method: docs/methods/annuity.md#growing_annuity_pv.
pub fn growing_annuity_pv<T: Float>(rate: T, growth: T, nper: T, payment: T) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_rate("growth", growth)?;
    check_non_negative("nper", nper)?;
    check_finite("payment", payment)?;
    if rate == growth {
        return value(payment * nper / (T::ONE + rate));
    }
    let d = ((growth - rate) / (T::ONE + rate)).ln_1p();
    value(payment * -(nper * d).exp_m1() / (rate - growth))
}

/// Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts
/// for ever.
///
/// Present value of perpetual payments: `payment * (1 + rate*w) / rate`.
/// `w` is 1 for Begin, 0 for End.
/// Source: `spec/perpetuity.yaml`, textbook formula (not read; locator missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this for the present value of level payments continuing forever; use
/// [`annuity_pv`] for a finite term or [`growing_perpetuity`] for growing payments.
/// `rate` is a finite decimal discount rate per payment period, greater than -1;
/// a finite value requires `rate > 0`. Finite `payment` is an amount per period.
/// The result has the payment's sign. [`When::End`] starts payments at period 1;
/// [`When::Begin`] starts at time zero. Match rate and payment periods.
/// A zero rate has no finite perpetuity value, even for a zero payment.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs or `rate <= -1`;
/// [`Error::NoValue`] for `rate <= 0` or a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{perpetuity, When};
/// assert_eq!(perpetuity(0.5_f64, 10.0, When::End).unwrap(), 20.0);
/// ```
///
/// # How it fits
///
/// [`annuity_pv`] is the version with a finite term. [`growing_perpetuity`] lets the payment
/// grow. For the method, see [perpetuity](https://en.wikipedia.org/wiki/Perpetuity).
///
/// # See also
/// [`annuity_pv`] has a finite term; [`growing_perpetuity`] allows payment growth.
///
/// # References
///
/// derived in this repository. Method: docs/methods/annuity.md#perpetuity.
pub fn perpetuity<T: Float>(rate: T, payment: T, when: When) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_finite("payment", payment)?;
    if rate <= T::ZERO {
        return Err(Error::NoValue {
            reason: "perpetuity requires a positive rate",
        });
    }
    value(payment * (T::ONE + rate * when.factor::<T>()) / rate)
}

/// Tells you what a never-ending payment that grows each period is worth today.
///
/// Present value of payments growing forever: `payment / (rate-growth)`.
/// The first payment is at the end of period 1.
/// Source: `spec/growing_perpetuity.yaml`, textbook formula (not read; locator missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this for the present value of payments growing forever; use [`perpetuity`]
/// for level payments or [`growing_annuity_pv`] for a finite term.
/// Finite decimal `rate, growth > -1` apply per payment period; a finite value
/// requires `rate > growth`. Finite `payment` is the first period-end amount.
/// The result has the payment's sign. Do not grow the first payment before passing it;
/// match growth and discount periods, and avoid `rate <= growth`.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs or either rate at or below -1;
/// [`Error::NoValue`] for `rate <= growth` or a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_finite_math::growing_perpetuity;
/// assert_eq!(growing_perpetuity(0.5_f64, 0.25, 10.0).unwrap(), 40.0);
/// ```
///
/// # How it fits
///
/// [`perpetuity`] is the case with no growth. [`growing_annuity_pv`] is the case with a finite
/// end. For the method, see [growing
/// perpetuity](https://en.wikipedia.org/wiki/Time_value_of_money#Present_value_of_a_growing_perpetuity).
///
/// # See also
/// [`perpetuity`] uses level payments; [`growing_annuity_pv`] has a finite term.
///
/// # References
///
/// derived in this repository. Method: docs/methods/annuity.md#growing_perpetuity.
pub fn growing_perpetuity<T: Float>(rate: T, growth: T, payment: T) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_rate("growth", growth)?;
    check_finite("payment", payment)?;
    if rate <= growth {
        return Err(Error::NoValue {
            reason: "rate must exceed growth for a growing perpetuity",
        });
    }
    value(payment / (rate - growth))
}

/// Tells you how much to save in each period to reach a target amount.
///
/// Payment needed to accumulate `future_value`:
/// `future_value * rate / ((1 + rate*w) * ((1+rate)^nper - 1))`.
/// At zero rate this is `future_value / nper`; `w` is 1 for Begin, 0 for End.
/// Source: `spec/sinking_fund_payment.yaml`, textbook formula (not read; locator missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this to find a level deposit for a savings target; use [`annuity_fv`]
/// to compute the target reached by a known payment.
/// `rate > -1` is a finite decimal rate per deposit period; finite `nper > 0`
/// counts periods and finite `future_value` is the target currency amount.
/// The payment has the target's sign. [`When::End`] deposits at period end;
/// [`When::Begin`] deposits at period start. Match rate and deposit periods.
/// Zero rate is supported, but a zero term is not.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs, `rate <= -1`, or `nper <= 0`;
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{sinking_fund_payment, When};
/// assert_eq!(sinking_fund_payment(0.0_f64, 10.0, 50.0, When::End).unwrap(), 5.0);
/// ```
///
/// # How it fits
///
/// [`annuity_fv`] is the reverse: it gives the target for a given payment. [`pmt`](crate::pmt) is
/// the same question with the sign rule. For the method, see [sinking
/// fund](https://en.wikipedia.org/wiki/Sinking_fund).
///
/// # See also
/// [`annuity_fv`] computes the target from a payment; [`crate::pmt`] uses cash-flow signs.
///
/// # References
///
/// derived in this repository. Method: docs/methods/annuity.md#sinking_fund_payment.
pub fn sinking_fund_payment<T: Float>(
    rate: T,
    nper: T,
    future_value: T,
    when: When,
) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_positive("nper", nper)?;
    check_finite("future_value", future_value)?;
    if rate == T::ZERO {
        return value(future_value / nper);
    }
    let c = T::ONE + rate * when.factor::<T>();
    let x = nper * rate.ln_1p();
    if x == T::ZERO {
        // The exponent underflowed: rate / expm1(x) tends to 1 / nper.
        value(future_value / (c * nper))
    } else if x > T::ZERO {
        value(future_value * (-x).exp() * rate / (c * -(-x).exp_m1()))
    } else {
        value(future_value * rate / (c * x.exp_m1()))
    }
}
