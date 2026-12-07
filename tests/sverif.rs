//! Independent fresh oracle replay for release verification.
mod common;
use ricemath_finite_math::*;
#[rustfmt::skip]
fn malformed() -> Error { Error::NoValue { reason: "malformed test input", } }
#[rustfmt::skip]
fn argument<T: Copy>(a: &[T], i: usize) -> Result<T, Error> { a.get(i).copied().ok_or_else(malformed) }
#[rustfmt::skip]
fn tail<T>(a: &[T], i: usize) -> Result<&[T], Error> { a.get(i..).ok_or_else(malformed) }
#[rustfmt::skip]
fn invoke<T: Float>(name: &str, a: &[T], w: Option<When>) -> Result<Vec<T>, Error> {
match name {
"fv" => { fv( argument(a, 0)?, argument(a, 1)?, argument(a, 2)?, argument(a, 3)?, w.ok_or_else(malformed)?, ) .map(|v| vec![v]) },
"pv" => { pv( argument(a, 0)?, argument(a, 1)?, argument(a, 2)?, argument(a, 3)?, w.ok_or_else(malformed)?, ) .map(|v| vec![v]) },
"pmt" => { pmt( argument(a, 0)?, argument(a, 1)?, argument(a, 2)?, argument(a, 3)?, w.ok_or_else(malformed)?, ) .map(|v| vec![v]) },
"nper" => { nper( argument(a, 0)?, argument(a, 1)?, argument(a, 2)?, argument(a, 3)?, w.ok_or_else(malformed)?, ) .map(|v| vec![v]) },
"rate" => { rate( argument(a, 0)?, argument(a, 1)?, argument(a, 2)?, argument(a, 3)?, w.ok_or_else(malformed)?, ) .map(|v| vec![v]) },
"ipmt" => { ipmt( argument(a, 0)?, common::int(argument(a, 1)?.to_f64()), argument(a, 2)?, argument(a, 3)?, argument(a, 4)?, w.ok_or_else(malformed)?, ) .map(|v| vec![v]) },
"ppmt" => { ppmt( argument(a, 0)?, common::int(argument(a, 1)?.to_f64()), argument(a, 2)?, argument(a, 3)?, argument(a, 4)?, w.ok_or_else(malformed)?, ) .map(|v| vec![v]) },
"npv" => { npv(argument(a, 0)?, tail(a, 1)?).map(|v| vec![v]) },
"irr" => irr(a).map(|v| vec![v]),
"mirr" => { mirr(tail(a, 2)?, argument(a, 0)?, argument(a, 1)?).map(|v| vec![v]) },
"simple_interest" => { simple_interest(argument(a, 0)?, argument(a, 1)?, argument(a, 2)?).map(|v| vec![v]) },
"compound_amount" => { compound_amount( argument(a, 0)?, argument(a, 1)?, common::int(argument(a, 2)?.to_f64()), argument(a, 3)?, ) .map(|v| vec![v]) },
"continuous_amount" => { continuous_amount(argument(a, 0)?, argument(a, 1)?, argument(a, 2)?).map(|v| vec![v]) },
"effective_rate" => { effective_rate(argument(a, 0)?, common::int(argument(a, 1)?.to_f64())).map(|v| vec![v]) },
"nominal_rate" => { nominal_rate(argument(a, 0)?, common::int(argument(a, 1)?.to_f64())).map(|v| vec![v]) },
"time_to_multiple" => { time_to_multiple(argument(a, 0)?, argument(a, 1)?).map(|v| vec![v]) },
"annuity_pv" => { annuity_pv( argument(a, 0)?, argument(a, 1)?, argument(a, 2)?, w.ok_or_else(malformed)?, ) .map(|v| vec![v]) },
"annuity_fv" => { annuity_fv( argument(a, 0)?, argument(a, 1)?, argument(a, 2)?, w.ok_or_else(malformed)?, ) .map(|v| vec![v]) },
"growing_annuity_pv" => { growing_annuity_pv( argument(a, 0)?, argument(a, 1)?, argument(a, 2)?, argument(a, 3)?, ) .map(|v| vec![v]) },
"perpetuity" => { perpetuity(argument(a, 0)?, argument(a, 1)?, w.ok_or_else(malformed)?).map(|v| vec![v]) },
"growing_perpetuity" => { growing_perpetuity(argument(a, 0)?, argument(a, 1)?, argument(a, 2)?).map(|v| vec![v]) },
"sinking_fund_payment" => { sinking_fund_payment( argument(a, 0)?, argument(a, 1)?, argument(a, 2)?, w.ok_or_else(malformed)?, ) .map(|v| vec![v]) },
"schedule" => { schedule( argument(a, 0)?, common::int(argument(a, 1)?.to_f64()), argument(a, 2)?, ) .and_then(|s| { let p = s .into_iter() .nth( common::size(argument(a, 3)?.to_f64()) .checked_sub(1) .ok_or_else(malformed)?, ) .ok_or_else(malformed)?; Ok(vec![p.payment, p.interest, p.principal, p.balance]) }) },
"balance_after" => { balance_after( argument(a, 0)?, common::int(argument(a, 1)?.to_f64()), argument(a, 2)?, common::int(argument(a, 3)?.to_f64()), ) .map(|v| vec![v]) },
"total_interest" => { total_interest( argument(a, 0)?, common::int(argument(a, 1)?.to_f64()), argument(a, 2)?, ) .map(|v| vec![v]) },
"total_paid" => { total_paid( argument(a, 0)?, common::int(argument(a, 1)?.to_f64()), argument(a, 2)?, ) .map(|v| vec![v]) },
"straight_line" => { straight_line( argument(a, 0)?, argument(a, 1)?, common::int(argument(a, 2)?.to_f64()), ) .map(|v| vec![v]) },
"declining_balance" => { declining_balance( argument(a, 0)?, argument(a, 1)?, common::int(argument(a, 2)?.to_f64()), common::int(argument(a, 3)?.to_f64()), ) .map(|v| vec![v]) },
"double_declining_balance" => { double_declining_balance( argument(a, 0)?, argument(a, 1)?, common::int(argument(a, 2)?.to_f64()), common::int(argument(a, 3)?.to_f64()), ) .map(|v| vec![v]) },
"sum_of_years_digits" => { sum_of_years_digits( argument(a, 0)?, argument(a, 1)?, common::int(argument(a, 2)?.to_f64()), common::int(argument(a, 3)?.to_f64()), ) .map(|v| vec![v]) },
"add" => { let (r, c) = ( common::size(argument(a, 0)?.to_f64()), common::size(argument(a, 1)?.to_f64()), ); let (x, y) = tail(a, 2)?.split_at((r * c).min(a.len() - 2)); let mut out = vec![T::ZERO; r * c]; add(r, c, x, y, &mut out).map(|()| out) },
"multiply" => { let (m, k, p) = ( common::size(argument(a, 0)?.to_f64()), common::size(argument(a, 1)?.to_f64()), common::size(argument(a, 2)?.to_f64()), ); let (x, y) = tail(a, 3)?.split_at((m * k).min(a.len() - 3)); let mut out = vec![T::ZERO; m * p]; multiply(m, k, p, x, y, &mut out).map(|()| out) },
"power" => { let n = common::size(argument(a, 0)?.to_f64()); let mut out = vec![T::ZERO; n * n]; let mut work = vec![T::ZERO; 2 * n * n]; power( n, tail(a, 2)?, common::int(argument(a, 1)?.to_f64()), &mut out, &mut work, ) .map(|()| out) },
"determinant" => { let n = common::size(argument(a, 0)?.to_f64()); let mut work = vec![T::ZERO; n * n]; determinant(n, tail(a, 1)?, &mut work).map(|v| vec![v]) },
"solve" => { let n = common::size(argument(a, 0)?.to_f64()); let (x, y) = tail(a, 1)?.split_at((n * n).min(a.len() - 1)); let mut out = vec![T::ZERO; n]; let mut work = vec![T::ZERO; n * n]; solve(n, x, y, &mut out, &mut work).map(|()| out) },
"inverse" => { let n = common::size(argument(a, 0)?.to_f64()); let mut out = vec![T::ZERO; n * n]; let mut work = vec![T::ZERO; n * n]; inverse(n, tail(a, 1)?, &mut out, &mut work).map(|()| out) },
"is_row_stochastic" => { let n = common::size(argument(a, 0)?.to_f64()); is_row_stochastic(n, tail(a, 2)?, argument(a, 1)?) .map(|b| vec![if b { T::ONE } else { T::ZERO }]) },
"distribution_after" => { let n = common::size(argument(a, 0)?.to_f64()); let (p, s) = tail(a, 2)?.split_at((n * n).min(a.len() - 2)); let mut out = vec![T::ZERO; n]; let mut work = vec![T::ZERO; n]; distribution_after( n, p, s, common::int(argument(a, 1)?.to_f64()), &mut out, &mut work, ) .map(|()| out) },
"stationary_distribution" => { let n = common::size(argument(a, 0)?.to_f64()); let mut out = vec![T::ZERO; n]; let mut work = vec![T::ZERO; 2 * n * n + n]; stationary_distribution(n, tail(a, 1)?, &mut out, &mut work).map(|()| out) },
"fundamental_matrix" => { let t = common::size(argument(a, 0)?.to_f64()); let mut out = vec![T::ZERO; t * t]; let mut work = vec![T::ZERO; 2 * t * t]; fundamental_matrix(t, tail(a, 1)?, &mut out, &mut work).map(|()| out) },
"expected_steps" => { let t = common::size(argument(a, 0)?.to_f64()); let mut out = vec![T::ZERO; t]; let mut work = vec![T::ZERO; 2 * t * t + t]; expected_steps(t, tail(a, 1)?, &mut out, &mut work).map(|()| out) },
"absorption_probabilities" => { let (t, na) = ( common::size(argument(a, 0)?.to_f64()), common::size(argument(a, 1)?.to_f64()), ); let (q, r) = tail(a, 2)?.split_at((t * t).min(a.len() - 2)); let mut out = vec![T::ZERO; t * na]; let mut work = vec![T::ZERO; 3 * t * t]; absorption_probabilities(t, na, q, r, &mut out, &mut work).map(|()| out) },
_ => Err(malformed()),
}
}
#[rustfmt::skip]
fn numbers(s: &str) -> Vec<f64> { s.split(',').map(|v| v.parse().unwrap()).collect() }
#[rustfmt::skip]
fn fresh<T: Float>(kind: &str) { let source = include_str!("sverif/generated/fresh_points.tsv"); assert!(source.starts_with("# generator: tools/sverif/fresh_points.py ")); let old = common::read(common::fixture_file::<T>()); let mut counts = std::collections::BTreeMap::new(); for line in source.lines().skip(2) { let f: Vec<_> = line.split('\t').collect(); if f[0] != kind { continue; } let args = numbers(f[4]); let w = match f[3] { "end" => Some(When::End), "begin" => Some(When::Begin), _ => None, }; assert!( !old.iter() .any(|r| r.function == f[1] && r.when == w && r.args == args) ); if f[2] == "underflow" { continue; } let row = common::Row { function: f[1].into(), case: f[2].parse().unwrap(), when: w, args: args.clone(), o: Ok(numbers(f[5])), scale: numbers(f[6]), k: f[7].parse().unwrap(), p_tol: None, x: None, }; let inputs: Vec<T> = args.into_iter().map(T::from_f64).collect(); let got = invoke(f[1], &inputs, w).unwrap(); let want = row.o.as_ref().unwrap(); assert_eq!(got.len(), want.len()); for (i, (y, o)) in got.iter().zip(want).enumerate() { assert!( y.is_finite() && (y.to_f64() - o).abs() <= row.k * T::EPSILON.to_f64() * row.scale_at(i), "{kind} {} case {}: got {} expected {o}, scale {} k {}", f[1], f[2], y, row.scale_at(i), row.k ); if f[8] != "-" { let x = numbers(f[8])[i]; assert!((y.to_f64()-x).abs() <= row.k*T::EPSILON.to_f64()*row.scale_at(i)+(x-o).abs()); } } *counts.entry(f[1]).or_insert(0) += 1; } assert_eq!(counts.len(), 42); assert!(counts.values().all(|n| *n == 6)); }
#[test]
#[rustfmt::skip]
fn fresh_f64() { fresh::<f64>("f64"); }
#[test]
#[rustfmt::skip]
fn fresh_f32() { fresh::<f32>("f32"); }
#[test]
#[rustfmt::skip]
fn schedule_closes_one_hundred_loans() { for n in 1..=100 { let periods: Vec<_> = schedule(0.0037_f64, n, 713.0).unwrap().collect(); assert_eq!(periods.len(), usize::try_from(n).unwrap()); assert_eq!(periods.last().unwrap().balance.to_bits(), 0.0_f64.to_bits()); } }
#[test]
#[rustfmt::skip]
fn baseline_helper_contract() { let report = common::replay::<f64, _>("fv", |a, w| { fv(a[0], a[1], a[2], a[3], w.unwrap()).map(|v| vec![v]) }); for (row, _) in report.values { assert_eq!(Some(common::when(&row)), row.when); } }

#[rustfmt::skip]
fn underflow<T: Float>(kind: &str, name: &str) {
    let line = include_str!("sverif/generated/fresh_points.tsv").lines().find(|s| s.starts_with(&format!("{kind}\t{name}\tunderflow\t"))).unwrap();
    let f: Vec<_> = line.split('\t').collect(); let args: Vec<T> = numbers(f[4]).into_iter().map(T::from_f64).collect();
    let result = invoke(name, &args, Some(When::End)); assert!(result.is_ok(), "{kind} {name}: oracle {} actual {result:?}", f[5]);
    let y = result.unwrap()[0].to_f64(); let o = numbers(f[5])[0]; let scale = numbers(f[6])[0]; let k: f64 = f[7].parse().unwrap();
    assert!((y-o).abs() <= k*T::EPSILON.to_f64()*scale);
}
#[test]
#[rustfmt::skip]
fn pmt_subnormal_f64() { underflow::<f64>("f64", "pmt"); }
#[test]
#[rustfmt::skip]
fn pmt_subnormal_f32() { underflow::<f32>("f32", "pmt"); }
#[test]
#[rustfmt::skip]
fn sinking_subnormal_f64() { underflow::<f64>("f64", "sinking_fund_payment"); }
#[test]
#[rustfmt::skip]
fn sinking_subnormal_f32() { underflow::<f32>("f32", "sinking_fund_payment"); }
// SVERIF F3: ten TVM functions have six fresh points per type; fv, pv and pmt are checked by the TVM residual, a route that shares no code with the crate.
fn tvm_residual(r: f64, n: f64, pmt: f64, pv: f64, fv: f64, begin: bool) -> (f64, f64) {
    let (g, ann) = if r == 0.0 {
        (1.0, n)
    } else {
        let m = (n * r.ln_1p()).exp_m1();
        (m + 1.0, m / r)
    };
    let w = if begin { 1.0 + r } else { 1.0 };
    let terms = [pv * g, pmt * w * ann, fv];
    (terms.iter().sum(), terms.iter().map(|t| t.abs()).sum())
}
#[test]
fn tvm_fresh_points_residual_and_counts() {
    let source = include_str!("sverif/generated/fresh_points.tsv");
    let mut counts = std::collections::BTreeMap::new();
    for line in source.lines().skip(2) {
        let f: Vec<_> = line.split('\t').collect();
        let name = f[1];
        if ![
            "fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt", "npv", "irr", "mirr",
        ]
        .contains(&name)
            || f[2] == "underflow"
        {
            continue;
        }
        *counts
            .entry((f[0].to_string(), name.to_string()))
            .or_insert(0) += 1;
        if !["fv", "pv", "pmt"].contains(&name) || f[0] != "f64" {
            continue;
        }
        let a = numbers(f[4]);
        let o = numbers(f[5])[0];
        let w = match f[3] {
            "begin" => Some(When::Begin),
            _ => Some(When::End),
        };
        let got = invoke::<f64>(name, &a, w).unwrap()[0];
        let begin = f[3] == "begin";
        for v in [o, got] {
            let (res, scale) = match name {
                "fv" => tvm_residual(a[0], a[1], a[2], a[3], v, begin),
                "pv" => tvm_residual(a[0], a[1], a[2], v, a[3], begin),
                _ => tvm_residual(a[0], a[1], v, a[2], a[3], begin),
            };
            assert!(
                res.abs() <= 1e-6 * scale.max(f64::MIN_POSITIVE),
                "{name} case {} residual {res} scale {scale}",
                f[2]
            );
        }
    }
    assert_eq!(counts.len(), 20);
    assert!(counts.values().all(|n| *n == 6), "{counts:?}");
}

#[test]
fn fresh_calls_are_repeatable() {
    // Given every fresh row, when called twice, then every output bit repeats (D4.28).
    fn check<T: Float>(kind: &str) {
        for line in include_str!("sverif/generated/fresh_points.tsv")
            .lines()
            .skip(2)
        {
            let fields: Vec<_> = line.split('\t').collect();
            if fields[0] != kind {
                continue;
            }
            let args: Vec<_> = numbers(fields[4]).into_iter().map(T::from_f64).collect();
            let when = match fields[3] {
                "begin" => Some(When::Begin),
                "end" => Some(When::End),
                _ => None,
            };
            let bits = || {
                invoke(fields[1], &args, when)
                    .unwrap()
                    .iter()
                    .map(|v| v.to_f64().to_bits())
                    .collect::<Vec<_>>()
            };
            assert_eq!(bits(), bits(), "{kind} {} {}", fields[1], fields[2]);
        }
        let items = || {
            schedule(T::from_f64(0.0037), 360, T::from_f64(713.0))
                .unwrap()
                .map(|p| {
                    (
                        p.number,
                        [p.payment, p.interest, p.principal, p.balance]
                            .map(|v| v.to_f64().to_bits()),
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(items(), items());
    }
    check::<f64>("f64");
    check::<f32>("f32");
}

#[test]
fn corrected_overflow_and_symmetry_statements() {
    // Given D3.22's explicit amount, when evaluated, then only f32 overflows.
    assert!(matches!(
        fv(0.1_f32, 500.0, 1e30, 0.0, When::End),
        Err(Error::NoValue { .. })
    ));
    assert!(
        fv(0.1_f64, 500.0, 1e30, 0.0, When::End)
            .unwrap()
            .is_finite()
    );
    // Given D4.26, when flows are scaled, then NPV scales and payment changes sign.
    let flows = [-713.0, 251.0, 317.0, 401.0];
    let scaled = flows.map(|v| 2.0 * v);
    assert_eq!(
        npv(0.037, &scaled).unwrap(),
        2.0 * npv(0.037, &flows).unwrap()
    );
    for when in [When::End, When::Begin] {
        assert_eq!(
            pmt(0.037, 17.0, -713.0, -53.0, when).unwrap(),
            -pmt(0.037, 17.0, 713.0, 53.0, when).unwrap()
        );
        // Given D4.1, when FV is inverted, then PV has its original sign.
        let future = fv(0.037, 17.0, -61.0, 713.0, when).unwrap();
        let back = pv(0.037, 17.0, -61.0, future, when).unwrap();
        assert!((back - 713.0).abs() <= 64.0 * f64::EPSILON * 713.0);
    }
}

// SVERIF F3 (scalar oracle quotas). The references below are independent of the crate: closed forms in f64
// with ln_1p and exp_m1, residual checks and solver constructions with a known root.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(self.0 >> 32).unwrap()) / 4_294_967_296.0
    }
    fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    fn log_between(&mut self, lo: f64, hi: f64) -> f64 {
        (lo.ln() + (hi.ln() - lo.ln()) * self.next()).exp()
    }
    fn count(&mut self, lo: f64, hi: f64) -> u32 {
        common::int(self.between(lo, hi).floor())
    }
    fn when(&mut self) -> When {
        if self.next() < 0.5 {
            When::End
        } else {
            When::Begin
        }
    }
}
fn round<T: Float>(v: f64) -> f64 {
    T::from_f64(v).to_f64()
}
fn annuity_factor(r: f64, n: f64) -> f64 {
    if r == 0.0 {
        n
    } else {
        (n * r.ln_1p()).exp_m1() / r
    }
}
fn timing(w: When) -> f64 {
    if matches!(w, When::Begin) { 1.0 } else { 0.0 }
}

fn quota_tvm<T: Float>() {
    let mut rng = Lcg(0x5eed_0001);
    let eps = T::EPSILON.to_f64();
    for case in 0..50 {
        let r = round::<T>(rng.between(0.002, 0.12));
        let n = f64::from(rng.count(2.0, 60.0));
        let a = round::<T>(rng.between(50.0, 900.0));
        let b = round::<T>(rng.between(100.0, 9000.0));
        let w = rng.when();
        let begin = matches!(w, When::Begin);
        let (x, y, z) = (T::from_f64(r), T::from_f64(n), T::from_f64(a));
        let bb = T::from_f64(b);
        let checks = [
            ("fv", fv(x, y, z, bb, w), 3),
            ("pv", pv(x, y, z, bb, w), 2),
            ("pmt", pmt(x, y, bb, z, w), 1),
        ];
        for (name, got, slot) in checks {
            let v = got.unwrap().to_f64();
            let (res, scale) = match slot {
                3 => tvm_residual(r, n, a, b, v, begin),
                2 => tvm_residual(r, n, a, v, b, begin),
                _ => tvm_residual(r, n, v, b, a, begin),
            };
            assert!(
                res.abs() <= 64.0 * eps * scale,
                "{name} case {case}: residual {res} scale {scale}"
            );
        }
        let w_f = 1.0 + r * timing(w);
        let g = annuity_factor(r, n);
        let apv = annuity_pv(x, y, z, w).unwrap().to_f64();
        let ref_pv = a * w_f * g / (1.0 + r).powf(n);
        assert!(
            (apv - ref_pv).abs() <= 256.0 * eps * ref_pv.abs(),
            "annuity_pv {case}"
        );
        let afv = annuity_fv(x, y, z, w).unwrap().to_f64();
        assert!(
            (afv - a * w_f * g).abs() <= 256.0 * eps * (a * w_f * g).abs(),
            "annuity_fv {case}"
        );
    }
    // Thirty annuity points each are covered above for each type; extend the count with thirty more annuity-only points.
    for case in 0..30 {
        let r = round::<T>(rng.between(0.001, 0.2));
        let n = f64::from(rng.count(1.0, 40.0));
        let a = round::<T>(rng.log_between(1.0, 1e5));
        let g = annuity_factor(r, n);
        let got = annuity_fv(T::from_f64(r), T::from_f64(n), T::from_f64(a), When::End).unwrap();
        assert!(
            (got.to_f64() - a * g).abs() <= 256.0 * eps * (a * g).abs(),
            "annuity_fv extra {case}"
        );
    }
}
#[test]
fn quota_tvm_annuity_f64() {
    quota_tvm::<f64>();
}
#[test]
fn quota_tvm_annuity_f32() {
    quota_tvm::<f32>();
}

fn npv_ref(r: f64, flows: &[f64]) -> (f64, f64) {
    let mut sum = 0.0;
    let mut scale = 0.0;
    for (i, c) in flows.iter().enumerate() {
        let t = c / (1.0 + r).powi(i32::try_from(i).unwrap());
        sum += t;
        scale += t.abs();
    }
    (sum, scale)
}
fn quota_irr<T: Float>() {
    let mut rng = Lcg(0x5eed_0002);
    let tol = if T::MANTISSA_DIGITS > 30 { 1e-9 } else { 1e-4 };
    for case in 0..30 {
        let len = 3 + usize::try_from(rng.count(0.0, 8.0)).unwrap();
        let mut flows = vec![-round::<T>(rng.between(500.0, 5000.0))];
        for _ in 1..len {
            flows.push(round::<T>(rng.between(50.0, 2500.0)));
        }
        let sum: f64 = flows.iter().sum();
        if sum <= 0.0 {
            flows[len - 1] += -sum + 100.0;
            flows[len - 1] = round::<T>(flows[len - 1]);
        }
        let typed: Vec<T> = flows.iter().map(|v| T::from_f64(*v)).collect();
        let r = irr(&typed).unwrap().to_f64();
        let (res, scale) = npv_ref(r, &flows);
        assert!(
            res.abs() <= tol * scale,
            "irr case {case}: r {r} residual {res} scale {scale}"
        );
    }
}
#[test]
fn quota_irr_f64() {
    quota_irr::<f64>();
}
#[test]
fn quota_irr_f32() {
    quota_irr::<f32>();
}

fn exponent_grid<T: Float>(lo: u32, hi: u32, step: usize) {
    let eps = T::EPSILON.to_f64();
    let n = 100.0;
    for x in (lo..=hi).step_by(step) {
        let r = round::<T>((f64::from(x) / n).exp_m1());
        let x_real = n * r.ln_1p();
        let (rt, nt, one) = (T::from_f64(r), T::from_f64(n), T::from_f64(1.0));
        // pv of a unit payment: (1 - e^-x) / r, finite whatever the size of x.
        let want = -(-(-x_real).exp_m1() / r);
        let got = pv(rt, nt, one, T::ZERO, When::End).unwrap().to_f64();
        assert!(
            (got - want).abs() <= 64.0 * eps * want.abs(),
            "pv x {x}: {got} {want}"
        );
        // pmt for a unit present value: -r / (1 - e^-x).
        let want = -r / -(-x_real).exp_m1();
        let got = pmt(rt, nt, one, T::ZERO, When::End).unwrap().to_f64();
        assert!(
            (got - want).abs() <= 64.0 * eps * want.abs(),
            "pmt x {x}: {got} {want}"
        );
        // fv grows as e^x: a finite result must match, an overflow must be a checked error.
        let want = -x_real.exp_m1() / r;
        match fv(rt, nt, one, T::ZERO, When::End) {
            Ok(v) => {
                assert!(v.to_f64().is_finite());
                assert!(
                    (v.to_f64() - want).abs() <= 64.0 * eps * want.abs(),
                    "fv x {x}"
                );
            }
            Err(e) => {
                assert!(matches!(e, Error::NoValue { .. }), "fv x {x}: {e:?}");
                assert!(
                    want.abs() > T::MAX.to_f64() / 4.0 || !want.is_finite(),
                    "fv x {x} refused early"
                );
            }
        }
    }
}
#[test]
fn exponent_grid_f64() {
    exponent_grid::<f64>(700, 800, 5);
}
#[test]
fn exponent_grid_f32() {
    exponent_grid::<f32>(80, 90, 1);
}

fn switch_neighbours<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let (n, a, b) = (10.0, 100.0, 1000.0);
    let base = fv(
        T::ZERO,
        T::from_f64(n),
        T::from_f64(a),
        T::from_f64(b),
        When::End,
    )
    .unwrap()
    .to_f64();
    let small = [1e-300, 1e-100, 1e-40, 1e-20];
    let floor = if T::MANTISSA_DIGITS > 30 {
        small.to_vec()
    } else {
        vec![1e-30_f64, 1e-25]
    };
    for s in floor {
        for r in [s, -s] {
            let rt = T::from_f64(r);
            if rt.to_f64() == 0.0 {
                continue;
            }
            let got = fv(
                rt,
                T::from_f64(n),
                T::from_f64(a),
                T::from_f64(b),
                When::End,
            )
            .unwrap()
            .to_f64();
            assert!(
                (got - base).abs() <= 64.0 * eps * base.abs(),
                "fv r {r}: {got} {base}"
            );
            let (res, scale) = tvm_residual(rt.to_f64(), n, a, b, got, false);
            assert!(res.abs() <= 64.0 * eps * scale, "residual r {r}");
        }
    }
    let pm0 = pmt(T::ZERO, T::from_f64(n), T::from_f64(b), T::ZERO, When::End)
        .unwrap()
        .to_f64();
    let pm1 = pmt(
        T::from_f64(1e-20),
        T::from_f64(n),
        T::from_f64(b),
        T::ZERO,
        When::End,
    )
    .unwrap()
    .to_f64();
    assert!((pm0 - pm1).abs() <= 64.0 * eps * pm0.abs());
}
#[test]
fn switch_neighbours_f64() {
    switch_neighbours::<f64>();
}
#[test]
fn switch_neighbours_f32() {
    switch_neighbours::<f32>();
}

fn solver_cases<T: Float>() {
    let tol = if T::MANTISSA_DIGITS > 30 { 1e-9 } else { 2e-3 };
    let cell = |j: i32| 1e-3 * 1.25_f64.powi(j);
    // Case 1 to 4: rate() recovers a known root on a grid node, mid-cell, a small and a large root.
    let roots = [cell(12), f64::midpoint(cell(20), cell(21)), 3e-6, 4.0];
    for r in roots {
        let r = round::<T>(r);
        let (n, p, v) = (24.0, -100.0, 1000.0);
        let f = -(v * (1.0 + r).powf(n) + p * (1.0 + r) * 0.0 + p * annuity_factor(r, n));
        let got = rate(
            T::from_f64(n),
            T::from_f64(p),
            T::from_f64(v),
            T::from_f64(round::<T>(f)),
            When::End,
        );
        let got = got.unwrap().to_f64();
        let (res, scale) = tvm_residual(got, n, p, v, round::<T>(f), false);
        assert!(
            res.abs() <= tol * scale.max(f64::MIN_POSITIVE),
            "rate root {r}: got {got} residual {res}"
        );
    }
    // Case 5: two roots 0.100 and 0.101 inside one cell: a result with a small residual or a stated NoSolution.
    let (v1, v2) = (1.0 / 1.1, 1.0 / 1.101);
    let p = 1.0 / (v1 * v2);
    let flows = [-1.0, p * (v1 + v2), -p];
    let typed = flows.map(T::from_f64);
    match irr(&typed) {
        Ok(r) => {
            let (res, scale) = npv_ref(r.to_f64(), &flows.map(round::<T>));
            assert!(res.abs() <= 1e-2 * scale, "two-root irr {r:?}");
        }
        Err(e) => assert!(
            matches!(e, Error::NoSolution { .. } | Error::NoValue { .. }),
            "{e:?}"
        ),
    }
    // One sign only: no root.
    assert!(irr(&[T::from_f64(1.0), T::from_f64(2.0)]).is_err());
}
#[test]
fn solver_cases_f64() {
    solver_cases::<f64>();
}
#[test]
fn solver_cases_f32() {
    solver_cases::<f32>();
}

fn sweep<T: Float>(seed: u64) {
    let mut rng = Lcg(seed);
    let mut errors = 0_u32;
    let mut check = |name: &str, r: Result<T, Error>| match r {
        Ok(v) => assert!(v.to_f64().is_finite(), "{name} returned a nonfinite value"),
        Err(Error::NoValue { .. } | Error::NoSolution { .. }) => errors += 1,
        Err(e) => panic!("{name}: valid input rejected: {e:?}"),
    };
    for _ in 0..10_000 {
        let t = |v: f64| T::from_f64(v);
        let r = t(rng.between(-0.5, 2.0));
        let rp = t(rng.log_between(1e-6, 2.0));
        let n = t((rng.count(1.0, 400.0)).into());
        let a = t(rng.log_between(1e-3, 1e8) * if rng.next() < 0.5 { -1.0 } else { 1.0 });
        let b = t(rng.log_between(1e-3, 1e8));
        let w = rng.when();
        let per = 1 + common::int((rng.next() * n.to_f64()).floor());
        let life = 1 + common::int((rng.next() * 40.0).floor());
        let per_year = 1 + common::int((rng.next() * 12.0).floor());
        let g = t(rng.between(-0.5, 0.5));
        let salvage = t(b.to_f64() * rng.between(0.0, 0.5));
        check("fv", fv(r, n, a, b, w));
        check("pv", pv(r, n, a, b, w));
        check("pmt", pmt(r, n, a, b, w));
        check("nper", nper(rp, a, b, t(-2.0 * b.to_f64()), w));
        check("rate", rate(n, a, b, t(-b.to_f64() * 3.0), w));
        check("ipmt", ipmt(r, per, n, a, b, w));
        check("ppmt", ppmt(r, per, n, a, b, w));
        check("annuity_pv", annuity_pv(r, n, a, w));
        check("annuity_fv", annuity_fv(r, n, a, w));
        check("growing_annuity_pv", growing_annuity_pv(rp, g, n, a));
        check("perpetuity", perpetuity(rp, a, w));
        check(
            "growing_perpetuity",
            growing_perpetuity(t(rng.between(0.2, 2.0)), g, a),
        );
        check("sinking_fund_payment", sinking_fund_payment(r, n, b, w));
        check("simple_interest", simple_interest(a, rp, n));
        check(
            "compound_amount",
            compound_amount(a, rp, per_year, t(rng.between(0.1, 30.0))),
        );
        check(
            "continuous_amount",
            continuous_amount(a, rp, t(rng.between(0.1, 30.0))),
        );
        check("effective_rate", effective_rate(rp, per_year));
        check("nominal_rate", nominal_rate(rp, per_year));
        check(
            "time_to_multiple",
            time_to_multiple(rp, t(rng.between(1.1, 10.0))),
        );
        check("straight_line", straight_line(b, t(0.0), life));
        check(
            "declining_balance",
            declining_balance(b, salvage, life, 1 + per % life),
        );
        check(
            "double_declining_balance",
            double_declining_balance(b, salvage, life, 1 + per % life),
        );
        check(
            "sum_of_years_digits",
            sum_of_years_digits(b, salvage, life, 1 + per % life),
        );
        let flows = [a, b, t(rng.between(-1e4, 1e4)), b];
        check("npv", npv(rp, &flows));
        check("irr", irr(&flows));
        check("mirr", mirr(&flows, rp, rp));
        let loan = 1 + common::int((rng.next() * 360.0).floor());
        check("total_interest", total_interest(rp.min_f(t(0.05)), loan, b));
        check(
            "balance_after",
            balance_after(rp.min_f(t(0.05)), loan, b, loan / 2),
        );
    }
    assert!(errors < 40_000, "too many checked errors: {errors}");
}
trait MinF: Copy {
    fn min_f(self, o: Self) -> Self;
}
impl<T: Float> MinF for T {
    fn min_f(self, o: Self) -> Self {
        if self.to_f64() < o.to_f64() { self } else { o }
    }
}
#[test]
fn ten_thousand_valid_points_f64() {
    sweep::<f64>(0x5eed_0003);
}
#[test]
fn ten_thousand_valid_points_f32() {
    sweep::<f32>(0x5eed_0004);
}

fn both<F, G>(name: &str, bound: f64, f: F, g: G)
where
    F: Fn() -> Result<f32, Error>,
    G: Fn() -> Result<f64, Error>,
{
    let (lo, hi) = (f64::from(f().unwrap()), g().unwrap());
    assert!(
        (lo - hi).abs() <= bound * f64::from(f32::EPSILON) * hi.abs(),
        "{name}: f32 {lo} f64 {hi}"
    );
}
#[test]
fn cross_precision_f32_rounded_points() {
    let mut rng = Lcg(0x5eed_0005);
    for _ in 0..20 {
        let r = round::<f32>(rng.between(0.002, 0.1));
        let n = f64::from(rng.count(2.0, 48.0));
        let a = round::<f32>(rng.between(50.0, 900.0));
        let b = round::<f32>(rng.between(100.0, 9000.0));
        let w = rng.when();
        let (r32, n32, a32, b32) = (
            f32::from_f64(r),
            f32::from_f64(n),
            f32::from_f64(a),
            f32::from_f64(b),
        );
        both(
            "fv",
            128.0,
            || fv(r32, n32, a32, b32, w),
            || fv(r, n, a, b, w),
        );
        both(
            "pv",
            128.0,
            || pv(r32, n32, a32, b32, w),
            || pv(r, n, a, b, w),
        );
        both(
            "pmt",
            128.0,
            || pmt(r32, n32, a32, b32, w),
            || pmt(r, n, a, b, w),
        );
        both(
            "annuity_pv",
            128.0,
            || annuity_pv(r32, n32, a32, w),
            || annuity_pv(r, n, a, w),
        );
        both(
            "annuity_fv",
            128.0,
            || annuity_fv(r32, n32, a32, w),
            || annuity_fv(r, n, a, w),
        );
        both(
            "sinking",
            128.0,
            || sinking_fund_payment(r32, n32, b32, w),
            || sinking_fund_payment(r, n, b, w),
        );
        both(
            "simple",
            128.0,
            || simple_interest(a32, r32, n32),
            || simple_interest(a, r, n),
        );
        both(
            "compound",
            128.0,
            || compound_amount(a32, r32, 4, 5.0),
            || compound_amount(a, r, 4, 5.0),
        );
        both(
            "continuous",
            128.0,
            || continuous_amount(a32, r32, 5.0),
            || continuous_amount(a, r, 5.0),
        );
        both(
            "effective",
            128.0,
            || effective_rate(r32, 12),
            || effective_rate(r, 12),
        );
    }
}

#[test]
fn d221_applicability_is_read_evidence() {
    // Given D2.21, when the sources are read, then each caller-type rule is stated in the docs and the report names no invented coefficients.
    for (file, text) in [
        ("tvm", include_str!("../src/tvm.rs")),
        ("annuity", include_str!("../src/annuity.rs")),
        ("periods_rate", include_str!("../src/periods_rate.rs")),
        ("interest", include_str!("../src/interest.rs")),
    ] {
        assert!(text.contains("D45 rule"), "{file}: no D45 precision rule");
    }
    let report = include_str!("../docs/sverif/report.md");
    assert!(report.contains("no published f64 coefficients identified"));
}

/// Fixed base set of the fresh generator: each fresh function has a case limit in
/// `BASE_CASE_LIMIT`, and the fixtures hold a non-error base case at or under it for both
/// precisions, so appended fixture rows (higher case numbers) do not move the fresh points.
#[test]
fn fresh_bases_are_a_fixed_case_set() {
    let generator = include_str!("../tools/sverif/fresh_points.py");
    let start = generator
        .find("BASE_CASE_LIMIT = {")
        .expect("generator has BASE_CASE_LIMIT");
    let body = &generator[start..];
    let body = &body[body.find('{').unwrap() + 1..body.find('}').unwrap()];
    let limits: std::collections::BTreeMap<&str, u32> = body
        .split(',')
        .filter(|s| !s.trim().is_empty())
        .map(|s| {
            let (k, v) = s.split_once(':').unwrap();
            (k.trim().trim_matches('"'), v.trim().parse().unwrap())
        })
        .collect();
    assert!(generator.contains("int(r[\"case\"]) <= BASE_CASE_LIMIT[name]"));
    let fresh: std::collections::BTreeSet<&str> = include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
        .map(|l| l.split('\t').nth(1).unwrap())
        .collect();
    for rows in [
        common::read(common::fixture_file::<f64>()),
        common::read(common::fixture_file::<f32>()),
    ] {
        for name in &fresh {
            let limit = *limits
                .get(name)
                .unwrap_or_else(|| panic!("{name}: no base case limit"));
            assert!(
                rows.iter()
                    .any(|r| r.function == *name && r.case <= limit && r.o.is_ok()),
                "{name}: no base case at or under {limit}"
            );
        }
    }
}
