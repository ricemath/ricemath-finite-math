//! Present value and rate of return for cash flows on dates (the spreadsheet functions XNPV and
//! XIRR), with uncertainty.
//!
//! Notation: `P_i` is the `i`-th amount, `t_i` its time in years from the first flow, `x = 1 +
//! rate`. The present value is `sum P_i x^(-t_i)`. `xnpv` takes whole day numbers (in any one
//! scale) and uses `t_i = (d_i - d_1) / 365`; `npv_dated` takes the times in years. The rate of
//! return is the `rate` where the sum is 0. Amounts are in one currency and rates are decimals.
//!
//! Exact arithmetic: the powers have fractional exponents, so these sums have no exact rational
//! form and the module has no exact version.
//!
//! The functions allocate nothing; `xirr_all` writes into a slice of the caller. The equations are
//! in `spec/npv_dated.yaml`, `spec/irr_dated.yaml` and `docs/expansion/dated-cash-flows-rs.md`.

use crate::Float;
use crate::daycount::{Date, days_between};
use crate::input::{
    Error, check_finite, check_len, check_positive, check_rate, check_values, value,
};
use crate::solver::refine;

/// Lowest rate that the searches return, `-0.999999`.
const RATE_MIN: f64 = -0.999_999;
/// Highest rate that the searches return, `1e6`.
const RATE_MAX: f64 = 1.0e6;
/// The number of equal steps in `u = ln(1 + rate)` of `xirr_all`.
const ALL_STEPS: u32 = 2000;
/// The step in `u` of the search of `xirr` around the guess.
const SCAN_STEP: f64 = 0.01;

/// The standard deviation and the value of an uncertain result of this module.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatedUncertain<T> {
    /// The value, as the plain function gives it.
    pub value: T,
    /// The standard deviation by first-order propagation of independent inputs.
    pub std_dev: T,
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn no_rate() -> Error {
    Error::NoSolution {
        reason: "no rate found",
    }
}

/// `sum P_i exp(-t_i * ln_x)` where `ln_x = ln(1 + rate)`.
fn sum_at<T: Float>(amounts: &[T], times: &[T], ln_x: T) -> T {
    let mut s = T::ZERO;
    for (p, t) in amounts.iter().zip(times.iter()) {
        s = s + *p * (-(*t) * ln_x).exp();
    }
    s
}

/// The sum for `x = 1 + rate` given directly, for the refinement.
fn sum_at_x<T: Float>(amounts: &[T], times: &[T], x: T) -> T {
    sum_at(amounts, times, x.ln())
}

fn check_times<T: Float>(amounts: &[T], times: &[T]) -> Result<(), Error> {
    check_values("amounts", amounts, 1)?;
    check_len("times", times, amounts.len())?;
    check_values("times", times, 1)?;
    if times.iter().any(|t| *t < T::ZERO) {
        return Err(invalid("times", "must be at least 0"));
    }
    Ok(())
}

/// Checks the amounts and the day numbers; writes `t_i = (d_i - d_1) / year_days` to `times`.
fn day_times<T: Float>(
    amounts: &[T],
    days: &[i64],
    year_days: T,
    times: &mut [T],
) -> Result<(), Error> {
    check_values("amounts", amounts, 1)?;
    check_len("day_numbers", days, amounts.len())?;
    check_len("times", times, amounts.len())?;
    check_positive("year_days", year_days)?;
    let first = days.first().copied().unwrap_or(0);
    for (t, d) in times.iter_mut().zip(days.iter()) {
        let diff = d
            .checked_sub(first)
            .ok_or_else(|| invalid("day_numbers", "span too large"))?;
        if diff < 0 {
            return Err(invalid("day_numbers", "a day is before the first day"));
        }
        *t = T::from_f64(day_f64(diff)?) / year_days;
    }
    Ok(())
}

/// A span of days as `f64`; the span must fit in an `i32`.
fn day_f64(d: i64) -> Result<f64, Error> {
    i32::try_from(d)
        .map(f64::from)
        .map_err(|_| invalid("day_numbers", "span too large"))
}

/// Present value of amounts at times in years: `sum P_i (1 + rate)^(-t_i)`.
///
/// # Usage
/// `rate` is a decimal a year, greater than -1. `times` are in years, each at least 0 and
/// finite, one for each amount. The first time need not be 0. Amounts are in one currency.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`. The powers have fractional
/// exponents, so there is no exact form. The result is rounded once, by the final operation in `T`.
///
/// # Errors
/// [`Error::InvalidInput`] for a rate that is not finite or at most -1, a non-finite amount or
/// time, a negative time or no amount; [`Error::LengthMismatch`] if `times` and `amounts` differ in
/// length; [`Error::NoValue`] if the sum is not finite.
///
/// # Examples
/// ```
/// use ricemath_finite_math::dated::npv_dated;
/// let v = npv_dated(0.1_f64, &[-100.0, 110.0], &[0.0, 1.0]).unwrap();
/// assert!(v.abs() <= 1e-13);
/// ```
///
/// # See also
/// [`xnpv`] takes day numbers; [`irr_dated`] finds the rate where this is 0.
///
/// # References
///
/// Method: `docs/methods/dated.md#npv_dated`.
pub fn npv_dated<T: Float>(rate: T, amounts: &[T], times: &[T]) -> Result<T, Error> {
    check_rate("rate", rate)?;
    check_times(amounts, times)?;
    value(sum_at(amounts, times, rate.ln_1p()))
}

/// The same as [`xnpv`] with another divisor for the years: `t_i = (d_i - d_1) / year_days`.
///
/// # Usage
/// `year_days` is 365, 365.25 or 360 for example, greater than 0. Only 365 matches the
/// spreadsheet function XNPV. `work` is a slice of the same length as `amounts` that the
/// function fills with the times in years.
///
/// # Precision
/// D45 rule: caller-type computation, no exact form (fractional powers). The result is rounded once, by the final operation in `T`.
///
/// # Errors
/// As [`xnpv`]; [`Error::InvalidInput`] also for a `year_days` that is not finite or not above 0.
///
/// # Examples
/// ```
/// use ricemath_finite_math::dated::xnpv_with;
/// let mut w = [0.0_f64; 2];
/// let v = xnpv_with(0.1, &[-100.0, 110.0], &[0, 360], 360.0, &mut w).unwrap();
/// assert!(v.abs() <= 1e-13);
/// ```
///
/// # See also
/// [`xnpv`] uses 365.
///
/// # References
///
/// Method: `docs/methods/dated.md#xnpv_with`.
pub fn xnpv_with<T: Float>(
    rate: T,
    amounts: &[T],
    day_numbers: &[i64],
    year_days: T,
    work: &mut [T],
) -> Result<T, Error> {
    check_rate("rate", rate)?;
    day_times(amounts, day_numbers, year_days, work)?;
    value(sum_at(amounts, work, rate.ln_1p()))
}

/// Present value of amounts on days, as the spreadsheet function XNPV:
/// `sum P_i / (1 + rate)^((d_i - d_1) / 365)`.
///
/// # Usage
/// `day_numbers` are whole numbers of days in any one scale (for example days since 1970-01-01),
/// one for each amount. The first one is the date of the present value. A day before the first
/// day is an error (the rule of this crate; the spreadsheet function gives an error too). `rate`
/// is a decimal a year, greater than -1. `work` has the length of `amounts` and holds the times.
///
/// # Precision
/// D45 rule: caller-type computation. No exact form (fractional powers). The result is rounded once, by the final operation in `T`.
///
/// # Errors
/// [`Error::InvalidInput`] for a bad rate, a non-finite amount, no amount or a day before the first
/// day; [`Error::LengthMismatch`] for slices of unequal length; [`Error::NoValue`] if the sum is
/// not finite.
///
/// # Examples
/// ```
/// use ricemath_finite_math::dated::xnpv;
/// let mut w = [0.0_f64; 5];
/// let v = xnpv(0.09, &[-10000.0, 2750.0, 4250.0, 3250.0, 2750.0], &[0, 60, 303, 411, 456], &mut w).unwrap();
/// assert!((v - 2086.65).abs() < 0.01);
/// ```
///
/// # See also
/// [`xnpv_with`] for another year length; [`xirr`] for the rate.
///
/// # References
///
/// Same method as `xnpv_with`.
pub fn xnpv<T: Float>(
    rate: T,
    amounts: &[T],
    day_numbers: &[i64],
    work: &mut [T],
) -> Result<T, Error> {
    xnpv_with(rate, amounts, day_numbers, T::from_f64(365.0), work)
}

/// [`xnpv`] with calendar dates `(year, month, day)` of [`crate::daycount`]; the day numbers
/// are the days from the first date.
///
/// # Usage
/// As [`xnpv`]; `work` has the length of `amounts` and the days are counted with
/// [`days_between`].
///
/// # Precision
/// D45 rule: caller-type computation; no exact form. The result is rounded once, by the final operation in `T`.
///
/// # Errors
/// As [`xnpv`]; [`Error::InvalidInput`] for a date that does not exist.
///
/// # Examples
/// ```
/// use ricemath_finite_math::dated::xnpv_dates;
/// let mut w = [0.0_f64; 2];
/// let v = xnpv_dates(0.1, &[-100.0, 110.0], &[(2023, 1, 1), (2024, 1, 1)], &mut w).unwrap();
/// assert!((v - (-100.0 + 110.0 / 1.1_f64.powf(365.0 / 365.0))).abs() < 1e-12);
/// ```
///
/// # See also
/// [`xnpv`] takes day numbers.
///
/// # References
///
/// Same method as `xnpv_with`.
pub fn xnpv_dates<T: Float>(
    rate: T,
    amounts: &[T],
    dates: &[Date],
    work: &mut [T],
) -> Result<T, Error> {
    check_len("dates", dates, amounts.len())?;
    check_len("times", work, amounts.len())?;
    check_rate("rate", rate)?;
    check_values("amounts", amounts, 1)?;
    let first = dates.first().copied().unwrap_or((1970, 1, 1));
    for (t, d) in work.iter_mut().zip(dates.iter()) {
        let diff = days_between(first, *d)?;
        if diff < 0 {
            return Err(invalid("dates", "a date is before the first date"));
        }
        *t = T::from_f64(day_f64(diff)?) / T::from_f64(365.0);
    }
    value(sum_at(amounts, work, rate.ln_1p()))
}

fn has_both_signs<T: Float>(amounts: &[T]) -> bool {
    amounts.iter().any(|p| *p > T::ZERO) && amounts.iter().any(|p| *p < T::ZERO)
}

fn all_same<T: Float>(times: &[T]) -> bool {
    let first = times.first().copied().unwrap_or(T::ZERO);
    times.iter().all(|t| *t == first)
}

/// Refines the root in `x = 1 + rate` between `u_lo` and `u_hi` (values `f_lo`, `f_hi`).
fn refine_u<T: Float>(amounts: &[T], times: &[T], u_lo: T, u_hi: T, f_lo: T, f_hi: T) -> T {
    let mut f = |x: T| sum_at_x(amounts, times, x);
    let x = refine(&mut f, u_lo.exp(), u_hi.exp(), f_lo, f_hi);
    x - T::ONE
}

/// Searches from `u0` outward in steps of [`SCAN_STEP`] for the nearest sign change.
fn nearest<T: Float>(amounts: &[T], times: &[T], u0: T) -> Result<T, Error> {
    let f0 = sum_at(amounts, times, u0);
    if f0 == T::ZERO {
        return Ok(u0.exp_m1());
    }
    let u_hi = T::from_f64(RATE_MAX).ln_1p();
    let u_lo = T::from_f64(RATE_MIN).ln_1p();
    let step = T::from_f64(SCAN_STEP);
    let (mut up, mut f_up) = (u0, f0);
    let (mut dn, mut f_dn) = (u0, f0);
    let (mut up_done, mut dn_done) = (false, false);
    while !(up_done && dn_done) {
        if !up_done {
            let mut next = up + step;
            if next >= u_hi {
                next = u_hi;
                up_done = true;
            }
            let f = sum_at(amounts, times, next);
            if f == T::ZERO {
                return Ok(next.exp_m1());
            }
            if f.is_finite() && f_up.is_finite() && (f < T::ZERO) != (f_up < T::ZERO) {
                return Ok(refine_u(amounts, times, up, next, f_up, f));
            }
            up = next;
            f_up = f;
        }
        if !dn_done {
            let mut next = dn - step;
            if next <= u_lo {
                next = u_lo;
                dn_done = true;
            }
            let f = sum_at(amounts, times, next);
            if f == T::ZERO {
                return Ok(next.exp_m1());
            }
            if f.is_finite() && f_dn.is_finite() && (f < T::ZERO) != (f_dn < T::ZERO) {
                return Ok(refine_u(amounts, times, next, dn, f, f_dn));
            }
            dn = next;
            f_dn = f;
        }
    }
    Err(no_rate())
}

fn rate_search<T: Float>(amounts: &[T], times: &[T], guess: T) -> Result<T, Error> {
    check_rate("guess", guess)?;
    if !has_both_signs(amounts) {
        return Err(invalid("amounts", "needs one flow above 0 and one below 0"));
    }
    if all_same(times) {
        return Err(no_rate());
    }
    value(nearest(amounts, times, guess.ln_1p())?)
}

/// The rate where [`npv_dated`] is 0; the root nearest to rate 0, times in years.
///
/// # Usage
/// `amounts` need one flow above 0 and one below 0. `times` are in years, each at least 0, one
/// for each amount. The search runs in `u = ln(1 + rate)` from 0 outward in steps of 0.01 up to
/// rates of -0.999999 and 1e6; the first sign change is refined to 1e-14 relative in `1 + rate`.
///
/// # Precision
/// D45 rule: caller-type computation. A double root gives no sign change and can be missed. The result is rounded once, by the final operation in `T`.
///
/// # Errors
/// [`Error::InvalidInput`] for amounts without both signs or for bad slices;
/// [`Error::NoSolution`] with the reason "no rate found" if no sign change exists (also when all
/// the times are equal).
///
/// # Examples
/// ```
/// use ricemath_finite_math::dated::irr_dated;
/// let r = irr_dated(&[-100.0_f64, 110.0], &[0.0, 1.0]).unwrap();
/// assert!((r - 0.1).abs() <= 1e-13);
/// ```
///
/// # See also
/// [`xirr`] takes day numbers and a guess.
///
/// # References
///
/// Method: `docs/methods/dated.md#irr_dated`.
/// Not complete: an algorithm of this repository (a search or a series); no source was read and the section has no full derivation yet.
pub fn irr_dated<T: Float>(amounts: &[T], times: &[T]) -> Result<T, Error> {
    check_times(amounts, times)?;
    rate_search(amounts, times, T::ZERO)
}

/// The rate where [`xnpv`] is 0, as the spreadsheet function XIRR.
///
/// # Usage
/// `amounts` need one flow above 0 and one below 0. `day_numbers` as in [`xnpv`]. `guess` is the
/// start of the search, a rate greater than -1 (0.1 is usual). The search goes in `u = ln(1 +
/// rate)` outward from the guess in steps of 0.01, within rates of -0.999999 and 1e6, and the
/// nearest sign change is refined to 1e-14 relative in `1 + rate`. `work` holds the times and
/// has the length of `amounts`.
///
/// # Precision
/// D45 rule: caller-type computation. A double root can be missed; use [`xirr_all`]. The result is rounded once, by the final operation in `T`.
///
/// # Errors
/// [`Error::InvalidInput`] for a bad guess, bad slices, or amounts of one sign;
/// [`Error::NoSolution`] with the reason "no rate found" if the sum has no sign change.
///
/// # Examples
/// ```
/// use ricemath_finite_math::dated::xirr;
/// let mut w = [0.0_f64; 5];
/// let r = xirr(&[-10000.0, 2750.0, 4250.0, 3250.0, 2750.0], &[0, 60, 303, 411, 456], 0.1, &mut w).unwrap();
/// assert!((r - 0.373362535).abs() < 1e-8);
/// ```
///
/// # See also
/// [`xirr_all`] finds every root; [`xirr_u`] gives the uncertainty.
///
/// # References
///
/// Method: `docs/methods/dated.md#xirr`.
/// Not complete: an algorithm of this repository (a search or a series); no source was read and the section has no full derivation yet.
pub fn xirr<T: Float>(
    amounts: &[T],
    day_numbers: &[i64],
    guess: T,
    work: &mut [T],
) -> Result<T, Error> {
    day_times(amounts, day_numbers, T::from_f64(365.0), work)?;
    rate_search(amounts, work, guess)
}

/// Every rate where [`xnpv`] is 0 between two rates, in rising order.
///
/// # Usage
/// `low` and `high` are rates with `-0.999999 <= low < high <= 1e6`. The span in `u = ln(1 +
/// rate)` is cut in 2000 equal steps; each step with a sign change gives one root, refined to
/// 1e-14 relative in `1 + rate`. The function writes the roots to `out` and returns their count.
/// `out` must have room for all of them; `work` has the length of `amounts`.
///
/// # Precision
/// D45 rule: caller-type computation. A double root, or two roots in one step, can be missed. The result is rounded once, by the final operation in `T`.
///
/// # Errors
/// [`Error::InvalidInput`] for bad limits, slices or amounts of one sign;
/// [`Error::LengthMismatch`] (`out`) if `out` is too short for the roots found.
///
/// # Examples
/// ```
/// use ricemath_finite_math::dated::xirr_all;
/// let (mut w, mut out) = ([0.0_f64; 3], [0.0_f64; 4]);
/// let n = xirr_all(&[-1000.0, 2300.0, -1320.0], &[0, 365, 730], -0.5, 5.0, &mut out, &mut w).unwrap();
/// assert_eq!(n, 2);
/// assert!((out[0] - 0.1).abs() < 1e-12 && (out[1] - 0.2).abs() < 1e-12);
/// ```
///
/// # See also
/// [`xirr`] gives the root nearest to a guess.
///
/// # References
///
/// Method: `docs/methods/dated.md#xirr_all`.
/// Not complete: an algorithm of this repository (a search or a series); no source was read and the section has no full derivation yet.
pub fn xirr_all<T: Float>(
    amounts: &[T],
    day_numbers: &[i64],
    low: T,
    high: T,
    out: &mut [T],
    work: &mut [T],
) -> Result<usize, Error> {
    day_times(amounts, day_numbers, T::from_f64(365.0), work)?;
    check_finite("low", low)?;
    check_finite("high", high)?;
    if low < T::from_f64(RATE_MIN) || low >= high || high > T::from_f64(RATE_MAX) {
        return Err(invalid(
            "low",
            "limits must satisfy -0.999999 <= low < high <= 1e6",
        ));
    }
    if !has_both_signs(amounts) {
        return Err(invalid("amounts", "needs one flow above 0 and one below 0"));
    }
    if all_same(work) {
        return Ok(0);
    }
    let (u0, u1) = (low.ln_1p(), high.ln_1p());
    let h = (u1 - u0) / T::from_u32(ALL_STEPS);
    let mut count = 0usize;
    let (mut prev_u, mut prev_f) = (u0, sum_at(amounts, work, u0));
    let mut push = |r: T, out: &mut [T]| -> Result<(), Error> {
        let found = out.len();
        let slot = out.get_mut(count).ok_or(Error::LengthMismatch {
            name: "out",
            expected: count + 1,
            found,
        })?;
        *slot = r;
        count += 1;
        Ok(())
    };
    if prev_f == T::ZERO {
        push(prev_u.exp_m1(), out)?;
    }
    for k in 1..=ALL_STEPS {
        let u = if k == ALL_STEPS {
            u1
        } else {
            u0 + h * T::from_u32(k)
        };
        let f = sum_at(amounts, work, u);
        if f == T::ZERO {
            push(u.exp_m1(), out)?;
        } else if f.is_finite()
            && prev_f.is_finite()
            && prev_f != T::ZERO
            && (f < T::ZERO) != (prev_f < T::ZERO)
        {
            push(refine_u(amounts, work, prev_u, u, prev_f, f), out)?;
        }
        prev_u = u;
        prev_f = f;
    }
    Ok(count)
}

fn check_sds<T: Float>(amounts: &[T], sds: &[T]) -> Result<(), Error> {
    check_len("amount_std_devs", sds, amounts.len())?;
    if sds.iter().any(|s| !s.is_finite() || *s < T::ZERO) {
        return Err(invalid("amount_std_devs", "must be finite and at least 0"));
    }
    Ok(())
}

fn root_sd<T: Float>(terms: impl Iterator<Item = (T, T)>) -> T {
    let mut s = T::ZERO;
    for (g, sd) in terms {
        let e = g * sd;
        s = s + e * e;
    }
    s.sqrt()
}

/// [`xnpv`] with an uncertain rate and uncertain amounts (independent inputs, first order).
///
/// # Usage
/// The gradient is `dXNPV/dP_i = (1 + rate)^(-t_i)` and `dXNPV/drate = sum -P_i t_i (1 +
/// rate)^(-t_i - 1)`. `grad` has length `amounts.len() + 1` and receives the rate first, then
/// the amounts. `rate_std_dev` and `amount_std_devs` are at least 0. `work` as in [`xnpv`]. The
/// derivation is made for this crate (no source read). Correlated inputs are not supported.
///
/// # Precision
/// D45 rule: caller-type computation; first-order propagation only. The result is rounded once, by the final operation in `T`.
///
/// # Errors
/// As [`xnpv`]; [`Error::InvalidInput`] for a bad standard deviation; [`Error::LengthMismatch`]
/// for a wrong `grad` length.
///
/// # Examples
/// ```
/// use ricemath_finite_math::dated::xnpv_u;
/// let (mut w, mut g) = ([0.0_f64; 2], [0.0_f64; 3]);
/// let u = xnpv_u(0.1, 0.01, &[-100.0, 110.0], &[0.0, 0.0], &[0, 365], &mut w, &mut g).unwrap();
/// assert!((u.std_dev - 0.01 * 110.0 / 1.21).abs() < 1e-12);
/// ```
///
/// # See also
/// [`xirr_u`] for the rate of return.
///
/// # References
///
/// Same method as `xnpv`.
pub fn xnpv_u<T: Float>(
    rate: T,
    rate_std_dev: T,
    amounts: &[T],
    amount_std_devs: &[T],
    day_numbers: &[i64],
    work: &mut [T],
    grad: &mut [T],
) -> Result<DatedUncertain<T>, Error> {
    let v = xnpv(rate, amounts, day_numbers, work)?;
    check_sds(amounts, amount_std_devs)?;
    check_len("grad", grad, amounts.len() + 1)?;
    if !rate_std_dev.is_finite() || rate_std_dev < T::ZERO {
        return Err(invalid("rate_std_dev", "must be finite and at least 0"));
    }
    let ln_x = rate.ln_1p();
    let x = T::ONE + rate;
    let mut d_rate = T::ZERO;
    for ((p, t), g) in amounts.iter().zip(work.iter()).zip(grad.iter_mut().skip(1)) {
        let disc = (-(*t) * ln_x).exp();
        *g = disc;
        d_rate = d_rate - *p * *t * disc / x;
    }
    if let Some(g0) = grad.first_mut() {
        *g0 = d_rate;
    }
    let sd = root_sd(
        grad.iter()
            .copied()
            .zip(core::iter::once(rate_std_dev).chain(amount_std_devs.iter().copied())),
    );
    Ok(DatedUncertain {
        value: v,
        std_dev: value(sd)?,
    })
}

/// [`xirr`] with uncertain amounts (independent, first order).
///
/// # Usage
/// By the implicit function rule `drate/dP_i = -(1 + rate)^(-t_i) / (dXNPV/drate)` at the root.
/// `grad` has the length of `amounts` and receives these slopes. The derivation is made for this
/// crate (no source read). A root where `dXNPV/drate` is 0 has no slope and gives an error.
///
/// # Precision
/// D45 rule: caller-type computation; first-order propagation only. The result is rounded once, by the final operation in `T`.
///
/// # Errors
/// As [`xirr`]; [`Error::NoValue`] where the slope of the sum is 0; [`Error::InvalidInput`] for a
/// bad standard deviation; [`Error::LengthMismatch`] for a wrong `grad` length.
///
/// # Examples
/// ```
/// use ricemath_finite_math::dated::xirr_u;
/// let (mut w, mut g) = ([0.0_f64; 2], [0.0_f64; 2]);
/// let u = xirr_u(&[-100.0, 110.0], &[1.0, 0.0], &[0, 365], 0.1, &mut w, &mut g).unwrap();
/// assert!((u.value - 0.1).abs() < 1e-12);
/// ```
///
/// # See also
/// [`xnpv_u`] for the present value.
///
/// # References
///
/// Same method as `xirr`.
pub fn xirr_u<T: Float>(
    amounts: &[T],
    amount_std_devs: &[T],
    day_numbers: &[i64],
    guess: T,
    work: &mut [T],
    grad: &mut [T],
) -> Result<DatedUncertain<T>, Error> {
    let r = xirr(amounts, day_numbers, guess, work)?;
    check_sds(amounts, amount_std_devs)?;
    check_len("grad", grad, amounts.len())?;
    let ln_x = r.ln_1p();
    let x = T::ONE + r;
    let mut slope = T::ZERO;
    for (p, t) in amounts.iter().zip(work.iter()) {
        slope = slope - *p * *t * (-(*t) * ln_x).exp() / x;
    }
    if slope == T::ZERO || !slope.is_finite() {
        return Err(Error::NoValue {
            reason: "the slope of the present value at the root is 0",
        });
    }
    for (g, t) in grad.iter_mut().zip(work.iter()) {
        *g = -(-(*t) * ln_x).exp() / slope;
    }
    let sd = root_sd(grad.iter().copied().zip(amount_std_devs.iter().copied()));
    Ok(DatedUncertain {
        value: r,
        std_dev: value(sd)?,
    })
}

pub use crate::rest_u::{npv_dated_u, xnpv_dates_u, xnpv_with_u};

#[rustfmt::skip]
#[path = "generated/dated.rs"]
mod forms;
pub use forms::*;
