//! `fv`, `pv` and `pmt` against every fixture row (routes O and P; see `tests/common/mod.rs`),
//! for f64 and f32. Route S is a generator check (the period-by-period balance); there is no
//! route X for these functions (numpy-financial is not installed on the generator host).

mod common;

use common::{Report, when};
use ricemath_finite_math::tvm::{fv, pmt, pv};
use ricemath_finite_math::{Error, Float, When};

fn w(when: Option<When>) -> When {
    when.expect("a tvm row has a when value")
}

fn replay_fv<T: Float>() -> Report {
    common::replay::<T, _>("fv", |a, wh| {
        fv(a[0], a[1], a[2], a[3], w(wh)).map(|v| vec![v])
    })
}

fn replay_pv<T: Float>() -> Report {
    common::replay::<T, _>("pv", |a, wh| {
        pv(a[0], a[1], a[2], a[3], w(wh)).map(|v| vec![v])
    })
}

fn replay_pmt<T: Float>() -> Report {
    common::replay::<T, _>("pmt", |a, wh| {
        pmt(a[0], a[1], a[2], a[3], w(wh)).map(|v| vec![v])
    })
}

/// Route P: the inverse function gives back the input, within the row's `p_tol`.
fn check_inverse<T: Float>(
    report: &Report,
    inverse: impl Fn(&[T], T, When) -> Result<T, Error>,
    want: usize,
) -> usize {
    let mut checked = 0;
    let mut failures = Vec::new();
    for (row, y) in &report.values {
        let Some(tol) = row.p_tol else { continue };
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let back = inverse(&a, T::from_f64(y[0]), when(row));
        let target = row.args[want];
        match back {
            Ok(b) if (b.to_f64() - target).abs() <= tol => {}
            _ => failures.push(format!(
                "case {} {:?}: {back:?} vs {target}",
                row.case, row.args
            )),
        }
        checked += 1;
    }
    assert!(
        failures.is_empty(),
        "P: {} failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
    checked
}

fn all_routes<T: Float>(counts: [usize; 6]) {
    let r = replay_fv::<T>();
    assert_eq!((r.rows, r.errors), (counts[0], counts[1]));
    let p = check_inverse::<T>(&r, |a, y, wh| pv(a[0], a[1], a[2], y, wh), 3);
    eprintln!(
        "fv: {} rows, max O error {:.2} eps*scale, {p} P checks",
        r.rows, r.max_o_err
    );
    let r = replay_pv::<T>();
    assert_eq!((r.rows, r.errors), (counts[2], counts[3]));
    let p = check_inverse::<T>(&r, |a, y, wh| fv(a[0], a[1], a[2], y, wh), 3);
    eprintln!(
        "pv: {} rows, max O error {:.2} eps*scale, {p} P checks",
        r.rows, r.max_o_err
    );
    let r = replay_pmt::<T>();
    assert_eq!((r.rows, r.errors), (counts[4], counts[5]));
    let p = check_inverse::<T>(&r, |a, y, wh| fv(a[0], a[1], y, a[2], wh), 3);
    eprintln!(
        "pmt: {} rows, max O error {:.2} eps*scale, {p} P checks",
        r.rows, r.max_o_err
    );
}

#[test]
fn fv_pv_pmt_replay_the_f64_fixtures() {
    all_routes::<f64>([726, 33, 726, 32, 721, 152]);
}

#[test]
fn fv_pv_pmt_replay_the_f32_fixtures() {
    all_routes::<f32>([722, 65, 716, 40, 711, 152]);
}

#[test]
fn zero_rate_is_the_limit_of_small_rates() {
    for wh in [When::End, When::Begin] {
        let z = fv(0.0_f64, 360.0, -100.0, 1000.0, wh).unwrap();
        let s = fv(1e-12_f64, 360.0, -100.0, 1000.0, wh).unwrap();
        assert!((z - s).abs() <= 1e-6 * z.abs(), "{z} {s}");
    }
}

#[test]
fn fixture_integer_helpers_preserve_boundaries() {
    // Given valid integer boundaries, when fixture inputs are converted, then
    // both helpers preserve the value, including negative zero.
    for (input, expected) in [(-0.0, 0), (1.0, 1), (f64::from(u32::MAX), u32::MAX)] {
        assert_eq!(common::int(input), expected);
        assert_eq!(common::size(input), usize::try_from(expected).unwrap());
    }
}

#[test]
#[should_panic(expected = "not a u32")]
fn fixture_integer_helper_rejects_fractional_input() {
    // Given a fractional input, when it is converted, then it is rejected.
    common::size(1.5);
}
