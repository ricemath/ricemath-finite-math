//! XNPV, XIRR and their relatives against `tests/fixtures/dated.tsv` (made by
//! `tools/oracle/gen_dated.py`), the check values of the Microsoft support pages, and the errors.
//! Tolerances (in units of the epsilon of the type) are stated in `docs/expansion/dated-cash-flows-rs.md`.

use ricemath_finite_math::dated::{
    irr_dated, npv_dated, xirr, xirr_all, xirr_u, xnpv, xnpv_dates, xnpv_u, xnpv_with,
};
use ricemath_finite_math::{Error, Float};

struct Case {
    v: Vec<f64>,
}

fn cases(kind: &str) -> Vec<Case> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/dated.tsv");
    let text = std::fs::read_to_string(path).expect("read fixture");
    text.lines()
        .filter(|l| !l.starts_with('#') && l.starts_with(kind))
        .filter(|l| l[kind.len()..].starts_with('\t'))
        .map(|l| {
            let mut it = l.split('\t');
            let _kind = it.next();
            Case {
                v: it.map(|x| x.parse().expect("number")).collect(),
            }
        })
        .collect()
}

fn days(v: &[f64]) -> Vec<i64> {
    v.iter()
        .map(|d| format!("{d}").parse().expect("day"))
        .collect()
}

fn whole(v: f64) -> usize {
    format!("{v}").parse().expect("count")
}

#[test]
fn xnpv_replay_f64() {
    let (mut worst, mut n) = (0.0_f64, 0);
    for c in cases("xnpv") {
        let k = whole(c.v[1]);
        let amounts = &c.v[2..2 + k];
        let d = days(&c.v[2 + k..2 + 2 * k]);
        let o = &c.v[2 + 2 * k..];
        let mut w = vec![0.0; k];
        let y = xnpv(c.v[0], amounts, &d, &mut w).unwrap();
        worst = worst.max((y - o[0]).abs() / (o[1] * f64::EPSILON));
        let years: Vec<f64> = d
            .iter()
            .map(|x| f64::from(i32::try_from(*x).unwrap()) / 365.0)
            .collect();
        let y2 = npv_dated(c.v[0], amounts, &years).unwrap();
        worst = worst.max((y2 - o[0]).abs() / (o[1] * f64::EPSILON));
        let y3 = xnpv_with(c.v[0], amounts, &d, 365.0, &mut w).unwrap();
        assert_eq!(y3, y);
        let mut g = vec![0.0; k + 1];
        let sd = vec![0.0; k];
        let u = xnpv_u(c.v[0], 0.0, amounts, &sd, &d, &mut w, &mut g).unwrap();
        assert_eq!(u.value, y);
        assert_eq!(u.std_dev, 0.0);
        worst = worst.max((g[0] - o[2]).abs() / (o[3] * f64::EPSILON));
        n += 1;
    }
    assert!(n >= 20, "{n} cases");
    println!("worst xnpv error in eps: {worst}");
    assert!(worst <= 64.0, "worst xnpv error {worst} eps");
}

#[test]
fn xnpv_replay_f32() {
    let mut worst = 0.0_f64;
    for c in cases("xnpv") {
        let k = whole(c.v[1]);
        let amounts: Vec<f32> = c.v[2..2 + k]
            .iter()
            .map(|x| <f32 as Float>::from_f64(*x))
            .collect();
        let d = days(&c.v[2 + k..2 + 2 * k]);
        let mut w = vec![0.0_f32; k];
        // The f32 inputs differ from the fixture inputs by rounding, so only a loose check:
        // the result stays finite or reports a value error for an overflow.
        match xnpv(<f32 as Float>::from_f64(c.v[0]), &amounts, &d, &mut w) {
            Ok(y) => {
                let o = &c.v[2 + 2 * k..];
                worst = worst.max((f64::from(y) - o[0]).abs() / o[1]);
            }
            Err(e) => assert!(matches!(e, Error::NoValue { .. }), "{e:?}"),
        }
    }
    println!("worst xnpv f32 relative to scale: {worst}");
    assert!(worst <= 1e-3, "{worst}");
}

#[test]
fn xirr_replay_f64() {
    let (mut worst, mut worst_g, mut n) = (0.0_f64, 0.0_f64, 0);
    for c in cases("xirr") {
        let k = whole(c.v[0]);
        let amounts = &c.v[1..=k];
        let d = days(&c.v[(1 + k)..=(2 * k)]);
        let o = &c.v[1 + 2 * k..];
        let mut w = vec![0.0; k];
        let r = xirr(amounts, &d, 0.1, &mut w).unwrap();
        let x = 1.0 + o[0];
        // The error in x that the rounding of the sum allows: eps * scale / |slope|.
        let allowed = f64::EPSILON * o[1] / o[2].abs() * x;
        worst = worst.max((r - o[0]).abs() / allowed.max(f64::EPSILON * x));
        let years: Vec<f64> = d
            .iter()
            .map(|x| f64::from(i32::try_from(*x).unwrap()) / 365.0)
            .collect();
        let r2 = irr_dated(amounts, &years).unwrap();
        assert!(
            (r2 - o[0]).abs() <= 64.0 * allowed.max(f64::EPSILON * x),
            "irr_dated {r2} {}",
            o[0]
        );
        let mut g = vec![0.0; k];
        let sd = vec![0.5; k];
        let u = xirr_u(amounts, &sd, &d, 0.1, &mut w, &mut g).unwrap();
        assert_eq!(u.value, r);
        for (got, want) in [(g[0], o[4]), (g[k - 1], o[5])] {
            worst_g = worst_g.max((got - want).abs() / want.abs().max(1e-300));
        }
        n += 1;
    }
    assert!(n >= 18, "{n} cases");
    println!(
        "worst xirr error (units of eps*scale/slope): {worst}; worst slope rel error {worst_g}"
    );
    assert!(worst <= 64.0, "worst xirr error {worst}");
    assert!(worst_g <= 1e-6, "worst slope error {worst_g}");
}

#[test]
fn microsoft_page_values() {
    let amounts = [-10000.0, 2750.0, 4250.0, 3250.0, 2750.0];
    let d = [0_i64, 60, 303, 411, 456];
    let mut w = [0.0; 5];
    let v = xnpv(0.09, &amounts, &d, &mut w).unwrap();
    assert!((v - 2086.65).abs() < 0.005, "{v}");
    let r = xirr(&amounts, &d, 0.1, &mut w).unwrap();
    assert!((r - 0.373_362_535).abs() < 5e-9, "{r}");
    // The page counts days between the real dates.
    let dates = [
        (2008, 1, 1),
        (2008, 3, 1),
        (2008, 10, 30),
        (2009, 2, 15),
        (2009, 4, 1),
    ];
    assert_eq!(xnpv_dates(0.09, &amounts, &dates, &mut w).unwrap(), v);
}

#[test]
fn two_roots() {
    let (mut w, mut out) = ([0.0; 3], [0.0; 4]);
    for c in cases("roots") {
        let amounts = &c.v[1..4];
        let d = days(&c.v[4..7]);
        let n = xirr_all(amounts, &d, c.v[7], c.v[8], &mut out, &mut w).unwrap();
        assert_eq!(n, whole(c.v[9]));
        for i in 0..n {
            assert!(
                (out[i] - c.v[10 + i]).abs() <= 1e-13,
                "{} {}",
                out[i],
                c.v[10 + i]
            );
        }
        // The nearest root depends on the guess.
        let a = xirr(amounts, &d, 0.0, &mut w).unwrap();
        let b = xirr(amounts, &d, 0.3, &mut w).unwrap();
        assert!(
            (a - c.v[10]).abs() <= 1e-13 && (b - c.v[11]).abs() <= 1e-13,
            "{a} {b}"
        );
        // A range with one root, and a too short out slice.
        assert_eq!(
            xirr_all(amounts, &d, 0.15, 5.0, &mut out, &mut w).unwrap(),
            1
        );
        let mut short = [0.0; 1];
        assert!(matches!(
            xirr_all(amounts, &d, -0.5, 5.0, &mut short, &mut w),
            Err(Error::LengthMismatch { name: "out", .. })
        ));
    }
}

#[test]
fn errors() {
    for c in cases("err") {
        let amounts = &c.v[1..4];
        let d = days(&c.v[4..7]);
        let mut w = [0.0; 3];
        assert!(matches!(
            xirr(amounts, &d, 0.1, &mut w),
            Err(Error::NoSolution {
                reason: "no rate found"
            })
        ));
        assert!(matches!(
            irr_dated(amounts, &[3.0, 3.0, 3.0]),
            Err(Error::NoSolution { .. })
        ));
    }
    let mut w = [0.0; 2];
    let p = [-100.0_f64, 110.0];
    let d = [0_i64, 365];
    let bad = |e: Result<f64, Error>, name: &str| match e {
        Err(Error::InvalidInput { name: n, .. } | Error::LengthMismatch { name: n, .. }) => {
            assert_eq!(n, name);
        }
        other => panic!("{name}: {other:?}"),
    };
    bad(xnpv(-1.0, &p, &d, &mut w), "rate");
    bad(xnpv(f64::NAN, &p, &d, &mut w), "rate");
    bad(xnpv(0.1, &[-100.0, f64::NAN], &d, &mut w), "amounts");
    bad(xnpv(0.1, &p, &[10, 5], &mut w), "day_numbers");
    bad(xnpv(0.1, &p, &[0], &mut w), "day_numbers");
    bad(xnpv(0.1, &[], &[], &mut []), "amounts");
    bad(xnpv_with(0.1, &p, &d, 0.0, &mut w), "year_days");
    bad(xnpv_with(0.1, &p, &d, f64::NAN, &mut w), "year_days");
    bad(xnpv(0.1, &p, &d, &mut [0.0; 1]), "times");
    bad(npv_dated(0.1, &p, &[0.0, -1.0]), "times");
    bad(npv_dated(0.1, &p, &[0.0]), "times");
    bad(xirr(&p, &d, -1.0, &mut w), "guess");
    more_errors(&mut w);
}

fn more_errors(w: &mut [f64; 2]) {
    let p = [-100.0_f64, 110.0];
    let d = [0_i64, 365];
    let bad = |e: Result<f64, Error>, name: &str| match e {
        Err(Error::InvalidInput { name: n, .. } | Error::LengthMismatch { name: n, .. }) => {
            assert_eq!(n, name);
        }
        other => panic!("{name}: {other:?}"),
    };
    let w = &mut w[..];
    bad(xirr(&[100.0, 110.0], &d, 0.1, &mut w), "amounts");
    bad(irr_dated(&[-1.0, -2.0], &[0.0, 1.0]), "amounts");
    let (mut out, mut g) = ([0.0; 2], [0.0; 3]);
    let all = |lo: f64, hi: f64, out: &mut [f64], w: &mut [f64]| xirr_all(&p, &d, lo, hi, out, w);
    assert!(matches!(
        all(-1.0, 1.0, &mut out, &mut w),
        Err(Error::InvalidInput { name: "low", .. })
    ));
    assert!(matches!(
        all(0.5, 0.5, &mut out, &mut w),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        all(0.0, 2.0e6, &mut out, &mut w),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        all(0.0, f64::NAN, &mut out, &mut w),
        Err(Error::InvalidInput { .. })
    ));
    let sd = [0.0, 0.0];
    assert!(matches!(
        xnpv_u(0.1, -1.0, &p, &sd, &d, &mut w, &mut g),
        Err(Error::InvalidInput {
            name: "rate_std_dev",
            ..
        })
    ));
    assert!(matches!(
        xnpv_u(0.1, 0.0, &p, &[0.0, -1.0], &d, &mut w, &mut g),
        Err(Error::InvalidInput {
            name: "amount_std_devs",
            ..
        })
    ));
    assert!(matches!(
        xnpv_u(0.1, 0.0, &p, &sd, &d, &mut w, &mut g[..2]),
        Err(Error::LengthMismatch { name: "grad", .. })
    ));
    assert!(matches!(
        xirr_u(&p, &sd, &d, 0.1, &mut w, &mut g[..1]),
        Err(Error::LengthMismatch { name: "grad", .. })
    ));
}

#[test]
fn xnpv_year_days_and_dates() {
    let p = [-100.0, 110.0];
    let mut w = [0.0; 2];
    // A year of 100 days: 100 days are one year.
    let v = xnpv_with(0.1, &p, &[0, 100], 100.0, &mut w).unwrap();
    assert!((v - (-100.0 + 110.0 / 1.1)).abs() < 1e-12);
    // 2024 is a leap year: 366 days from 2024-01-01 to 2025-01-01.
    let v = xnpv_dates(0.1, &p, &[(2024, 1, 1), (2025, 1, 1)], &mut w).unwrap();
    assert!((v - (-100.0 + 110.0 * 1.1_f64.powf(-366.0 / 365.0))).abs() < 1e-12);
    assert!(matches!(
        xnpv_dates(0.1, &p, &[(2024, 1, 1), (2024, 2, 30)], &mut w),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        xnpv_dates(0.1, &p, &[(2024, 1, 1), (2023, 1, 1)], &mut w),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn uncertainty_sums_in_quadrature_and_matches_finite_difference() {
    let amounts = [-10000.0, 2750.0, 4250.0, 3250.0, 2750.0];
    let d = [0_i64, 60, 303, 411, 456];
    let sd = [10.0, 20.0, 30.0, 40.0, 50.0];
    let (mut w, mut g) = ([0.0_f64; 5], [0.0_f64; 6]);
    let u = xnpv_u(0.09, 0.01, &amounts, &sd, &d, &mut w, &mut g).unwrap();
    let want: f64 = (g[0] * 0.01).powi(2)
        + g.iter()
            .skip(1)
            .zip(sd)
            .map(|(a, b)| (a * b).powi(2))
            .sum::<f64>();
    assert!((u.std_dev - want.sqrt()).abs() <= 1e-12 * want.sqrt());
    let h = 1e-6;
    let mut w2 = [0.0; 5];
    let up = xnpv(0.09 + h, &amounts, &d, &mut w2).unwrap();
    let dn = xnpv(0.09 - h, &amounts, &d, &mut w2).unwrap();
    assert!(((up - dn) / (2.0 * h) - g[0]).abs() <= 1e-4 * g[0].abs());
    let mut g2 = [0.0; 5];
    let r = xirr_u(&amounts, &sd, &d, 0.1, &mut w, &mut g2).unwrap();
    assert!(r.std_dev > 0.0 && r.std_dev.is_finite());
    // The result of xirr makes xnpv 0.
    let v = xnpv(r.value, &amounts, &d, &mut w).unwrap();
    assert!(v.abs() <= 1e-9, "{v}");
}

#[test]
fn f32_runs() {
    let mut w = [0.0_f32; 2];
    let r = xirr(&[-100.0_f32, 110.0], &[0, 365], 0.1, &mut w).unwrap();
    assert!((r - 0.1).abs() <= 64.0 * <f32 as Float>::EPSILON);
}
