//! Interest and principal portions of a periodic payment, using the numpy-financial
//! sign convention: money received is positive and money paid is negative.

pub use crate::finance_u::{ipmt_propagate, ipmt_u, ppmt_propagate, ppmt_u};
use crate::input::{check_count, check_finite, check_positive, check_rate, value};
use crate::{Error, Float, When, tvm};

fn check_inputs<T: Float>(rate: T, per: u32, nper: T, pv: T, fv: T) -> Result<(), Error> {
    check_rate("rate", rate)?;
    check_positive("nper", nper)?;
    check_finite("pv", pv)?;
    check_finite("fv", fv)?;
    check_count("per", per, 1, u32::MAX)?;
    // Compare in f64 so an f32 conversion cannot round an out-of-range period down.
    if f64::from(per) > nper.to_f64() {
        return Err(Error::InvalidInput {
            name: "per",
            reason: "must not exceed nper",
        });
    }
    Ok(())
}

/// Tells you how much of one payment is interest. Use it to see what a loan costs you in a given
/// month.
///
/// The interest portion of payment `per`.
///
/// With `payment = pmt(rate, nper, pv, fv, when)`, the interest is
/// `rate * fv(rate, per - 1, payment, pv, when)`. For [`When::Begin`],
/// the first payment has zero interest; later interest is divided by `1 + rate`.
/// At zero rate, interest is zero. The TVM functions use the stable `ln_1p`
/// and `exp_m1` forms.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this for one payment's interest; use [`ppmt`] for principal or
/// [`crate::pmt`] for the whole payment.
/// All float inputs must be finite: `rate > -1` is a decimal rate per payment period,
/// `nper > 0` counts periods, and integer `per` is in `1..=nper`, starting at one.
/// `pv` and `fv` are amounts in the same currency; received cash is positive,
/// paid cash negative. `when` selects beginning or end of each period.
/// Match the rate's period to payments. With [`When::Begin`], the first interest is zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if any float input is non-finite, `rate <= -1`,
/// `nper <= 0`, or `per` is outside `1..=nper`. Checks occur in the order
/// `rate`, `nper`, `pv`, `fv`, `per`. Returns [`Error::NoValue`] if a required
/// calculation has no finite value.
///
/// Source: the formula and sign/when conventions of numpy-financial (BSD-3-Clause),
/// `numpy_financial/_financial.py`, function `ipmt`, as cited in `spec/ipmt.yaml`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::{When, ipmt};
/// let interest = ipmt(0.01_f64, 1, 12.0, 1000.0, 0.0, When::Begin).unwrap();
/// assert_eq!(interest, 0.0);
/// ```
///
/// # How it fits
///
/// [`ppmt`] gives the other part of the payment. [`pmt`](crate::pmt) gives the whole payment, and
/// the two parts add up to it. [`schedule`](crate::schedule) lists all payments of a loan with
/// positive amounts.
///
/// # See also
///
/// [`ppmt`] gives the principal portion; [`crate::pmt`] gives the whole payment;
/// [`crate::schedule`] iterates loan payments with positive repayment amounts.
///
/// # References
///
/// NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function ipmt in numpy_financial/_financial.py (docstring and code) (formula; read directly); Wheeler, D. A., Rathke, E., Weir, R. (Eds.) (2009), Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12, as cited in the references of ipmt in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/payment_parts.md#ipmt.
pub fn ipmt<T: Float>(rate: T, per: u32, nper: T, pv: T, fv: T, when: When) -> Result<T, Error> {
    check_inputs(rate, per, nper, pv, fv)?;
    if rate == T::ZERO || (when == When::Begin && per == 1) {
        return value(T::ZERO);
    }
    let log_rate = rate.ln_1p();
    let x = nper * log_rate;
    let s = T::from_u32(per - 1) * log_rate;
    // Eliminate the payment before evaluating the balance. The ratios are
    // (g^n - g^(per-1))/(g^n - 1) and (g^(per-1) - 1)/(g^n - 1).
    // For positive rates, scale numerator and denominator by g^(-n).
    let (present, future) = if rate > T::ZERO {
        let denominator = -(-x).exp_m1();
        (
            -((T::from_u32(per - 1) - nper) * log_rate).exp_m1() / denominator,
            ((T::from_u32(per - 1) - nper) * log_rate).exp() * -(-s).exp_m1() / denominator,
        )
    } else {
        let denominator = x.exp_m1();
        (
            s.exp() * ((nper - T::from_u32(per - 1)) * log_rate).exp_m1() / denominator,
            s.exp_m1() / denominator,
        )
    };
    let interest = rate * (fv * future - pv * present);
    value(if when == When::Begin {
        interest / (T::ONE + rate)
    } else {
        interest
    })
}

/// Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the
/// loan.
///
/// The principal portion of payment `per`.
///
/// Computes `pmt(rate, nper, pv, fv, when) - ipmt(rate, per, nper, pv, fv, when)`.
/// At zero rate the whole payment is principal. Payment signs follow the
/// numpy-financial convention, so repayment of a positive loan is negative.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this for one payment's principal; use [`ipmt`] for interest or
/// [`crate::pmt`] for the whole payment.
/// All float inputs must be finite: `rate > -1` is a decimal rate per payment period,
/// `nper > 0` counts periods, and integer `per` is in `1..=nper`, starting at one.
/// `pv` and `fv` are amounts in the same currency; received cash is positive,
/// paid cash negative. `when` selects beginning or end of each period.
/// Match the rate's period to payments; at zero rate the entire payment is principal.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if any float input is non-finite, `rate <= -1`,
/// `nper <= 0`, or `per` is outside `1..=nper`. Checks occur in the order
/// `rate`, `nper`, `pv`, `fv`, `per`. Returns [`Error::NoValue`] if a required
/// calculation or the resulting principal has no finite value.
///
/// Source: numpy-financial (BSD-3-Clause), `numpy_financial/_financial.py`,
/// function `ppmt`, as cited in `spec/ppmt.yaml`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::{When, ppmt};
/// let principal = ppmt(0.0_f64, 1, 10.0, 1000.0, 0.0, When::End).unwrap();
/// assert_eq!(principal, -100.0);
/// ```
///
/// # How it fits
///
/// [`ipmt`] gives the interest part. [`pmt`](crate::pmt) gives the whole payment.
/// [`balance_after`](crate::balance_after) tells you the loan balance after any number of
/// payments.
///
/// # See also
///
/// [`ipmt`] gives the interest portion; [`crate::pmt`] gives the whole payment;
/// [`crate::balance_after`] gives a loan balance after payments.
///
/// # References
///
/// NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function ppmt in numpy_financial/_financial.py (docstring and code) (formula; read directly); Wheeler, D. A., Rathke, E., Weir, R. (Eds.) (2009), Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12, as cited in the references of ppmt in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/payment_parts.md#ppmt.
pub fn ppmt<T: Float>(rate: T, per: u32, nper: T, pv: T, fv: T, when: When) -> Result<T, Error> {
    check_inputs(rate, per, nper, pv, fv)?;
    if rate == T::ZERO || (when == When::Begin && per == 1) {
        return tvm::pmt(rate, nper, pv, fv, when);
    }
    // Algebraically, pmt - ipmt = -(pv + fv) * r * g^(per-1)
    // / ((1 + r*w) * (g^n - 1)). Avoid subtracting nearly equal payments.
    let log_rate = rate.ln_1p();
    let x = nper * log_rate;
    let factor = if rate > T::ZERO {
        rate * ((T::from_u32(per - 1) - nper) * log_rate).exp() / -(-x).exp_m1()
    } else if (T::ONE + rate) - T::ONE == rate {
        // If 1 + rate is exact, integer powers avoid the log/exp round trip
        // in the principal's geometric progression. Keep exp_m1 for the
        // denominator, including fractional nper and rates near zero.
        let mut base = T::ONE + rate;
        let mut exponent = per - 1;
        let mut growth = T::ONE;
        while exponent != 0 {
            if exponent & 1 != 0 {
                growth = growth * base;
            }
            exponent >>= 1;
            if exponent != 0 {
                base = base * base;
            }
        }
        // Divide the rate first so tiny amounts are not multiplied by a
        // tiny rate before its cancellation with the denominator.
        let initial = rate / x.exp_m1();
        let principal = (-pv * initial) * growth - (fv * initial) * growth;
        return value(if when == When::Begin {
            principal / (T::ONE + rate)
        } else {
            principal
        });
    } else {
        rate * (T::from_u32(per - 1) * log_rate).exp() / x.exp_m1()
    };
    let principal = -pv * factor - fv * factor;
    value(if when == When::Begin {
        principal / (T::ONE + rate)
    } else {
        principal
    })
}
