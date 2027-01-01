//! Forms with a standard deviation for bonds, cash flows with times, and the whole-task calls.
//!
//! First-order rule for independent inputs. The value of each result is the plain result of the same call, bit
//! for bit. The slopes of the bond, loan and savings forms are central differences in `f64`
//! (see `numeric_slope`); the sums of discounted amounts use the derivative in closed form.

use crate::bonds::{
    Bond, bond_duration, bond_price, bond_yield, zero_coupon_price, zero_coupon_yield,
};
use crate::cash_flows::npv;
use crate::dated::{npv_dated, xnpv_dates, xnpv_with};
use crate::daycount::Date;
use crate::numeric_slope::std_devs;
use crate::uncertain::{Measured, Uncertain, UncertainError, Warning, WarningKind};
use crate::whole_task::{
    Cheaper, LoanComparison, LoanTerms, extra_payment_effect, loan_compare, loan_summary,
    savings_goal,
};
use crate::{Float, When, amortization};

/// Joins the plain results with the standard deviations of the slopes.
fn finish<T: Float, const N: usize, const M: usize>(
    plain: [T; M],
    names: [&'static str; N],
    m: [Measured<T>; N],
    g: impl Fn(&[f64; N]) -> Option<[f64; M]>,
) -> Result<[Uncertain<T>; M], UncertainError> {
    let x = m.map(|v| v.value().to_f64());
    let u = m.map(|v| v.std_dev().to_f64());
    let (s, warning) = std_devs(g, &names, &x, &u)?;
    let mut it = s.into_iter();
    Ok(plain.map(|value| Uncertain {
        value,
        std_dev: T::from_f64(it.next().unwrap_or(0.0)),
        warning,
    }))
}

fn one<T, const M: usize>(a: [T; M]) -> Result<T, UncertainError>
where
    T: Copy,
{
    a.first()
        .copied()
        .ok_or(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "no result",
        }))
}

/// Zero-coupon price with an uncertainty on `face`, `yield_rate` and `years`.
///
/// The value has the bits of [`zero_coupon_price`]. `frequency` stays plain. Gives the `near_limit`
/// warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`] where the
/// slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{bonds::zero_coupon_price_u, uncertain::Measured};
/// let p = zero_coupon_price_u(
///     Measured::exact(1000.0_f64),
///     Measured::new(0.05, 0.001).unwrap(),
///     2,
///     Measured::exact(5.0),
/// )
/// .unwrap();
/// assert!(p.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#zero_coupon_price_u`.
pub fn zero_coupon_price_u<T: Float>(
    face: Measured<T>,
    yield_rate: Measured<T>,
    frequency: u32,
    years: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = zero_coupon_price(face.value(), yield_rate.value(), frequency, years.value())?;
    let g = |x: &[f64; 3]| {
        let [f, y, t] = *x;
        zero_coupon_price::<f64>(f, y, frequency, t)
            .ok()
            .map(|v| [v])
    };
    one(finish(
        [plain],
        ["face", "yield_rate", "years"],
        [face, yield_rate, years],
        g,
    )?)
}

/// Zero-coupon yield with an uncertainty on `price`, `face` and `years`.
///
/// The value has the bits of [`zero_coupon_yield`]. `frequency` stays plain.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`zero_coupon_price_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{bonds::zero_coupon_yield_u, uncertain::Measured};
/// let y = zero_coupon_yield_u(
///     Measured::new(780.0_f64, 1.0).unwrap(),
///     Measured::exact(1000.0),
///     2,
///     Measured::exact(5.0),
/// )
/// .unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#zero_coupon_yield_u`.
pub fn zero_coupon_yield_u<T: Float>(
    price: Measured<T>,
    face: Measured<T>,
    frequency: u32,
    years: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = zero_coupon_yield(price.value(), face.value(), frequency, years.value())?;
    let g = |x: &[f64; 3]| {
        let [p, f, t] = *x;
        zero_coupon_yield::<f64>(p, f, frequency, t)
            .ok()
            .map(|v| [v])
    };
    one(finish(
        [plain],
        ["price", "face", "years"],
        [price, face, years],
        g,
    )?)
}

/// The measured real fields of a bond; `frequency` and `periods` stay plain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BondU<T> {
    /// The face value.
    pub face: Measured<T>,
    /// The coupon rate a year.
    pub coupon_rate: Measured<T>,
    /// The coupons a year.
    pub frequency: u32,
    /// The coupons left.
    pub periods: u32,
    /// The redemption value.
    pub redemption: Measured<T>,
    /// The fraction of a period to the next coupon.
    pub next_coupon_fraction: Measured<T>,
}

impl<T: Float> BondU<T> {
    fn plain(&self) -> Bond<T> {
        Bond {
            face: self.face.value(),
            coupon_rate: self.coupon_rate.value(),
            frequency: self.frequency,
            periods: self.periods,
            redemption: self.redemption.value(),
            next_coupon_fraction: self.next_coupon_fraction.value(),
        }
    }

    fn measured(&self) -> [Measured<T>; 4] {
        [
            self.face,
            self.coupon_rate,
            self.redemption,
            self.next_coupon_fraction,
        ]
    }

    fn at(&self, x: &[f64; 4]) -> Bond<f64> {
        let [face, coupon_rate, redemption, next_coupon_fraction] = *x;
        Bond {
            face,
            coupon_rate,
            frequency: self.frequency,
            periods: self.periods,
            redemption,
            next_coupon_fraction,
        }
    }
}

const BOND_NAMES: [&str; 4] = ["face", "coupon_rate", "redemption", "next_coupon_fraction"];

/// The prices of a bond with a standard deviation each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BondPriceU<T> {
    /// Price with the accrued interest.
    pub dirty: Uncertain<T>,
    /// The accrued interest.
    pub accrued: Uncertain<T>,
    /// Price without the accrued interest.
    pub clean: Uncertain<T>,
}

/// Bond price with an uncertainty on the bond fields and on `yield_rate`.
///
/// The values have the bits of [`bond_price`]. The three results come from the same inputs, so their errors
/// are correlated; each standard deviation stands alone.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`zero_coupon_price_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{bonds::{bond_price_u, BondU}, uncertain::Measured};
/// let bond = BondU {
///     face: Measured::exact(1000.0_f64),
///     coupon_rate: Measured::exact(0.06),
///     frequency: 2,
///     periods: 10,
///     redemption: Measured::exact(1000.0),
///     next_coupon_fraction: Measured::exact(1.0),
/// };
/// let p = bond_price_u(&bond, Measured::new(0.05, 0.001).unwrap()).unwrap();
/// assert!(p.dirty.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#bond_price_u`.
pub fn bond_price_u<T: Float>(
    bond: &BondU<T>,
    yield_rate: Measured<T>,
) -> Result<BondPriceU<T>, UncertainError> {
    let p = bond_price(&bond.plain(), yield_rate.value())?;
    let [a, b, c, d] = bond.measured();
    let g = |x: &[f64; 5]| {
        let [f, cr, r, w, y] = *x;
        let r = bond_price::<f64>(&bond.at(&[f, cr, r, w]), y).ok()?;
        Some([r.dirty, r.accrued, r.clean])
    };
    let names = [
        BOND_NAMES[0],
        BOND_NAMES[1],
        BOND_NAMES[2],
        BOND_NAMES[3],
        "yield_rate",
    ];
    let [dirty, accrued, clean] = finish(
        [p.dirty, p.accrued, p.clean],
        names,
        [a, b, c, d, yield_rate],
        g,
    )?;
    Ok(BondPriceU {
        dirty,
        accrued,
        clean,
    })
}

/// Bond yield with an uncertainty on the bond fields and on `dirty_price`.
///
/// The value has the bits of [`bond_yield`]. The slope is that of the root, found with the iteration of the
/// plain call; where the iteration noise hides the slope the form gives `Unavailable`.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`zero_coupon_price_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{bonds::{bond_yield_u, BondU}, uncertain::Measured};
/// let bond = BondU {
///     face: Measured::exact(1000.0_f64),
///     coupon_rate: Measured::exact(0.06),
///     frequency: 2,
///     periods: 10,
///     redemption: Measured::exact(1000.0),
///     next_coupon_fraction: Measured::exact(1.0),
/// };
/// let y = bond_yield_u(Measured::new(1040.0, 1.0).unwrap(), &bond).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#bond_yield_u`.
pub fn bond_yield_u<T: Float>(
    dirty_price: Measured<T>,
    bond: &BondU<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = bond_yield(dirty_price.value(), &bond.plain())?;
    let [a, b, c, d] = bond.measured();
    let g = |x: &[f64; 5]| {
        let [p, f, cr, r, w] = *x;
        bond_yield::<f64>(p, &bond.at(&[f, cr, r, w]))
            .ok()
            .map(|v| [v])
    };
    let names = [
        "dirty_price",
        BOND_NAMES[0],
        BOND_NAMES[1],
        BOND_NAMES[2],
        BOND_NAMES[3],
    ];
    one(finish([plain], names, [dirty_price, a, b, c, d], g)?)
}

/// The durations of a bond with a standard deviation each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BondDurationU<T> {
    /// The Macaulay duration in years.
    pub macaulay: Uncertain<T>,
    /// The modified duration in years.
    pub modified: Uncertain<T>,
    /// The convexity in years squared.
    pub convexity: Uncertain<T>,
    /// The price change for one basis point.
    pub price_change_1bp: Uncertain<T>,
}

/// Bond duration with an uncertainty on the bond fields and on `yield_rate`.
///
/// The values have the bits of [`bond_duration`].
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`zero_coupon_price_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{bonds::{bond_duration_u, BondU}, uncertain::Measured};
/// let bond = BondU {
///     face: Measured::exact(1000.0_f64),
///     coupon_rate: Measured::exact(0.06),
///     frequency: 2,
///     periods: 10,
///     redemption: Measured::exact(1000.0),
///     next_coupon_fraction: Measured::exact(1.0),
/// };
/// let d = bond_duration_u(&bond, Measured::new(0.05, 0.001).unwrap()).unwrap();
/// assert!(d.macaulay.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#bond_duration_u`.
pub fn bond_duration_u<T: Float>(
    bond: &BondU<T>,
    yield_rate: Measured<T>,
) -> Result<BondDurationU<T>, UncertainError> {
    let p = bond_duration(&bond.plain(), yield_rate.value())?;
    let [a, b, c, d] = bond.measured();
    let g = |x: &[f64; 5]| {
        let [f, cr, r, w, y] = *x;
        let r = bond_duration::<f64>(&bond.at(&[f, cr, r, w]), y).ok()?;
        Some([r.macaulay, r.modified, r.convexity, r.price_change_1bp])
    };
    let names = [
        BOND_NAMES[0],
        BOND_NAMES[1],
        BOND_NAMES[2],
        BOND_NAMES[3],
        "yield_rate",
    ];
    let [macaulay, modified, convexity, price_change_1bp] = finish(
        [p.macaulay, p.modified, p.convexity, p.price_change_1bp],
        names,
        [a, b, c, d, yield_rate],
        g,
    )?;
    Ok(BondDurationU {
        macaulay,
        modified,
        convexity,
        price_change_1bp,
    })
}

fn first<T: Float>(r: T, nper: u32, p: T) -> Option<T> {
    amortization::schedule(r, nper, p)
        .ok()?
        .next()
        .map(|q| q.payment)
}

/// Payment of a loan schedule with an uncertainty on `rate` and `principal`.
///
/// The value is the payment of the first period of [`amortization::schedule`]. `nper` stays plain.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`zero_coupon_price_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{amortization::schedule_u, uncertain::Measured};
/// let p = schedule_u(Measured::new(0.01_f64, 0.001).unwrap(), 12, Measured::exact(1000.0)).unwrap();
/// assert!(p.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#schedule_u`.
pub fn schedule_u<T: Float>(
    rate: Measured<T>,
    nper: u32,
    principal: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = first(rate.value(), nper, principal.value()).ok_or_else(|| {
        amortization::schedule(rate.value(), nper, principal.value())
            .err()
            .map_or(
                UncertainError::Unavailable(crate::uncertain::Unavailable {
                    reason: "no payment",
                }),
                UncertainError::Plain,
            )
    })?;
    let g = |x: &[f64; 2]| {
        let [r, p] = *x;
        first::<f64>(r, nper, p).map(|v| [v])
    };
    one(finish(
        [plain],
        ["rate", "principal"],
        [rate, principal],
        g,
    )?)
}

/// The results of [`loan_summary`] with a real value, each with a standard deviation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoanSummaryU<T> {
    /// Payment of each period.
    pub payment: Uncertain<T>,
    /// Sum of all payments.
    pub total_paid: Uncertain<T>,
    /// Sum of all interest.
    pub total_interest: Uncertain<T>,
    /// Interest in the first payment.
    pub first_interest: Uncertain<T>,
    /// Principal in the first payment.
    pub first_principal: Uncertain<T>,
}

/// Loan summary with an uncertainty on `principal` and `rate_percent_per_year`.
///
/// The values have the bits of [`loan_summary`]. The counts and the first date stay plain.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`zero_coupon_price_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{whole_task::loan_summary_u, uncertain::Measured};
/// let s = loan_summary_u(
///     Measured::exact(10000.0_f64),
///     Measured::new(6.0, 0.1).unwrap(),
///     12,
///     24,
///     (2026, 1, 1),
/// )
/// .unwrap();
/// assert!(s.payment.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#loan_summary_u`.
pub fn loan_summary_u<T: Float>(
    principal: Measured<T>,
    rate_percent_per_year: Measured<T>,
    payments_per_year: u32,
    payments: u32,
    first_payment: Date,
) -> Result<LoanSummaryU<T>, UncertainError> {
    let s = loan_summary(
        principal.value(),
        rate_percent_per_year.value(),
        payments_per_year,
        payments,
        first_payment,
    )?;
    let g = |x: &[f64; 2]| {
        let [p, r] = *x;
        let s = loan_summary::<f64>(p, r, payments_per_year, payments, first_payment).ok()?;
        Some([
            s.payment,
            s.total_paid,
            s.total_interest,
            s.first_interest,
            s.first_principal,
        ])
    };
    let [
        payment,
        total_paid,
        total_interest,
        first_interest,
        first_principal,
    ] = finish(
        [
            s.payment,
            s.total_paid,
            s.total_interest,
            s.first_interest,
            s.first_principal,
        ],
        ["principal", "rate_percent_per_year"],
        [principal, rate_percent_per_year],
        g,
    )?;
    Ok(LoanSummaryU {
        payment,
        total_paid,
        total_interest,
        first_interest,
        first_principal,
    })
}

/// The real results of [`extra_payment_effect`], each with a standard deviation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtraPaymentEffectU<T> {
    /// Regular payment of each period.
    pub payment: Uncertain<T>,
    /// Total interest with no extra payment.
    pub interest_before: Uncertain<T>,
    /// Total interest with the extra payment.
    pub interest_after: Uncertain<T>,
    /// Interest saved.
    pub interest_saved: Uncertain<T>,
    /// Amount of the last payment with the extra payment.
    pub last_payment_amount: Uncertain<T>,
}

/// Extra payment effect with an uncertainty on `principal`, `rate_percent_per_year` and `extra_payment`.
///
/// The values have the bits of [`extra_payment_effect`]. The number of payments is a step function of the
/// inputs: at a step the form gives `Unavailable` and never a wrong number.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`zero_coupon_price_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{whole_task::extra_payment_effect_u, uncertain::Measured};
/// let e = extra_payment_effect_u(
///     Measured::exact(10000.0_f64),
///     Measured::new(6.0, 0.1).unwrap(),
///     12,
///     24,
///     Measured::exact(50.0),
/// )
/// .unwrap();
/// assert!(e.payment.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#extra_payment_effect_u`.
pub fn extra_payment_effect_u<T: Float>(
    principal: Measured<T>,
    rate_percent_per_year: Measured<T>,
    payments_per_year: u32,
    payments: u32,
    extra_payment: Measured<T>,
) -> Result<ExtraPaymentEffectU<T>, UncertainError> {
    let e = extra_payment_effect(
        principal.value(),
        rate_percent_per_year.value(),
        payments_per_year,
        payments,
        extra_payment.value(),
    )?;
    let g = |x: &[f64; 3]| {
        let [p, r, extra] = *x;
        let e = extra_payment_effect::<f64>(p, r, payments_per_year, payments, extra).ok()?;
        Some([
            e.payment,
            e.interest_before,
            e.interest_after,
            e.interest_saved,
            e.last_payment_amount,
        ])
    };
    let [
        payment,
        interest_before,
        interest_after,
        interest_saved,
        last_payment_amount,
    ] = finish(
        [
            e.payment,
            e.interest_before,
            e.interest_after,
            e.interest_saved,
            e.last_payment_amount,
        ],
        ["principal", "rate_percent_per_year", "extra_payment"],
        [principal, rate_percent_per_year, extra_payment],
        g,
    )?;
    Ok(ExtraPaymentEffectU {
        payment,
        interest_before,
        interest_after,
        interest_saved,
        last_payment_amount,
    })
}

/// The real results of [`savings_goal`], each with a standard deviation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SavingsGoalU<T> {
    /// Deposit of each period.
    pub deposit: Uncertain<T>,
    /// Deposit times the number of deposits.
    pub total_deposits: Uncertain<T>,
    /// What the start balance grows to at the end.
    pub value_of_start: Uncertain<T>,
    /// Interest earned.
    pub interest_earned: Uncertain<T>,
}

/// Savings goal with an uncertainty on `target`, `start_balance` and `rate_percent_per_year`.
///
/// The values have the bits of [`savings_goal`]. At the point where the start balance alone reaches the
/// target the deposit has a corner: there the form gives `Unavailable`.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`zero_coupon_price_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{whole_task::savings_goal_u, uncertain::Measured, When};
/// let s = savings_goal_u(
///     Measured::new(10000.0_f64, 10.0).unwrap(),
///     Measured::exact(1000.0),
///     Measured::new(5.0, 0.1).unwrap(),
///     12,
///     60,
///     When::End,
/// )
/// .unwrap();
/// assert!(s.deposit.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#savings_goal_u`.
pub fn savings_goal_u<T: Float>(
    target: Measured<T>,
    start_balance: Measured<T>,
    rate_percent_per_year: Measured<T>,
    deposits_per_year: u32,
    deposits: u32,
    when: When,
) -> Result<SavingsGoalU<T>, UncertainError> {
    let s = savings_goal(
        target.value(),
        start_balance.value(),
        rate_percent_per_year.value(),
        deposits_per_year,
        deposits,
        when,
    )?;
    let g = |x: &[f64; 3]| {
        let [t, b, r] = *x;
        let s = savings_goal::<f64>(t, b, r, deposits_per_year, deposits, when).ok()?;
        Some([
            s.deposit,
            s.total_deposits,
            s.value_of_start,
            s.interest_earned,
        ])
    };
    let [deposit, total_deposits, value_of_start, interest_earned] = finish(
        [
            s.deposit,
            s.total_deposits,
            s.value_of_start,
            s.interest_earned,
        ],
        ["target", "start_balance", "rate_percent_per_year"],
        [target, start_balance, rate_percent_per_year],
        g,
    )?;
    Ok(SavingsGoalU {
        deposit,
        total_deposits,
        value_of_start,
        interest_earned,
    })
}

/// Standard deviation of `sum a_k (1 + r)^-t_k` for independent `a_k` and `r`.
fn sum_u<T: Float>(
    plain: T,
    rate: Measured<T>,
    amounts: &[T],
    amount_std_devs: &[T],
    time: impl Fn(usize) -> f64,
) -> Result<Uncertain<T>, UncertainError> {
    if amounts.len() != amount_std_devs.len() {
        return Err(UncertainError::BadStdDev {
            input: "amount_std_devs",
        });
    }
    if amount_std_devs
        .iter()
        .any(|s| !s.is_finite() || s.to_f64() < 0.0)
    {
        return Err(UncertainError::BadStdDev {
            input: "amount_std_devs",
        });
    }
    let base = 1.0 + rate.value().to_f64();
    let mut var_amounts = 0.0_f64;
    let mut slope_rate = 0.0_f64;
    for (k, (a, s)) in amounts.iter().zip(amount_std_devs).enumerate() {
        let t = time(k);
        let disc = libm::pow(base, -t);
        var_amounts = libm::hypot(var_amounts, s.to_f64() * disc);
        slope_rate -= t * a.to_f64() * disc / base;
    }
    let sd = libm::hypot(var_amounts, slope_rate * rate.std_dev().to_f64());
    if !sd.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "no single finite slope at this input",
        }));
    }
    let warning = (rate.std_dev().to_f64() > 0.0 && base - 2.0 * rate.std_dev().to_f64() <= 0.0)
        .then_some(Warning {
            kind: WarningKind::NearLimit,
            input: "rate",
        });
    Ok(Uncertain {
        value: plain,
        std_dev: T::from_f64(sd),
        warning,
    })
}

/// Net present value with an uncertainty on `rate` and on each value.
///
/// The value has the bits of [`npv`]. `value_std_devs` has one standard deviation for each value.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadStdDev`] for a bad or missing standard deviation; the plain error otherwise.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{cash_flows::npv_u, uncertain::Measured};
/// let v = npv_u(Measured::new(0.1_f64, 0.01).unwrap(), &[-100.0, 60.0, 60.0], &[1.0, 1.0, 1.0]).unwrap();
/// assert!(v.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#npv_u`.
pub fn npv_u<T: Float>(
    rate: Measured<T>,
    values: &[T],
    value_std_devs: &[T],
) -> Result<Uncertain<T>, UncertainError> {
    let plain = npv(rate.value(), values)?;
    sum_u(plain, rate, values, value_std_devs, |k| {
        f64::from(u32::try_from(k).unwrap_or(u32::MAX))
    })
}

/// Net present value at times in years with an uncertainty on `rate` and on each amount.
///
/// The value has the bits of [`npv_dated`]. The times are exact.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`npv_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{dated::npv_dated_u, uncertain::Measured};
/// let v = npv_dated_u(Measured::new(0.1_f64, 0.01).unwrap(), &[-100.0, 110.0], &[1.0, 1.0], &[0.0, 1.0]).unwrap();
/// assert!(v.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#npv_dated_u`.
pub fn npv_dated_u<T: Float>(
    rate: Measured<T>,
    amounts: &[T],
    amount_std_devs: &[T],
    times: &[T],
) -> Result<Uncertain<T>, UncertainError> {
    let plain = npv_dated(rate.value(), amounts, times)?;
    sum_u(plain, rate, amounts, amount_std_devs, |k| {
        times.get(k).map_or(0.0, |t| t.to_f64())
    })
}

/// Like [`xnpv_with`], with an uncertainty on `rate` and on each amount.
///
/// The value has the bits of [`xnpv_with`]. `work` is filled with the times in years.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`npv_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{dated::xnpv_with_u, uncertain::Measured};
/// let mut w = [0.0_f64; 2];
/// let v = xnpv_with_u(Measured::new(0.1_f64, 0.01).unwrap(), &[-100.0, 110.0], &[1.0, 1.0], &[0, 360], 360.0, &mut w).unwrap();
/// assert!(v.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#xnpv_with_u`.
pub fn xnpv_with_u<T: Float>(
    rate: Measured<T>,
    amounts: &[T],
    amount_std_devs: &[T],
    day_numbers: &[i64],
    year_days: T,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let plain = xnpv_with(rate.value(), amounts, day_numbers, year_days, work)?;
    let times: &[T] = work;
    sum_u(plain, rate, amounts, amount_std_devs, |k| {
        times.get(k).map_or(0.0, |t| t.to_f64())
    })
}

/// Like [`xnpv_dates`], with an uncertainty on `rate` and on each amount.
///
/// The value has the bits of [`xnpv_dates`]. `work` is filled with the times in years.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The value is the plain result; the slopes run in `f64`, and the standard deviation is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`npv_u`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{dated::xnpv_dates_u, uncertain::Measured};
/// let mut w = [0.0_f64; 2];
/// let v = xnpv_dates_u(Measured::new(0.1_f64, 0.01).unwrap(), &[-100.0, 110.0], &[1.0, 1.0], &[(2026, 1, 1), (2027, 1, 1)], &mut w).unwrap();
/// assert!(v.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#xnpv_dates_u`.
pub fn xnpv_dates_u<T: Float>(
    rate: Measured<T>,
    amounts: &[T],
    amount_std_devs: &[T],
    dates: &[Date],
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let plain = xnpv_dates(rate.value(), amounts, dates, work)?;
    let times: &[T] = work;
    sum_u(plain, rate, amounts, amount_std_devs, |k| {
        times.get(k).map_or(0.0, |t| t.to_f64())
    })
}

/// The six real outputs of a loan comparison, each with a standard deviation.
///
/// `cheaper` is the plain classification at the nominal inputs, not a probability.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoanComparisonU<T> {
    /// Payment of loan a.
    pub payment_a: Uncertain<T>,
    /// Payment of loan b.
    pub payment_b: Uncertain<T>,
    /// Total paid plus fees of loan a.
    pub total_cost_a: Uncertain<T>,
    /// Total paid plus fees of loan b.
    pub total_cost_b: Uncertain<T>,
    /// Payment of b minus payment of a.
    pub payment_difference: Uncertain<T>,
    /// Cost of b minus cost of a.
    pub cost_difference: Uncertain<T>,
    /// Classification at the nominal inputs; it has no standard deviation.
    pub cheaper: Cheaper,
}

fn comparison_fields<T>(s: LoanComparison<T>) -> [T; 6] {
    [
        s.payment_a,
        s.payment_b,
        s.total_cost_a,
        s.total_cost_b,
        s.payment_difference,
        s.cost_difference,
    ]
}

fn plain_terms<T: Float>(t: LoanTerms<Measured<T>>) -> LoanTerms<T> {
    LoanTerms {
        principal: t.principal.value(),
        rate_percent_per_year: t.rate_percent_per_year.value(),
        payments_per_year: t.payments_per_year,
        payments: t.payments,
        fees: t.fees.value(),
    }
}

/// Loan comparison with independent measured principals, annual percent rates and fees.
///
/// The six values have the bits of [`loan_compare`]. Counts stay exact. The `cheaper` field
/// is the plain classification at the nominal values; no probability of being cheaper is computed.
/// Output fields can be correlated; do not combine their standard deviations as independent inputs.
///
/// # Usage
/// Supply `LoanTerms<Measured<T>>`; an exact real input has standard deviation zero.
/// Money uses one currency, rates are percent per year, and counts are those of the plain call.
///
/// # Precision
/// D45 rule: caller-type computation. Values come from the plain call in `T`; slopes use
/// central differences in `f64`, and each standard deviation is rounded once to `T`.
///
/// # Errors
/// [`UncertainError::Plain`] for invalid loan terms or a nonfinite plain result;
/// [`UncertainError::Unavailable`] if a real output has no single finite slope.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{whole_task::{LoanTerms, loan_compare_u}, uncertain::Measured};
/// let a = LoanTerms {
///     principal: Measured::new(10000.0_f64, 10.0).unwrap(),
///     rate_percent_per_year: Measured::exact(6.0),
///     payments_per_year: 12, payments: 24, fees: Measured::exact(50.0),
/// };
/// let b = LoanTerms { fees: Measured::exact(100.0), ..a };
/// let result = loan_compare_u(a, b).unwrap();
/// assert!(result.total_cost_a.std_dev > 0.0);
/// ```
///
/// # See also
/// [`loan_compare`] and [`loan_summary_u`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest_2.md#loan_compare_u`.
pub fn loan_compare_u<T: Float>(
    a: LoanTerms<Measured<T>>,
    b: LoanTerms<Measured<T>>,
) -> Result<LoanComparisonU<T>, UncertainError> {
    let plain = loan_compare(plain_terms(a), plain_terms(b))?;
    let g = |x: &[f64; 6]| {
        let [principal_a, rate_a, fees_a, principal_b, rate_b, fees_b] = *x;
        loan_compare(
            LoanTerms {
                principal: principal_a,
                rate_percent_per_year: rate_a,
                payments_per_year: a.payments_per_year,
                payments: a.payments,
                fees: fees_a,
            },
            LoanTerms {
                principal: principal_b,
                rate_percent_per_year: rate_b,
                payments_per_year: b.payments_per_year,
                payments: b.payments,
                fees: fees_b,
            },
        )
        .ok()
        .map(comparison_fields)
    };
    let [
        payment_a,
        payment_b,
        total_cost_a,
        total_cost_b,
        payment_difference,
        cost_difference,
    ] = finish(
        comparison_fields(plain),
        [
            "a.principal",
            "a.rate_percent_per_year",
            "a.fees",
            "b.principal",
            "b.rate_percent_per_year",
            "b.fees",
        ],
        [
            a.principal,
            a.rate_percent_per_year,
            a.fees,
            b.principal,
            b.rate_percent_per_year,
            b.fees,
        ],
        g,
    )?;
    Ok(LoanComparisonU {
        payment_a,
        payment_b,
        total_cost_a,
        total_cost_b,
        payment_difference,
        cost_difference,
        cheaper: plain.cheaper,
    })
}
