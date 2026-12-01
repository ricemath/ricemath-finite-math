//! Loan amortization with no allocation and no currency rounding.
//!
//! Closed forms use `ln_1p` and `exp_m1`; balances are computed independently
//! rather than accumulating rounding error through a recurrence.
//! Source: standard textbook formulas, spec/schedule.yaml and the companion
//! balance and totals specs; no textbook was read (locator missing).

use crate::Float;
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

/// Construct exactly `nper` payments, with positive payments for positive principal.
///
/// Payment is `principal * rate / (1 - (1 + rate)^-nper)`, or
/// `principal / nper` at zero rate. Interest is `rate * previous_balance`;
/// the final principal part is the previous balance and the final balance is 0.
/// Source: standard textbook formula, spec/schedule.yaml (read: none, locator missing).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite principal, a nonfinite rate
/// or rate <= -1, or nper = 0; [`Error::NoValue`] for nonfinite payment or interest.
///
/// ```
/// use ricemath_finite_math::amortization::schedule;
/// let last = schedule(0.0_f64, 2, 100.0).unwrap().last().unwrap();
/// assert_eq!(last.balance, 0.0);
/// assert_eq!(last.payment, 50.0);
/// ```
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

/// Balance `principal * (1+r)^k * ((1+r)^(nper-k)-1) / ((1+r)^nper-1)`.
///
/// At rate 0 this is `principal * (nper-k) / nper`; at k = nper it is exactly 0.
/// Source: standard textbook formula, `spec/balance_after.yaml` (read: none, locator missing).
///
/// # Errors
/// The input rules of [`schedule`] apply; k > nper gives [`Error::InvalidInput`]
/// with name `k`. A nonfinite result gives [`Error::NoValue`].
///
/// ```
/// use ricemath_finite_math::amortization::balance_after;
/// assert_eq!(balance_after(0.0_f64, 2, 100.0, 1).unwrap(), 50.0);
/// ```
pub fn balance_after<T: Float>(rate: T, nper: u32, principal: T, k: u32) -> Result<T, Error> {
    check_loan(rate, nper, principal)?;
    check_count("k", k, 0, nper)?;
    value(balance(rate, nper, principal, k))
}

/// Total interest: `nper * payment - principal`.
/// Source: standard textbook formula, `spec/total_interest.yaml` (read: none, locator missing).
///
/// # Errors
/// The input rules of [`schedule`] apply. A nonfinite result gives [`Error::NoValue`].
///
/// ```
/// use ricemath_finite_math::amortization::total_interest;
/// assert_eq!(total_interest(0.0_f64, 2, 100.0).unwrap(), 0.0);
/// ```
pub fn total_interest<T: Float>(rate: T, nper: u32, principal: T) -> Result<T, Error> {
    check_loan(rate, nper, principal)?;
    value(T::from_u32(nper) * payment(rate, nper, principal) - principal)
}

/// Total paid: `nper * payment`.
/// Source: standard textbook formula, `spec/total_paid.yaml` (read: none, locator missing).
///
/// # Errors
/// The input rules of [`schedule`] apply. A nonfinite result gives [`Error::NoValue`].
///
/// ```
/// use ricemath_finite_math::amortization::total_paid;
/// assert_eq!(total_paid(0.0_f64, 2, 100.0).unwrap(), 100.0);
/// ```
pub fn total_paid<T: Float>(rate: T, nper: u32, principal: T) -> Result<T, Error> {
    check_loan(rate, nper, principal)?;
    value(T::from_u32(nper) * payment(rate, nper, principal))
}
