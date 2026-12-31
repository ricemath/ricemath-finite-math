//! Forms with a standard deviation for bonds, loans, savings goals and sums of dated amounts.
//! Each is checked against a closed-form derivative or a Monte Carlo run with a fixed seed.

use ricemath_finite_math::When;
use ricemath_finite_math::amortization::{schedule, schedule_u};
use ricemath_finite_math::bonds::{
    Bond, BondU, bond_duration, bond_duration_u, bond_price, bond_price_u, bond_yield,
    bond_yield_u, zero_coupon_price, zero_coupon_price_u, zero_coupon_yield, zero_coupon_yield_u,
};
use ricemath_finite_math::cash_flows::{npv, npv_u};
use ricemath_finite_math::dated::{
    npv_dated, npv_dated_u, xnpv_dates, xnpv_dates_u, xnpv_with, xnpv_with_u,
};
use ricemath_finite_math::uncertain::Measured;
use ricemath_finite_math::whole_task::{
    extra_payment_effect, extra_payment_effect_u, loan_summary, loan_summary_u, savings_goal,
    savings_goal_u,
};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn close(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs().max(1e-300), "{a} vs {b}");
}

/// Sample standard deviation of `f` over `n` normal draws of each input (fixed seed).
fn monte_carlo<const N: usize>(x: [f64; N], s: [f64; N], f: impl Fn(&[f64; N]) -> f64) -> f64 {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(state >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    };
    let n = 40_000;
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let mut y = x;
        for (v, sd) in y.iter_mut().zip(s) {
            let (a, b) = (next(), next());
            *v += sd * libm::sqrt(-2.0 * libm::log(a)) * libm::cos(2.0 * core::f64::consts::PI * b);
        }
        let r = f(&y);
        sum += r;
        sq += r * r;
    }
    let mean = sum / f64::from(n);
    libm::sqrt((sq / f64::from(n) - mean * mean).max(0.0))
}

fn bond_u() -> BondU<f64> {
    BondU {
        face: Measured::exact(1000.0),
        coupon_rate: m(0.06, 0.002),
        frequency: 2,
        periods: 10,
        redemption: Measured::exact(1000.0),
        next_coupon_fraction: Measured::exact(1.0),
    }
}

fn bond(c: f64) -> Bond<f64> {
    Bond {
        face: 1000.0,
        coupon_rate: c,
        frequency: 2,
        periods: 10,
        redemption: 1000.0,
        next_coupon_fraction: 1.0,
    }
}

#[test]
fn zero_coupon_price_matches_the_derivative() {
    let r = zero_coupon_price_u(m(1000.0, 5.0), m(0.05, 0.002), 2, Measured::exact(5.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        zero_coupon_price(1000.0_f64, 0.05, 2, 5.0)
            .unwrap()
            .to_bits()
    );
    let p = zero_coupon_price(1000.0_f64, 0.05, 2, 5.0).unwrap();
    let dy = -5.0 * p / (1.0 + 0.05 / 2.0);
    let sd = libm::hypot(p / 1000.0 * 5.0, dy * 0.002);
    close(r.std_dev, sd, 1e-6);
}

#[test]
fn zero_coupon_yield_matches_monte_carlo() {
    let r = zero_coupon_yield_u(m(780.0, 2.0), m(1000.0, 3.0), 2, Measured::exact(5.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        zero_coupon_yield(780.0_f64, 1000.0, 2, 5.0)
            .unwrap()
            .to_bits()
    );
    let mc = monte_carlo([780.0, 1000.0], [2.0, 3.0], |x| {
        zero_coupon_yield(x[0], x[1], 2, 5.0).unwrap()
    });
    close(r.std_dev, mc, 0.03);
}

#[test]
fn bond_forms_match_monte_carlo() {
    let y = m(0.05, 0.001);
    let p = bond_price_u(&bond_u(), y).unwrap();
    let plain = bond_price(&bond(0.06), 0.05).unwrap();
    assert_eq!(p.dirty.value.to_bits(), plain.dirty.to_bits());
    assert_eq!(p.clean.value.to_bits(), plain.clean.to_bits());
    let mc = monte_carlo([0.06, 0.05], [0.002, 0.001], |x| {
        bond_price(&bond(x[0]), x[1]).unwrap().dirty
    });
    close(p.dirty.std_dev, mc, 0.03);

    let d = bond_duration_u(&bond_u(), y).unwrap();
    let pd = bond_duration(&bond(0.06), 0.05).unwrap();
    assert_eq!(d.macaulay.value.to_bits(), pd.macaulay.to_bits());
    let mc = monte_carlo([0.06, 0.05], [0.002, 0.001], |x| {
        bond_duration(&bond(x[0]), x[1]).unwrap().modified
    });
    close(d.modified.std_dev, mc, 0.03);

    let yl = bond_yield_u(m(1040.0, 2.0), &bond_u()).unwrap();
    assert_eq!(
        yl.value.to_bits(),
        bond_yield(1040.0, &bond(0.06)).unwrap().to_bits()
    );
    let mc = monte_carlo([1040.0, 0.06], [2.0, 0.002], |x| {
        bond_yield(x[0], &bond(x[1])).unwrap()
    });
    close(yl.std_dev, mc, 0.03);
}

#[test]
fn schedule_and_loan_forms_match_the_derivative_and_monte_carlo() {
    let p = schedule_u(m(0.01, 0.001), 12, m(1000.0, 5.0)).unwrap();
    let first = schedule(0.01_f64, 12, 1000.0)
        .unwrap()
        .next()
        .unwrap()
        .payment;
    assert_eq!(p.value.to_bits(), first.to_bits());
    // payment = principal * k(rate); d/dprincipal = payment / principal.
    let mc = monte_carlo([0.01, 1000.0], [0.001, 5.0], |x| {
        schedule(x[0], 12, x[1]).unwrap().next().unwrap().payment
    });
    close(p.std_dev, mc, 0.03);

    let l = loan_summary_u(m(10000.0, 50.0), m(6.0, 0.1), 12, 24, (2026, 1, 1)).unwrap();
    let pl = loan_summary(10000.0_f64, 6.0, 12, 24, (2026, 1, 1)).unwrap();
    assert_eq!(
        l.total_interest.value.to_bits(),
        pl.total_interest.to_bits()
    );
    let mc = monte_carlo([10000.0, 6.0], [50.0, 0.1], |x| {
        loan_summary(x[0], x[1], 12, 24, (2026, 1, 1))
            .unwrap()
            .total_interest
    });
    close(l.total_interest.std_dev, mc, 0.03);
}

#[test]
fn extra_payment_and_savings_goal_match_monte_carlo() {
    let e = extra_payment_effect_u(m(10000.0, 50.0), m(6.0, 0.1), 12, 24, Measured::exact(50.0))
        .unwrap();
    let pe = extra_payment_effect(10000.0_f64, 6.0, 12, 24, 50.0).unwrap();
    assert_eq!(
        e.interest_after.value.to_bits(),
        pe.interest_after.to_bits()
    );
    let mc = monte_carlo([10000.0, 6.0], [50.0, 0.1], |x| {
        extra_payment_effect(x[0], x[1], 12, 24, 50.0)
            .unwrap()
            .interest_after
    });
    close(e.interest_after.std_dev, mc, 0.03);

    let s = savings_goal_u(
        m(10000.0, 10.0),
        Measured::exact(1000.0),
        m(5.0, 0.1),
        12,
        60,
        When::End,
    )
    .unwrap();
    let ps = savings_goal(10000.0_f64, 1000.0, 5.0, 12, 60, When::End).unwrap();
    assert_eq!(s.deposit.value.to_bits(), ps.deposit.to_bits());
    let mc = monte_carlo([10000.0, 5.0], [10.0, 0.1], |x| {
        savings_goal(x[0], 1000.0, x[1], 12, 60, When::End)
            .unwrap()
            .deposit
    });
    close(s.deposit.std_dev, mc, 0.03);
}

#[test]
fn sums_of_discounted_amounts_match_the_derivative() {
    let a = [-100.0, 60.0, 60.0];
    let s = [1.0, 2.0, 3.0];
    let r = npv_u(m(0.1, 0.01), &a, &s).unwrap();
    assert_eq!(r.value.to_bits(), npv(0.1, &a).unwrap().to_bits());
    let d = [1.0, 1.1_f64.recip(), 1.1_f64.powi(-2)];
    let var_a: f64 = d.iter().zip(s).map(|(d, s)| (d * s) * (d * s)).sum();
    let slope = -(60.0 / 1.1 / 1.1 + 2.0 * 60.0 / (1.1_f64.powi(3)));
    close(
        r.std_dev,
        (var_a + (slope * 0.01) * (slope * 0.01)).sqrt(),
        1e-9,
    );

    let t = [0.0, 0.5, 2.0];
    let rd = npv_dated_u(m(0.1, 0.01), &a, &s, &t).unwrap();
    assert_eq!(
        rd.value.to_bits(),
        npv_dated(0.1, &a, &t).unwrap().to_bits()
    );
    let mc = monte_carlo([0.1, -100.0, 60.0, 60.0], [0.01, 1.0, 2.0, 3.0], |x| {
        npv_dated(x[0], &x[1..], &t).unwrap()
    });
    close(rd.std_dev, mc, 0.03);

    let mut w = [0.0; 3];
    let days = [0_i64, 180, 730];
    let xw = xnpv_with_u(m(0.1, 0.01), &a, &s, &days, 365.0, &mut w).unwrap();
    let mut w2 = [0.0; 3];
    assert_eq!(
        xw.value.to_bits(),
        xnpv_with(0.1, &a, &days, 365.0, &mut w2).unwrap().to_bits()
    );
    let mc = monte_carlo([0.1, -100.0, 60.0, 60.0], [0.01, 1.0, 2.0, 3.0], |x| {
        let mut w = [0.0; 3];
        xnpv_with(x[0], &x[1..], &days, 365.0, &mut w).unwrap()
    });
    close(xw.std_dev, mc, 0.03);

    let dates = [(2026, 1, 1), (2026, 7, 1), (2027, 12, 31)];
    let xd = xnpv_dates_u(m(0.1, 0.01), &a, &s, &dates, &mut w).unwrap();
    assert_eq!(
        xd.value.to_bits(),
        xnpv_dates(0.1, &a, &dates, &mut w2).unwrap().to_bits()
    );
    assert!(xd.std_dev > 0.0);
}

#[test]
fn a_bad_std_dev_is_an_error_and_a_corner_gives_no_number() {
    assert!(npv_u(m(0.1, 0.01), &[-1.0, 2.0], &[1.0]).is_err());
    assert!(npv_u(m(0.1, 0.01), &[-1.0, 2.0], &[1.0, -1.0]).is_err());
    // The yield 0 has a corner? No: a price of 0 is a plain error.
    assert!(zero_coupon_yield_u(m(0.0, 1.0), m(1000.0, 1.0), 2, Measured::exact(5.0)).is_err());
}
