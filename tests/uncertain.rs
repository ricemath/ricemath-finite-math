//! Uncertain forms of the interest, periods, rate, time-value and payment-part functions.
//! `tests/data/uncertain_reference.tsv` is made by `tools/oracle/uncertain_reference.py` (mpmath).
use ricemath_finite_math::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_finite_math::{When, interest, payment_parts, periods_rate, tvm};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn w(flag: &str) -> When {
    if flag == "1" { When::Begin } else { When::End }
}

fn nums(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

fn arr<const N: usize>(v: &[f64]) -> [f64; N] {
    v.try_into().unwrap()
}

/// Gradient and `std_dev` of one reference row, from the `_propagate` call.
fn run(name: &str, extra: &str, x: &[f64], u: &[f64]) -> (Vec<f64>, f64) {
    let get = |key: &str| {
        extra
            .split(',')
            .find_map(|p| p.strip_prefix(key))
            .map(str::to_owned)
    };
    let when = w(&get("when=").unwrap_or_default());
    let mm: u32 = get("m=").map_or(0, |v| v.parse().unwrap());
    let per: u32 = get("per=").map_or(0, |v| v.parse().unwrap());
    macro_rules! go {
        ($n:literal, $call:expr) => {{
            let p = $call.unwrap();
            (p.gradient.to_vec(), p.output.std_dev)
        }};
    }
    let (a, b) = (x, u);
    match name {
        "simple_interest" => go!(
            3,
            interest::simple_interest_propagate(arr::<3>(a), arr(b), None)
        ),
        "compound_amount" => go!(
            3,
            interest::compound_amount_propagate(arr::<3>(a), arr(b), None, mm)
        ),
        "continuous_amount" => go!(
            3,
            interest::continuous_amount_propagate(arr::<3>(a), arr(b), None)
        ),
        "effective_rate" => go!(
            1,
            interest::effective_rate_propagate(arr::<1>(a), arr(b), None, mm)
        ),
        "nominal_rate" => go!(
            1,
            interest::nominal_rate_propagate(arr::<1>(a), arr(b), None, mm)
        ),
        "time_to_multiple" => go!(
            2,
            interest::time_to_multiple_propagate(arr::<2>(a), arr(b), None)
        ),
        "fv" => go!(4, tvm::fv_propagate(arr::<4>(a), arr(b), None, when)),
        "pv" => go!(4, tvm::pv_propagate(arr::<4>(a), arr(b), None, when)),
        "pmt" => go!(4, tvm::pmt_propagate(arr::<4>(a), arr(b), None, when)),
        "nper" => go!(
            4,
            periods_rate::nper_propagate(arr::<4>(a), arr(b), None, when)
        ),
        "rate" => go!(
            4,
            periods_rate::rate_propagate(arr::<4>(a), arr(b), None, when)
        ),
        "ipmt" => go!(
            4,
            payment_parts::ipmt_propagate(arr::<4>(a), arr(b), None, per, when)
        ),
        "ppmt" => go!(
            4,
            payment_parts::ppmt_propagate(arr::<4>(a), arr(b), None, per, when)
        ),
        _ => panic!("unknown function {name}"),
    }
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * (a.abs().max(b.abs()) + 1e-300) || (a - b).abs() < 1e-14
}

#[test]
fn reference_table_is_replayed_at_1e_9() {
    // Given the mpmath reference rows, when replayed, then each gradient and std_dev agrees.
    // The tolerance is 1e-9, except `nper` and `rate`, which divide by a small difference: 1e-7.
    let text = std::fs::read_to_string("tests/data/uncertain_reference.tsv").unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        let (name, extra) = (c[0], c[1]);
        let (x, u, g) = (nums(c[2]), nums(c[3]), nums(c[4]));
        let tol = if name == "nper" || name == "rate" {
            1e-7
        } else {
            1e-9
        };
        let (grad, sd) = run(name, extra, &x, &u);
        for (i, (got, want)) in grad.iter().zip(&g).enumerate() {
            assert!(
                close(*got, *want, tol),
                "{name} {extra} g[{i}] {got} {want}"
            );
        }
        assert!(close(sd, c[5].parse().unwrap(), tol), "{name} {extra} sd");
        rows += 1;
    }
    assert!(rows >= 50, "rows {rows}");
}

#[test]
fn value_bits_equal_plain_and_exact_inputs_give_zero() {
    // Given exact and uncertain inputs, when `_u` runs, then the value has the plain bits.
    let e = |v| m(v, 0.0);
    let plain = tvm::fv(0.05_f64, 10.0, -100.0, 500.0, When::End).unwrap();
    for sd in [0.0, 0.003] {
        let o = tvm::fv_u(m(0.05, sd), e(10.0), e(-100.0), e(500.0), When::End).unwrap();
        assert_eq!(o.value.to_bits(), plain.to_bits());
        assert_eq!(o.std_dev == 0.0, sd == 0.0);
    }
    let p = interest::compound_amount(1000.0_f64, 0.05, 12, 2.0).unwrap();
    let o = interest::compound_amount_u(e(1000.0), m(0.05, 0.01), 12, e(2.0)).unwrap();
    assert_eq!(o.value.to_bits(), p.to_bits());
    let p = payment_parts::ipmt(0.05_f64, 3, 10.0, 500.0, 0.0, When::Begin).unwrap();
    let o =
        payment_parts::ipmt_u(m(0.05, 0.01), 3, e(10.0), e(500.0), e(0.0), When::Begin).unwrap();
    assert_eq!(o.value.to_bits(), p.to_bits());
    let p = periods_rate::rate(10.0_f64, -100.0, 500.0, 506.231_402_843_906_27, When::End).unwrap();
    let o = periods_rate::rate_u(
        e(10.0),
        m(-100.0, 1.0),
        e(500.0),
        e(506.231_402_843_906_27),
        When::End,
    )
    .unwrap();
    assert_eq!(o.value.to_bits(), p.to_bits());
    let p = tvm::pmt(0.05_f32, 10.0, 500.0, 0.0, When::End).unwrap();
    let o = tvm::pmt_u(
        Measured::new(0.05_f32, 0.001).unwrap(),
        Measured::exact(10.0),
        Measured::exact(500.0),
        Measured::exact(0.0),
        When::End,
    )
    .unwrap();
    assert_eq!(o.value.to_bits(), p.to_bits());
}

#[test]
fn bad_std_dev_and_bad_correlation_are_refused() {
    assert!(matches!(
        Measured::new(1.0_f64, -1.0),
        Err(UncertainError::BadStdDev { .. })
    ));
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    let r = interest::time_to_multiple_propagate([0.05, 2.0], [0.01, 0.1], Some(&bad));
    assert!(matches!(r, Err(UncertainError::BadCorrelation { .. })));
    let neg = [[1.0, 2.0], [2.0, 1.0]];
    let r = interest::time_to_multiple_propagate([0.05, 2.0], [0.01, 0.1], Some(&neg));
    assert!(matches!(r, Err(UncertainError::BadCorrelation { .. })));
}

#[test]
fn near_limit_warning_names_the_input() {
    // Given a nominal point within 2 standard deviations of a limit, then the warning names it.
    let e = |v| m(v, 0.0);
    let o = tvm::fv_u(m(-0.995, 0.01), e(10.0), e(-100.0), e(500.0), When::End).unwrap();
    assert_eq!(o.warning.unwrap().input, "rate");
    assert_eq!(o.warning.unwrap().kind, WarningKind::NearLimit);
    let o = tvm::fv_u(e(0.05), m(0.01, 0.01), e(-100.0), e(500.0), When::End).unwrap();
    assert_eq!(o.warning.unwrap().input, "nper");
    // The corner at rate 0: analytic, so the result is the linear one, with a warning.
    let o = tvm::pv_u(m(0.001, 0.001), e(10.0), e(-100.0), e(500.0), When::End).unwrap();
    assert_eq!(o.warning.unwrap().input, "rate");
    let o = payment_parts::ppmt_u(e(0.05), 3, m(3.5, 1.0), e(500.0), e(0.0), When::End).unwrap();
    assert_eq!(o.warning.unwrap().input, "nper");
    let o = interest::simple_interest_u(e(100.0), e(0.05), m(0.5, 0.5)).unwrap();
    assert_eq!(o.warning.unwrap().input, "time");
    assert!(
        tvm::fv_u(e(0.05), e(10.0), e(-100.0), e(500.0), When::End)
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn jump_gives_an_error_for_a_single_output_function() {
    // Given the pole of `time_to_multiple` at rate 0, then the output is unavailable.
    let r = interest::time_to_multiple_u(m(0.001, 0.001), m(2.0, 0.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(u)) if u.reason == "rate"));
    // An exact rate is not near a pole by its own width.
    assert!(interest::time_to_multiple_u(m(0.001, 0.0), m(2.0, 0.1)).is_ok());
    // The zero denominator of the period formula: pmt c + pv r = 0.
    let r = periods_rate::nper_u(
        m(0.05, 0.001),
        m(-24.9, 0.5),
        m(500.0, 0.0),
        m(-499.0, 0.0),
        When::End,
    );
    assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
}

/// A fixed-seed generator for the Monte Carlo checks.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.next(), self.next());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

fn monte_carlo(f: &dyn Fn(&[f64]) -> f64, x: &[f64], u: &[f64], rho: f64) -> f64 {
    let mut rng = Lcg(12345);
    let n = 20_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let (z0, z1) = (rng.normal(), rng.normal());
        let mut v = x.to_vec();
        v[0] += u[0] * z0;
        if v.len() > 1 {
            v[1] += u[1] * (rho * z0 + (1.0 - rho * rho).sqrt() * z1);
        }
        let y = f(&v);
        s += y;
        s2 += y * y;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

#[test]
fn monte_carlo_agrees_for_five_functions_one_correlated() {
    // Given small standard deviations, then the std_dev is within 3 percent of a fixed-seed run
    // (and not less than 0.99 of it, to that tolerance), also for linked inputs.
    let corr2 = [[1.0, 0.8], [0.8, 1.0]];
    let r = 0.001;
    // fv with the rate at its corner (rate 0 within 2 standard deviations).
    let o = tvm::fv_propagate(
        [0.0005, 10.0, -100.0, 500.0],
        [r, 0.0, 0.0, 0.0],
        None,
        When::End,
    )
    .unwrap();
    let f = |v: &[f64]| tvm::fv(v[0], 10.0, -100.0, 500.0, When::End).unwrap();
    let mc = monte_carlo(&f, &[0.0005], &[r], 0.0);
    assert!(o.output.std_dev >= 0.97 * mc && o.output.std_dev <= 1.03 * mc);
    assert_eq!(o.output.warning.unwrap().input, "rate");
    // pmt with linked rate and nper.
    let c4 = [
        [1.0, 0.8, 0.0, 0.0],
        [0.8, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let o = tvm::pmt_propagate(
        [0.05, 10.0, 500.0, 0.0],
        [0.002, 0.05, 0.0, 0.0],
        Some(&c4),
        When::End,
    )
    .unwrap();
    let f = |v: &[f64]| tvm::pmt(v[0], v[1], 500.0, 0.0, When::End).unwrap();
    let mc = monte_carlo(&f, &[0.05, 10.0], &[0.002, 0.05], 0.8);
    assert!(o.output.std_dev >= 0.97 * mc && o.output.std_dev <= 1.03 * mc);
    let _ = corr2;
    // compound_amount, time_to_multiple and ipmt.
    let o = interest::compound_amount_propagate([1000.0, 0.05, 2.0], [0.0, 0.0005, 0.0], None, 12)
        .unwrap();
    let f = |v: &[f64]| interest::compound_amount(1000.0, v[0], 12, 2.0).unwrap();
    let mc = monte_carlo(&f, &[0.05], &[0.0005], 0.0);
    assert!(o.output.std_dev >= 0.97 * mc && o.output.std_dev <= 1.03 * mc);
    let o = interest::time_to_multiple_propagate([0.05, 2.0], [0.0005, 0.005], None).unwrap();
    let f = |v: &[f64]| interest::time_to_multiple(v[0], v[1]).unwrap();
    let mc = monte_carlo(&f, &[0.05, 2.0], &[0.0005, 0.005], 0.0);
    assert!(o.output.std_dev >= 0.97 * mc && o.output.std_dev <= 1.03 * mc);
    let o = payment_parts::ipmt_propagate(
        [0.05, 10.0, 500.0, 0.0],
        [0.0005, 0.0, 5.0, 0.0],
        None,
        3,
        When::End,
    )
    .unwrap();
    let f = |v: &[f64]| payment_parts::ipmt(v[0], 3, 10.0, v[1], 0.0, When::End).unwrap();
    let mc = monte_carlo(&f, &[0.05, 500.0], &[0.0005, 5.0], 0.0);
    assert!(o.output.std_dev >= 0.97 * mc && o.output.std_dev <= 1.03 * mc);
}
