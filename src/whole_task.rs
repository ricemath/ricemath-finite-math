//! Whole tasks in one call: loan summary, loan comparison, extra payments and a savings goal.
//!
//! Each function gives the complete answer as one record. It calls the public functions of the
//! crate and writes no formula a second time. Money is in one currency and is not rounded to
//! cents. `rate_percent_per_year` is the nominal rate in percent (6.4 is 6.4 %); the rate of one
//! period is `rate / 100 / payments_per_year`. Payments are at the end of each period.
//! `payments_per_year` is 1, 2, 3, 4, 6, 12, 26 or 52.
//!
//! The `_u` forms propagate the real fields; counts and classifications stay plain.
//! For a measured rate or principal also use [`total_interest_u`](crate::amortization::total_interest_u),
//! [`total_paid_u`](crate::amortization::total_paid_u) and the other `_u` functions of the crate.
//! Source: the formulas of the called functions; no source was read for the record layout
//! (locator missing).

use crate::amortization::{Schedule, schedule, total_interest, total_paid};
use crate::annuity::sinking_fund_payment;
use crate::daycount::{Date, days_between, is_leap_year};
use crate::input::{Error, check_count, check_finite, value};
use crate::{Float, When};

const PERCENT: &str = "a percent from 0 to 1000";
const FREQUENCY: &str = "one of 1, 2, 3, 4, 6, 12, 26 or 52";
const POSITIVE: &str = "a finite amount above 0";
const NON_NEGATIVE: &str = "a finite amount of 0 or more";

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, POSITIVE))
    }
}

fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, NON_NEGATIVE))
    }
}

fn check_percent<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO && v <= T::from_u32(1000) {
        Ok(())
    } else {
        Err(invalid(name, PERCENT))
    }
}

fn check_frequency(name: &'static str, n: u32) -> Result<(), Error> {
    if matches!(n, 1 | 2 | 3 | 4 | 6 | 12 | 26 | 52) {
        Ok(())
    } else {
        Err(invalid(name, FREQUENCY))
    }
}

fn check_count_range(name: &'static str, n: u32) -> Result<(), Error> {
    check_count(name, n, 1, 10_000).map_err(|_| invalid(name, "a count from 1 to 10000"))
}

/// Rate of one period from a nominal percent a year.
fn period_rate<T: Float>(rate_percent: T, per_year: u32) -> T {
    rate_percent / T::from_u32(100) / T::from_u32(per_year)
}

/// Checked loan inputs: the period rate and the payment.
fn loan_core<T: Float>(
    principal: T,
    rate_percent_per_year: T,
    payments_per_year: u32,
    payments: u32,
) -> Result<(T, crate::amortization::Period<T>), Error> {
    check_positive("principal", principal)?;
    check_percent("rate_percent_per_year", rate_percent_per_year)?;
    check_frequency("payments_per_year", payments_per_year)?;
    check_count_range("payments", payments)?;
    let r = period_rate(rate_percent_per_year, payments_per_year);
    let first = schedule(r, payments, principal)?
        .next()
        .ok_or(Error::NoValue {
            reason: "the schedule is empty",
        })?;
    Ok((r, first))
}

fn month_length(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn date_out_of_range() -> Error {
    Error::NoValue {
        reason: "a payment date is after the year 9999",
    }
}

/// The date `months` months after `start`, counted from `start` (the day is cut to the month).
fn add_months(start: Date, months: u32) -> Result<Date, Error> {
    let (y, m, d) = start;
    let index = i64::from(y) * 12 + i64::from(m - 1) + i64::from(months);
    let year = i32::try_from(index.div_euclid(12)).map_err(|_| date_out_of_range())?;
    if year > 9999 {
        return Err(date_out_of_range());
    }
    let month = u32::try_from(index.rem_euclid(12)).map_err(|_| date_out_of_range())? + 1;
    Ok((year, month, d.min(month_length(year, month))))
}

fn add_days(start: Date, days: u32) -> Result<Date, Error> {
    let (mut y, mut m, mut d) = start;
    let mut left = days;
    while left > 0 {
        let room = month_length(y, m) - d;
        if left <= room {
            d += left;
            left = 0;
        } else {
            left -= room + 1;
            d = 1;
            if m == 12 {
                m = 1;
                y += 1;
                if y > 9999 {
                    return Err(date_out_of_range());
                }
            } else {
                m += 1;
            }
        }
    }
    Ok((y, m, d))
}

/// The date of payment number `k` (0 is the first), always counted from the first date.
fn payment_date(first: Date, per_year: u32, k: u32) -> Result<Date, Error> {
    match per_year {
        26 => add_days(first, 14 * k),
        52 => add_days(first, 7 * k),
        n => add_months(first, k * (12 / n)),
    }
}

/// The whole answer for one loan; made by [`loan_summary`].
#[derive(Clone, Debug)]
pub struct LoanSummary<T> {
    /// Payment of each period (money).
    pub payment: T,
    /// Sum of all payments (money).
    pub total_paid: T,
    /// Sum of all interest (money).
    pub total_interest: T,
    /// Interest in the first payment (money).
    pub first_interest: T,
    /// Principal in the first payment (money).
    pub first_principal: T,
    /// Date of the last payment.
    pub last_payment: Date,
    /// The schedule of every payment, as the iterator of [`schedule`].
    pub schedule: Schedule<T>,
}

/// Tells you the whole picture of a loan in one record.
///
/// Calls [`schedule`], [`total_paid`] and [`total_interest`] with the period rate
/// `rate_percent_per_year / 100 / payments_per_year`.
///
/// # Precision
/// D45 rule: caller-type computation. Each field is the value of the direct call of the function that makes it,
/// rounded once, by the final operation in `T`.
///
/// # Usage
/// `principal` is money above 0. `rate_percent_per_year` is a nominal percent from 0 to 1000.
/// `payments_per_year` is 1, 2, 3, 4, 6, 12, 26 or 52; `payments` is the count, 1 to 10000.
/// `first_payment` is the date of the first payment. Later dates are `12/n` months after the first
/// date, always counted from it (31 January gives 28 February, then 31 March), or 14 or 7 days
/// for 26 or 52 payments a year. No rounding to cents.
/// For a measured rate or principal see `total_interest_u` and `total_paid_u`.
///
/// # Errors
/// [`Error::InvalidInput`] naming the argument, with the range that is permitted, for
/// NaN, infinity or a value out of range, or for a date that does not exist.
/// [`Error::NoValue`] if the last date is after the year 9999 or a result is not finite.
///
/// # Examples
/// ```
/// use ricemath_finite_math::whole_task::loan_summary;
/// let s = loan_summary(1200.0_f64, 0.0, 12, 12, (2027, 1, 1)).unwrap();
/// assert_eq!(s.payment, 100.0);
/// assert_eq!(s.last_payment, (2027, 12, 1));
/// ```
///
/// # See also
/// [`loan_compare`] compares two loans; [`extra_payment_effect`] adds extra payments.
///
/// # References
///
/// Method: `docs/methods/whole_task.md#loan_summary`.
pub fn loan_summary<T: Float>(
    principal: T,
    rate_percent_per_year: T,
    payments_per_year: u32,
    payments: u32,
    first_payment: Date,
) -> Result<LoanSummary<T>, Error> {
    days_between(first_payment, first_payment)?;
    let (r, first) = loan_core(
        principal,
        rate_percent_per_year,
        payments_per_year,
        payments,
    )?;
    let last_payment = payment_date(first_payment, payments_per_year, payments - 1)?;
    Ok(LoanSummary {
        payment: first.payment,
        total_paid: total_paid(r, payments, principal)?,
        total_interest: total_interest(r, payments, principal)?,
        first_interest: first.interest,
        first_principal: first.principal,
        last_payment,
        schedule: schedule(r, payments, principal)?,
    })
}

/// The terms of one loan for [`loan_compare`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoanTerms<T> {
    /// Amount borrowed (money, above 0).
    pub principal: T,
    /// Nominal rate in percent a year (0 to 1000).
    pub rate_percent_per_year: T,
    /// Payments a year: 1, 2, 3, 4, 6, 12, 26 or 52.
    pub payments_per_year: u32,
    /// Number of payments, 1 to 10000.
    pub payments: u32,
    /// Fees paid once (money, 0 or more).
    pub fees: T,
}

/// Which loan costs less in [`loan_compare`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cheaper {
    /// The first loan has the lower total cost.
    First,
    /// The second loan has the lower total cost.
    Second,
    /// The total costs are equal.
    Equal,
}

/// The answer of [`loan_compare`]. Differences are `b - a`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoanComparison<T> {
    /// Payment of loan a (money).
    pub payment_a: T,
    /// Payment of loan b (money).
    pub payment_b: T,
    /// Total paid plus fees of loan a (money).
    pub total_cost_a: T,
    /// Total paid plus fees of loan b (money).
    pub total_cost_b: T,
    /// `payment_b - payment_a`.
    pub payment_difference: T,
    /// `total_cost_b - total_cost_a`.
    pub cost_difference: T,
    /// The loan with the lower total cost.
    pub cheaper: Cheaper,
}

fn cost_of<T: Float>(t: &LoanTerms<T>) -> Result<(T, T), Error> {
    check_non_negative("fees", t.fees)?;
    let (r, first) = loan_core(
        t.principal,
        t.rate_percent_per_year,
        t.payments_per_year,
        t.payments,
    )?;
    let paid = total_paid(r, t.payments, t.principal)?;
    Ok((first.payment, value(paid + t.fees)?))
}

/// Tells you which of two loans costs less, with the payment and the total cost of each.
///
/// Total cost is total paid plus fees. It is not discounted to present value: a loan with a
/// later payment is not made cheaper for that.
///
/// # Precision
/// D45 rule: caller-type computation. The payment and total paid are the values of [`schedule`] and
/// [`total_paid`], rounded once, by the final operation in `T`.
///
/// # Usage
/// Each of `a` and `b` is a [`LoanTerms`]; see [`loan_summary`] for the ranges.
/// `fees` is money, 0 or more. `cheaper` follows the total cost.
/// For a measured rate or principal see `total_paid_u`.
///
/// # Errors
/// [`Error::InvalidInput`] naming the argument (for example `fees`), with the range that
/// is permitted. [`Error::NoValue`] if a result is not finite.
///
/// # Examples
/// ```
/// use ricemath_finite_math::whole_task::{loan_compare, Cheaper, LoanTerms};
/// let t = LoanTerms { principal: 1200.0_f64, rate_percent_per_year: 0.0,
///     payments_per_year: 12, payments: 12, fees: 0.0 };
/// let u = LoanTerms { fees: 10.0, ..t };
/// assert_eq!(loan_compare(t, u).unwrap().cheaper, Cheaper::First);
/// ```
///
/// # See also
/// [`loan_summary`] gives the whole picture of one loan.
///
/// # References
///
/// Method: `docs/methods/whole_task.md#loan_compare`.
pub fn loan_compare<T: Float>(
    a: LoanTerms<T>,
    b: LoanTerms<T>,
) -> Result<LoanComparison<T>, Error> {
    let (payment_a, total_cost_a) = cost_of(&a)?;
    let (payment_b, total_cost_b) = cost_of(&b)?;
    let cheaper = if total_cost_a < total_cost_b {
        Cheaper::First
    } else if total_cost_b < total_cost_a {
        Cheaper::Second
    } else {
        Cheaper::Equal
    };
    Ok(LoanComparison {
        payment_a,
        payment_b,
        total_cost_a,
        total_cost_b,
        payment_difference: value(payment_b - payment_a)?,
        cost_difference: value(total_cost_b - total_cost_a)?,
        cheaper,
    })
}

/// The answer of [`extra_payment_effect`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtraPaymentEffect<T> {
    /// Regular payment of each period (money).
    pub payment: T,
    /// Number of payments with no extra payment.
    pub payments_before: u32,
    /// Number of payments with the extra payment.
    pub payments_after: u32,
    /// `payments_before - payments_after`.
    pub payments_saved: u32,
    /// Total interest with no extra payment (money).
    pub interest_before: T,
    /// Total interest with the extra payment (money).
    pub interest_after: T,
    /// `interest_before - interest_after` (money).
    pub interest_saved: T,
    /// Amount of the last payment with the extra payment (money).
    pub last_payment_amount: T,
}

/// Tells you how much sooner a loan ends, and how much interest you save, if you pay extra each period.
///
/// Goes through the periods: interest is balance times the period rate; when balance plus
/// interest is at most `payment + extra`, that is the last payment. At most `payments` steps.
///
/// # Precision
/// D45 rule: caller-type computation. The "before" values are those of [`schedule`] and
/// [`total_interest`]; each result is rounded once, by the final operation in `T`.
///
/// # Usage
/// `extra_payment` is money paid on top of each regular payment, 0 or more. For the other
/// arguments see [`loan_summary`]. No rounding to cents.
/// For a measured rate or principal see `total_interest_u`.
///
/// # Errors
/// [`Error::InvalidInput`] naming the argument, with the range that is permitted.
/// [`Error::NoValue`] if a result is not finite.
///
/// # Examples
/// ```
/// use ricemath_finite_math::whole_task::extra_payment_effect;
/// let e = extra_payment_effect(1200.0_f64, 0.0, 12, 12, 100.0).unwrap();
/// assert_eq!(e.payments_after, 6);
/// assert_eq!(e.payments_saved, 6);
/// ```
///
/// # See also
/// [`loan_summary`] gives the loan with no extra payment.
///
/// # References
///
/// Method: `docs/methods/whole_task.md#extra_payment_effect`.
pub fn extra_payment_effect<T: Float>(
    principal: T,
    rate_percent_per_year: T,
    payments_per_year: u32,
    payments: u32,
    extra_payment: T,
) -> Result<ExtraPaymentEffect<T>, Error> {
    check_non_negative("extra_payment", extra_payment)?;
    let (r, first) = loan_core(
        principal,
        rate_percent_per_year,
        payments_per_year,
        payments,
    )?;
    let payment = first.payment;
    let interest_before = total_interest(r, payments, principal)?;
    let pay = value(payment + extra_payment)?;
    let mut balance = principal;
    let mut interest_after = T::ZERO;
    let mut payments_after = payments;
    let mut last = T::ZERO;
    for k in 1..=payments {
        let interest = balance * r;
        interest_after = interest_after + interest;
        let due = balance + interest;
        if k == payments || due <= pay {
            payments_after = k;
            last = due;
            break;
        }
        balance = due - pay;
    }
    Ok(ExtraPaymentEffect {
        payment,
        payments_before: payments,
        payments_after,
        payments_saved: payments - payments_after,
        interest_before,
        interest_after: value(interest_after)?,
        interest_saved: value(interest_before - interest_after)?,
        last_payment_amount: value(last)?,
    })
}

/// The answer of [`savings_goal`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SavingsGoal<T> {
    /// Deposit of each period (money); 0 if the start balance reaches the target alone.
    pub deposit: T,
    /// `deposit` times the number of deposits (money).
    pub total_deposits: T,
    /// What the start balance grows to at the end (money).
    pub value_of_start: T,
    /// `target - start_balance - total_deposits` (money).
    pub interest_earned: T,
    /// True if the start balance alone reaches the target.
    pub reached_without_deposits: bool,
}

/// Tells you the deposit that reaches a savings target, with the interest earned.
///
/// `deposit = sinking_fund_payment(r, n, target - start (1+r)^n, when)`.
///
/// # Precision
/// D45 rule: caller-type computation. The deposit is the value of [`sinking_fund_payment`], rounded once, by the final operation in `T`.
///
/// # Usage
/// `target` is money above 0; `start_balance` is money, 0 or more.
/// `rate_percent_per_year` is a nominal percent from 0 to 1000; the period rate is
/// `rate / 100 / deposits_per_year`. `deposits_per_year` is 1, 2, 3, 4, 6, 12, 26 or 52;
/// `deposits` is the count, 1 to 10000. `when` is [`When::End`] or [`When::Begin`]. If the start
/// balance alone reaches the target, the deposit is 0 and `interest_earned` is
/// `value_of_start - start_balance`. No rounding to cents.
///
/// # Errors
/// [`Error::InvalidInput`] naming the argument, with the range that is permitted.
/// [`Error::NoValue`] if a result is not finite.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{whole_task::savings_goal, When};
/// let g = savings_goal(10000.0_f64, 0.0, 0.0, 12, 40, When::End).unwrap();
/// assert_eq!(g.deposit, 250.0);
/// assert_eq!(g.interest_earned, 0.0);
/// ```
///
/// # See also
/// [`sinking_fund_payment`] is the deposit for a target with no start balance.
///
/// # References
///
/// Method: `docs/methods/whole_task.md#savings_goal`.
pub fn savings_goal<T: Float>(
    target: T,
    start_balance: T,
    rate_percent_per_year: T,
    deposits_per_year: u32,
    deposits: u32,
    when: When,
) -> Result<SavingsGoal<T>, Error> {
    check_positive("target", target)?;
    check_non_negative("start_balance", start_balance)?;
    check_percent("rate_percent_per_year", rate_percent_per_year)?;
    check_frequency("deposits_per_year", deposits_per_year)?;
    check_count_range("deposits", deposits)?;
    let r = period_rate(rate_percent_per_year, deposits_per_year);
    let n = T::from_u32(deposits);
    let value_of_start = value(start_balance * (n * r.ln_1p()).exp())?;
    check_finite("target", target)?;
    let needed = target - value_of_start;
    if needed <= T::ZERO {
        return Ok(SavingsGoal {
            deposit: T::ZERO,
            total_deposits: T::ZERO,
            value_of_start,
            interest_earned: value(value_of_start - start_balance)?,
            reached_without_deposits: true,
        });
    }
    let deposit = sinking_fund_payment(r, n, needed, when)?;
    let total_deposits = value(deposit * n)?;
    Ok(SavingsGoal {
        deposit,
        total_deposits,
        value_of_start,
        interest_earned: value(target - start_balance - total_deposits)?,
        reached_without_deposits: false,
    })
}

pub use crate::rest_u::{
    ExtraPaymentEffectU, LoanComparisonU, LoanSummaryU, SavingsGoalU, extra_payment_effect_u,
    loan_compare_u, loan_summary_u, savings_goal_u,
};

#[rustfmt::skip]
#[path = "generated/whole_task.rs"]
mod forms;
pub use forms::*;
