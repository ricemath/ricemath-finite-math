//! Day count replays against `tests/fixtures/daycount.tsv` (Python datetime and fractions, made by
//! `tools/oracle/gen_bonds.py`), and checks of the errors.

use ricemath_finite_math::Error;
use ricemath_finite_math::daycount::{
    Convention, Date, DayCountFactor, day_count_factor, days_between, is_leap_year,
};

fn lines(kind: &str) -> Vec<Vec<String>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/daycount.tsv");
    let text = std::fs::read_to_string(path).expect("read fixture");
    text.lines()
        .filter(|l| l.starts_with(kind) && l[kind.len()..].starts_with('\t'))
        .map(|l| l.split('\t').skip(1).map(str::to_string).collect())
        .collect()
}

fn int(s: &str) -> i64 {
    s.parse().expect("integer")
}

fn date(v: &[String]) -> Date {
    (
        i32::try_from(int(&v[0])).unwrap(),
        u32::try_from(int(&v[1])).unwrap(),
        u32::try_from(int(&v[2])).unwrap(),
    )
}

/// `p/q` of the fixture; the crate's fraction must be equal (cross products).
fn same(f: &DayCountFactor<f64>, expected: &str) {
    let (p, q) = expected.split_once('/').expect("fraction");
    let (p, q) = (int(p), int(q));
    assert_eq!(
        i128::from(f.numerator) * i128::from(q),
        i128::from(p) * i128::from(f.denominator),
        "{f:?} vs {expected}"
    );
    let exact = expected_parts(expected);
    assert!(
        (f.factor - exact).abs() <= 4.0 * f64::EPSILON * exact.abs(),
        "{f:?} {expected}"
    );
}

fn expected_parts(expected: &str) -> f64 {
    let (p, q) = expected.split_once('/').expect("fraction");
    p.parse::<f64>().unwrap() / q.parse::<f64>().unwrap()
}

#[test]
fn pairs_match_python_datetime() {
    let rows = lines("pair");
    assert_eq!(rows.len(), 2000);
    let conventions = [
        Convention::Thirty360BondBasis,
        Convention::Thirty360European,
        Convention::Actual360,
        Convention::Actual365Fixed,
        Convention::Actual364,
        Convention::ActualActualIsda,
    ];
    for r in rows {
        let (a, b) = (date(&r[0..3]), date(&r[3..6]));
        assert_eq!(days_between(a, b).unwrap(), int(&r[6]));
        assert_eq!(days_between(b, a).unwrap(), -int(&r[6]));
        for (k, c) in conventions.into_iter().enumerate() {
            same(&day_count_factor::<f64>(a, b, c).unwrap(), &r[7 + k]);
        }
    }
}

#[test]
fn icma_matches_fractions() {
    let rows = lines("icma");
    assert_eq!(rows.len(), 300);
    for r in rows {
        let (a, b, n) = (date(&r[0..3]), date(&r[3..6]), date(&r[6..9]));
        let c = Convention::ActualActualIcma {
            next_coupon: n,
            frequency: u32::try_from(int(&r[9])).unwrap(),
        };
        same(&day_count_factor::<f64>(a, b, c).unwrap(), &r[10]);
    }
}

#[test]
fn leap_years_and_edges() {
    assert!(is_leap_year(2000) && is_leap_year(2024) && !is_leap_year(1900) && !is_leap_year(2023));
    // End of February and 31-day months.
    let f = |a, b, c| day_count_factor::<f64>(a, b, c).unwrap();
    assert_eq!(
        f((2023, 2, 28), (2023, 3, 31), Convention::Thirty360BondBasis).numerator,
        33
    );
    assert_eq!(
        f((2024, 1, 31), (2024, 3, 31), Convention::Thirty360BondBasis).numerator,
        60
    );
    assert_eq!(
        f((2024, 1, 30), (2024, 3, 31), Convention::Thirty360European).numerator,
        60
    );
    assert_eq!(
        f((2024, 1, 15), (2024, 3, 31), Convention::Thirty360BondBasis).numerator,
        76
    );
    assert_eq!(
        f((2024, 5, 5), (2024, 5, 5), Convention::ActualActualIsda).numerator,
        0
    );
    // One full leap year: 366 / 366 = 1.
    let isda = f((2024, 1, 1), (2025, 1, 1), Convention::ActualActualIsda);
    assert_eq!(isda.factor, 1.0);
    // f32 gives the same value to f32 precision.
    let g = day_count_factor::<f32>((2024, 1, 1), (2024, 7, 1), Convention::Actual360).unwrap();
    assert!((g.factor - 182.0 / 360.0).abs() < 1e-6);
}

fn invalid<V: core::fmt::Debug>(r: Result<V, Error>, name: &str) {
    match r {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        other => panic!("expected InvalidInput {name}, got {other:?}"),
    }
}

#[test]
fn invalid_dates_and_arguments() {
    let ok = (2024, 1, 1);
    invalid(days_between((2023, 2, 29), ok), "start");
    invalid(days_between(ok, (2024, 13, 1)), "end");
    invalid(days_between((0, 1, 1), ok), "start");
    invalid(days_between(ok, (10000, 1, 1)), "end");
    invalid(days_between(ok, (2024, 4, 31)), "end");
    invalid(days_between(ok, (2024, 4, 0)), "end");
    invalid(
        day_count_factor::<f64>((2024, 2, 1), ok, Convention::Actual360),
        "end",
    );
    let icma = |next, frequency| Convention::ActualActualIcma {
        next_coupon: next,
        frequency,
    };
    let start = (2024, 1, 1);
    let mid = (2024, 3, 1);
    invalid(
        day_count_factor::<f64>(start, mid, icma((2024, 7, 1), 0)),
        "frequency",
    );
    invalid(
        day_count_factor::<f64>(start, mid, icma((2024, 2, 1), 2)),
        "next_coupon",
    );
    invalid(
        day_count_factor::<f64>(start, mid, icma(start, 2)),
        "next_coupon",
    );
    invalid(
        day_count_factor::<f64>(start, mid, icma((2024, 2, 30), 2)),
        "next_coupon",
    );
}
