//! C exports of the whole-task functions (`ricemath_finite_math::whole_task`): one call, one record.
//! Results are written to a struct; the schedule is not in the record (use `rm_finite_schedule`).
//! A date is three values: year, month, day. A cheaper loan is an `int32_t` constant.
use super::{
    Fault, RM_FINITE_INVALID_INPUT, RM_FINITE_NULL_POINTER, RM_FINITE_PANIC, RmFiniteErrorDetail,
    fault_of, finish, make_code, when_from_code,
};
use core::panic::AssertUnwindSafe;
use ricemath_finite_math::Error;
use ricemath_finite_math::whole_task::{self, Cheaper, LoanTerms};
use std::panic::catch_unwind;

/// First loan is cheaper.
pub const RM_FINITE_CHEAPER_FIRST: i32 = 0;
/// Second loan is cheaper.
pub const RM_FINITE_CHEAPER_SECOND: i32 = 1;
/// The total costs are equal.
pub const RM_FINITE_CHEAPER_EQUAL: i32 = 2;

/// Terms of one loan (`rm_finite_loan_terms`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RmFiniteLoanTerms {
    /// Amount borrowed.
    pub principal: f64,
    /// Nominal rate in percent a year.
    pub rate_percent_per_year: f64,
    /// Payments a year.
    pub payments_per_year: u32,
    /// Number of payments.
    pub payments: u32,
    /// Fees paid once.
    pub fees: f64,
}

/// Result of `rm_finite_loan_summary`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RmFiniteLoanSummaryResult {
    /// Payment of each period.
    pub payment: f64,
    /// Sum of all payments.
    pub total_paid: f64,
    /// Sum of all interest.
    pub total_interest: f64,
    /// Interest in the first payment.
    pub first_interest: f64,
    /// Principal in the first payment.
    pub first_principal: f64,
    /// Year of the last payment.
    pub last_year: i32,
    /// Month of the last payment (1 to 12).
    pub last_month: u32,
    /// Day of the last payment.
    pub last_day: u32,
}

/// Result of `rm_finite_loan_compare`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RmFiniteLoanComparison {
    /// Payment of loan a.
    pub payment_a: f64,
    /// Payment of loan b.
    pub payment_b: f64,
    /// Total cost of loan a.
    pub total_cost_a: f64,
    /// Total cost of loan b.
    pub total_cost_b: f64,
    /// `payment_b - payment_a`.
    pub payment_difference: f64,
    /// `total_cost_b - total_cost_a`.
    pub cost_difference: f64,
    /// One of the `RM_FINITE_CHEAPER_*` constants.
    pub cheaper: i32,
}

/// Result of `rm_finite_extra_payment_effect`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RmFiniteExtraPaymentEffectResult {
    /// Regular payment.
    pub payment: f64,
    /// Payments without the extra amount.
    pub payments_before: u32,
    /// Payments with the extra amount.
    pub payments_after: u32,
    /// `payments_before - payments_after`.
    pub payments_saved: u32,
    /// Interest without the extra amount.
    pub interest_before: f64,
    /// Interest with the extra amount.
    pub interest_after: f64,
    /// `interest_before - interest_after`.
    pub interest_saved: f64,
    /// Amount of the last payment.
    pub last_payment_amount: f64,
}

/// Result of `rm_finite_savings_goal`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RmFiniteSavingsGoalResult {
    /// Deposit of each period.
    pub deposit: f64,
    /// Sum of all deposits.
    pub total_deposits: f64,
    /// What the start balance grows to.
    pub value_of_start: f64,
    /// Interest earned.
    pub interest_earned: f64,
    /// 1 if the start balance alone reaches the target, else 0.
    pub reached_without_deposits: i32,
}

fn fail(code: i32, field: &'static str, reason: &'static str) -> Fault {
    Fault {
        code,
        field,
        reason,
        ..fault_of(&Error::Singular, &[])
    }
}

fn null(name: &'static str, args: &[&str]) -> Fault {
    fail(
        make_code(RM_FINITE_NULL_POINTER, Some(name), args),
        name,
        "the pointer is null",
    )
}

fn guard(f: impl FnOnce() -> Result<(), Fault>) -> Result<(), Fault> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => Err(fail(
            RM_FINITE_PANIC,
            "",
            "the library had an internal error",
        )),
    }
}

fn terms_of(
    p: *const RmFiniteLoanTerms,
    name: &'static str,
    args: &[&str],
) -> Result<LoanTerms<f64>, Fault> {
    if p.is_null() {
        return Err(null(name, args));
    }
    // SAFETY: non-null; the caller promises a valid struct.
    let t = unsafe { *p };
    Ok(LoanTerms {
        principal: t.principal,
        rate_percent_per_year: t.rate_percent_per_year,
        payments_per_year: t.payments_per_year,
        payments: t.payments,
        fees: t.fees,
    })
}

fn out_ref<'a, T>(p: *mut T, args: &[&str]) -> Result<&'a mut T, Fault> {
    if p.is_null() {
        Err(null("out", args))
    } else {
        // SAFETY: non-null; the caller promises one writable struct.
        Ok(unsafe { &mut *p })
    }
}

const SUMMARY_ARGS: &[&str] = &[
    "principal",
    "rate_percent_per_year",
    "payments_per_year",
    "payments",
    "year",
    "month",
    "day",
    "out",
];

/// `whole_task::loan_summary` (the schedule is not in the record).
/// # Safety
/// `out` is null or one writable struct; `detail` is null or one writable struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_finite_loan_summary(
    principal: f64,
    rate_percent_per_year: f64,
    payments_per_year: u32,
    payments: u32,
    year: i32,
    month: u32,
    day: u32,
    out: *mut RmFiniteLoanSummaryResult,
    detail: *mut RmFiniteErrorDetail,
) -> i32 {
    let r = guard(|| {
        let o = out_ref(out, SUMMARY_ARGS)?;
        let s = whole_task::loan_summary(
            principal,
            rate_percent_per_year,
            payments_per_year,
            payments,
            (year, month, day),
        )
        .map_err(|e| fault_of(&e, SUMMARY_ARGS))?;
        *o = RmFiniteLoanSummaryResult {
            payment: s.payment,
            total_paid: s.total_paid,
            total_interest: s.total_interest,
            first_interest: s.first_interest,
            first_principal: s.first_principal,
            last_year: s.last_payment.0,
            last_month: s.last_payment.1,
            last_day: s.last_payment.2,
        };
        Ok(())
    });
    finish(r, detail)
}

const COMPARE_ARGS: &[&str] = &["a", "b", "out"];

/// `whole_task::loan_compare`.
/// # Safety
/// `a` and `b` are null or readable structs; `out` and `detail` as above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_finite_loan_compare(
    a: *const RmFiniteLoanTerms,
    b: *const RmFiniteLoanTerms,
    out: *mut RmFiniteLoanComparison,
    detail: *mut RmFiniteErrorDetail,
) -> i32 {
    let r = guard(|| {
        let ta = terms_of(a, "a", COMPARE_ARGS)?;
        let tb = terms_of(b, "b", COMPARE_ARGS)?;
        let o = out_ref(out, COMPARE_ARGS)?;
        let c = whole_task::loan_compare(ta, tb).map_err(|e| fault_of(&e, COMPARE_ARGS))?;
        *o = RmFiniteLoanComparison {
            payment_a: c.payment_a,
            payment_b: c.payment_b,
            total_cost_a: c.total_cost_a,
            total_cost_b: c.total_cost_b,
            payment_difference: c.payment_difference,
            cost_difference: c.cost_difference,
            cheaper: match c.cheaper {
                Cheaper::First => RM_FINITE_CHEAPER_FIRST,
                Cheaper::Second => RM_FINITE_CHEAPER_SECOND,
                Cheaper::Equal => RM_FINITE_CHEAPER_EQUAL,
            },
        };
        Ok(())
    });
    finish(r, detail)
}

const EXTRA_ARGS: &[&str] = &[
    "principal",
    "rate_percent_per_year",
    "payments_per_year",
    "payments",
    "extra_payment",
    "out",
];

/// `whole_task::extra_payment_effect`.
/// # Safety
/// `out` and `detail` as above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_finite_extra_payment_effect(
    principal: f64,
    rate_percent_per_year: f64,
    payments_per_year: u32,
    payments: u32,
    extra_payment: f64,
    out: *mut RmFiniteExtraPaymentEffectResult,
    detail: *mut RmFiniteErrorDetail,
) -> i32 {
    let r = guard(|| {
        let o = out_ref(out, EXTRA_ARGS)?;
        let e = whole_task::extra_payment_effect(
            principal,
            rate_percent_per_year,
            payments_per_year,
            payments,
            extra_payment,
        )
        .map_err(|e| fault_of(&e, EXTRA_ARGS))?;
        *o = RmFiniteExtraPaymentEffectResult {
            payment: e.payment,
            payments_before: e.payments_before,
            payments_after: e.payments_after,
            payments_saved: e.payments_saved,
            interest_before: e.interest_before,
            interest_after: e.interest_after,
            interest_saved: e.interest_saved,
            last_payment_amount: e.last_payment_amount,
        };
        Ok(())
    });
    finish(r, detail)
}

const GOAL_ARGS: &[&str] = &[
    "target",
    "start_balance",
    "rate_percent_per_year",
    "deposits_per_year",
    "deposits",
    "when",
    "out",
];

/// `whole_task::savings_goal`; `when` is `RM_FINITE_WHEN_END` or `RM_FINITE_WHEN_BEGIN`.
/// # Safety
/// `out` and `detail` as above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_finite_savings_goal(
    target: f64,
    start_balance: f64,
    rate_percent_per_year: f64,
    deposits_per_year: u32,
    deposits: u32,
    when: i32,
    out: *mut RmFiniteSavingsGoalResult,
    detail: *mut RmFiniteErrorDetail,
) -> i32 {
    let r = guard(|| {
        let o = out_ref(out, GOAL_ARGS)?;
        let w = when_from_code(when).ok_or_else(|| {
            fail(
                make_code(RM_FINITE_INVALID_INPUT, Some("when"), GOAL_ARGS),
                "when",
                "must be 0 (end) or 1 (begin)",
            )
        })?;
        let g = whole_task::savings_goal(
            target,
            start_balance,
            rate_percent_per_year,
            deposits_per_year,
            deposits,
            w,
        )
        .map_err(|e| fault_of(&e, GOAL_ARGS))?;
        *o = RmFiniteSavingsGoalResult {
            deposit: g.deposit,
            total_deposits: g.total_deposits,
            value_of_start: g.value_of_start,
            interest_earned: g.interest_earned,
            reached_without_deposits: i32::from(g.reached_without_deposits),
        };
        Ok(())
    });
    finish(r, detail)
}
