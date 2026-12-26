//! Report entries for the bond, dated cash flow, day count and simplex functions.
//!
//! Each entry replays the reference rows that the test of the function reads (the same file, the
//! same columns and the same formula for the error), and counts value rows and error rows. The
//! unit of `max_o_err` is stated next to each entry. These functions are replayed in `f64`: the
//! reference rows of the test files are checked in `f64` only.

use ricemath_finite_math::Error;
use ricemath_finite_math::bonds::{
    Bond, bond_duration, bond_price, bond_yield, zero_coupon_price, zero_coupon_yield,
};
use ricemath_finite_math::dated::{irr_dated, npv_dated, xirr, xirr_all, xnpv, xnpv_with};
use ricemath_finite_math::daycount::{Convention, Date, day_count_factor, days_between};
#[cfg(feature = "std")]
use ricemath_finite_math::simplex::lp_solve_f64;
use ricemath_finite_math::simplex::{
    Fraction, LpStatus, Relation, Sense, lp_solve, lp_solve_steps, lp_work_len,
};
use std::io;

const EPS: f64 = f64::EPSILON;

/// The count of rows and error rows, and the largest error, of one function.
#[derive(Default)]
struct Meas {
    rows: usize,
    errors: usize,
    max: f64,
}

impl Meas {
    fn note(&mut self, e: f64) {
        self.max = self.max.max(e);
    }
}

fn line(name: &str, m: &Meas) -> String {
    format!(
        "  {{\"function\":\"{name}\",\"type\":\"f64\",\"rows\":{},\"errors\":{},\"max_o_err\":{:.3e}}}",
        m.rows, m.errors, m.max
    )
}

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_string())
}

fn read(path: &str) -> io::Result<String> {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
}

fn numbers(file: &str, kind: &str) -> io::Result<Vec<Vec<f64>>> {
    let text = read(file)?;
    text.lines()
        .filter(|l| !l.starts_with('#') && l.starts_with(kind) && l[kind.len()..].starts_with('\t'))
        .map(|l| {
            l.split('\t')
                .skip(1)
                .map(|v| v.parse::<f64>().map_err(|_| bad("number")))
                .collect()
        })
        .collect()
}

fn whole(v: f64) -> io::Result<usize> {
    format!("{v}").parse().map_err(|_| bad("whole number"))
}

fn count(v: f64) -> io::Result<u32> {
    format!("{v}").parse().map_err(|_| bad("whole number"))
}

fn at(r: &[f64], i: usize) -> io::Result<f64> {
    r.get(i).copied().ok_or_else(|| bad("column"))
}

fn bond(r: &[f64]) -> io::Result<Bond<f64>> {
    Ok(Bond {
        face: at(r, 0)?,
        coupon_rate: at(r, 1)?,
        frequency: count(at(r, 2)?)?,
        periods: count(at(r, 3)?)?,
        redemption: at(r, 4)?,
        next_coupon_fraction: at(r, 5)?,
    })
}

/// Relative error with an absolute floor, as in `tests/bonds.rs`.
fn rel(y: f64, o: f64) -> f64 {
    (y - o).abs() / o.abs().max(1e-300)
}

fn bonds() -> io::Result<Vec<String>> {
    let (mut price, mut dur, mut yld) = (Meas::default(), Meas::default(), Meas::default());
    for r in numbers("tests/fixtures/bonds.tsv", "price")? {
        let (b, y) = (bond(&r)?, at(&r, 6)?);
        let p = bond_price(&b, y).map_err(|_| bad("bond_price"))?;
        price.rows += 1;
        for (v, o) in [(p.dirty, 7), (p.accrued, 8), (p.clean, 9)] {
            price.note(rel(v, at(&r, o)?) / EPS);
        }
        let d = bond_duration(&b, y).map_err(|_| bad("bond_duration"))?;
        dur.rows += 1;
        for (v, o) in [
            (d.macaulay, 10),
            (d.modified, 11),
            (d.convexity, 12),
            (d.price_change_1bp, 13),
        ] {
            dur.note(rel(v, at(&r, o)?) / EPS);
        }
    }
    for r in numbers("tests/fixtures/bonds.tsv", "yield")? {
        let b = bond(&r)?;
        let want = at(&r, 7)?;
        let y = bond_yield(at(&r, 6)?, &b).map_err(|_| bad("bond_yield"))?;
        let m = bond_duration(&b, want)
            .map_err(|_| bad("duration"))?
            .modified;
        yld.rows += 1;
        yld.note((y - want).abs() / (EPS * (want.abs() + 1.0 / m)));
    }
    let (mut zp, mut zy) = (Meas::default(), Meas::default());
    for r in numbers("tests/fixtures/bonds.tsv", "zero")? {
        let (f, years) = (count(at(&r, 1)?)?, at(&r, 2)?);
        let p = zero_coupon_price(at(&r, 0)?, at(&r, 3)?, f, years)
            .map_err(|_| bad("zero_coupon_price"))?;
        zp.rows += 1;
        zp.note(rel(p, at(&r, 4)?) / EPS);
        let y = zero_coupon_yield(at(&r, 4)?, at(&r, 0)?, f, years)
            .map_err(|_| bad("zero_coupon_yield"))?;
        let want = at(&r, 5)?;
        zy.rows += 1;
        zy.note((y - want).abs() / (EPS * (want.abs() + 1.0 / years)));
    }
    Ok(vec![
        line("bond_price", &price),
        line("bond_yield", &yld),
        line("bond_duration", &dur),
        line("zero_coupon_price", &zp),
        line("zero_coupon_yield", &zy),
    ])
}

fn days(v: &[f64]) -> io::Result<Vec<i64>> {
    v.iter()
        .map(|d| format!("{d}").parse().map_err(|_| bad("day")))
        .collect()
}

fn years(d: &[i64]) -> io::Result<Vec<f64>> {
    d.iter()
        .map(|x| {
            i32::try_from(*x)
                .map(|v| f64::from(v) / 365.0)
                .map_err(|_| bad("day"))
        })
        .collect()
}

fn dated() -> io::Result<Vec<String>> {
    let (mut x, mut nd, mut xw) = (Meas::default(), Meas::default(), Meas::default());
    for c in numbers("tests/fixtures/dated.tsv", "xnpv")? {
        let k = whole(at(&c, 1)?)?;
        let amounts = c.get(2..2 + k).ok_or_else(|| bad("amounts"))?;
        let d = days(c.get(2 + k..2 + 2 * k).ok_or_else(|| bad("days"))?)?;
        let o = c.get(2 + 2 * k..).ok_or_else(|| bad("oracle"))?;
        let (rate, want, scale) = (at(&c, 0)?, at(o, 0)?, at(o, 1)?);
        let mut w = vec![0.0; k];
        let y = xnpv(rate, amounts, &d, &mut w).map_err(|_| bad("xnpv"))?;
        x.rows += 1;
        x.note((y - want).abs() / (scale * EPS));
        let y2 = npv_dated(rate, amounts, &years(&d)?).map_err(|_| bad("npv_dated"))?;
        nd.rows += 1;
        nd.note((y2 - want).abs() / (scale * EPS));
        let y3 = xnpv_with(rate, amounts, &d, 365.0, &mut w).map_err(|_| bad("xnpv_with"))?;
        xw.rows += 1;
        xw.note((y3 - want).abs() / (scale * EPS));
    }
    let (mut xi, mut id, mut all) = (Meas::default(), Meas::default(), Meas::default());
    for c in numbers("tests/fixtures/dated.tsv", "xirr")? {
        let k = whole(at(&c, 0)?)?;
        let amounts = c.get(1..=k).ok_or_else(|| bad("amounts"))?;
        let d = days(c.get(1 + k..=2 * k).ok_or_else(|| bad("days"))?)?;
        let o = c.get(1 + 2 * k..).ok_or_else(|| bad("oracle"))?;
        let (want, scale, slope) = (at(o, 0)?, at(o, 1)?, at(o, 2)?);
        let xx = 1.0 + want;
        let allowed = (EPS * scale / slope.abs() * xx).max(EPS * xx);
        let mut w = vec![0.0; k];
        let r = xirr(amounts, &d, 0.1, &mut w).map_err(|_| bad("xirr"))?;
        xi.rows += 1;
        xi.note((r - want).abs() / allowed);
        let r2 = irr_dated(amounts, &years(&d)?).map_err(|_| bad("irr_dated"))?;
        id.rows += 1;
        id.note((r2 - want).abs() / allowed);
    }
    for c in numbers("tests/fixtures/dated.tsv", "err")? {
        let amounts = c.get(1..4).ok_or_else(|| bad("amounts"))?;
        let d = days(c.get(4..7).ok_or_else(|| bad("days"))?)?;
        let mut w = [0.0; 3];
        if !matches!(
            xirr(amounts, &d, 0.1, &mut w),
            Err(Error::NoSolution { .. })
        ) {
            return Err(bad("xirr error row"));
        }
        xi.rows += 1;
        xi.errors += 1;
        if !matches!(
            irr_dated(amounts, &[3.0, 3.0, 3.0]),
            Err(Error::NoSolution { .. })
        ) {
            return Err(bad("irr_dated error row"));
        }
        id.rows += 1;
        id.errors += 1;
    }
    // The error of a root is in units of the epsilon of the type, relative to 1 + |root|.
    for c in numbers("tests/fixtures/dated.tsv", "roots")? {
        let amounts = c.get(1..4).ok_or_else(|| bad("amounts"))?;
        let d = days(c.get(4..7).ok_or_else(|| bad("days"))?)?;
        let (mut out, mut w) = ([0.0; 4], [0.0; 3]);
        let n = xirr_all(amounts, &d, at(&c, 7)?, at(&c, 8)?, &mut out, &mut w)
            .map_err(|_| bad("xirr_all"))?;
        all.rows += 1;
        if n != whole(at(&c, 9)?)? {
            return Err(bad("xirr_all root count"));
        }
        for (i, got) in out.iter().take(n).enumerate() {
            let want = at(&c, 10 + i)?;
            all.note((got - want).abs() / (EPS * (1.0 + want.abs())));
        }
    }
    Ok(vec![
        line("xnpv", &x),
        line("xnpv_with", &xw),
        line("npv_dated", &nd),
        line("xirr", &xi),
        line("irr_dated", &id),
        line("xirr_all", &all),
    ])
}

fn date(v: &[&str]) -> io::Result<Date> {
    let n = |i: usize| -> io::Result<i64> {
        v.get(i)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| bad("date"))
    };
    Ok((
        i32::try_from(n(0)?).map_err(|_| bad("year"))?,
        u32::try_from(n(1)?).map_err(|_| bad("month"))?,
        u32::try_from(n(2)?).map_err(|_| bad("day"))?,
    ))
}

/// The error in units of the epsilon: 0 for the same fraction, and the relative error of the
/// factor (the test allows 4) otherwise.
fn fraction_err(
    f: &ricemath_finite_math::daycount::DayCountFactor<f64>,
    text: &str,
) -> io::Result<f64> {
    let (p, q) = text.split_once('/').ok_or_else(|| bad("fraction"))?;
    let (p, q): (i64, i64) = (
        p.parse().map_err(|_| bad("p"))?,
        q.parse().map_err(|_| bad("q"))?,
    );
    if i128::from(f.numerator) * i128::from(q) != i128::from(p) * i128::from(f.denominator) {
        return Err(bad("day count fraction differs"));
    }
    let exact = p.to_string().parse::<f64>().map_err(|_| bad("p"))?
        / q.to_string().parse::<f64>().map_err(|_| bad("q"))?;
    Ok((f.factor - exact).abs() / (EPS * exact.abs().max(1e-300)))
}

fn daycount() -> io::Result<Vec<String>> {
    let text = read("tests/fixtures/daycount.tsv")?;
    let conventions = [
        Convention::Thirty360BondBasis,
        Convention::Thirty360European,
        Convention::Actual360,
        Convention::Actual365Fixed,
        Convention::Actual364,
        Convention::ActualActualIsda,
    ];
    let (mut db, mut dc) = (Meas::default(), Meas::default());
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = l.split('\t').collect();
        match f.first().copied() {
            Some("pair") => {
                let (a, b) = (
                    date(f.get(1..4).ok_or_else(|| bad("a"))?)?,
                    date(f.get(4..7).ok_or_else(|| bad("b"))?)?,
                );
                let want: i64 = f
                    .get(7)
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| bad("days"))?;
                let got = days_between(a, b).map_err(|_| bad("days_between"))?;
                let back = days_between(b, a).map_err(|_| bad("days_between"))?;
                db.rows += 1;
                // The error is in days; the days are whole numbers and must be equal.
                db.note(f64::from(
                    u32::try_from((got - want).abs() + (back + want).abs()).unwrap_or(u32::MAX),
                ));
                dc.rows += 1;
                for (k, c) in conventions.into_iter().enumerate() {
                    let r =
                        day_count_factor::<f64>(a, b, c).map_err(|_| bad("day_count_factor"))?;
                    dc.note(fraction_err(&r, f.get(8 + k).ok_or_else(|| bad("col"))?)?);
                }
            }
            Some("icma") => {
                let (a, b, n) = (
                    date(f.get(1..4).ok_or_else(|| bad("a"))?)?,
                    date(f.get(4..7).ok_or_else(|| bad("b"))?)?,
                    date(f.get(7..10).ok_or_else(|| bad("n"))?)?,
                );
                let frequency = f
                    .get(10)
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| bad("f"))?;
                let c = Convention::ActualActualIcma {
                    next_coupon: n,
                    frequency,
                };
                let r = day_count_factor::<f64>(a, b, c).map_err(|_| bad("day_count_factor"))?;
                dc.rows += 1;
                dc.note(fraction_err(&r, f.get(11).ok_or_else(|| bad("col"))?)?);
            }
            _ => {}
        }
    }
    Ok(vec![
        line("days_between", &db),
        line("day_count_factor", &dc),
    ])
}

/// The fraction as two rounded `u128` values divided (the rule of the report before the shared type).
fn frac_to_f64(f: Fraction) -> f64 {
    fn wide(u: u128) -> f64 {
        u.to_le_bytes()
            .chunks(4)
            .rev()
            .fold(0.0_f64, |r, w| {
                r * 4_294_967_296.0 + f64::from(u32::from_le_bytes(<[u8; 4]>::try_from(w).unwrap_or([0; 4])))
            })
    }
    wide(f.numer().unsigned_abs()).copysign(if f.numer() < 0 { -1.0 } else { 1.0 })
        / wide(f.denom().unsigned_abs())
}

fn frac(s: &str) -> io::Result<Fraction> {
    let num = |t: &str| t.parse::<i64>().map_err(|_| bad("integer"));
    match s.split_once('/') {
        Some((p, q)) => {
            Fraction::new(i128::from(num(p)?), i128::from(num(q)?)).ok_or_else(|| bad("frac"))
        }
        None => Ok(Fraction::from_int(i128::from(num(s)?))),
    }
}

fn frac_list(s: &str) -> io::Result<Vec<Fraction>> {
    s.split(' ').filter(|t| !t.is_empty()).map(frac).collect()
}

/// A zero error when the status and the objective equal the exact reference, one otherwise.
fn lp_err(kind: &str, status: LpStatus, objective: Fraction, want: &str) -> io::Result<f64> {
    let ok = match kind {
        "infeasible" => status == LpStatus::Infeasible,
        "unbounded" => status == LpStatus::Unbounded,
        _ => status == LpStatus::Optimal && objective == frac(want)?,
    };
    Ok(if ok { 0.0 } else { 1.0 })
}

fn simplex() -> io::Result<Vec<String>> {
    let text = include_str!("../../tests/data/simplex_cases.tsv");
    let (mut s, mut st, mut sf) = (Meas::default(), Meas::default(), Meas::default());
    #[cfg(not(feature = "std"))]
    let _ = &mut sf;
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = l.split('\t').collect();
        let col = |i: usize| f.get(i).copied().ok_or_else(|| bad("column"));
        let sense = if col(1)? == "max" {
            Sense::Maximize
        } else {
            Sense::Minimize
        };
        let (n, m): (usize, usize) = (
            col(2)?.parse().map_err(|_| bad("n"))?,
            col(3)?.parse().map_err(|_| bad("m"))?,
        );
        let (c, a, b) = (
            frac_list(col(4)?)?,
            frac_list(col(5)?)?,
            frac_list(col(7)?)?,
        );
        let rel: Vec<Relation> = col(6)?
            .split(' ')
            .map(|r| match r {
                "<=" => Relation::Le,
                ">=" => Relation::Ge,
                _ => Relation::Eq,
            })
            .collect();
        let mut work = vec![Fraction::ZERO; lp_work_len(m, n)];
        let r = lp_solve(sense, &c, &a, &rel, &b, &mut work).map_err(|_| bad("lp_solve"))?;
        s.rows += 1;
        s.note(lp_err(col(0)?, r.status, r.objective, col(8)?)?);
        let r = lp_solve_steps(sense, &c, &a, &rel, &b, &mut work, |_, _, _| {})
            .map_err(|_| bad("lp_solve_steps"))?;
        st.rows += 1;
        st.note(lp_err(col(0)?, r.status, r.objective, col(8)?)?);
        // lp_solve_f64 takes the cases whose data are whole numbers (exact as floats).
        #[cfg(feature = "std")]
        {
            let whole_data = [4, 5, 7]
                .iter()
                .all(|&i| f.get(i).is_some_and(|t| !t.contains('/')));
            if whole_data {
                let fl = |s: &str| -> io::Result<Vec<f64>> {
                    s.split(' ')
                        .filter(|t| !t.is_empty())
                        .map(|t| t.parse().map_err(|_| bad("float")))
                        .collect()
                };
                let r = lp_solve_f64(sense, &fl(col(4)?)?, &fl(col(5)?)?, &rel, &fl(col(7)?)?)
                    .map_err(|_| bad("lp_solve_f64"))?;
                sf.rows += 1;
                let e = match col(0)? {
                    "infeasible" => f64::from(u8::from(r.status != LpStatus::Infeasible)),
                    "unbounded" => f64::from(u8::from(r.status != LpStatus::Unbounded)),
                    _ => {
                        let o = frac(col(8)?)?;
                        let want = frac_to_f64(o);
                        (r.objective - want).abs() / (EPS * want.abs().max(1e-300))
                    }
                };
                sf.note(e);
            }
        }
    }
    let mut out = vec![line("lp_solve", &s)];
    #[cfg(feature = "std")]
    out.push(line("lp_solve_f64", &sf));
    out.push(line("lp_solve_steps", &st));
    Ok(out)
}

/// The entries appended after the entries of the first release.
pub(crate) fn entries() -> io::Result<Vec<String>> {
    let mut all = bonds()?;
    all.extend(dated()?);
    all.extend(daycount()?);
    all.extend(simplex()?);
    Ok(all)
}
