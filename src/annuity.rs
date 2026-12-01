//! Ordinary and due annuities, growing annuities, perpetuities and sinking funds.
//!
//! Results have the sign of the payment or target amount. All transcendental operations
//! use `Float` (libm), with `ln_1p` and `exp_m1` to preserve accuracy near zero rates.
//! Sources: the standard textbook formulas recorded in `spec/annuity_pv.yaml`,
//! `spec/annuity_fv.yaml`, `spec/growing_annuity_pv.yaml`, `spec/perpetuity.yaml`,
//! `spec/growing_perpetuity.yaml` and `spec/sinking_fund_payment.yaml`.
//! No textbook was read; each citation has `read: none` and locator `missing`.

use crate::Float;
use crate::input::{
    Error, When, check_finite, check_non_negative, check_positive, check_rate, value,
};

/// Present value: `payment * (1 + rate*w) * (1 - (1+rate)^-nper) / rate`.
/// At zero rate the value is `payment * nper`; `w` is 1 for Begin, 0 for End.
/// Source: `spec/annuity_pv.yaml`, textbook formula (not read; locator missing).
///
/// # Errors
/// `InvalidInput` for nonfinite inputs, `rate <= -1`, or `nper < 0`;
/// `NoValue` for a nonfinite result.
///
/// ```
/// use ricemath_finite_math::{annuity::annuity_pv, When};
/// assert_eq!(annuity_pv(0.0_f64, 10.0, 5.0, When::End), Ok(50.0));
/// ```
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

/// Future value: `payment * (1 + rate*w) * ((1+rate)^nper - 1) / rate`.
/// At zero rate the value is `payment * nper`; `w` is 1 for Begin, 0 for End.
/// Source: `spec/annuity_fv.yaml`, textbook formula (not read; locator missing).
///
/// # Errors
/// `InvalidInput` for nonfinite inputs, `rate <= -1`, or `nper < 0`;
/// `NoValue` for a nonfinite result, including overflow.
///
/// ```
/// use ricemath_finite_math::{annuity::annuity_fv, When};
/// assert_eq!(annuity_fv(0.0_f32, 10.0, 5.0, When::Begin), Ok(50.0));
/// ```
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

/// Present value: `payment * (1 - ((1+growth)/(1+rate))^nper) / (rate-growth)`.
/// The first payment is at period 1. At equal rates this is
/// `payment * nper / (1+rate)`.
/// Source: `spec/growing_annuity_pv.yaml`, textbook formula (not read; locator missing).
///
/// # Errors
/// `InvalidInput` for nonfinite inputs, either rate at or below -1, or `nper < 0`;
/// `NoValue` for a nonfinite result.
///
/// ```
/// use ricemath_finite_math::annuity::growing_annuity_pv;
/// assert_eq!(growing_annuity_pv(0.0_f64, 0.0, 10.0, 5.0), Ok(50.0));
/// ```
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

/// Present value of perpetual payments: `payment * (1 + rate*w) / rate`.
/// `w` is 1 for Begin, 0 for End.
/// Source: `spec/perpetuity.yaml`, textbook formula (not read; locator missing).
///
/// # Errors
/// `InvalidInput` for nonfinite inputs or `rate <= -1`;
/// `NoValue` for `rate <= 0` or a nonfinite result.
///
/// ```
/// use ricemath_finite_math::{annuity::perpetuity, When};
/// assert_eq!(perpetuity(0.5_f64, 10.0, When::End), Ok(20.0));
/// ```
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

/// Present value of payments growing forever: `payment / (rate-growth)`.
/// The first payment is at the end of period 1.
/// Source: `spec/growing_perpetuity.yaml`, textbook formula (not read; locator missing).
///
/// # Errors
/// `InvalidInput` for nonfinite inputs or either rate at or below -1;
/// `NoValue` for `rate <= growth` or a nonfinite result.
///
/// ```
/// use ricemath_finite_math::annuity::growing_perpetuity;
/// assert_eq!(growing_perpetuity(0.5_f64, 0.25, 10.0), Ok(40.0));
/// ```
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

/// Payment needed to accumulate `future_value`:
/// `future_value * rate / ((1 + rate*w) * ((1+rate)^nper - 1))`.
/// At zero rate this is `future_value / nper`; `w` is 1 for Begin, 0 for End.
/// Source: `spec/sinking_fund_payment.yaml`, textbook formula (not read; locator missing).
///
/// # Errors
/// `InvalidInput` for nonfinite inputs, `rate <= -1`, or `nper <= 0`;
/// `NoValue` for a nonfinite result.
///
/// ```
/// use ricemath_finite_math::{annuity::sinking_fund_payment, When};
/// assert_eq!(sinking_fund_payment(0.0_f64, 10.0, 50.0, When::End), Ok(5.0));
/// ```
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
    if x > T::ZERO {
        value(future_value * (-x).exp() * rate / (c * -(-x).exp_m1()))
    } else {
        value(future_value * rate / (c * x.exp_m1()))
    }
}
