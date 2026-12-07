//! Fresh independent TVM points through the C boundary and the core crate (D5.16).
//! The test also writes the core results to `target/sverif/fresh_rust.tsv` for the wasm and Go replays.
use core::fmt::Write as _;
use ricemath_finite_math::{self as core_math, Error, Float, When};
use ricemath_finite_math_capi as capi;

const TVM: [&str; 10] = [
    "fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt", "npv", "irr", "mirr",
];

#[cfg(test)]
fn numbers(text: &str) -> Vec<f64> {
    text.split(',').map(|v| v.parse().unwrap()).collect()
}

#[cfg(test)]
fn count(value: f64) -> u32 {
    assert!(value >= 0.0 && value.fract() == 0.0 && value < 1e9);
    format!("{value}").parse().unwrap()
}

macro_rules! five {
    ($c:path, $r:path, $g:ident, $when:ident, $w:ident, $p:ident, $q:ident) => {
        (
            $c($g(0), $g(1), $g(2), $g(3), $when, $p, $q),
            $r($g(0), $g(1), $g(2), $g(3), $w),
        )
    };
}
macro_rules! six {
    ($c:path, $r:path, $g:ident, $n:ident, $when:ident, $w:ident, $p:ident, $q:ident) => {
        (
            $c($g(0), $n, $g(2), $g(3), $g(4), $when, $p, $q),
            $r($g(0), $n, $g(2), $g(3), $g(4), $w),
        )
    };
}
type Detail = capi::RmFiniteErrorDetail;

// One module per float type: the C names differ only by the f32 suffix.
macro_rules! surface {
    ($m:ident, $t:ty, $fv:ident, $pv:ident, $pmt:ident, $nper:ident, $rate:ident, $ipmt:ident,
     $ppmt:ident, $npv:ident, $irr:ident, $mirr:ident) => {
        #[cfg(test)]
        mod $m {
            use super::*;
            pub(crate) type T = $t;
            // Returns the C result (or its code) and the core result.
            pub(crate) fn run(
                name: &str,
                a: &[f64],
                when: i32,
            ) -> (Result<T, i32>, Result<T, Error>) {
                let x: Vec<T> = a.iter().map(|v| <T as Float>::from_f64(*v)).collect();
                let g = |i: usize| x.get(i).copied().unwrap_or_default();
                let tail = |i: usize| x.get(i..).unwrap_or_default();
                let w = if when == 1 { When::Begin } else { When::End };
                let mut out: T = -12345.25;
                let mut d: Detail = capi::fault_of(&Error::Singular, &[]).detail();
                let (p, q) = (&raw mut out, &raw mut d);
                let n = if name.ends_with("pmt") && name != "pmt" {
                    count(a[1])
                } else {
                    0
                };
                // SAFETY: every input slice outlives the call; out and d are live and disjoint.
                let (code, want) = unsafe {
                    match name {
                        "fv" => five!(capi::$fv, core_math::fv, g, when, w, p, q),
                        "pv" => five!(capi::$pv, core_math::pv, g, when, w, p, q),
                        "pmt" => five!(capi::$pmt, core_math::pmt, g, when, w, p, q),
                        "nper" => five!(capi::$nper, core_math::nper, g, when, w, p, q),
                        "rate" => five!(capi::$rate, core_math::rate, g, when, w, p, q),
                        "ipmt" => six!(capi::$ipmt, core_math::ipmt, g, n, when, w, p, q),
                        "ppmt" => six!(capi::$ppmt, core_math::ppmt, g, n, when, w, p, q),
                        "npv" => (
                            capi::$npv(g(0), tail(1).as_ptr(), tail(1).len(), p, q),
                            core_math::npv(g(0), tail(1)),
                        ),
                        "irr" => (capi::$irr(x.as_ptr(), x.len(), p, q), core_math::irr(&x)),
                        "mirr" => (
                            capi::$mirr(tail(2).as_ptr(), tail(2).len(), g(0), g(1), p, q),
                            core_math::mirr(tail(2), g(0), g(1)),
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

// Distance in units in the last place between two finite values (the f32 key uses the widened sign bit).
#[cfg(test)]
fn ulps(a: f64, b: f64, wide: bool) -> u64 {
    let key = |v: f64| {
        let bits = if wide {
            v.to_bits()
        } else {
            u64::from((v as f32).to_bits()) << 32
        };
        if bits >> 63 == 1 {
            !bits
        } else {
            bits | (1 << 63)
        }
    };
    let d = key(a).abs_diff(key(b));
    if wide {
        d
    } else {
        d >> 32
    }
}

fn fld<'a>(f: &[&'a str], i: usize) -> &'a str {
    f.get(i).copied().unwrap_or_default()
}
#[cfg(test)]
fn first(text: &str) -> f64 {
    numbers(text).first().copied().unwrap_or(f64::NAN)
}

#[test]
fn fresh_tvm_points_agree_between_c_and_core() {
    // Each output row is the oracle row (fields 0 to 7) plus the core result bits, for the wasm and Go replays.
    let mut report = String::new();
    let mut seen = std::collections::BTreeMap::new();
    let table = include_str!("../../tests/sverif/generated/fresh_points.tsv");
    for line in table.lines().skip(2) {
        let f: Vec<_> = line.split('\t').collect();
        if !TVM.contains(&fld(&f, 1)) || fld(&f, 2) == "underflow" {
            continue;
        }
        let a = numbers(fld(&f, 4));
        let (o, scale) = (first(fld(&f, 5)), first(fld(&f, 6)));
        let k: f64 = fld(&f, 7).parse().unwrap();
        let (kind, name, case) = (fld(&f, 0), fld(&f, 1), fld(&f, 2));
        *seen.entry((kind, name)).or_insert(0) += 1;
        let when = i32::from(fld(&f, 3) == "begin");
        let (r, eps) = if kind == "f64" {
            let (c, r) = s64::run(name, &a, when);
            let (c, r) = (c.expect("C status"), r.expect("core result"));
            assert!(ulps(c, r, true) <= 1, "f64 {name} {case}: C {c} core {r}");
            ((c, r), f64::EPSILON)
        } else {
            let (c, r) = s32::run(name, &a, when);
            let (c, r) = (
                f64::from(c.expect("C status")),
                f64::from(r.expect("core result")),
            );
            assert!(ulps(c, r, false) <= 1, "f32 {name} {case}: C {c} core {r}");
            ((c, r), f64::from(f32::EPSILON))
        };
        assert!(
            (r.0 - o).abs() <= k * eps * scale,
            "{kind} {name} {case}: C {} oracle {o}",
            r.0
        );
        writeln!(report, "{}\t{:016x}", f[..8].join("\t"), r.1.to_bits()).unwrap();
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
