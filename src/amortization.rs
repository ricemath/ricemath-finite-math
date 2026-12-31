//! Loan amortization with no allocation and no currency rounding.
//!
//! Closed forms use `ln_1p` and `exp_m1`; balances are computed independently
//! rather than accumulating rounding error through a recurrence.
//! Source: standard textbook formulas, spec/schedule.yaml and the companion
//! balance and totals specs; no textbook was read (locator missing).

use crate::Float;
pub use crate::amortization_u::{
    balance_after_propagate, balance_after_u, total_interest_propagate, total_interest_u,
    total_paid_propagate, total_paid_u,
};
use crate::input::{Error, check_count, check_finite, check_rate, value};

/// One payment of an amortizing loan, using the textbook sign convention.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Period<T> {
    /// Period number, starting at 1.
    pub number: u32,
    /// Payment, including interest and principal.
    pub payment: T,
    /// Interest charged on the previous balance.
    pub interest: T,
    /// Principal repaid in this period.
    pub principal: T,
    /// Balance after this payment.
    pub balance: T,
}

/// An allocation-free iterator constructed by [`schedule`].
#[derive(Clone, Debug)]
pub struct Schedule<T> {
    rate: T,
    nper: u32,
    principal: T,
    payment: T,
    completed: u32,
}

fn check_loan<T: Float>(rate: T, nper: u32, principal: T) -> Result<(), Error> {
    check_rate("rate", rate)?;
    check_finite("principal", principal)?;
    check_count("nper", nper, 1, u32::MAX)
}

fn payment<T: Float>(rate: T, nper: u32, principal: T) -> T {
    let n = T::from_u32(nper);
    if rate == T::ZERO {
        return principal / n;
    }
    let x = n * rate.ln_1p();
    if rate > T::ZERO {
        principal * (rate / -(-x).exp_m1())
    } else {
        principal * (x.exp() * (rate / x.exp_m1()))
    }
}

fn balance<T: Float>(rate: T, nper: u32, principal: T, k: u32) -> T {
    if k == nper {
        return T::ZERO;
    }
    if k == 0 {
        return principal;
    }
    let n = T::from_u32(nper);
    let remaining = T::from_u32(nper - k);
    if rate == T::ZERO {
        return principal * (remaining / n);
    }
    let l = rate.ln_1p();
    let ratio = if rate > T::ZERO {
        // Divide numerator and denominator by (1 + rate)^nper.
        (-(remaining * l)).exp_m1() / (-(n * l)).exp_m1()
    } else {
        (T::from_u32(k) * l).exp() * ((remaining * l).exp_m1() / (n * l).exp_m1())
    };
    principal * ratio
}

impl<T: Float> Iterator for Schedule<T> {
    type Item = Period<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.completed == self.nper {
            return None;
        }
        let previous = balance(self.rate, self.nper, self.principal, self.completed);
        self.completed += 1;
        let interest = self.rate * previous;
        let last = self.completed == self.nper;
        let principal = if last {
            previous
        } else {
            self.payment - interest
        };
        Some(Period {
            number: self.completed,
            payment: if last {
                previous + interest
            } else {
                self.payment
            },
            interest,
            principal,
            balance: balance(self.rate, self.nper, self.principal, self.completed),
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = (self.nper - self.completed) as usize;
        (remaining, Some(remaining))
    }
}

/// Gives you a table of a loan: for each payment, how much is interest, how much reduces the
/// loan, and what you still owe.
///
/// Construct exactly `nper` payments, with positive payments for positive principal.
///
/// Payment is `principal * rate / (1 - (1 + rate)^-nper)`, or
/// `principal / nper` at zero rate. Interest is `rate * previous_balance`;
/// the final principal part is the previous balance and the final balance is 0.
/// Source: standard textbook formula, spec/schedule.yaml (read: none, locator missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this to inspect each loan payment; use [`balance_after`] for one balance
/// or [`total_paid`] for the total without iterating. Payments occur at period end.
/// `rate` is a finite decimal rate per payment period, greater than -1;
/// `nper >= 1` counts payments, and `principal` is a finite currency amount.
/// Positive principal gives positive payments; zero and negative principal are accepted.
/// Match the rate period to the payment period, not the annual rate by default.
/// Amounts are not rounded to currency units; the final balance is exactly zero.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite `rate` or `principal`, `rate <= -1`,
/// or `nper = 0`. [`Error::NoValue`] if the payment or initial `rate * principal` is nonfinite.
///
/// # Examples
/// ```
/// use ricemath_finite_math::schedule;
/// let last = schedule(0.0_f64, 2, 100.0).unwrap().last().unwrap();
/// assert_eq!(last.balance, 0.0);
/// assert_eq!(last.payment, 50.0);
/// ```
///
/// # How it fits
///
/// [`balance_after`] gives one balance without the table. [`total_interest`] and [`total_paid`]
/// give the totals. [`ipmt`](crate::ipmt) and [`ppmt`](crate::ppmt) give one row with the sign
/// rule. For the method, see [amortization
/// schedule](https://en.wikipedia.org/wiki/Amortization_schedule).
///
/// # See also
/// [`balance_after`] computes one balance; [`total_interest`] and [`total_paid`] compute totals.
///
/// # References
///
/// Method: `docs/methods/amortization.md#schedule`.
pub fn schedule<T: Float>(rate: T, nper: u32, principal: T) -> Result<Schedule<T>, Error> {
    check_loan(rate, nper, principal)?;
    let payment = value(payment(rate, nper, principal))?;
    value(rate * principal)?;
    Ok(Schedule {
        rate,
        nper,
        principal,
        payment,
        completed: 0,
    })
}

/// Tells you how much you still owe on a loan after some payments.
///
/// Balance `principal * (1+r)^k * ((1+r)^(nper-k)-1) / ((1+r)^nper-1)`.
///
/// At rate 0 this is `principal * (nper-k) / nper`; at k = nper it is exactly 0.
/// Source: standard textbook formula, `spec/balance_after.yaml` (read: none, locator missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this for a loan balance after `k` payments without building a schedule;
/// use [`schedule`] when you need each payment's interest and principal parts.
/// `rate` is a finite decimal rate per payment period, greater than -1;
/// `nper >= 1` is the payment count and `principal` is a finite currency amount.
/// Positive principal uses the positive loan-amount convention; either sign is accepted.
/// `0 <= k <= nper`: zero returns the initial principal, `nper` returns zero.
/// Match rate and payment periods; `k` counts completed payments, not elapsed years.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite `rate` or `principal`, `rate <= -1`,
/// or `nper = 0`. `k > nper` also gives [`Error::InvalidInput`]. A nonfinite result gives [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::balance_after;
/// assert_eq!(balance_after(0.0_f64, 2, 100.0, 1).unwrap(), 50.0);
/// ```
///
/// # How it fits
///
/// [`schedule`] shows every payment. [`ppmt`](crate::ppmt) shows how much of one payment reduces
/// this balance.
///
/// # See also
/// [`schedule`] gives payment details; [`total_paid`] gives the lifetime payment sum.
///
/// # References
///
/// Method: `docs/methods/amortization.md#balance_after`.
pub fn balance_after<T: Float>(rate: T, nper: u32, principal: T, k: u32) -> Result<T, Error> {
    check_loan(rate, nper, principal)?;
    check_count("k", k, 0, nper)?;
    value(balance(rate, nper, principal, k))
}

/// Tells you how much interest you pay over the whole life of a loan.
///
/// Total interest: `nper * payment - principal`.
/// Source: standard textbook formula, `spec/total_interest.yaml` (read: none, locator missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this for a loan's lifetime interest in the same currency units as the
/// principal; use [`total_paid`] to include principal or [`schedule`] for details.
/// `rate` is a finite decimal rate per payment period, greater than -1;
/// `nper >= 1` counts payments and `principal` is finite (either sign is accepted).
/// Use positive principal for positive loan amounts and match rate to payment periods.
/// A zero rate gives zero interest; no currency rounding is applied.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite `rate` or `principal`, `rate <= -1`,
/// or `nper = 0`. A nonfinite result gives [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::total_interest;
/// assert_eq!(total_interest(0.0_f64, 2, 100.0).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// [`total_paid`] includes the principal. [`schedule`] shows the interest of each payment. For
/// the method, see [interest](https://en.wikipedia.org/wiki/Interest).
///
/// # See also
/// [`total_paid`] includes principal; [`schedule`] gives the interest for each payment.
///
/// # References
///
/// Method: `docs/methods/amortization.md#total_interest`.
pub fn total_interest<T: Float>(rate: T, nper: u32, principal: T) -> Result<T, Error> {
    check_loan(rate, nper, principal)?;
    value(T::from_u32(nper) * payment(rate, nper, principal) - principal)
}

/// Tells you the total of all payments of a loan.
///
/// Total paid: `nper * payment`.
/// Source: standard textbook formula, `spec/total_paid.yaml` (read: none, locator missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this for the sum of loan payments, including principal; use
/// [`total_interest`] for interest alone or [`schedule`] for payment details.
/// `rate` is a finite decimal rate per payment period, greater than -1;
/// `nper >= 1` counts payments and `principal` is a finite currency amount.
/// Use positive principal for positive payments; either sign is accepted.
/// Match rate and payment periods. Zero rate returns principal, not zero.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite `rate` or `principal`, `rate <= -1`,
/// or `nper = 0`. A nonfinite result gives [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::total_paid;
/// assert_eq!(total_paid(0.0_f64, 2, 100.0).unwrap(), 100.0);
/// ```
///
/// # How it fits
///
/// [`total_interest`] is the same total without the principal. [`schedule`] lists each payment.
///
/// # See also
/// [`total_interest`] excludes principal; [`schedule`] gives individual payments.
///
/// # References
///
/// Method: `docs/methods/amortization.md#total_paid`.
pub fn total_paid<T: Float>(rate: T, nper: u32, principal: T) -> Result<T, Error> {
    check_loan(rate, nper, principal)?;
    value(T::from_u32(nper) * payment(rate, nper, principal))
}

pub use crate::rest_u::schedule_u;

#[rustfmt::skip]
#[path = "generated/amortization.rs"]
mod forms;
pub use forms::*;
