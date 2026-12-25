//! Uncertain forms (`_u` and `_propagate`) of the interest, periods and rate, time-value and
//! payment-part functions, re-exported by [`crate::interest`], [`crate::periods_rate`],
//! [`crate::tvm`] and [`crate::payment_parts`].
//!
//! The gradients are exact partial derivatives, calculated in `f64`. The formulas are those of the
//! specifications in `spec/`, differentiated by hand. `rate` uses the implicit derivative of the
//! equation that it solves: `dr/dx = -F_x / F_r`.

use crate::Float;
use crate::annuity_u::{accumulation, lim, ordinary, out, split, zero_corner};
use crate::input::When;
use crate::interest::{
    compound_amount, continuous_amount, effective_rate, nominal_rate, simple_interest,
    time_to_multiple,
};
use crate::periods_rate::{nper, rate};
use crate::uncertain::{Measured, Probe, Propagated, Uncertain, UncertainError};
use crate::uncertain_core::{Call, propagate};
use crate::{payment_parts, tvm};

/// A probe with no usable slope: every gradient entry is infinite, so each input with a
/// positive standard deviation makes the output unavailable.
fn poison<const N: usize>(_u: &[f64; N]) -> Probe<N> {
    Probe {
        grad: [f64::INFINITY; N],
        corner: None,
    }
}

/// Standard deviation of the linear form `g . x` for the standard deviations `u` and the
/// correlation matrix `r`.
fn lin_sd<const N: usize>(g: &[f64; N], u: &[f64; N], r: &[[f64; N]; N]) -> f64 {
    let mut s = 0.0_f64;
    for (i, (gi, ui)) in g.iter().zip(u.iter()).enumerate() {
        for (j, (gj, uj)) in g.iter().zip(u.iter()).enumerate() {
            let rij = r.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0);
            s += gi * gj * ui * uj * rij;
        }
    }
    <f64 as Float>::sqrt(s.max(0.0))
}

/// Gradient of the final value for `[rate, nper, pmt, pv]`.
fn fv_grad(v: &[f64; 4], w: f64) -> [f64; 4] {
    let (r, n, pmt, pv) = (v[0], v[1], v[2], v[3]);
    let l = Float::ln_1p(r);
    let g = Float::exp(n * l);
    let (b, br, bn) = accumulation(r, n);
    let c = 1.0 + r * w;
    [
        -(pv * n * g / (1.0 + r) + pmt * (w * b + c * br)),
        -(pv * g * l + pmt * c * bn),
        -c * b,
        -g,
    ]
}

/// Gradient of the present value for `[rate, nper, pmt, fv]`.
fn pv_grad(v: &[f64; 4], w: f64) -> [f64; 4] {
    let (r, n, pmt, fv) = (v[0], v[1], v[2], v[3]);
    let l = Float::ln_1p(r);
    let e = Float::exp(-n * l);
    let (a, ar, an) = ordinary(r, n);
    let c = 1.0 + r * w;
    [
        fv * n * e / (1.0 + r) - pmt * (w * a + c * ar),
        fv * l * e - pmt * c * an,
        -c * a,
        -e,
    ]
}

/// Gradient of the payment for `[rate, nper, pv, fv]`: `pmt = -(fv + pv g) / (c B)`.
fn pmt_grad(v: &[f64; 4], w: f64) -> [f64; 4] {
    let (r, n, pv, fv) = (v[0], v[1], v[2], v[3]);
    let l = Float::ln_1p(r);
    let g = Float::exp(n * l);
    let (b, br, bn) = accumulation(r, n);
    let c = 1.0 + r * w;
    let top = fv + pv * g;
    let bottom = c * b;
    let d_top = [pv * n * g / (1.0 + r), pv * g * l, g, 1.0];
    let d_bottom = [w * b + c * br, c * bn, 0.0, 0.0];
    let mut out = [0.0_f64; 4];
    for (o, (dt, db)) in out.iter_mut().zip(d_top.iter().zip(d_bottom.iter())) {
        *o = -(dt * bottom - top * db) / (bottom * bottom);
    }
    out
}

/// Gradient of the interest part (`interest` true) or the principal part for
/// `[rate, nper, pv, fv]`. `ipmt = pmt - ppmt` and `ppmt = -(pv + fv) (1+r)^(per-1) / (c B)`.
fn parts_grad(v: &[f64; 4], per: u32, w: f64, interest: bool) -> [f64; 4] {
    let begin_first = w > 0.5 && per == 1;
    if begin_first {
        // The plain call: no interest yet, the whole payment is principal.
        return if interest { [0.0; 4] } else { pmt_grad(v, w) };
    }
    let (r, n, pv, fv) = (v[0], v[1], v[2], v[3]);
    let k = f64::from(per - 1);
    let (b, br, bn) = accumulation(r, n);
    let c = 1.0 + r * w;
    let f = Float::exp(k * Float::ln_1p(r)) / b;
    let f_r = f * (k / (1.0 + r) - br / b);
    let s = pv + fv;
    let principal = [
        -s * (f_r * c - f * w) / (c * c),
        s * f * bn / (c * b),
        -f / c,
        -f / c,
    ];
    if !interest {
        return principal;
    }
    let pay = pmt_grad(v, w);
    let mut out = [0.0_f64; 4];
    for (o, (a, p)) in out.iter_mut().zip(pay.iter().zip(principal.iter())) {
        *o = a - p;
    }
    out
}

/// Gradient of the rate for `[nper, pmt, pv, fv]` by the implicit derivative of
/// `F = fv + pv g + pmt c B = 0` at the root `r`.
fn rate_grad(v: &[f64; 4], r: f64, w: f64) -> [f64; 4] {
    let (n, pmt, pv) = (v[0], v[1], v[2]);
    let l = Float::ln_1p(r);
    let g = Float::exp(n * l);
    let (b, br, bn) = accumulation(r, n);
    let c = 1.0 + r * w;
    let f_r = pv * n * g / (1.0 + r) + pmt * (w * b + c * br);
    let f_n = pv * g * l + pmt * c * bn;
    let scale = Float::abs(pv * n * g) + Float::abs(pmt * c * b) + Float::abs(pmt * w * b);
    if !f_r.is_finite() || Float::abs(f_r) <= 1e-12 * scale {
        // A double root or a flat equation: the slope of the root is not a single finite number.
        return [f64::INFINITY; 4];
    }
    [-f_n / f_r, -(c * b) / f_r, -g / f_r, -1.0 / f_r]
}

/// Probe of the number of periods for `[rate, pmt, pv, fv]`.
fn nper_probe(v: &[f64; 4], u: &[f64; 4], corr: &[[f64; 4]; 4], w: f64) -> Probe<4> {
    let (r, pmt, pv, fv) = (v[0], v[1], v[2], v[3]);
    let s = fv + pv;
    let c = 1.0 + r * w;
    let d = pmt * c + pv * r;
    let k = pmt * w + pv;
    // Seam: the denominator `d` is 0 (a pole of the period formula).
    let sd_d = lin_sd(&[k, c, r, 0.0], u, corr);
    if sd_d > 0.0 && Float::abs(d) <= 2.0 * sd_d {
        return poison(u);
    }
    let a = -r * s / d;
    let da = [
        -s / d + r * s * k / (d * d),
        r * s * c / (d * d),
        -r / d + r * r * s / (d * d),
        -r / d,
    ];
    // Seam: the argument of the logarithm reaches -1 (no real logarithm).
    let sd_a = lin_sd(&da, u, corr);
    if sd_a > 0.0 && 1.0 + a <= 2.0 * sd_a {
        return poison(u);
    }
    let corner = zero_corner(r, u[0]);
    if crate::uncertain_core::is_zero(r) {
        let p = pmt;
        return Probe {
            grad: [
                s * k / (p * p) - s * s / (2.0 * p * p) - s / (2.0 * p),
                s / (p * p),
                -1.0 / p,
                -1.0 / p,
            ],
            corner,
        };
    }
    let l = Float::ln_1p(r);
    let big_a = Float::ln_1p(a);
    let opa = 1.0 + a;
    Probe {
        grad: [
            da[0] / (opa * l) - big_a / (l * l * (1.0 + r)),
            da[1] / (opa * l),
            da[2] / (opa * l),
            da[3] / (opa * l),
        ],
        corner,
    }
}

/// Simple interest with an uncertainty on each real input.
///
/// The value has the bits of [`crate::interest::simple_interest`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::simple_interest_u, uncertain::Measured};
/// let out = simple_interest_u(Measured::new(1000.0_f64, 0.001).unwrap(), Measured::exact(0.05), Measured::exact(2.0)).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `simple_interest`.
pub fn simple_interest_u<T: Float>(
    principal: Measured<T>,
    rate: Measured<T>,
    time: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([principal, rate, time]);
    out(simple_interest_core(x, sd, None, false))
}

/// Like [`simple_interest_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::simple_interest_propagate};
/// let p = simple_interest_propagate([1000.0_f64, 0.05, 2.0], [0.001, 0.0, 0.0], None).unwrap();
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `simple_interest`.
pub fn simple_interest_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    simple_interest_core(values, std_devs, correlation, true)
}

fn simple_interest_core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    promise: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = simple_interest(x[0], x[1], x[2])?;

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["principal", "rate", "time"],
        limits: [None, None, Some(lim(0.0, false))],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        Probe {
            grad: [v[1] * v[2], v[0] * v[2], v[0] * v[1]],
            corner: None,
        }
    })
}

/// Compound amount with an uncertainty on each real input.
///
/// The value has the bits of [`crate::interest::compound_amount`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::compound_amount_u, uncertain::Measured};
/// let out = compound_amount_u(Measured::new(1000.0_f64, 0.001).unwrap(), Measured::exact(0.05), 12, Measured::exact(2.0)).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `compound_amount`.
pub fn compound_amount_u<T: Float>(
    principal: Measured<T>,
    annual_rate: Measured<T>,
    periods_per_year: u32,
    years: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([principal, annual_rate, years]);
    out(compound_amount_core(x, sd, None, periods_per_year, false))
}

/// Like [`compound_amount_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::compound_amount_propagate};
/// let p = compound_amount_propagate([1000.0_f64, 0.05, 2.0], [0.001, 0.0, 0.0], None, 12).unwrap();
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `compound_amount`.
pub fn compound_amount_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    periods_per_year: u32,
) -> Result<Propagated<T, 3>, UncertainError> {
    compound_amount_core(values, std_devs, correlation, periods_per_year, true)
}

fn compound_amount_core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    periods_per_year: u32,
    promise: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = compound_amount(x[0], x[1], periods_per_year, x[2])?;
    let m = f64::from(periods_per_year);

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["principal", "annual_rate", "years"],
        limits: [None, Some(lim(-m, true)), Some(lim(0.0, false))],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        let g = Float::exp(m * v[2] * Float::ln_1p(v[1] / m));
        Probe {
            grad: [
                g,
                v[0] * g * v[2] / (1.0 + v[1] / m),
                v[0] * g * m * Float::ln_1p(v[1] / m),
            ],
            corner: None,
        }
    })
}

/// Continuous compound amount with an uncertainty on each real input.
///
/// The value has the bits of [`crate::interest::continuous_amount`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::continuous_amount_u, uncertain::Measured};
/// let out = continuous_amount_u(Measured::new(1000.0_f64, 0.001).unwrap(), Measured::exact(0.05), Measured::exact(2.0)).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `continuous_amount`.
pub fn continuous_amount_u<T: Float>(
    principal: Measured<T>,
    annual_rate: Measured<T>,
    years: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([principal, annual_rate, years]);
    out(continuous_amount_core(x, sd, None, false))
}

/// Like [`continuous_amount_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::continuous_amount_propagate};
/// let p = continuous_amount_propagate([1000.0_f64, 0.05, 2.0], [0.001, 0.0, 0.0], None).unwrap();
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `continuous_amount`.
pub fn continuous_amount_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    continuous_amount_core(values, std_devs, correlation, true)
}

fn continuous_amount_core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    promise: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = continuous_amount(x[0], x[1], x[2])?;

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["principal", "annual_rate", "years"],
        limits: [None, None, Some(lim(0.0, false))],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        let g = Float::exp(v[1] * v[2]);
        Probe {
            grad: [g, v[0] * g * v[2], v[0] * g * v[1]],
            corner: None,
        }
    })
}

/// Effective rate with an uncertainty on each real input.
///
/// The value has the bits of [`crate::interest::effective_rate`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::effective_rate_u, uncertain::Measured};
/// let out = effective_rate_u(Measured::new(0.05_f64, 0.001).unwrap(), 12).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `effective_rate`.
pub fn effective_rate_u<T: Float>(
    nominal_rate: Measured<T>,
    periods_per_year: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([nominal_rate]);
    out(effective_rate_core(x, sd, None, periods_per_year, false))
}

/// Like [`effective_rate_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::effective_rate_propagate};
/// let p = effective_rate_propagate([0.05_f64], [0.001], None, 12).unwrap();
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `effective_rate`.
pub fn effective_rate_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
    periods_per_year: u32,
) -> Result<Propagated<T, 1>, UncertainError> {
    effective_rate_core(values, std_devs, correlation, periods_per_year, true)
}

fn effective_rate_core<T: Float>(
    x: [T; 1],
    sd: [T; 1],
    corr: Option<&[[T; 1]; 1]>,
    periods_per_year: u32,
    promise: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let plain = effective_rate(x[0], periods_per_year)?;
    let m = f64::from(periods_per_year);

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["nominal_rate"],
        limits: [Some(lim(-m, true))],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        let g = Float::exp(m * Float::ln_1p(v[0] / m));
        Probe {
            grad: [g / (1.0 + v[0] / m)],
            corner: None,
        }
    })
}

/// Nominal rate with an uncertainty on each real input.
///
/// The value has the bits of [`crate::interest::nominal_rate`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::nominal_rate_u, uncertain::Measured};
/// let out = nominal_rate_u(Measured::new(0.05_f64, 0.001).unwrap(), 12).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `nominal_rate`.
pub fn nominal_rate_u<T: Float>(
    effective_rate: Measured<T>,
    periods_per_year: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([effective_rate]);
    out(nominal_rate_core(x, sd, None, periods_per_year, false))
}

/// Like [`nominal_rate_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::nominal_rate_propagate};
/// let p = nominal_rate_propagate([0.05_f64], [0.001], None, 12).unwrap();
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `nominal_rate`.
pub fn nominal_rate_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
    periods_per_year: u32,
) -> Result<Propagated<T, 1>, UncertainError> {
    nominal_rate_core(values, std_devs, correlation, periods_per_year, true)
}

fn nominal_rate_core<T: Float>(
    x: [T; 1],
    sd: [T; 1],
    corr: Option<&[[T; 1]; 1]>,
    periods_per_year: u32,
    promise: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let plain = nominal_rate(x[0], periods_per_year)?;
    let m = f64::from(periods_per_year);

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["effective_rate"],
        limits: [Some(lim(-1.0, true))],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        let g = Float::exp(Float::ln_1p(v[0]) / m);
        Probe {
            grad: [g / (1.0 + v[0])],
            corner: None,
        }
    })
}

/// Time to grow by a multiple with an uncertainty on each real input.
///
/// The value has the bits of [`crate::interest::time_to_multiple`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::time_to_multiple_u, uncertain::Measured};
/// let out = time_to_multiple_u(Measured::new(0.05_f64, 0.001).unwrap(), Measured::exact(2.0)).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `time_to_multiple`.
pub fn time_to_multiple_u<T: Float>(
    rate: Measured<T>,
    multiple: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, multiple]);
    out(time_to_multiple_core(x, sd, None, false))
}

/// Like [`time_to_multiple_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{interest::time_to_multiple_propagate};
/// let p = time_to_multiple_propagate([0.05_f64, 2.0], [0.001, 0.0], None).unwrap();
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `time_to_multiple`.
pub fn time_to_multiple_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    time_to_multiple_core(values, std_devs, correlation, true)
}

fn time_to_multiple_core<T: Float>(
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    promise: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = time_to_multiple(x[0], x[1])?;

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "multiple"],
        limits: [Some(lim(-1.0, true)), Some(lim(0.0, true))],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        if u[0] > 0.0 && Float::abs(v[0]) <= 2.0 * u[0] {
            // Pole at rate 0: the value changes sign there (a jump), so no output is given.
            return poison(u);
        }
        let l = Float::ln_1p(v[0]);
        Probe {
            grad: [-Float::ln(v[1]) / (l * l * (1.0 + v[0])), 1.0 / (v[1] * l)],
            corner: None,
        }
    })
}

/// Number of periods with an uncertainty on each real input.
///
/// The value has the bits of [`crate::periods_rate::nper`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{periods_rate::nper_u, uncertain::Measured, When};
/// let out = nper_u(Measured::new(0.05_f64, 0.001).unwrap(), Measured::exact(-100.0), Measured::exact(500.0), Measured::exact(0.0), When::End).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `nper`.
pub fn nper_u<T: Float>(
    rate: Measured<T>,
    pmt: Measured<T>,
    pv: Measured<T>,
    fv: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, pmt, pv, fv]);
    out(nper_core(x, sd, None, when, false))
}

/// Like [`nper_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{periods_rate::nper_propagate, When};
/// let p = nper_propagate([0.05_f64, -100.0, 500.0, 0.0], [0.001, 0.0, 0.0, 0.0], None, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 4);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `nper`.
pub fn nper_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    when: When,
) -> Result<Propagated<T, 4>, UncertainError> {
    nper_core(values, std_devs, correlation, when, true)
}

fn nper_core<T: Float>(
    x: [T; 4],
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let plain = nper(x[0], x[1], x[2], x[3], when)?;
    let w = when.factor::<f64>();

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "pmt", "pv", "fv"],
        limits: [Some(lim(-1.0, true)), None, None, None],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        nper_probe(v, u, r, w)
    })
}

/// Rate per period with an uncertainty on each real input.
///
/// The value has the bits of [`crate::periods_rate::rate`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{periods_rate::rate_u, uncertain::Measured, When};
/// let out = rate_u(Measured::new(10.0_f64, 0.001).unwrap(), Measured::exact(-100.0), Measured::exact(500.0), Measured::exact(0.0), When::End).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `rate`.
pub fn rate_u<T: Float>(
    nper: Measured<T>,
    pmt: Measured<T>,
    pv: Measured<T>,
    fv: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([nper, pmt, pv, fv]);
    out(rate_core(x, sd, None, when, false))
}

/// Like [`rate_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{periods_rate::rate_propagate, When};
/// let p = rate_propagate([10.0_f64, -100.0, 500.0, 0.0], [0.001, 0.0, 0.0, 0.0], None, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 4);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `rate`.
pub fn rate_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    when: When,
) -> Result<Propagated<T, 4>, UncertainError> {
    rate_core(values, std_devs, correlation, when, true)
}

fn rate_core<T: Float>(
    x: [T; 4],
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let plain = rate(x[0], x[1], x[2], x[3], when)?;
    let w = when.factor::<f64>();
    let root = plain.to_f64();
    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["nper", "pmt", "pv", "fv"],
        limits: [Some(lim(0.0, true)), None, None, None],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        Probe {
            grad: rate_grad(v, root, w),
            corner: None,
        }
    })
}

/// Final value with an uncertainty on each real input.
///
/// The value has the bits of [`crate::tvm::fv`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{tvm::fv_u, uncertain::Measured, When};
/// let out = fv_u(Measured::new(0.05_f64, 0.001).unwrap(), Measured::exact(10.0), Measured::exact(-100.0), Measured::exact(500.0), When::End).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `fv`.
pub fn fv_u<T: Float>(
    rate: Measured<T>,
    nper: Measured<T>,
    pmt: Measured<T>,
    pv: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, nper, pmt, pv]);
    out(fv_core(x, sd, None, when, false))
}

/// Like [`fv_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{tvm::fv_propagate, When};
/// let p = fv_propagate([0.05_f64, 10.0, -100.0, 500.0], [0.001, 0.0, 0.0, 0.0], None, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 4);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `fv`.
pub fn fv_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    when: When,
) -> Result<Propagated<T, 4>, UncertainError> {
    fv_core(values, std_devs, correlation, when, true)
}

fn fv_core<T: Float>(
    x: [T; 4],
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let plain = tvm::fv(x[0], x[1], x[2], x[3], when)?;
    let w = when.factor::<f64>();

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "nper", "pmt", "pv"],
        limits: [Some(lim(-1.0, true)), Some(lim(0.0, false)), None, None],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        Probe {
            grad: fv_grad(v, w),
            corner: zero_corner(v[0], u[0]),
        }
    })
}

/// Present value with an uncertainty on each real input.
///
/// The value has the bits of [`crate::tvm::pv`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{tvm::pv_u, uncertain::Measured, When};
/// let out = pv_u(Measured::new(0.05_f64, 0.001).unwrap(), Measured::exact(10.0), Measured::exact(-100.0), Measured::exact(500.0), When::End).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `pv`.
pub fn pv_u<T: Float>(
    rate: Measured<T>,
    nper: Measured<T>,
    pmt: Measured<T>,
    fv: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, nper, pmt, fv]);
    out(pv_core(x, sd, None, when, false))
}

/// Like [`pv_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{tvm::pv_propagate, When};
/// let p = pv_propagate([0.05_f64, 10.0, -100.0, 500.0], [0.001, 0.0, 0.0, 0.0], None, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 4);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `pv`.
pub fn pv_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    when: When,
) -> Result<Propagated<T, 4>, UncertainError> {
    pv_core(values, std_devs, correlation, when, true)
}

fn pv_core<T: Float>(
    x: [T; 4],
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let plain = tvm::pv(x[0], x[1], x[2], x[3], when)?;
    let w = when.factor::<f64>();

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "nper", "pmt", "fv"],
        limits: [Some(lim(-1.0, true)), Some(lim(0.0, false)), None, None],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        Probe {
            grad: pv_grad(v, w),
            corner: zero_corner(v[0], u[0]),
        }
    })
}

/// Payment with an uncertainty on each real input.
///
/// The value has the bits of [`crate::tvm::pmt`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{tvm::pmt_u, uncertain::Measured, When};
/// let out = pmt_u(Measured::new(0.05_f64, 0.001).unwrap(), Measured::exact(10.0), Measured::exact(500.0), Measured::exact(0.0), When::End).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `pmt`.
pub fn pmt_u<T: Float>(
    rate: Measured<T>,
    nper: Measured<T>,
    pv: Measured<T>,
    fv: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, nper, pv, fv]);
    out(pmt_core(x, sd, None, when, false))
}

/// Like [`pmt_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{tvm::pmt_propagate, When};
/// let p = pmt_propagate([0.05_f64, 10.0, 500.0, 0.0], [0.001, 0.0, 0.0, 0.0], None, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 4);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `pmt`.
pub fn pmt_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    when: When,
) -> Result<Propagated<T, 4>, UncertainError> {
    pmt_core(values, std_devs, correlation, when, true)
}

fn pmt_core<T: Float>(
    x: [T; 4],
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let plain = tvm::pmt(x[0], x[1], x[2], x[3], when)?;
    let w = when.factor::<f64>();

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "nper", "pv", "fv"],
        limits: [Some(lim(-1.0, true)), Some(lim(0.0, true)), None, None],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        Probe {
            grad: pmt_grad(v, w),
            corner: zero_corner(v[0], u[0]),
        }
    })
}

/// Interest part of a payment with an uncertainty on each real input.
///
/// The value has the bits of [`crate::payment_parts::ipmt`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{payment_parts::ipmt_u, uncertain::Measured, When};
/// let out = ipmt_u(Measured::new(0.05_f64, 0.001).unwrap(), 3, Measured::exact(10.0), Measured::exact(500.0), Measured::exact(0.0), When::End).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `ipmt`.
pub fn ipmt_u<T: Float>(
    rate: Measured<T>,
    per: u32,
    nper: Measured<T>,
    pv: Measured<T>,
    fv: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, nper, pv, fv]);
    out(ipmt_core(x, sd, None, per, when, false))
}

/// Like [`ipmt_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{payment_parts::ipmt_propagate, When};
/// let p = ipmt_propagate([0.05_f64, 10.0, 500.0, 0.0], [0.001, 0.0, 0.0, 0.0], None, 3, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 4);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `ipmt`.
pub fn ipmt_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    per: u32,
    when: When,
) -> Result<Propagated<T, 4>, UncertainError> {
    ipmt_core(values, std_devs, correlation, per, when, true)
}

fn ipmt_core<T: Float>(
    x: [T; 4],
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    per: u32,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let plain = payment_parts::ipmt(x[0], per, x[1], x[2], x[3], when)?;
    let w = when.factor::<f64>();

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "nper", "pv", "fv"],
        limits: [
            Some(lim(-1.0, true)),
            Some(lim(f64::from(per), false)),
            None,
            None,
        ],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        Probe {
            grad: parts_grad(v, per, w, true),
            corner: zero_corner(v[0], u[0]),
        }
    })
}

/// Principal part of a payment with an uncertainty on each real input.
///
/// The value has the bits of [`crate::payment_parts::ppmt`]. Integer, enum and flag inputs stay plain. Gives
/// the `near_limit` warning when an input is within 2 standard deviations of its limit.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::Plain`] with the error of the plain call; [`UncertainError::Unavailable`]
/// where the slope of the output has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{payment_parts::ppmt_u, uncertain::Measured, When};
/// let out = ppmt_u(Measured::new(0.05_f64, 0.001).unwrap(), 3, Measured::exact(10.0), Measured::exact(500.0), Measured::exact(0.0), When::End).unwrap();
/// assert!(out.std_dev >= 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `ppmt`.
pub fn ppmt_u<T: Float>(
    rate: Measured<T>,
    per: u32,
    nper: Measured<T>,
    pv: Measured<T>,
    fv: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, nper, pv, fv]);
    out(ppmt_core(x, sd, None, per, when, false))
}

/// Like [`ppmt_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
///
/// # Usage
/// Pass arrays in the order of the plain call, without the plain integer, enum or flag inputs.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a diagonal other
/// than 1, or is not positive semidefinite; [`UncertainError::Plain`] for the plain error;
/// [`UncertainError::Unavailable`] where the slope has no single finite value.
///
/// # Examples
/// ```
/// use ricemath_finite_math::{payment_parts::ppmt_propagate, When};
/// let p = ppmt_propagate([0.05_f64, 10.0, 500.0, 0.0], [0.001, 0.0, 0.0, 0.0], None, 3, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 4);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `ppmt`.
pub fn ppmt_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    per: u32,
    when: When,
) -> Result<Propagated<T, 4>, UncertainError> {
    ppmt_core(values, std_devs, correlation, per, when, true)
}

fn ppmt_core<T: Float>(
    x: [T; 4],
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    per: u32,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let plain = payment_parts::ppmt(x[0], per, x[1], x[2], x[3], when)?;
    let w = when.factor::<f64>();

    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "nper", "pv", "fv"],
        limits: [
            Some(lim(-1.0, true)),
            Some(lim(f64::from(per), false)),
            None,
            None,
        ],
        promise,
    };
    propagate(&c, |v, u, r| {
        let _ = (u, r);
        Probe {
            grad: parts_grad(v, per, w, false),
            corner: zero_corner(v[0], u[0]),
        }
    })
}
