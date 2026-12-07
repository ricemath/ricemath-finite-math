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
