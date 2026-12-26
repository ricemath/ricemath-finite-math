//! Tests of `whole_task`: worked examples, equality with the direct calls, and bad inputs.

use ricemath_finite_math::whole_task::{
    Cheaper, LoanTerms, extra_payment_effect, loan_compare, loan_summary, savings_goal,
};
use ricemath_finite_math::{
    Error, When, schedule, sinking_fund_payment, total_interest, total_paid,
};

fn close(got: f64, want: f64, tol: f64, what: &str) {
    assert!(
        (got - want).abs() <= tol * want.abs().max(1e-300),
        "{what}: got {got}, want {want}"
    );
}

fn terms(p: f64, r: f64, n: u32, fees: f64) -> LoanTerms<f64> {
    LoanTerms {
        principal: p,
        rate_percent_per_year: r,
        payments_per_year: 12,
        payments: n,
        fees,
    }
}

#[test]
fn summary_example_mortgage() {
    let s = loan_summary(310000.0_f64, 6.4, 12, 360, (2027, 2, 1)).unwrap();
    close(s.payment, 1939.068318709, 1e-9, "payment");
    close(s.total_paid, 698064.594735223, 1e-9, "total_paid");
    close(s.total_interest, 388064.594735223, 1e-9, "total_interest");
    close(s.first_interest, 1653.333333333, 1e-9, "first_interest");
    close(s.first_principal, 285.734985376, 1e-9, "first_principal");
    assert_eq!(s.last_payment, (2057, 1, 1));
}

#[test]
fn summary_example_month_end() {
    let s = loan_summary(18000.0_f64, 7.9, 12, 60, (2027, 1, 31)).unwrap();
    close(s.payment, 364.114254637, 1e-9, "payment");
    close(s.total_interest, 3846.855278219, 1e-9, "total_interest");
    assert_eq!(s.last_payment, (2031, 12, 31));
}

#[test]
fn summary_fields_equal_direct_calls() {
    let s = loan_summary(310000.0_f64, 6.4, 12, 360, (2027, 2, 1)).unwrap();
    let r = 6.4_f64 / 100.0 / 12.0;
    let first = schedule(r, 360, 310000.0_f64).unwrap().next().unwrap();
    assert_eq!(s.payment.to_bits(), first.payment.to_bits());
    assert_eq!(s.first_interest.to_bits(), first.interest.to_bits());
    assert_eq!(s.first_principal.to_bits(), first.principal.to_bits());
    assert_eq!(
        s.total_paid.to_bits(),
        total_paid(r, 360, 310000.0_f64).unwrap().to_bits()
    );
    assert_eq!(
        s.total_interest.to_bits(),
        total_interest(r, 360, 310000.0_f64).unwrap().to_bits()
    );
    let a: Vec<_> = s.schedule.collect();
    let b: Vec<_> = schedule(r, 360, 310000.0_f64).unwrap().collect();
    assert_eq!(a, b);
}

#[test]
fn summary_dates() {
    let s = loan_summary(1000.0_f64, 5.0, 12, 3, (2027, 1, 31)).unwrap();
    assert_eq!(s.last_payment, (2027, 3, 31));
    let s = loan_summary(1000.0_f64, 5.0, 12, 2, (2027, 1, 31)).unwrap();
    assert_eq!(s.last_payment, (2027, 2, 28));
    let s = loan_summary(1000.0_f64, 5.0, 26, 3, (2027, 1, 1)).unwrap();
    assert_eq!(s.last_payment, (2027, 1, 29));
    let s = loan_summary(1000.0_f64, 5.0, 52, 6, (2027, 12, 25)).unwrap();
    assert_eq!(s.last_payment, (2028, 1, 29));
    let s = loan_summary(1000.0_f64, 5.0, 4, 5, (2027, 11, 30)).unwrap();
    assert_eq!(s.last_payment, (2028, 11, 30));
    assert!(loan_summary(1000.0_f64, 5.0, 12, 3, (2027, 2, 30)).is_err());
    assert!(loan_summary(1000.0_f64, 5.0, 1, 10000, (2027, 1, 1)).is_err());
}

#[test]
fn compare_examples() {
    let c = loan_compare(
        terms(200000.0, 6.0, 360, 0.0),
        terms(200000.0, 5.5, 360, 4000.0),
    )
    .unwrap();
    close(c.payment_a, 1199.101050306, 1e-9, "payment_a");
    close(c.payment_b, 1135.578002694, 1e-9, "payment_b");
    close(c.total_cost_a, 431676.378109985, 1e-9, "cost_a");
    close(c.total_cost_b, 412808.080969840, 1e-9, "cost_b");
    close(
        c.payment_difference,
        -63.523047612,
        1e-9,
        "payment_difference",
    );
    close(c.cost_difference, -18868.297140145, 1e-9, "cost_difference");
    assert_eq!(c.cheaper, Cheaper::Second);
    let c = loan_compare(terms(18000.0, 7.9, 60, 450.0), terms(18000.0, 8.4, 48, 0.0)).unwrap();
    close(c.total_cost_a, 22296.855278219, 1e-9, "cost_a");
    close(c.total_cost_b, 21255.366323863, 1e-9, "cost_b");
    close(
        c.payment_difference,
        78.705877110,
        1e-9,
        "payment_difference",
    );
    assert_eq!(c.cheaper, Cheaper::Second);
}

#[test]
fn compare_equal_first_and_bits() {
    let t = terms(1000.0, 5.0, 24, 10.0);
    assert_eq!(loan_compare(t, t).unwrap().cheaper, Cheaper::Equal);
    let u = terms(1000.0, 5.0, 24, 20.0);
    assert_eq!(loan_compare(t, u).unwrap().cheaper, Cheaper::First);
    let c = loan_compare(t, u).unwrap();
    let r = 5.0_f64 / 100.0 / 12.0;
    assert_eq!(
        c.total_cost_a.to_bits(),
        (total_paid(r, 24, 1000.0_f64).unwrap() + 10.0).to_bits()
    );
}

#[test]
fn extra_examples() {
    let e = extra_payment_effect(310000.0_f64, 6.4, 12, 360, 300.0).unwrap();
    assert_eq!(
        (e.payments_before, e.payments_after, e.payments_saved),
        (360, 253, 107)
    );
    close(e.interest_saved, 133600.3868266, 1e-9, "interest_saved");
    close(e.last_payment_amount, 218.99159398, 1e-7, "last");
    let e = extra_payment_effect(18000.0_f64, 7.9, 12, 60, 100.0).unwrap();
    assert_eq!((e.payments_after, e.payments_saved), (45, 15));
    close(e.interest_saved, 994.970408868, 1e-9, "interest_saved");
    close(e.last_payment_amount, 430.857665324, 1e-7, "last");
    close(e.payment, 364.114254637, 1e-9, "payment");
}

#[test]
fn extra_zero_and_before_values() {
    let e = extra_payment_effect(18000.0_f64, 7.9, 12, 60, 0.0).unwrap();
    assert_eq!(e.payments_after, 60);
    assert_eq!(e.payments_saved, 0);
    let r = 7.9_f64 / 100.0 / 12.0;
    assert_eq!(
        e.interest_before.to_bits(),
        total_interest(r, 60, 18000.0_f64).unwrap().to_bits()
    );
}

#[test]
fn savings_examples() {
    let g = savings_goal(20000.0_f64, 2000.0, 3.0, 12, 60, When::End).unwrap();
    close(g.deposit, 273.436431953, 1e-9, "deposit");
    close(g.total_deposits, 16406.185917189, 1e-9, "total_deposits");
    close(g.interest_earned, 1593.814082811, 1e-9, "interest_earned");
    close(g.value_of_start, 2323.233563111, 1e-9, "value_of_start");
    assert!(!g.reached_without_deposits);
    let g = savings_goal(10000.0_f64, 0.0, 0.0, 12, 40, When::End).unwrap();
    assert_eq!(g.deposit, 250.0);
    assert_eq!(g.interest_earned, 0.0);
}

#[test]
fn savings_deposit_equals_direct_call_and_reached() {
    let g = savings_goal(20000.0_f64, 2000.0, 3.0, 12, 60, When::Begin).unwrap();
    let r = 3.0_f64 / 100.0 / 12.0;
    let need = 20000.0 - g.value_of_start;
    assert_eq!(
        g.deposit.to_bits(),
        sinking_fund_payment(r, 60.0, need, When::Begin)
            .unwrap()
            .to_bits()
    );
    let g = savings_goal(1000.0_f64, 5000.0, 3.0, 12, 12, When::End).unwrap();
    assert!(g.reached_without_deposits);
    assert_eq!(g.deposit, 0.0);
    assert_eq!(g.total_deposits, 0.0);
    close(
        g.interest_earned,
        g.value_of_start - 5000.0,
        1e-12,
        "interest",
    );
}

#[test]
fn f32_works() {
    let s = loan_summary(1000.0_f32, 5.0, 12, 12, (2027, 1, 1)).unwrap();
    assert!(s.payment > 85.0 && s.payment < 86.0);
}

fn name_of<T: std::fmt::Debug>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, reason }) => {
            assert!(!reason.is_empty());
            name
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn bad_inputs_name_the_argument() {
    let d = (2027, 1, 1);
    let bad = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0];
    for p in bad {
        assert_eq!(name_of(loan_summary(p, 5.0, 12, 12, d)), "principal");
        assert_eq!(
            name_of(extra_payment_effect(p, 5.0, 12, 12, 0.0)),
            "principal"
        );
        assert_eq!(
            name_of(savings_goal(p, 0.0, 5.0, 12, 12, When::End)),
            "target"
        );
    }
    for r in [f64::NAN, f64::INFINITY, -0.1, 1000.5] {
        assert_eq!(
            name_of(loan_summary(100.0, r, 12, 12, d)),
            "rate_percent_per_year"
        );
        assert_eq!(
            name_of(extra_payment_effect(100.0, r, 12, 12, 0.0)),
            "rate_percent_per_year"
        );
        assert_eq!(
            name_of(savings_goal(100.0, 0.0, r, 12, 12, When::End)),
            "rate_percent_per_year"
        );
        assert_eq!(
            name_of(loan_compare(
                terms(100.0, r, 12, 0.0),
                terms(100.0, 1.0, 12, 0.0)
            )),
            "rate_percent_per_year"
        );
    }
    for n in [0, 5, 7, 13, 53] {
        assert_eq!(
            name_of(loan_summary(100.0_f64, 5.0, n, 12, d)),
            "payments_per_year"
        );
        assert_eq!(
            name_of(savings_goal(100.0_f64, 0.0, 5.0, n, 12, When::End)),
            "deposits_per_year"
        );
    }
    for n in [0, 10001] {
        assert_eq!(name_of(loan_summary(100.0_f64, 5.0, 12, n, d)), "payments");
        assert_eq!(
            name_of(savings_goal(100.0_f64, 0.0, 5.0, 12, n, When::End)),
            "deposits"
        );
    }
    for x in [f64::NAN, f64::INFINITY, -1.0] {
        assert_eq!(
            name_of(extra_payment_effect(100.0, 5.0, 12, 12, x)),
            "extra_payment"
        );
        assert_eq!(
            name_of(savings_goal(100.0, x, 5.0, 12, 12, When::End)),
            "start_balance"
        );
        let t = terms(100.0, 5.0, 12, x);
        assert_eq!(name_of(loan_compare(terms(100.0, 5.0, 12, 0.0), t)), "fees");
    }
}

#[test]
fn huge_inputs_do_not_panic() {
    let _ = loan_summary(f64::MAX, 1000.0, 52, 10000, (2027, 1, 1));
    let _ = extra_payment_effect(f64::MAX, 1000.0, 1, 10000, f64::MAX);
    let _ = savings_goal(f64::MAX, f64::MAX, 1000.0, 1, 10000, When::Begin);
    let _ = loan_summary(1e-300_f64, 0.0, 1, 1, (9999, 12, 31));
}

fn fixture(kind: &str) -> Vec<Vec<f64>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/whole_task.tsv");
    let text = std::fs::read_to_string(path).expect("read fixture");
    text.lines()
        .filter(|l| !l.starts_with('#') && l.split('\t').next() == Some(kind))
        .map(|l| {
            l.split('\t')
                .skip(1)
                .map(|x| x.parse().expect("number"))
                .collect()
        })
        .collect()
}

#[test]
fn fixture_loan_summary() {
    let rows = fixture("loan_summary");
    assert!(rows.len() >= 8);
    for v in rows {
        let s = loan_summary(v[0], v[1], v[2] as u32, v[3] as u32, (2027, 1, 1)).unwrap();
        close(s.payment, v[4], 1e-12, "payment");
        close(s.total_paid, v[5], 1e-12, "total_paid");
        if v[6] > 0.0 {
            close(s.total_interest, v[6], 1e-9, "total_interest");
            close(s.first_interest, v[7], 1e-12, "first_interest");
        }
        close(s.first_principal, v[8], 1e-12, "first_principal");
    }
}

#[test]
fn fixture_loan_compare() {
    for v in fixture("loan_compare") {
        let a = LoanTerms {
            principal: v[0],
            rate_percent_per_year: v[1],
            payments_per_year: v[2] as u32,
            payments: v[3] as u32,
            fees: v[4],
        };
        let b = LoanTerms {
            principal: v[5],
            rate_percent_per_year: v[6],
            payments_per_year: v[7] as u32,
            payments: v[8] as u32,
            fees: v[9],
        };
        let c = loan_compare(a, b).unwrap();
        close(c.payment_a, v[10], 1e-12, "payment_a");
        close(c.payment_b, v[11], 1e-12, "payment_b");
        close(c.total_cost_a, v[12], 1e-12, "cost_a");
        close(c.total_cost_b, v[13], 1e-12, "cost_b");
    }
}

#[test]
fn fixture_extra_payment_effect() {
    for v in fixture("extra_payment_effect") {
        let e = extra_payment_effect(v[0], v[1], v[2] as u32, v[3] as u32, v[4]).unwrap();
        assert_eq!(e.payments_after, v[5] as u32);
        close(e.interest_saved, v[6], 1e-8, "interest_saved");
        close(e.last_payment_amount, v[7], 1e-7, "last");
    }
}

#[test]
fn fixture_savings_goal() {
    for v in fixture("savings_goal") {
        let when = if v[5] == 1.0 { When::Begin } else { When::End };
        let g = savings_goal(v[0], v[1], v[2], v[3] as u32, v[4] as u32, when).unwrap();
        close(g.deposit, v[6], 1e-12, "deposit");
        close(g.value_of_start, v[9], 1e-12, "value_of_start");
        assert_eq!(g.reached_without_deposits, v[10] == 1.0);
        if v[8].abs() > 1.0 {
            close(g.interest_earned, v[8], 1e-9, "interest_earned");
        }
    }
}
