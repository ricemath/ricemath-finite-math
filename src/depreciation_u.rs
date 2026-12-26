//! Uncertain forms of the depreciation functions (`_u` and `_propagate`), re-exported by
//! [`crate::depreciation`]. The gradients are exact partial derivatives, calculated in `f64`.
//! Source: the formulas of `spec/straight_line.yaml` and its siblings, differentiated by hand.

use crate::Float;
use crate::annuity_u::{lim, out, split};
use crate::depreciation::{
    declining_balance, double_declining_balance, straight_line, sum_of_years_digits,
};
use crate::uncertain::{Measured, Probe, Propagated, Uncertain, UncertainError};
use crate::uncertain_core::{Call, propagate, sd_diff};

#[derive(Clone, Copy)]
enum Kind {
    Straight(u32),
    Declining(u32, u32),
    Double(u32, u32),
    Sum(u32, u32),
}

/// The variance of a gradient `g` for the standard deviations `u` and correlations `r`.
fn variance(g: [f64; 2], u: &[f64; 2], r: &[[f64; 2]; 2]) -> f64 {
    let mut v = 0.0;
    for ((gi, ui), row) in g.iter().zip(u).zip(r) {
        for ((gj, uj), rij) in g.iter().zip(u).zip(row) {
            v += gi * gj * ui * uj * rij;
        }
    }
    v
}

/// `declining_balance`: `f = c q^(p-1) (1-q)` with `q = (s/c)^(1/life)`.
fn declining_grad(c: f64, s: f64, life: u32, period: u32) -> [f64; 2] {
    let l = f64::from(life);
    let pm = f64::from(period - 1);
    if s <= 0.0 {
        // Salvage 0 gives cost in period 1 and 0 after; the slope in salvage is infinite
        // there unless life is 1 (no single finite derivative otherwise).
        let ds = if life == 1 { -1.0 } else { f64::NEG_INFINITY };
        return [if period == 1 { 1.0 } else { 0.0 }, ds];
    }
    let q = Float::exp(Float::ln(s / c) / l);
    let qp = Float::powf(q, pm);
    let dc = qp * (1.0 - q) - (pm * qp * (1.0 - q) - qp * q) / l;
    let ds = c * qp / (l * s) * (pm - (pm + 1.0) * q);
    [dc, ds]
}

fn double_grad(
    cost: f64,
    salvage: f64,
    life: u32,
    period: u32,
    u: &[f64; 2],
    r: &[[f64; 2]; 2],
) -> ([f64; 2], bool) {
    let rate = 2.0 / f64::from(life);
    let om = if rate >= 1.0 { 0.0 } else { 1.0 - rate };
    let pw = Float::powf(om, f64::from(period - 1));
    // Regime A: uncapped, B: the cap takes the rest, C: nothing is left.
    let b = [pw, -1.0];
    let a = if rate >= 1.0 { b } else { [rate * pw, 0.0] };
    let none = [0.0, 0.0];
    let gp = cost * pw * om - salvage;
    let gq = cost * pw - salvage;
    let sd_p = <f64 as Float>::sqrt(variance([pw * om, -1.0], u, r).max(0.0));
    let sd_q = <f64 as Float>::sqrt(variance([pw, -1.0], u, r).max(0.0));
    let here = if gq <= 0.0 { 2 } else { usize::from(gp < 0.0) };
    let sides = [a, b, none];
    // Seams: A|B where the book after this period meets salvage, B|C one period earlier.
    // The output is continuous across both (the step is 0); the std_dev is the largest of
    // the full-gradient std_devs of the sides that are near.
    let mut near = [false; 3];
    if let Some(n) = near.get_mut(here) {
        *n = true;
    }
    let mut corner = false;
    if sd_p > 0.0 && gp.abs() <= 2.0 * sd_p {
        near[0] = true;
        near[1] = true;
        corner = true;
    }
    if sd_q > 0.0 && gq.abs() <= 2.0 * sd_q {
        near[1] = true;
        near[2] = true;
        corner = true;
    }
    let mut best = sides.get(here).copied().unwrap_or(none);
    let mut best_var = variance(best, u, r);
    for (i, side) in sides.iter().enumerate() {
        let var = variance(*side, u, r);
        if near.get(i).copied().unwrap_or(false) && var > best_var {
            best = *side;
            best_var = var;
        }
    }
    (best, corner)
}

fn core<T: Float>(
    kind: Kind,
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    promise: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = match kind {
        Kind::Straight(life) => straight_line(x[0], x[1], life)?,
        Kind::Declining(life, period) => declining_balance(x[0], x[1], life, period)?,
        Kind::Double(life, period) => double_declining_balance(x[0], x[1], life, period)?,
        Kind::Sum(life, period) => sum_of_years_digits(x[0], x[1], life, period)?,
    };
    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["cost", "salvage"],
        limits: [Some(lim(0.0, true)), Some(lim(0.0, false))],
        promise,
    };
    propagate(&c, |v, u, r| {
        let (cost, salvage) = (v[0], v[1]);
        // The range limit salvage <= cost: the nominal gap against the sd of the gap.
        let gap_sd = sd_diff(u, 0, 1, r[0][1]);
        let mut corner = (gap_sd > 0.0 && cost - salvage <= 2.0 * gap_sd).then_some("salvage");
        let grad = match kind {
            Kind::Straight(life) => {
                let l = f64::from(life);
                [1.0 / l, -1.0 / l]
            }
            Kind::Declining(life, period) => declining_grad(cost, salvage, life, period),
            Kind::Sum(life, period) => {
                // Linear in cost and salvage: f = (cost - salvage) * w, w = 2 (life - period + 1) / (life (life + 1)).
                let (l, p) = (f64::from(life), f64::from(period));
                let w = 2.0 * (l - p + 1.0) / (l * (l + 1.0));
                [w, -w]
            }
            Kind::Double(life, period) => {
                let (g, seam) = double_grad(cost, salvage, life, period, u, r);
                if seam {
                    corner = Some("salvage");
                }
                g
            }
        };
        Probe { grad, corner }
    })
}

/// Equal loss of value per period, with an uncertainty on `cost` and `salvage`.
///
/// The value has the bits of [`straight_line`]. `life` stays plain. Gives the `near_limit` warning for
/// salvage within 2 standard deviations of cost (the range limit); `cost` within 2 standard deviations of 0 also warns. Where the slope in `salvage`
/// is infinite (`declining_balance` at `salvage = 0`, life above 1) an uncertain salvage gives
/// [`UncertainError::Unavailable`].
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{depreciation::straight_line_u, uncertain::Measured};
/// let c = Measured::new(100.0_f64, 1.0).unwrap();
/// let s = Measured::exact(20.0);
/// let out = straight_line_u(c, s, 5).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `straight_line`.
pub fn straight_line_u<T: Float>(
    cost: Measured<T>,
    salvage: Measured<T>,
    life: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([cost, salvage]);
    out(core(Kind::Straight(life), x, sd, None, false))
}

/// Like [`straight_line_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input), in the order `cost`, `salvage`.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error.
///
/// # Examples
/// ```
/// use ricemath_finite_math::depreciation::straight_line_propagate;
/// let p = straight_line_propagate([100.0_f64, 20.0], [1.0, 0.0], None, 5).unwrap();
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `straight_line`.
pub fn straight_line_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    life: u32,
) -> Result<Propagated<T, 2>, UncertainError> {
    core(Kind::Straight(life), values, std_devs, correlation, true)
}

/// Loss of value in one period at a fixed declining rate, with an uncertainty on `cost` and `salvage`.
///
/// The value has the bits of [`declining_balance`]. `life` and `period` stay plain. Gives the `near_limit` warning for
/// salvage within 2 standard deviations of 0 or of cost; `cost` within 2 standard deviations of 0 also warns. Where the slope in `salvage`
/// is infinite (`declining_balance` at `salvage = 0`, life above 1) an uncertain salvage gives
/// [`UncertainError::Unavailable`].
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{depreciation::declining_balance_u, uncertain::Measured};
/// let c = Measured::new(100.0_f64, 1.0).unwrap();
/// let s = Measured::exact(20.0);
/// let out = declining_balance_u(c, s, 5, 2).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `declining_balance`.
pub fn declining_balance_u<T: Float>(
    cost: Measured<T>,
    salvage: Measured<T>,
    life: u32,
    period: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([cost, salvage]);
    out(core(Kind::Declining(life, period), x, sd, None, false))
}

/// Like [`declining_balance_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input), in the order `cost`, `salvage`.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error.
///
/// # Examples
/// ```
/// use ricemath_finite_math::depreciation::declining_balance_propagate;
/// let p = declining_balance_propagate([100.0_f64, 20.0], [1.0, 0.0], None, 5, 2).unwrap();
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `declining_balance`.
pub fn declining_balance_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    life: u32,
    period: u32,
) -> Result<Propagated<T, 2>, UncertainError> {
    core(
        Kind::Declining(life, period),
        values,
        std_devs,
        correlation,
        true,
    )
}

/// Loss of value in one period at twice the straight-line rate, with an uncertainty on `cost` and `salvage`.
///
/// The value has the bits of [`double_declining_balance`]. `life` and `period` stay plain. Gives the `near_limit` warning for
/// salvage within 2 standard deviations of 0 or of cost, or of the point where the cap starts or ends (the value is continuous there, so the step is 0; the largest `std_dev` of the sides is used); `cost` within 2 standard deviations of 0 also warns. Where the slope in `salvage`
/// is infinite (`declining_balance` at `salvage = 0`, life above 1) an uncertain salvage gives
/// [`UncertainError::Unavailable`].
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{depreciation::double_declining_balance_u, uncertain::Measured};
/// let c = Measured::new(100.0_f64, 1.0).unwrap();
/// let s = Measured::exact(20.0);
/// let out = double_declining_balance_u(c, s, 5, 2).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `double_declining_balance`.
pub fn double_declining_balance_u<T: Float>(
    cost: Measured<T>,
    salvage: Measured<T>,
    life: u32,
    period: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([cost, salvage]);
    out(core(Kind::Double(life, period), x, sd, None, false))
}

/// Like [`double_declining_balance_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input), in the order `cost`, `salvage`.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error.
///
/// # Examples
/// ```
/// use ricemath_finite_math::depreciation::double_declining_balance_propagate;
/// let p = double_declining_balance_propagate([100.0_f64, 20.0], [1.0, 0.0], None, 5, 2).unwrap();
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `double_declining_balance`.
pub fn double_declining_balance_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    life: u32,
    period: u32,
) -> Result<Propagated<T, 2>, UncertainError> {
    core(
        Kind::Double(life, period),
        values,
        std_devs,
        correlation,
        true,
    )
}

/// Sum-of-years-digits expense in one period, with an uncertainty on `cost` and `salvage`.
///
/// The value has the bits of [`sum_of_years_digits`]. `life` and `period` stay plain. The result is
/// linear in `cost` and `salvage`, so there is no seam. Gives the `near_limit` warning for
/// salvage within 2 standard deviations of cost (the range limit).
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{depreciation::sum_of_years_digits_u, uncertain::Measured};
/// let c = Measured::new(100.0_f64, 1.0).unwrap();
/// let s = Measured::exact(10.0);
/// let out = sum_of_years_digits_u(c, s, 5, 1).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `sum_of_years_digits`.
pub fn sum_of_years_digits_u<T: Float>(
    cost: Measured<T>,
    salvage: Measured<T>,
    life: u32,
    period: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([cost, salvage]);
    out(core(Kind::Sum(life, period), x, sd, None, false))
}

/// Like [`sum_of_years_digits_u`], with arrays of values and standard deviations, an optional
/// correlation matrix and the full gradient (also of an exact input), in the order `cost`, `salvage`.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error.
///
/// # Examples
/// ```
/// use ricemath_finite_math::depreciation::sum_of_years_digits_propagate;
/// let p = sum_of_years_digits_propagate([100.0_f64, 10.0], [1.0, 0.0], None, 5, 1).unwrap();
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `sum_of_years_digits`.
pub fn sum_of_years_digits_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    life: u32,
    period: u32,
) -> Result<Propagated<T, 2>, UncertainError> {
    core(Kind::Sum(life, period), values, std_devs, correlation, true)
}
