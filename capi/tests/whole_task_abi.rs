//! C ABI of the whole-task functions: worked examples, same bits as Rust, bad inputs, null pointers.
use core::ptr::{null, null_mut};
use ricemath_finite_math::When;
use ricemath_finite_math::whole_task as core_wt;
use ricemath_finite_math_capi::whole_task::*;
use ricemath_finite_math_capi::{RM_FINITE_INVALID_INPUT, RM_FINITE_NULL_POINTER};

fn detail() -> ricemath_finite_math_capi::RmFiniteErrorDetail {
    // SAFETY: the detail struct holds only numbers and char arrays; all zero is valid.
    unsafe { core::mem::zeroed() }
}

fn field(d: &ricemath_finite_math_capi::RmFiniteErrorDetail) -> String {
    d.field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(u8::try_from(*c).unwrap_or(b'?')))
        .collect()
}

fn close(got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs(),
        "got {got}, want {want}"
    );
}

fn terms(p: f64, r: f64, n: u32, fees: f64) -> RmFiniteLoanTerms {
    RmFiniteLoanTerms {
        principal: p,
        rate_percent_per_year: r,
        payments_per_year: 12,
        payments: n,
        fees,
    }
}

#[test]
fn loan_summary_example_and_bits() {
    let mut o = RmFiniteLoanSummaryResult::default();
    // SAFETY: `o` is writable; detail is null.
    let code = unsafe {
        rm_finite_loan_summary(310_000.0, 6.4, 12, 360, 2027, 2, 1, &raw mut o, null_mut())
    };
    assert_eq!(code, 0);
    close(o.payment, 1_939.068_318_709, 1e-9);
    close(o.total_interest, 388_064.594_735_223, 1e-9);
    assert_eq!((o.last_year, o.last_month, o.last_day), (2057, 1, 1));
    let s = core_wt::loan_summary(310_000.0_f64, 6.4, 12, 360, (2027, 2, 1)).unwrap();
    assert_eq!(o.payment.to_bits(), s.payment.to_bits());
    assert_eq!(o.total_paid.to_bits(), s.total_paid.to_bits());
    assert_eq!(o.first_principal.to_bits(), s.first_principal.to_bits());
}

#[test]
fn loan_compare_example_and_bits() {
    let (a, b) = (
        terms(200_000.0, 6.0, 360, 0.0),
        terms(200_000.0, 5.5, 360, 4000.0),
    );
    let mut o = RmFiniteLoanComparison::default();
    // SAFETY: valid structs.
    let code =
        unsafe { rm_finite_loan_compare(&raw const a, &raw const b, &raw mut o, null_mut()) };
    assert_eq!(code, 0);
    close(o.payment_a, 1_199.101_050_306, 1e-9);
    close(o.cost_difference, -18_868.297_140_145, 1e-9);
    assert_eq!(o.cheaper, RM_FINITE_CHEAPER_SECOND);
    let ta = core_wt::LoanTerms {
        principal: 200_000.0_f64,
        rate_percent_per_year: 6.0,
        payments_per_year: 12,
        payments: 360,
        fees: 0.0,
    };
    let tb = core_wt::LoanTerms {
        rate_percent_per_year: 5.5,
        fees: 4000.0,
        ..ta
    };
    let c = core_wt::loan_compare(ta, tb).unwrap();
    assert_eq!(o.total_cost_b.to_bits(), c.total_cost_b.to_bits());
    assert_eq!(
        o.payment_difference.to_bits(),
        c.payment_difference.to_bits()
    );
}

#[test]
fn extra_payment_example_and_bits() {
    let mut o = RmFiniteExtraPaymentEffectResult::default();
    // SAFETY: `o` is writable.
    let code = unsafe {
        rm_finite_extra_payment_effect(310_000.0, 6.4, 12, 360, 300.0, &raw mut o, null_mut())
    };
    assert_eq!(code, 0);
    assert_eq!((o.payments_after, o.payments_saved), (253, 107));
    close(o.interest_saved, 133_600.386_826_6, 1e-9);
    let e = core_wt::extra_payment_effect(310_000.0_f64, 6.4, 12, 360, 300.0).unwrap();
    assert_eq!(
        o.last_payment_amount.to_bits(),
        e.last_payment_amount.to_bits()
    );
    assert_eq!(o.interest_saved.to_bits(), e.interest_saved.to_bits());
}

#[test]
fn savings_goal_example_and_bits() {
    let mut o = RmFiniteSavingsGoalResult::default();
    // SAFETY: `o` is writable.
    let code = unsafe {
        rm_finite_savings_goal(20_000.0, 2_000.0, 3.0, 12, 60, 0, &raw mut o, null_mut())
    };
    assert_eq!(code, 0);
    close(o.deposit, 273.436_431_953, 1e-9);
    close(o.value_of_start, 2_323.233_563_111, 1e-9);
    let g = core_wt::savings_goal(20_000.0_f64, 2_000.0, 3.0, 12, 60, When::End).unwrap();
    assert_eq!(o.deposit.to_bits(), g.deposit.to_bits());
    assert_eq!(o.interest_earned.to_bits(), g.interest_earned.to_bits());
    assert_eq!(o.reached_without_deposits, 0);
}

#[test]
fn bad_inputs_name_the_argument() {
    let mut d = detail();
    let mut o = RmFiniteLoanSummaryResult::default();
    // SAFETY: valid pointers.
    let code = unsafe {
        rm_finite_loan_summary(f64::NAN, 6.4, 12, 360, 2027, 2, 1, &raw mut o, &raw mut d)
    };
    assert_eq!(code & 0xff, RM_FINITE_INVALID_INPUT);
    assert_eq!(field(&d), "principal");
    let mut g = RmFiniteSavingsGoalResult::default();
    // SAFETY: valid pointers.
    let code =
        unsafe { rm_finite_savings_goal(100.0, 0.0, 1.0, 12, 10, 7, &raw mut g, &raw mut d) };
    assert_eq!(code & 0xff, RM_FINITE_INVALID_INPUT);
    assert_eq!(field(&d), "when");
    // SAFETY: valid pointers.
    let code = unsafe { rm_finite_savings_goal(100.0, 0.0, 1.0, 5, 10, 0, &raw mut g, &raw mut d) };
    assert_eq!(code & 0xff, RM_FINITE_INVALID_INPUT);
    assert_eq!(field(&d), "deposits_per_year");
}

fn null_case(code: i32, d: &ricemath_finite_math_capi::RmFiniteErrorDetail, name: &str) {
    assert_eq!(code & 0xff, RM_FINITE_NULL_POINTER);
    assert_eq!(field(d), name);
}

#[test]
fn null_terms_are_refused() {
    let mut d = detail();
    let a = terms(1000.0, 5.0, 12, 0.0);
    let mut c = RmFiniteLoanComparison::default();
    // SAFETY: null is the case under test; the other pointers are valid.
    let code = unsafe { rm_finite_loan_compare(&raw const a, null(), &raw mut c, &raw mut d) };
    null_case(code, &d, "b");
    // SAFETY: as above.
    let code = unsafe { rm_finite_loan_compare(null(), &raw const a, &raw mut c, &raw mut d) };
    null_case(code, &d, "a");
}

#[test]
fn null_out_is_refused() {
    let mut d = detail();
    // SAFETY: null `out` is the case under test; `d` is writable.
    let code =
        unsafe { rm_finite_loan_summary(1000.0, 5.0, 12, 12, 2027, 1, 1, null_mut(), &raw mut d) };
    null_case(code, &d, "out");
    // SAFETY: as above.
    let code =
        unsafe { rm_finite_extra_payment_effect(1000.0, 5.0, 12, 12, 1.0, null_mut(), &raw mut d) };
    null_case(code, &d, "out");
    // SAFETY: as above.
    let code =
        unsafe { rm_finite_savings_goal(1000.0, 0.0, 5.0, 12, 12, 0, null_mut(), &raw mut d) };
    null_case(code, &d, "out");
}
