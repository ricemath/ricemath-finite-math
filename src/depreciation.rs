//! Depreciation for teaching, without currency rounding.
//!
//! Formulas and validation routes are specified in `spec/straight_line.yaml`,
//! `spec/declining_balance.yaml`, `spec/double_declining_balance.yaml` and
//! `spec/sum_of_years_digits.yaml`. These cite standard textbook formulas with
//! locator missing and `read: none`; no textbook source was read.

use crate::Float;

/// Periods up to this number use the step-by-step loop; later periods use the closed form.
const EXACT_LOOP_PERIODS: u32 = 64;

pub use crate::depreciation_u::{
    declining_balance_propagate, declining_balance_u, double_declining_balance_propagate,
    double_declining_balance_u, straight_line_propagate, straight_line_u,
    sum_of_years_digits_propagate, sum_of_years_digits_u,
};
use crate::input::{Error, check_count, check_non_negative, check_positive, value};

fn check_asset<T: Float>(cost: T, salvage: T, life: u32) -> Result<(), Error> {
    check_positive("cost", cost)?;
    check_non_negative("salvage", salvage)?;
    if salvage > cost {
        return Err(Error::InvalidInput {
            name: "salvage",
            reason: "must not exceed cost",
        });
    }
    check_count("life", life, 1, u32::MAX)
}

/// Tells you the loss of value of an asset in each period when it loses the same amount every
/// period.
///
/// Constant depreciation per period: `(cost - salvage) / life`.
///
/// Source: `spec/straight_line.yaml`, standard textbook formula, locator missing,
/// `read: none` (no textbook was read).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use for an equal expense each asset-life period; use [`declining_balance`] for a
/// fixed rate applied to falling book value. Finite `cost > 0` and `0 <= salvage <= cost`
/// are amounts in the same currency; `life >= 1` counts periods (for example, years).
/// The result is an amount per period, without currency rounding. Equal cost and salvage
/// give zero; use the same period length throughout rather than mixing months and years.
///
/// # Errors
///
/// [`Error::InvalidInput`] if cost is not finite and positive, salvage is not
/// finite or outside `0..=cost`, or life is zero. [`Error::NoValue`] if the result
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::straight_line;
/// assert_eq!(straight_line(120.0_f64, 20.0, 5), Ok(20.0));
/// ```
///
/// # How it fits
///
/// The next three functions give larger amounts in the early periods: [`declining_balance`],
/// [`double_declining_balance`] and [`sum_of_years_digits`]. The function `straight_line_batch`
/// in the `batch` module does many assets at once. For the method, see [Straight-line
/// depreciation](https://en.wikipedia.org/wiki/Depreciation#Straight-line_depreciation).
///
/// # See also
///
/// [`declining_balance`] uses a fixed declining rate; [`double_declining_balance`] uses `2 / life`;
/// [`sum_of_years_digits`] weights expenses by remaining life.
///
/// # References
///
/// Method: `docs/methods/depreciation.md#straight_line`.
pub fn straight_line<T: Float>(cost: T, salvage: T, life: u32) -> Result<T, Error> {
    check_asset(cost, salvage, life)?;
    value((cost - salvage) / T::from_u32(life))
}

/// Tells you the loss of value of an asset in one period when it loses a fixed share of its value
/// each period.
///
/// Depreciation in a period at a fixed declining rate, without rounding the rate.
///
/// With `x = ln(salvage / cost) / life`, the result is
/// `cost * exp((period - 1) * x) * (-exp_m1(x))`. Zero salvage gives cost in
/// period 1 and zero thereafter. Equal cost and salvage give zero.
/// Source: `spec/declining_balance.yaml`, standard textbook formula, locator
/// missing, `read: none` (no textbook was read).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use a fixed declining rate that reaches salvage over the asset life; use
/// [`double_declining_balance`] for a rate of `2 / life` instead. Finite `cost > 0` and
/// `0 <= salvage <= cost` use one currency; `life >= 1` counts periods and
/// `period` is in `1..=life`. The result is that period's expense, not accumulated expense.
/// Zero salvage writes off the full cost in period 1; equal cost and salvage give zero.
/// The rate is not rounded as in Excel DB; periods start at 1, not 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] if cost is not finite and positive, salvage is not
/// finite or outside `0..=cost`, life is zero, or period is outside `1..=life`.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::declining_balance;
/// assert_eq!(declining_balance(100.0_f64, 0.0, 5, 1), Ok(100.0));
/// ```
///
/// # How it fits
///
/// [`double_declining_balance`] uses a fixed rate of `2 / life` instead. [`straight_line`] gives
/// equal amounts. For the method, see [declining balance
/// method](https://en.wikipedia.org/wiki/Depreciation#Diminishing_balance_method).
///
/// # See also
///
/// [`straight_line`] gives equal expenses; [`double_declining_balance`] uses `2 / life`;
/// [`sum_of_years_digits`] weights expenses by remaining life.
///
/// # References
///
/// Method: `docs/methods/depreciation.md#declining_balance`.
pub fn declining_balance<T: Float>(
    cost: T,
    salvage: T,
    life: u32,
    period: u32,
) -> Result<T, Error> {
    check_asset(cost, salvage, life)?;
    check_count("period", period, 1, life)?;
    if salvage == T::ZERO {
        return value(if period == 1 { cost } else { T::ZERO });
    }
    let two = T::from_u32(2);
    let ratio = salvage / cost;
    let log_ratio = if salvage > cost / two {
        // Preserve the small difference when salvage is close to cost.
        ((salvage - cost) / cost).ln_1p()
    } else if ratio == T::ZERO {
        // The ratio may underflow even though both inputs are positive.
        salvage.ln() - cost.ln()
    } else {
        ratio.ln()
    };
    let x = log_ratio / T::from_u32(life);
    value(cost * (T::from_u32(period - 1) * x).exp() * -x.exp_m1())
}

/// Tells you the loss of value of an asset in one period when it loses value twice as fast as in
/// a straight line.
///
/// Double declining depreciation, capped at the remaining depreciable amount.
///
/// Starting with `book = cost`, each period takes
/// `min(book * (2 / life), max(book - salvage, 0))` and subtracts it from book.
/// There is no switch to straight line. The period is found in constant time from the closed
/// form `cost * (1 - 2 / life)^(period - 1)`, with no loop over the periods, so any `life` up to
/// `u32::MAX` returns at once.
/// Source: `spec/double_declining_balance.yaml`, standard textbook formula,
/// locator missing, `read: none` (no textbook was read).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use accelerated depreciation at `2 / life`, capped to preserve salvage; use
/// [`declining_balance`] for a rate derived from the salvage-to-cost ratio.
/// Finite `cost > 0` and `0 <= salvage <= cost` are amounts in one currency;
/// `life >= 1` counts periods and `period` is in `1..=life`.
/// The result is only the requested period's expense. There is no switch to straight line,
/// so do not assume the full depreciable amount is exhausted by the final period.
///
/// # Errors
///
/// [`Error::InvalidInput`] if cost is not finite and positive, salvage is not
/// finite or outside `0..=cost`, life is zero, or period is outside `1..=life`.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::double_declining_balance;
/// assert_eq!(double_declining_balance(100.0_f64, 20.0, 5, 1), Ok(40.0));
/// ```
///
/// # How it fits
///
/// [`declining_balance`] finds its rate from the salvage value. [`straight_line`] and
/// [`sum_of_years_digits`] are the other methods. For the method, see [double declining
/// balance](https://en.wikipedia.org/wiki/Depreciation#Diminishing_balance_method).
///
/// # See also
///
/// [`declining_balance`] derives its rate from salvage; [`straight_line`] gives equal expenses;
/// [`sum_of_years_digits`] weights expenses by remaining life.
///
/// # References
///
/// Method: `docs/methods/depreciation.md#double_declining_balance`.
pub fn double_declining_balance<T: Float>(
    cost: T,
    salvage: T,
    life: u32,
    period: u32,
) -> Result<T, Error> {
    check_asset(cost, salvage, life)?;
    check_count("period", period, 1, life)?;
    let rate = T::from_u32(2) / T::from_u32(life);
    if period <= EXACT_LOOP_PERIODS {
        // Short schedules keep the step-by-step result, so their values do not change.
        let mut book = cost;
        let mut depreciation = T::ZERO;
        for _ in 0..period {
            let remaining = book - salvage;
            if remaining <= T::ZERO {
                return value(T::ZERO);
            }
            // For life 1, the cap is selected before book * 2 can overflow.
            depreciation = if rate >= T::ONE {
                remaining
            } else {
                let candidate = book * rate;
                if candidate < remaining {
                    candidate
                } else {
                    remaining
                }
            };
            book = book - depreciation;
        }
        return value(depreciation);
    }
    // Closed form for longer schedules, no loop over the periods: before period p the book
    // value is cost * (1 - rate)^(p - 1). Once the book value is not above salvage the
    // expense is zero, because the cap has already stopped the book at salvage.
    if rate >= T::ONE {
        // For life 1 (and life 2), the first period takes the whole depreciable amount.
        return value(T::ZERO);
    }
    let keep_log = (-rate).ln_1p();
    let book = cost * (T::from_u32(period - 1) * keep_log).exp();
    let remaining = book - salvage;
    if remaining <= T::ZERO {
        return value(T::ZERO);
    }
    let candidate = book * rate;
    value(if candidate < remaining {
        candidate
    } else {
        remaining
    })
}

/// Tells you the loss of value of an asset in one period when it loses more in the early years.
///
/// Sum of the years' digits depreciation for a period.
///
/// `(cost - salvage) * 2 * (life - period + 1) / (life * (life + 1))`.
/// Source: `spec/sum_of_years_digits.yaml`, standard textbook formula, locator
/// missing, `read: none` (no textbook was read).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use accelerated expenses weighted by remaining life; use [`straight_line`] for
/// an equal expense each period. Finite `cost > 0` and `0 <= salvage <= cost` are
/// amounts in one currency; `life >= 1` counts periods and `period` is in `1..=life`.
/// The result is the requested period's expense, not accumulated depreciation.
/// Periods start at 1, not 0; equal cost and salvage give zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] if cost is not finite and positive, salvage is not
/// finite or outside `0..=cost`, life is zero, or period is outside `1..=life`.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::sum_of_years_digits;
/// assert_eq!(sum_of_years_digits(120.0_f64, 20.0, 4, 1), Ok(40.0));
/// ```
///
/// # How it fits
///
/// [`straight_line`] gives equal amounts. [`declining_balance`] and [`double_declining_balance`]
/// are the other accelerated methods. For the method, see [sum-of-years-digits
/// method](https://en.wikipedia.org/wiki/Depreciation#Sum-of-years-digits_method).
///
/// # See also
///
/// [`straight_line`] gives equal expenses; [`declining_balance`] uses a fixed declining rate;
/// [`double_declining_balance`] uses `2 / life` with a salvage cap.
///
/// # References
///
/// Method: `docs/methods/depreciation.md#sum_of_years_digits`.
pub fn sum_of_years_digits<T: Float>(
    cost: T,
    salvage: T,
    life: u32,
    period: u32,
) -> Result<T, Error> {
    check_asset(cost, salvage, life)?;
    check_count("period", period, 1, life)?;
    let n = T::from_u32(life);
    let weight = (T::from_u32(life - period + 1) / n) * (T::from_u32(2) / (n + T::ONE));
    value((cost - salvage) * weight)
}

#[rustfmt::skip]
#[path = "generated/depreciation.rs"]
mod forms;
pub use forms::*;
