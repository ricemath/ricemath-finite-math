//! Day counts and day count factors between two dates of the Gregorian calendar.
//!
//! A date is a tuple `(year, month, day)` of the proleptic Gregorian calendar, with the year in
//! `1..=9999`. The functions use no clock and no time zone. The rules are the ones of the
//! article "Day count convention" of Wikipedia (read on 2026-12-24); see
//! `spec/day_count_factor.yaml`. This is mathematics, not advice: a contract can have other
//! rules (end-of-month rules, holidays, stub periods).

use crate::Float;
use crate::float::count_to_f64;
use crate::input::Error;

/// A calendar date `(year, month, day)`: year in `1..=9999`, month in `1..=12`, day in `1..=31`
/// and not after the last day of the month.
pub type Date = (i32, u32, u32);

/// A day count convention for [`day_count_factor`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Convention {
    /// 30/360 bond basis: `D1 = min(D1, 30)`; if `D1 > 29` then `D2 = min(D2, 30)`.
    Thirty360BondBasis,
    /// 30E/360: `D1 = min(D1, 30)` and `D2 = min(D2, 30)`.
    Thirty360European,
    /// Actual days divided by 360.
    Actual360,
    /// Actual days divided by 365 (every year).
    Actual365Fixed,
    /// Actual days divided by 364.
    Actual364,
    /// Actual/Actual ISDA: days in non-leap years over 365 plus days in leap years over 366.
    /// The start day counts, the end day does not.
    ActualActualIsda,
    /// Actual/Actual ICMA for a regular period: `days(start, end) / (frequency * days(start, next))`.
    ActualActualIcma {
        /// The next coupon date: after `start`, not before `end`.
        next_coupon: Date,
        /// The number of coupons a year, at least 1.
        frequency: u32,
    },
}

/// A day count factor with its exact fraction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayCountFactor<T> {
    /// The numerator, a whole number. For ISDA it is `d_common * 366 + d_leap * 365`.
    pub numerator: i64,
    /// The denominator, a whole number. For ISDA it is always `365 * 366`.
    pub denominator: i64,
    /// `numerator / denominator`, divided in `f64` and rounded once to `T`.
    pub factor: T,
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn days_before_month(month: u32) -> i64 {
    match month {
        2 => 31,
        3 => 59,
        4 => 90,
        5 => 120,
        6 => 151,
        7 => 181,
        8 => 212,
        9 => 243,
        10 => 273,
        11 => 304,
        12 => 334,
        _ => 0,
    }
}

/// Tells you whether a year of the Gregorian calendar has 366 days.
///
/// # Precision
/// Integer arithmetic only, so the result is exact: there is no caller-type computation, and nothing is rounded once or more.
///
/// # Usage
/// `year` is a calendar year; the rule is divisible by 4, except by 100, but then by 400.
/// It needs no range and never fails.
///
/// # Examples
/// ```
/// use ricemath_finite_math::daycount::is_leap_year;
/// assert!(is_leap_year(2000) && !is_leap_year(1900) && is_leap_year(2024));
/// ```
///
/// # See also
/// [`days_between`] and [`day_count_factor`] use this rule.
///
/// # References
///
/// a definition. Method: docs/methods/daycount.md#is_leap_year.
#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn month_length(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn check_date(name: &'static str, d: Date) -> Result<(), Error> {
    let (y, m, day) = d;
    if !(1..=9999).contains(&y) {
        return Err(invalid(name, "year must be in 1..=9999"));
    }
    if !(1..=12).contains(&m) {
        return Err(invalid(name, "month must be in 1..=12"));
    }
    if day < 1 || day > month_length(y, m) {
        return Err(invalid(name, "day is not in the month"));
    }
    Ok(())
}

/// Day number of a valid date; 1 is 0001-01-01.
fn ordinal(d: Date) -> i64 {
    let (y, m, day) = d;
    let p = i64::from(y) - 1;
    let mut n = 365 * p + p / 4 - p / 100 + p / 400 + days_before_month(m) + i64::from(day);
    if m > 2 && is_leap_year(y) {
        n += 1;
    }
    n
}

/// Tells you the number of days from one date to another. It is negative if `end` is first.
///
/// # Precision
/// Integer arithmetic only, so the result is exact: there is no caller-type computation, and nothing is rounded once or more.
///
/// # Usage
/// Both dates are `(year, month, day)` of the Gregorian calendar, year in `1..=9999`.
/// The result is in days.
///
/// # Errors
/// [`Error::InvalidInput`] if a date does not exist (month 13, 30 February, year 0).
///
/// # Examples
/// ```
/// use ricemath_finite_math::daycount::days_between;
/// assert_eq!(days_between((2024, 2, 28), (2024, 3, 1)).unwrap(), 2);
/// ```
///
/// # See also
/// [`day_count_factor`] turns a day count into a year fraction.
///
/// # References
///
/// a definition. Method: docs/methods/daycount.md#days_between.
pub fn days_between(start: Date, end: Date) -> Result<i64, Error> {
    check_date("start", start)?;
    check_date("end", end)?;
    Ok(ordinal(end) - ordinal(start))
}

fn thirty_360(start: Date, end: Date, european: bool) -> DayCountFactor<f64> {
    let (y1, m1, mut d1) = (i64::from(start.0), i64::from(start.1), i64::from(start.2));
    let (y2, m2, mut d2) = (i64::from(end.0), i64::from(end.1), i64::from(end.2));
    d1 = d1.min(30);
    if european || d1 > 29 {
        d2 = d2.min(30);
    }
    DayCountFactor {
        numerator: 360 * (y2 - y1) + 30 * (m2 - m1) + (d2 - d1),
        denominator: 360,
        factor: 0.0,
    }
}

fn isda(start: Date, end: Date) -> DayCountFactor<f64> {
    let (mut common, mut leap) = (0_i64, 0_i64);
    for y in start.0..=end.0 {
        let from = if y == start.0 {
            ordinal(start)
        } else {
            ordinal((y, 1, 1))
        };
        let to = if y == end.0 {
            ordinal(end)
        } else {
            ordinal((y + 1, 1, 1))
        };
        if is_leap_year(y) {
            leap += to - from;
        } else {
            common += to - from;
        }
    }
    DayCountFactor {
        numerator: common * 366 + leap * 365,
        denominator: 365 * 366,
        factor: 0.0,
    }
}

/// Tells you the fraction of a year between two dates under a day count convention.
///
/// # Precision
/// The numerator and denominator are exact integers. The quotient is divided in `f64` and rounded once to `T` (D45 rule: caller-type computation does not widen: `f64` is the exact carrier of the integers).
///
/// # Usage
/// `start` and `end` are dates with `start <= end`. The result is in years: the numerator
/// and denominator are whole numbers, and `factor` is their quotient. For
/// [`Convention::ActualActualIcma`] the period is regular: `start < next_coupon` and
/// `end <= next_coupon`. This is mathematics, not advice; a contract can have other rules.
///
/// # Errors
/// [`Error::InvalidInput`] if a date does not exist, `end` is before `start`, the
/// ICMA frequency is 0, or the ICMA next coupon date does not follow the period.
///
/// # Examples
/// ```
/// use ricemath_finite_math::daycount::{day_count_factor, Convention};
/// let f = day_count_factor::<f64>((2024, 1, 31), (2024, 3, 31), Convention::Thirty360BondBasis).unwrap();
/// assert_eq!((f.numerator, f.denominator), (60, 360));
/// ```
///
/// # See also
/// [`days_between`] gives the day count; [`crate::bonds`] uses year fractions of periods.
///
/// # References
///
/// Wikipedia contributors (2026), Day count convention, article 'Day count convention'; conventions of the Convention enum (formula; read directly). Method: docs/methods/daycount.md#day_count_factor.
pub fn day_count_factor<T: Float>(
    start: Date,
    end: Date,
    convention: Convention,
) -> Result<DayCountFactor<T>, Error> {
    let days = days_between(start, end)?;
    if days < 0 {
        return Err(invalid("end", "must not be before start"));
    }
    let raw = match convention {
        Convention::Thirty360BondBasis => thirty_360(start, end, false),
        Convention::Thirty360European => thirty_360(start, end, true),
        Convention::Actual360 => DayCountFactor {
            numerator: days,
            denominator: 360,
            factor: 0.0,
        },
        Convention::Actual365Fixed => DayCountFactor {
            numerator: days,
            denominator: 365,
            factor: 0.0,
        },
        Convention::Actual364 => DayCountFactor {
            numerator: days,
            denominator: 364,
            factor: 0.0,
        },
        Convention::ActualActualIsda => isda(start, end),
        Convention::ActualActualIcma {
            next_coupon,
            frequency,
        } => {
            check_date("next_coupon", next_coupon)?;
            if frequency == 0 {
                return Err(invalid("frequency", "must be at least 1"));
            }
            let period = days_between(start, next_coupon)?;
            if period <= 0 || days > period {
                return Err(invalid(
                    "next_coupon",
                    "must be after start and not before end",
                ));
            }
            DayCountFactor {
                numerator: days,
                denominator: i64::from(frequency) * period,
                factor: 0.0,
            }
        }
    };
    let to_f64 = |v: i64| -> Result<f64, Error> {
        usize::try_from(v)
            .map(count_to_f64)
            .map_err(|_| invalid("end", "day count out of range"))
    };
    let q = to_f64(raw.numerator)? / to_f64(raw.denominator)?;
    Ok(DayCountFactor {
        numerator: raw.numerator,
        denominator: raw.denominator,
        factor: T::from_f64(q),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinal_epoch() {
        assert_eq!(ordinal((1, 1, 1)), 1);
        assert_eq!(ordinal((2000, 3, 1)) - ordinal((2000, 2, 28)), 2);
    }
}
