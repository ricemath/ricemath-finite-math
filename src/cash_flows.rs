//! Net present value and rates of return for cash flows whose first value is at time zero.
//!
//! Formulas and sign convention: numpy-financial (BSD-3-Clause), functions `npv`, `irr`,
//! and `mirr` in `numpy_financial/_financial.py`, via the citations in `spec/npv.yaml`,
//! `spec/irr.yaml`, and `spec/mirr.yaml`. The implementation is written from those formulas.

use crate::Float;
use crate::float::count_to_f64;
use crate::input::{Error, check_rate, check_values, value};

/// Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
///
/// Net present value: `sum values[t] * exp(-t * ln_1p(rate))`.
///
/// The first cash flow is at time zero. Negative values represent payments and positive
/// values receipts. See `spec/npv.yaml` for the numpy-financial formula citation.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Value uneven payments and receipts at a known discount rate; use [`irr`] to find a rate.
/// `values` holds at least one finite amount in a common currency, at equally spaced times.
/// `rate` is a finite decimal rate per interval, greater than -1.
/// Negative amounts are payments; positive amounts are receipts. `values[0]` is today,
/// so do not put the first future payment there or mix annual rates with monthly flows.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `rate` is not finite or is at most -1, or `values` is empty
/// or contains a non-finite value. [`Error::NoValue`] if the calculation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::npv;
/// assert_eq!(npv(0.0_f64, &[-200.0, 80.0, 140.0]).unwrap(), 20.0);
/// ```
///
/// # How it fits
///
/// [`irr`] finds the rate at which `npv` is 0. [`mirr`] does the same with separate rates for
/// borrowing and investing. For the method, see [net present
/// value](https://en.wikipedia.org/wiki/Net_present_value).
///
/// # See also
///
/// [`irr`] finds a rate giving zero present value; [`mirr`] uses separate financing and reinvestment rates.
///
/// # References
///
/// NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function npv in numpy_financial/_financial.py (docstring and code) (formula; read directly); Gitman, L. J. (2003), Principles of Managerial Finance, Brief, as cited in the references of npv in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/cash_flows.md#npv.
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
        let term = v * (-T::from_f64(count_to_f64(t)) * log_rate).exp();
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

/// Tells you the return of a project: the rate at which its payments and receipts cancel out.
///
/// Internal rate of return: a root `r > -1` of [`npv`] for `values`.
///
/// Returns the root with the smallest `|r|` among the sign changes found on the shared
/// solver's grid in `ln(1 + r)` (from -40 to 14). The solver refines the first sign change
/// on each side of zero; two roots within one grid cell can be missed.
/// Unlike numpy-financial, this does not first filter roots by the sign of the larger
/// cash-flow total, and returns an error rather than `NaN`. See `spec/irr.yaml` for citations.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Find a per-interval return for uneven cash flows; use [`mirr`] to specify financing
/// and reinvestment rates instead. Supply at least two finite amounts in one currency,
/// at equally spaced times starting today, with both positive and negative values.
/// The returned rate is a decimal greater than -1, not a percentage or necessarily annual.
/// Both signs do not guarantee a root; multiple sign changes can give multiple returns.
///
/// # Errors
///
/// [`Error::InvalidInput`] if fewer than two values are supplied or any is non-finite.
/// [`Error::NoSolution`] if the values do not have both signs or the grid finds no root.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::irr;
/// let r = irr(&[-200.0_f64, 220.0]).unwrap();
/// assert!((r - 0.1).abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// Call [`npv`] with the result to check that it gives about 0. Call [`mirr`] when you want to
/// name the rates for borrowing and investing. Use [`rate`](crate::rate) when the payments are
/// equal. For the method, see [internal rate of
/// return](https://en.wikipedia.org/wiki/Internal_rate_of_return).
///
/// # See also
///
/// [`npv`] values flows at a supplied rate; [`mirr`] uses separate financing and reinvestment assumptions.
///
/// # References
///
/// NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function irr in numpy_financial/_financial.py (docstring and code) (formula; read directly); Gitman, L. J. (2003), Principles of Managerial Finance, Brief, as cited in the references of irr in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/cash_flows.md#irr.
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

/// Tells you the return of a project when you borrow at one rate and invest the gains at another
/// rate.
///
/// Modified internal rate of return, using separate financing and reinvestment rates.
///
/// With `n = values.len()`, the formula is
/// `(|npv(reinvest_rate, positives)| / |npv(finance_rate, negatives)|)^(1/(n-1)) * (1 + reinvest_rate) - 1`. Zero entries retain their time positions.
/// The final power is evaluated with logarithms and `exp_m1`.
/// See `spec/mirr.yaml` for the numpy-financial formula and its citations.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Compare projects using explicit financing and reinvestment assumptions; use [`irr`]
/// for a return without those separate assumptions. `values` contains at least two finite
/// amounts in one currency, at equally spaced times starting today, with both signs.
/// Both rates must be finite decimals greater than -1 per cash-flow interval; the result
/// is a decimal return per interval. Keep zero entries: removing them changes timing.
/// Do not mix annual rates with monthly cash flows.
///
/// # Errors
///
/// [`Error::InvalidInput`] if fewer than two values are supplied, any value is non-finite,
/// or either rate is non-finite or at most -1. [`Error::NoSolution`] if the cash flows do
/// not have both signs. [`Error::NoValue`] if the calculation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::mirr;
/// let r = mirr(&[-200.0_f64, 220.0], 0.0, 0.0).unwrap();
/// assert!((r - 0.1).abs() <= 32.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// Use [`irr`] when you have no separate rates. Use [`npv`] to value the same list at a rate that
/// you choose. For the method, see [modified internal rate of
/// return](https://en.wikipedia.org/wiki/Modified_internal_rate_of_return).
///
/// # See also
///
/// [`irr`] searches for a zero of present value; [`npv`] discounts at one supplied rate.
///
/// # References
///
/// NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function mirr in numpy_financial/_financial.py (docstring and code) (formula; read directly); Wheeler, D. A., Rathke, E., Weir, R. (Eds.) (2009), Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12, as cited in the references of mirr in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/cash_flows.md#mirr.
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
        let time = T::from_f64(count_to_f64(t));
        if v > T::ZERO {
            positive = positive + v * (-time * reinvest_log).exp();
        } else if v < T::ZERO {
            negative = negative - v * (-time * finance_log).exp();
        }
    }
    let periods = T::from_f64(count_to_f64(values.len() - 1));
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
