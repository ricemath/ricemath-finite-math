//! Fresh independent TVM points through the C boundary and the core crate (D5.16).
//! The test also writes the core results to `target/sverif/fresh_rust.tsv` for the wasm and Go replays.
use ricemath_finite_math::{self as core_math, Error, When};
use ricemath_finite_math_capi as capi;
use std::fmt::Write as _;

const TVM: [&str; 10] = [
    "fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt", "npv", "irr", "mirr",
];

fn numbers(text: &str) -> Vec<f64> {
    text.split(',')
        .map(|v| v.parse().expect("number"))
        .collect()
}

fn count(value: f64) -> u32 {
    assert!(value >= 0.0 && value.fract() == 0.0 && value < 1e9);
    format!("{value}").parse().expect("count")
}

type Detail = capi::RmFiniteErrorDetail;

// One module per float type: the C names differ only by the f32 suffix.
macro_rules! surface {
    ($m:ident, $t:ty, $fv:ident, $pv:ident, $pmt:ident, $nper:ident, $rate:ident, $ipmt:ident,
     $ppmt:ident, $npv:ident, $irr:ident, $mirr:ident) => {
        mod $m {
            use super::*;
            pub(crate) type T = $t;
            // Returns the C result (or its code) and the core result.
            pub(crate) fn run(
                name: &str,
                a: &[f64],
                when: i32,
            ) -> (Result<T, i32>, Result<T, Error>) {
                #[allow(trivial_numeric_casts, clippy::cast_possible_truncation)]
                let x: Vec<T> = a.iter().map(|v| *v as T).collect();
                let w = if when == 1 { When::Begin } else { When::End };
                let mut out: T = -12345.25;
                let mut d: Detail = capi::fault_of(&Error::Singular, &[]).detail();
                let (p, q) = (&raw mut out, &raw mut d);
                // SAFETY: every input slice outlives the call; out and d are live and disjoint.
                let (code, want) = unsafe {
                    match name {
                        "fv" => (
                            capi::$fv(x[0], x[1], x[2], x[3], when, p, q),
                            core_math::fv(x[0], x[1], x[2], x[3], w),
                        ),
                        "pv" => (
                            capi::$pv(x[0], x[1], x[2], x[3], when, p, q),
                            core_math::pv(x[0], x[1], x[2], x[3], w),
                        ),
                        "pmt" => (
                            capi::$pmt(x[0], x[1], x[2], x[3], when, p, q),
                            core_math::pmt(x[0], x[1], x[2], x[3], w),
                        ),
                        "nper" => (
                            capi::$nper(x[0], x[1], x[2], x[3], when, p, q),
                            core_math::nper(x[0], x[1], x[2], x[3], w),
                        ),
                        "rate" => (
                            capi::$rate(x[0], x[1], x[2], x[3], when, p, q),
                            core_math::rate(x[0], x[1], x[2], x[3], w),
                        ),
                        "ipmt" => {
                            let n = count(a[1]);
                            (
                                capi::$ipmt(x[0], n, x[2], x[3], x[4], when, p, q),
                                core_math::ipmt(x[0], n, x[2], x[3], x[4], w),
                            )
                        }
                        "ppmt" => {
                            let n = count(a[1]);
                            (
                                capi::$ppmt(x[0], n, x[2], x[3], x[4], when, p, q),
                                core_math::ppmt(x[0], n, x[2], x[3], x[4], w),
                            )
                        }
                        "npv" => (
                            capi::$npv(x[0], x[1..].as_ptr(), x.len() - 1, p, q),
                            core_math::npv(x[0], &x[1..]),
                        ),
                        "irr" => (capi::$irr(x.as_ptr(), x.len(), p, q), core_math::irr(&x)),
                        "mirr" => (
                            capi::$mirr(x[2..].as_ptr(), x.len() - 2, x[0], x[1], p, q),
                            core_math::mirr(&x[2..], x[0], x[1]),
                        ),
                        other => panic!("unknown function {other}"),
                    }
                };
                (if code == 0 { Ok(out) } else { Err(code) }, want)
            }
        }
    };
}
surface!(
    s64,
    f64,
    rm_finite_fv,
    rm_finite_pv,
    rm_finite_pmt,
    rm_finite_nper,
    rm_finite_rate,
    rm_finite_ipmt,
    rm_finite_ppmt,
    rm_finite_npv,
    rm_finite_irr,
    rm_finite_mirr
);
surface!(
    s32,
    f32,
    rm_finite_fv_f32,
    rm_finite_pv_f32,
    rm_finite_pmt_f32,
    rm_finite_nper_f32,
    rm_finite_rate_f32,
    rm_finite_ipmt_f32,
    rm_finite_ppmt_f32,
    rm_finite_npv_f32,
    rm_finite_irr_f32,
    rm_finite_mirr_f32
);

// Distance in units in the last place between two finite values of one type.
fn ulps64(a: f64, b: f64) -> u64 {
    let key = |v: f64| {
        let bits = v.to_bits();
        if bits >> 63 == 1 {
            !bits
        } else {
            bits | (1 << 63)
        }
    };
    key(a).abs_diff(key(b))
}
fn ulps32(a: f32, b: f32) -> u32 {
    let key = |v: f32| {
        let bits = v.to_bits();
        if bits >> 31 == 1 {
            !bits
        } else {
            bits | (1 << 31)
        }
    };
    key(a).abs_diff(key(b))
}

#[test]
fn fresh_tvm_points_agree_between_c_and_core() {
    let mut report = String::new();
    let mut seen = std::collections::BTreeMap::new();
    for line in include_str!("../../tests/sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
    {
        let f: Vec<_> = line.split('\t').collect();
        if !TVM.contains(&f[1]) || f[2] == "underflow" {
            continue;
        }
        let when = i32::from(f[3] == "begin");
        let a = numbers(f[4]);
        let o = numbers(f[5])[0];
        let scale = numbers(f[6])[0];
        let k: f64 = f[7].parse().unwrap();
        *seen.entry((f[0], f[1])).or_insert(0) += 1;
        let (name, case) = (f[1], f[2]);
        if f[0] == "f64" {
            let (c, r) = s64::run(name, &a, when);
            let (c, r) = (c.expect("C status"), r.expect("core result"));
            assert!(ulps64(c, r) <= 1, "f64 {name} {case}: C {c} core {r}");
            assert!(
                (c - o).abs() <= k * f64::EPSILON * scale,
                "f64 {name} {case}: C {c} oracle {o}"
            );
            writeln!(report, "f64\t{name}\t{case}\t{:016x}", r.to_bits()).unwrap();
        } else {
            let (c, r) = s32::run(name, &a, when);
            let (c, r) = (c.expect("C status"), r.expect("core result"));
            assert!(ulps32(c, r) <= 1, "f32 {name} {case}: C {c} core {r}");
            assert!(
                (f64::from(c) - o).abs() <= k * f64::from(f32::EPSILON) * scale,
                "f32 {name} {case}: C {c} oracle {o}"
            );
            writeln!(
                report,
                "f32\t{name}\t{case}\t{:016x}",
                f64::from(r).to_bits()
            )
            .unwrap();
        }
    }
    assert_eq!(seen.len(), 20);
    assert!(seen.values().all(|n| *n == 6), "{seen:?}");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/sverif");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("fresh_rust.tsv"), report).unwrap();
}

#[test]
fn fresh_error_codes_are_mapped() {
    // Given invalid inputs, when called through C, then the status carries kind and argument position.
    let (c, r) = s64::run("fv", &[-1.0, 120.0, -100.0, -100.0], 0);
    assert!(r.is_err());
    assert_eq!(c, Err(257));
    let (c, _) = s32::run("fv", &[-1.0, 120.0, -100.0, -100.0], 0);
    assert_eq!(c, Err(257));
    let (c, r) = s64::run("irr", &[1.0, 2.0, 3.0], 0);
    assert!(r.is_err());
    assert!(c.is_err());
}
