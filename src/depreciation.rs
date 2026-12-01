//! Depreciation for teaching, without currency rounding.
//!
//! Formulas and validation routes are specified in `spec/straight_line.yaml`,
//! `spec/declining_balance.yaml`, `spec/double_declining_balance.yaml` and
//! `spec/sum_of_years_digits.yaml`. These cite standard textbook formulas with
//! locator missing and `read: none`; no textbook source was read.

use crate::Float;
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

/// Constant depreciation per period: `(cost - salvage) / life`.
///
/// Source: `spec/straight_line.yaml`, standard textbook formula, locator missing,
/// `read: none` (no textbook was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] if cost is not finite and positive, salvage is not
/// finite or outside `0..=cost`, or life is zero. [`Error::NoValue`] if the result
/// is not finite.
///
/// # Example
///
/// ```
/// use ricemath_finite_math::depreciation::straight_line;
/// assert_eq!(straight_line(120.0_f64, 20.0, 5), Ok(20.0));
/// ```
pub fn straight_line<T: Float>(cost: T, salvage: T, life: u32) -> Result<T, Error> {
    check_asset(cost, salvage, life)?;
    value((cost - salvage) / T::from_u32(life))
}

/// Depreciation in a period at a fixed declining rate, without rounding the rate.
///
/// With `x = ln(salvage / cost) / life`, the result is
/// `cost * exp((period - 1) * x) * (-exp_m1(x))`. Zero salvage gives cost in
/// period 1 and zero thereafter. Equal cost and salvage give zero.
/// Source: `spec/declining_balance.yaml`, standard textbook formula, locator
/// missing, `read: none` (no textbook was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] if cost is not finite and positive, salvage is not
/// finite or outside `0..=cost`, life is zero, or period is outside `1..=life`.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_finite_math::depreciation::declining_balance;
/// assert_eq!(declining_balance(100.0_f64, 0.0, 5, 1), Ok(100.0));
/// ```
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

/// Double declining depreciation, capped at the remaining depreciable amount.
///
/// Starting with `book = cost`, each period takes
/// `min(book * (2 / life), max(book - salvage, 0))` and subtracts it from book.
/// There is no switch to straight line.
/// Source: `spec/double_declining_balance.yaml`, standard textbook formula,
/// locator missing, `read: none` (no textbook was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] if cost is not finite and positive, salvage is not
/// finite or outside `0..=cost`, life is zero, or period is outside `1..=life`.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_finite_math::depreciation::double_declining_balance;
/// assert_eq!(double_declining_balance(100.0_f64, 20.0, 5, 1), Ok(40.0));
/// ```
pub fn double_declining_balance<T: Float>(
    cost: T,
    salvage: T,
    life: u32,
    period: u32,
) -> Result<T, Error> {
    check_asset(cost, salvage, life)?;
    check_count("period", period, 1, life)?;
    let rate = T::from_u32(2) / T::from_u32(life);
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
    value(depreciation)
}

/// Sum of the years' digits depreciation for a period.
///
/// `(cost - salvage) * 2 * (life - period + 1) / (life * (life + 1))`.
/// Source: `spec/sum_of_years_digits.yaml`, standard textbook formula, locator
/// missing, `read: none` (no textbook was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] if cost is not finite and positive, salvage is not
/// finite or outside `0..=cost`, life is zero, or period is outside `1..=life`.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_finite_math::depreciation::sum_of_years_digits;
/// assert_eq!(sum_of_years_digits(120.0_f64, 20.0, 4, 1), Ok(40.0));
/// ```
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
