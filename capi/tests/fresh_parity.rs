//! Fresh independent TVM points through the C boundary and the core crate (D5.16).
//! Writes oracle rows plus the core result bits to `target/sverif/fresh_rust.tsv` for the wasm and Go replays.
use core::fmt::Write as _;
use ricemath_finite_math::{self as core_math, Error, Float, When};
use ricemath_finite_math_capi as capi;

const TVM: [&str; 10] = [
    "fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt", "npv", "irr", "mirr",
];
type Detail = capi::RmFiniteErrorDetail;

#[rustfmt::skip]
macro_rules! surface {
    ($m:ident, $t:ty, $fv:ident, $pv:ident, $pmt:ident, $nper:ident, $rate:ident, $ipmt:ident, $ppmt:ident, $npv:ident, $irr:ident, $mirr:ident) => {
        mod $m {
            use super::*;
            pub(crate) fn run(name: &str, a: &[f64], when: i32) -> (Result<$t, i32>, Result<$t, Error>) {
                let x: Vec<$t> = a.iter().map(|v| <$t as Float>::from_f64(*v)).collect();
                let g = |i: usize| x.get(i).copied().unwrap_or_default();
                let tail = |i: usize| x.get(i..).unwrap_or_default();
                let w = if when == 1 { When::Begin } else { When::End };
                let n = if name.ends_with("pmt") && name != "pmt" { format!("{}", a.get(1).copied().unwrap_or_default()).parse().unwrap_or(0) } else { 0 };
                let mut out: $t = -12345.25;
                let mut d: Detail = capi::fault_of(&Error::Singular, &[]).detail();
                let (p, q) = (&raw mut out, &raw mut d);
                // SAFETY: every input slice outlives the call; out and d are live and disjoint.
                let (code, want) = unsafe { match name {
                    "fv" => (capi::$fv(g(0), g(1), g(2), g(3), when, p, q), core_math::fv(g(0), g(1), g(2), g(3), w)),
                    "pv" => (capi::$pv(g(0), g(1), g(2), g(3), when, p, q), core_math::pv(g(0), g(1), g(2), g(3), w)),
                    "pmt" => (capi::$pmt(g(0), g(1), g(2), g(3), when, p, q), core_math::pmt(g(0), g(1), g(2), g(3), w)),
                    "nper" => (capi::$nper(g(0), g(1), g(2), g(3), when, p, q), core_math::nper(g(0), g(1), g(2), g(3), w)),
                    "rate" => (capi::$rate(g(0), g(1), g(2), g(3), when, p, q), core_math::rate(g(0), g(1), g(2), g(3), w)),
                    "ipmt" => (capi::$ipmt(g(0), n, g(2), g(3), g(4), when, p, q), core_math::ipmt(g(0), n, g(2), g(3), g(4), w)),
                    "ppmt" => (capi::$ppmt(g(0), n, g(2), g(3), g(4), when, p, q), core_math::ppmt(g(0), n, g(2), g(3), g(4), w)),
                    "npv" => (capi::$npv(g(0), tail(1).as_ptr(), tail(1).len(), p, q), core_math::npv(g(0), tail(1))),
                    "irr" => (capi::$irr(x.as_ptr(), x.len(), p, q), core_math::irr(&x)),
                    "mirr" => (capi::$mirr(tail(2).as_ptr(), tail(2).len(), g(0), g(1), p, q), core_math::mirr(tail(2), g(0), g(1))),
                    other => panic!("unknown function {other}"),
                } };
                (if code == 0 { Ok(out) } else { Err(code) }, want)
            }
        }
    };
}
#[rustfmt::skip]
surface!(s64, f64, rm_finite_fv, rm_finite_pv, rm_finite_pmt, rm_finite_nper, rm_finite_rate, rm_finite_ipmt, rm_finite_ppmt, rm_finite_npv, rm_finite_irr, rm_finite_mirr);
#[rustfmt::skip]
surface!(s32, f32, rm_finite_fv_f32, rm_finite_pv_f32, rm_finite_pmt_f32, rm_finite_nper_f32, rm_finite_rate_f32, rm_finite_ipmt_f32, rm_finite_ppmt_f32, rm_finite_npv_f32, rm_finite_irr_f32, rm_finite_mirr_f32);

#[rustfmt::skip]
fn ulps(a: f64, b: f64, wide: bool) -> u64 {
    let key = |v: f64| {
        let bits = if wide { v.to_bits() } else { u64::from(<f32 as Float>::from_f64(v).to_bits()) << 32 };
        if bits >> 63 == 1 { !bits } else { bits | (1 << 63) }
    };
    let d = key(a).abs_diff(key(b));
    if wide { d } else { d >> 32 }
}

#[test]
#[rustfmt::skip]
fn fresh_tvm_points_agree_between_c_and_core() {
    let (mut report, mut seen) = (String::new(), std::collections::BTreeMap::new());
    let table = include_str!("../../tests/sverif/generated/fresh_points.tsv");
    for line in table.lines().skip(2) {
        let f: Vec<_> = line.split('\t').collect();
        if !TVM.contains(&f[1]) || f[2] == "underflow" { continue; }
        let num = |s: &str| -> Vec<f64> { s.split(',').map(|v| v.parse().unwrap()).collect() };
        let (a, o, scale, k) = (num(f[4]), num(f[5])[0], num(f[6])[0], num(f[7])[0]);
        let (kind, name, case) = (f[0], f[1], f[2]);
        *seen.entry((kind, name)).or_insert(0) += 1;
        let when = i32::from(f[3] == "begin");
        let (c, r, eps) = if kind == "f64" {
            let (c, r) = s64::run(name, &a, when);
            (c.expect("C status"), r.expect("core result"), f64::EPSILON)
        } else {
            let (c, r) = s32::run(name, &a, when);
            (f64::from(c.expect("C status")), f64::from(r.expect("core result")), f64::from(f32::EPSILON))
        };
        assert!(ulps(c, r, kind == "f64") <= 1, "{kind} {name} {case}: C {c} core {r}");
        assert!((c - o).abs() <= k * eps * scale, "{kind} {name} {case}: C {c} oracle {o}");
        writeln!(report, "{}\t{:016x}", f[..8].join("\t"), r.to_bits()).unwrap();
    }
    assert!(seen.len() == 20 && seen.values().all(|n| *n == 6), "{seen:?}");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/sverif");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("fresh_rust.tsv"), report).unwrap();
}

#[test]
fn fresh_error_codes_are_mapped() {
    // Given invalid inputs, when called through C, then the status carries kind and argument position.
    let bad = [-1.0, 120.0, -100.0, -100.0];
    assert_eq!(s64::run("fv", &bad, 0).0, Err(257));
    assert_eq!(s32::run("fv", &bad, 0).0, Err(257));
    assert!(s64::run("irr", &[1.0, 2.0, 3.0], 0).0.is_err());
}

// The function-number dispatch of the wasm crate, compiled here over the same core (no new dependency).
#[path = "../../wasm/src/lib.rs"]
pub mod dispatch;

#[test]
#[rustfmt::skip]
fn python_fresh_points_write_the_rust_reference() {
    // Given 20 fresh points per release function and type, when the core runs them,
    // then the result bits (or the error status) go to target/sverif/fresh_rust_python.tsv.
    let table = include_str!("../../tests/sverif/generated/python_fresh_points.tsv");
    let (mut report, mut seen) = (String::new(), std::collections::BTreeMap::new());
    for line in table.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let (kind, name, case) = (f[0], f[1], f[2]);
        let index = dispatch::FUNCTION_NAMES.iter().position(|n| n.to_bytes() == name.as_bytes()).expect("function");
        let args: Vec<f64> = f[4].split(',').map(|v| v.parse().unwrap()).collect();
        let when = i32::from(f[3] == "begin");
        let mut out = Vec::new();
        let number = u32::try_from(index).unwrap();
        let result = if kind == "f64" { dispatch::call::<f64>(number, when, &args, &mut out) } else { dispatch::call::<f32>(number, when, &args, &mut out) };
        let status = match &result { Ok(()) => 0, Err(dispatch::Fault::Core(e)) => capi::error_status(e), Err(dispatch::Fault::BadCall(_)) => 100 };
        let bits: Vec<_> = out.iter().map(|v| format!("{:016x}", v.to_bits())).collect();
        let bits = if result.is_ok() { bits.join(",") } else { "-".into() };
        *seen.entry((kind, name)).or_insert(0) += 1;
        writeln!(report, "{kind}\t{name}\t{case}\t{status}\t{bits}").unwrap();
    }
    assert!(seen.len() == 2 * 42 /* the fresh table holds the first 42 functions */ && seen.values().all(|n| *n == 20), "{seen:?}");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/sverif");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("fresh_rust_python.tsv"), report).unwrap();
}
