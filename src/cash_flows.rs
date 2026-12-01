#![expect(
    clippy::cast_precision_loss,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Net present value and rates of return for cash flows whose first value is at time zero.
//!
//! Formulas and sign convention: numpy-financial (BSD-3-Clause), functions `npv`, `irr`,
//! and `mirr` in `numpy_financial/_financial.py`, via the citations in `spec/npv.yaml`,
//! `spec/irr.yaml`, and `spec/mirr.yaml`. The implementation is written from those formulas.

use crate::Float;
use crate::input::{Error, check_rate, check_values, value};

/// Net present value: `sum values[t] * exp(-t * ln_1p(rate))`.
///
/// The first cash flow is at time zero. Negative values represent payments and positive
/// values receipts. See `spec/npv.yaml` for the numpy-financial formula citation.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `rate` is not finite or is at most -1, or `values` is empty
/// or contains a non-finite value. [`Error::NoValue`] if the calculation is not finite.
///
/// # Example
///
/// ```
/// use ricemath_finite_math::cash_flows::npv;
/// assert_eq!(npv(0.0_f64, &[-200.0, 80.0, 140.0]).unwrap(), 20.0);
/// ```
pub fn npv<T: Float>(rate: T, values: &[T]) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_values("values", values, 1)?;
    let log_rate = rate.ln_1p();
    let mut sum = T::ZERO;
    let mut correction = T::ZERO;
    for (t, &v) in values.iter().enumerate() {
        if v == T::ZERO {
            continue;
        }
        let term = v * (-T::from_f64(t as f64) * log_rate).exp();
        // Compensate rounding when cash flows of different magnitudes cancel.
        let next = sum + term;
        correction = correction
            + if sum.abs() >= term.abs() {
                (sum - next) + term
            } else {
                (term - next) + sum
            };
        sum = next;
    }
    value(sum + correction)
}

/// Internal rate of return: a root `r > -1` of [`npv`] for `values`.
///
/// Returns the root with the smallest `|r|` among the sign changes found on the shared
/// solver's grid in `ln(1 + r)` (from -40 to 14). The solver refines the first sign change
/// on each side of zero; two roots within one grid cell can be missed.
/// Unlike numpy-financial, this does not first filter roots by the sign of the larger
/// cash-flow total, and returns an error rather than `NaN`. See `spec/irr.yaml` for citations.
///
/// # Errors
///
/// [`Error::InvalidInput`] if fewer than two values are supplied or any is non-finite.
/// [`Error::NoSolution`] if the values do not have both signs or the grid finds no root.
///
/// # Example
///
/// ```
/// use ricemath_finite_math::cash_flows::irr;
/// let r = irr(&[-200.0_f64, 220.0]).unwrap();
/// assert!((r - 0.1).abs() < 1e-14);
/// ```
pub fn irr<T: Float>(values: &[T]) -> Result<T, Error> {
    check_values("values", values, 2)?;
    check_signs(values)?;
    let r =
        crate::solver::nearest_root(|r| npv(r, values).unwrap_or_else(|_| T::from_f64(f64::NAN)))
            .map_err(|_| Error::NoSolution {
            reason: "the cash flows have no root on the search grid",
        })?;
    value(r)
}

/// Modified internal rate of return, using separate financing and reinvestment rates.
///
/// With `n = values.len()`, the formula is
/// `(|npv(reinvest_rate, positives)| / |npv(finance_rate, negatives)|)^(1/(n-1))
/// * (1 + reinvest_rate) - 1`. Zero entries retain their time positions.
/// The final power is evaluated with logarithms and `exp_m1`.
/// See `spec/mirr.yaml` for the numpy-financial formula and its citations.
///
/// # Errors
///
/// [`Error::InvalidInput`] if fewer than two values are supplied, any value is non-finite,
/// or either rate is non-finite or at most -1. [`Error::NoSolution`] if the cash flows do
/// not have both signs. [`Error::NoValue`] if the calculation is not finite.
///
/// # Example
///
/// ```
/// use ricemath_finite_math::cash_flows::mirr;
/// let r = mirr(&[-200.0_f64, 220.0], 0.0, 0.0).unwrap();
/// assert!((r - 0.1).abs() < 1e-14);
/// ```
pub fn mirr<T: Float>(values: &[T], finance_rate: T, reinvest_rate: T) -> Result<T, Error> {
    check_values("values", values, 2)?;
    check_rate("finance_rate", finance_rate)?;
    check_rate("reinvest_rate", reinvest_rate)?;
    check_signs(values)?;
    let finance_log = finance_rate.ln_1p();
    let reinvest_log = reinvest_rate.ln_1p();
    let mut positive = T::ZERO;
    let mut negative = T::ZERO;
    for (t, &v) in values.iter().enumerate() {
        let time = T::from_f64(t as f64);
        if v > T::ZERO {
            positive = positive + v * (-time * reinvest_log).exp();
        } else if v < T::ZERO {
            negative = negative - v * (-time * finance_log).exp();
        }
    }
    let periods = T::from_f64((values.len() - 1) as f64);
    value(((positive.ln() - negative.ln()) / periods + reinvest_log).exp_m1())
}

fn check_signs<T: Float>(values: &[T]) -> Result<(), Error> {
    if values.iter().any(|&v| v > T::ZERO) && values.iter().any(|&v| v < T::ZERO) {
        Ok(())
    } else {
        Err(Error::NoSolution {
            reason: "cash flows must contain both positive and negative values",
        })
    }
}
