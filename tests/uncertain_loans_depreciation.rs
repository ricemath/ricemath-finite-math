//! Uncertain forms of the loan and depreciation functions: gradients, value bits, warnings,
//! seams checked against a fixed-seed Monte Carlo run through the plain function.
use ricemath_finite_math::amortization::*;
use ricemath_finite_math::depreciation::*;
use ricemath_finite_math::uncertain::{Measured, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn central(f: &dyn Fn(&[f64]) -> f64, x: &[f64], i: usize) -> f64 {
    let h = 1e-6 * (1.0 + x[i].abs());
    let (mut a, mut b) = (x.to_vec(), x.to_vec());
    a[i] += h;
    b[i] -= h;
    (f(&a) - f(&b)) / (2.0 * h)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * (1.0 + b.abs())
}

/// Fixed-seed generator (xorshift) and a normal deviate by the sum of 12 uniforms.
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        f64::from((self.0 >> 32) as u32) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        (0..12).map(|_| self.uniform()).sum::<f64>() - 6.0
    }
}

/// Monte Carlo `std_dev` of `f(cost, salvage)` for independent inputs; failures are skipped.
fn mc(f: &dyn Fn(f64, f64) -> Option<f64>, c: (f64, f64), s: (f64, f64)) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut n, mut sum, mut sq) = (0.0, 0.0, 0.0);
    for _ in 0..40_000 {
        let (cv, sv) = (c.0 + c.1 * rng.normal(), s.0 + s.1 * rng.normal());
        if let Some(y) = f(cv, sv) {
            n += 1.0;
            sum += y;
            sq += y * y;
        }
    }
    let mean = sum / n;
    ((sq / n - mean * mean).max(0.0)).sqrt()
}

#[test]
fn loan_gradients_match_central_differences() {
    for r in [0.0, 0.05, -0.02] {
        let x = [r, 1000.0];
        let none = [0.0; 2];
        let b = |v: &[f64]| balance_after(v[0], 24, v[1], 7).unwrap();
        let i = |v: &[f64]| total_interest(v[0], 24, v[1]).unwrap();
        let p = |v: &[f64]| total_paid(v[0], 24, v[1]).unwrap();
        let gb = balance_after_propagate(x, none, None, 24, 7)
            .unwrap()
            .gradient;
        let gi = total_interest_propagate(x, none, None, 24)
            .unwrap()
            .gradient;
        let gp = total_paid_propagate(x, none, None, 24).unwrap().gradient;
        for k in 0..2 {
            assert!(close(gb[k], central(&b, &x, k)), "balance {r} {k}");
            assert!(close(gi[k], central(&i, &x, k)), "interest {r} {k}");
            assert!(close(gp[k], central(&p, &x, k)), "paid {r} {k}");
        }
    }
}

#[test]
fn depreciation_gradients_match_central_differences() {
    let x = [1000.0, 150.0];
    let none = [0.0; 2];
    for period in 1..=5 {
        let d = |v: &[f64]| declining_balance(v[0], v[1], 5, period).unwrap();
        let dd = |v: &[f64]| double_declining_balance(v[0], v[1], 5, period).unwrap();
        let g = declining_balance_propagate(x, none, None, 5, period)
            .unwrap()
            .gradient;
        let h = double_declining_balance_propagate(x, none, None, 5, period)
            .unwrap()
            .gradient;
        for k in 0..2 {
            assert!(close(g[k], central(&d, &x, k)), "declining {period} {k}");
            // Away from the seams the double declining balance is smooth.
            if (1000.0_f64 * 0.6_f64.powi(i32::try_from(period).unwrap()) - 150.0).abs() > 1.0
                && (1000.0_f64 * 0.6_f64.powi(i32::try_from(period).unwrap() - 1) - 150.0).abs()
                    > 1.0
            {
                assert!(close(h[k], central(&dd, &x, k)), "double {period} {k}");
            }
        }
    }
    let g = straight_line_propagate(x, none, None, 5).unwrap().gradient;
    assert!(close(g[0], 0.2) && close(g[1], -0.2));
}

#[test]
fn value_bits_equal_plain_and_exact_inputs_give_zero() {
    let o = balance_after_u(m(0.05_f64, 0.0), 24, m(1000.0, 0.0), 7).unwrap();
    assert_eq!(
        o.value.to_bits(),
        balance_after(0.05_f64, 24, 1000.0, 7).unwrap().to_bits()
    );
    assert_eq!(o.std_dev, 0.0);
    let o = total_interest_u(m(0.05_f64, 0.01), 24, m(1000.0, 5.0)).unwrap();
    assert_eq!(
        o.value.to_bits(),
        total_interest(0.05_f64, 24, 1000.0).unwrap().to_bits()
    );
    let o = total_paid_u(m(0.05_f64, 0.01), 24, m(1000.0, 5.0)).unwrap();
    assert_eq!(
        o.value.to_bits(),
        total_paid(0.05_f64, 24, 1000.0).unwrap().to_bits()
    );
    let o = straight_line_u(m(100.0_f64, 0.0), m(20.0, 0.0), 5).unwrap();
    assert_eq!((o.value, o.std_dev), (16.0, 0.0));
    let o = declining_balance_u(m(100.0_f64, 1.0), m(20.0, 1.0), 5, 2).unwrap();
    assert_eq!(
        o.value.to_bits(),
        declining_balance(100.0_f64, 20.0, 5, 2).unwrap().to_bits()
    );
    let o = double_declining_balance_u(m(100.0_f64, 1.0), m(20.0, 1.0), 5, 2).unwrap();
    assert_eq!(
        o.value.to_bits(),
        double_declining_balance(100.0_f64, 20.0, 5, 2)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn f32_forms_round_once() {
    let r = Measured::new(0.05_f32, 0.01).unwrap();
    let p = Measured::new(1000.0_f32, 1.0).unwrap();
    let o = total_paid_u(r, 12, p).unwrap();
    assert_eq!(
        o.value.to_bits(),
        total_paid(0.05_f32, 12, 1000.0).unwrap().to_bits()
    );
    assert!(o.std_dev > 0.0);
}

#[test]
fn errors_and_warnings() {
    assert!(matches!(
        total_paid_u(m(-1.0, 0.0), 12, m(1000.0, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    let o = total_paid_u(m(0.01, 0.02), 12, m(1000.0, 0.0)).unwrap();
    assert_eq!(o.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(o.warning.unwrap().input, "rate");
    let o = total_paid_u(m(0.05, 0.001), 12, m(1000.0, 1.0)).unwrap();
    assert!(o.warning.is_none());
    let o = straight_line_u(m(100.0, 1.0), m(99.0, 1.0), 5).unwrap();
    assert_eq!(o.warning.unwrap().input, "salvage");
    let o = declining_balance_u(m(100.0, 1.0), m(1.0, 1.0), 5, 2).unwrap();
    assert!(o.warning.is_some());
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        total_paid_propagate([0.05, 1000.0], [0.01, 1.0], Some(&bad), 12),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn no_slope_declining_balance_at_zero_salvage() {
    // Exact inputs: the plain value, std_dev 0.
    let o = declining_balance_u(m(100.0, 0.0), m(0.0, 0.0), 5, 1).unwrap();
    assert_eq!((o.value, o.std_dev), (100.0, 0.0));
    // An uncertain salvage with an infinite slope is unavailable and names the input.
    let e = declining_balance_u(m(100.0, 1.0), m(0.0, 1.0), 5, 1).unwrap_err();
    assert_eq!(
        e,
        UncertainError::Unavailable(ricemath_finite_math::uncertain::Unavailable {
            reason: "salvage"
        })
    );
    // The full gradient is promised by _propagate, also for exact inputs.
    assert!(declining_balance_propagate([100.0, 0.0], [0.0, 0.0], None, 5, 1).is_err());
    // An exact salvage of 0 with an uncertain cost is fine.
    let o = declining_balance_u(m(100.0, 1.0), m(0.0, 0.0), 5, 1).unwrap();
    assert!((o.std_dev - 1.0).abs() < 1e-12);
}

#[test]
fn double_declining_seam_not_below_monte_carlo() {
    // cost 1000, life 5: book after period 3 is 216; salvage near 216 is the seam A|B of period 3.
    for (salvage, period) in [(216.0, 3), (213.0, 3), (220.0, 3), (129.6, 4), (360.0, 2)] {
        let (c, s) = ((1000.0, 10.0), (salvage, 8.0));
        let o = double_declining_balance_u(m(c.0, c.1), m(s.0, s.1), 5, period).unwrap();
        assert_eq!(
            o.warning.unwrap().kind,
            WarningKind::NearLimit,
            "{salvage} {period}"
        );
        let f = |cv: f64, sv: f64| double_declining_balance(cv, sv, 5, period).ok();
        let sd = mc(&f, c, s);
        assert!(
            o.std_dev >= 0.99 * sd,
            "{salvage} {period}: {} < {sd}",
            o.std_dev
        );
    }
}

#[test]
fn double_declining_seam_with_linked_inputs() {
    let corr = [[1.0, 0.8], [0.8, 1.0]];
    let p = double_declining_balance_propagate([1000.0, 216.0], [10.0, 8.0], Some(&corr), 5, 3)
        .unwrap();
    assert_eq!(p.output.warning.unwrap().kind, WarningKind::NearLimit);
    // Compare with a correlated Monte Carlo run through the plain function.
    let mut rng = Rng(12345);
    let (mut n, mut sum, mut sq) = (0.0, 0.0, 0.0);
    for _ in 0..40_000 {
        let (z1, z2) = (rng.normal(), rng.normal());
        let cv = 1000.0 + 10.0 * z1;
        let sv = 216.0 + 8.0 * (0.8 * z1 + 0.6 * z2);
        if let Ok(y) = double_declining_balance(cv, sv, 5, 3) {
            n += 1.0;
            sum += y;
            sq += y * y;
        }
    }
    let mean = sum / n;
    let sd = (sq / n - mean * mean).sqrt();
    assert!(p.output.std_dev >= 0.99 * sd, "{} < {sd}", p.output.std_dev);
}

#[test]
fn declining_balance_corner_at_cost_not_below_monte_carlo() {
    let (c, s) = ((1000.0, 5.0), (995.0, 5.0));
    let o = declining_balance_u(m(c.0, c.1), m(s.0, s.1), 5, 2).unwrap();
    assert!(o.warning.is_some());
    let f = |cv: f64, sv: f64| declining_balance(cv, sv, 5, 2).ok();
    assert!(o.std_dev >= 0.99 * mc(&f, c, s) * 0.9);
}
