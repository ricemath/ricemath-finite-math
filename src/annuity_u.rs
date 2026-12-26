//! Uncertain forms of the annuity functions (`_u` and `_propagate`), re-exported by
//! [`crate::annuity`]. The gradients are exact partial derivatives, calculated in `f64`.
//! Source: the formulas of `spec/annuity_pv.yaml` and its siblings, differentiated by hand.

use crate::Float;
use crate::annuity::{
    annuity_fv, annuity_pv, growing_annuity_pv, growing_perpetuity, perpetuity,
    sinking_fund_payment,
};
use crate::input::When;
use crate::uncertain::{Limit, Measured, Probe, Propagated, Uncertain, UncertainError};
use crate::uncertain_core::{Call, is_zero, propagate, sd_diff};

/// `A = (1 - (1+r)^-n) / r` with `dA/dr` and `dA/dn`; the limit at `r = 0` is used there.
pub(crate) fn ordinary(r: f64, n: f64) -> (f64, f64, f64) {
    if is_zero(r) {
        return (n, -n * (n + 1.0) / 2.0, 1.0);
    }
    let x = Float::ln_1p(r);
    let e = Float::exp(-n * x);
    let a = -Float::exp_m1(-n * x) / r;
    (a, (n * e / (1.0 + r) - a) / r, x * e / r)
}

/// `B = ((1+r)^n - 1) / r` with `dB/dr` and `dB/dn`; the limit at `r = 0` is used there.
pub(crate) fn accumulation(r: f64, n: f64) -> (f64, f64, f64) {
    if is_zero(r) {
        return (n, n * (n - 1.0) / 2.0, 1.0);
    }
    let x = Float::ln_1p(r);
    let e = Float::exp(n * x);
    let b = Float::exp_m1(n * x) / r;
    (b, (n * e / (1.0 + r) - b) / r, x * e / r)
}

/// The corner at `rate = 0`: `Some("rate")` when 0 is within 2 standard deviations.
pub(crate) fn zero_corner(r: f64, u: f64) -> Option<&'static str> {
    (u > 0.0 && Float::abs(r) <= 2.0 * u).then_some("rate")
}

pub(crate) fn lim(at: f64, strict: bool) -> Limit {
    Limit { at, strict }
}

pub(crate) fn out<T: Float, const N: usize>(
    p: Result<Propagated<T, N>, UncertainError>,
) -> Result<Uncertain<T>, UncertainError> {
    p.map(|p| p.output)
}

pub(crate) fn split<T: Float, const N: usize>(m: [Measured<T>; N]) -> ([T; N], [T; N]) {
    (m.map(|v| v.value()), m.map(|v| v.std_dev()))
}

/// Present value of equal payments with an uncertainty on `rate`, `nper` and `payment`.
///
/// The value has the bits of [`annuity_pv`]. `when` stays plain. Gives the `near_limit` warning
/// when `rate` is within 2 standard deviations of -1 or 0 (the formula changes at 0), or `nper`
/// of 0.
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
/// use ricemath_finite_math::{annuity::annuity_pv_u, uncertain::Measured, When};
/// let r = Measured::new(0.05_f64, 0.01).unwrap();
/// let out = annuity_pv_u(r, Measured::exact(10.0), Measured::exact(100.0), When::End).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `annuity_pv`.
pub fn annuity_pv_u<T: Float>(
    rate: Measured<T>,
    nper: Measured<T>,
    payment: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, nper, payment]);
    out(annuity_pv_core(x, sd, None, when, false))
}

/// Like [`annuity_pv_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input).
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
/// use ricemath_finite_math::{annuity::annuity_pv_propagate, When};
/// let p = annuity_pv_propagate([0.05_f64, 10.0, 100.0], [0.01, 0.0, 0.0], None, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `annuity_pv`.
pub fn annuity_pv_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    when: When,
) -> Result<Propagated<T, 3>, UncertainError> {
    annuity_pv_core(values, std_devs, correlation, when, true)
}

fn annuity_pv_core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = annuity_pv(x[0], x[1], x[2], when)?;
    let w = when.factor::<f64>();
    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "nper", "payment"],
        limits: [Some(lim(-1.0, true)), Some(lim(0.0, false)), None],
        promise,
    };
    propagate(&c, |v, u, _| {
        let (r, n, p) = (v[0], v[1], v[2]);
        let (a, a_rate, a_nper) = ordinary(r, n);
        let cc = 1.0 + r * w;
        Probe {
            grad: [p * (w * a + cc * a_rate), p * cc * a_nper, cc * a],
            corner: zero_corner(r, u[0]),
        }
    })
}

/// Final value of equal payments with an uncertainty on `rate`, `nper` and `payment`.
///
/// The value has the bits of [`annuity_fv`]. `when` stays plain. Warnings as in [`annuity_pv_u`].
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
/// use ricemath_finite_math::{annuity::annuity_fv_u, uncertain::Measured, When};
/// let r = Measured::new(0.05_f64, 0.01).unwrap();
/// let out = annuity_fv_u(r, Measured::exact(10.0), Measured::exact(100.0), When::End).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `annuity_fv`.
pub fn annuity_fv_u<T: Float>(
    rate: Measured<T>,
    nper: Measured<T>,
    payment: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, nper, payment]);
    out(annuity_fv_core(x, sd, None, when, false))
}

/// Like [`annuity_fv_u`], with arrays, an optional correlation matrix and the full gradient.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`annuity_pv_propagate`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{annuity::annuity_fv_propagate, When};
/// let p = annuity_fv_propagate([0.05_f64, 10.0, 100.0], [0.01, 0.0, 0.0], None, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `annuity_fv`.
pub fn annuity_fv_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    when: When,
) -> Result<Propagated<T, 3>, UncertainError> {
    annuity_fv_core(values, std_devs, correlation, when, true)
}

fn annuity_fv_core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = annuity_fv(x[0], x[1], x[2], when)?;
    let w = when.factor::<f64>();
    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "nper", "payment"],
        limits: [Some(lim(-1.0, true)), Some(lim(0.0, false)), None],
        promise,
    };
    propagate(&c, |v, u, _| {
        let (r, n, p) = (v[0], v[1], v[2]);
        let (b, b_rate, b_nper) = accumulation(r, n);
        let cc = 1.0 + r * w;
        Probe {
            grad: [p * (w * b + cc * b_rate), p * cc * b_nper, cc * b],
            corner: zero_corner(r, u[0]),
        }
    })
}

/// Present value of growing payments with an uncertainty on `rate`, `growth`, `nper` and
/// `payment`.
///
/// The value has the bits of [`growing_annuity_pv`]. Gives the `near_limit` warning when `rate`
/// and `growth` are within 2 standard deviations of each other (the corner where they are
/// equal; both sides have the same slopes), or a limit of an input is near.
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
/// use ricemath_finite_math::{annuity::growing_annuity_pv_u, uncertain::Measured};
/// let r = Measured::new(0.07_f64, 0.005).unwrap();
/// let g = Measured::exact(0.03);
/// let out = growing_annuity_pv_u(r, g, Measured::exact(10.0), Measured::exact(100.0)).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `growing_annuity_pv`.
pub fn growing_annuity_pv_u<T: Float>(
    rate: Measured<T>,
    growth: Measured<T>,
    nper: Measured<T>,
    payment: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, growth, nper, payment]);
    out(growing_annuity_pv_core(x, sd, None, false))
}

/// Like [`growing_annuity_pv_u`], with arrays, an optional correlation matrix and the full
/// gradient.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`annuity_pv_propagate`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::annuity::growing_annuity_pv_propagate;
/// let p = growing_annuity_pv_propagate([0.07_f64, 0.03, 10.0, 100.0], [0.005, 0.0, 0.0, 0.0], None).unwrap();
/// assert_eq!(p.gradient.len(), 4);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `growing_annuity_pv`.
pub fn growing_annuity_pv_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    growing_annuity_pv_core(values, std_devs, correlation, true)
}

fn growing_annuity_pv_core<T: Float>(
    x: [T; 4],
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    promise: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let plain = growing_annuity_pv(x[0], x[1], x[2], x[3])?;
    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "growth", "nper", "payment"],
        limits: [
            Some(lim(-1.0, true)),
            Some(lim(-1.0, true)),
            Some(lim(0.0, false)),
            None,
        ],
        promise,
    };
    propagate(&c, |v, u, r| {
        let (rt, g, n, p) = (v[0], v[1], v[2], v[3]);
        let d = rt - g;
        let sdd = sd_diff(u, 0, 1, r[0][1]);
        let corner = (sdd > 0.0 && Float::abs(d) <= 2.0 * sdd).then_some("rate");
        if is_zero(d) {
            // The limit at rate = growth, with the second order term of the expansion in d.
            let k = 1.0 + rt;
            return Probe {
                grad: [
                    -p * n / (k * k) - p * n * (n - 1.0) / (2.0 * k * k),
                    p * n * (n - 1.0) / (2.0 * k * k),
                    p / k,
                    n / k,
                ],
                corner,
            };
        }
        let q = (1.0 + g) / (1.0 + rt);
        let qn = Float::powf(q, n);
        let f = 1.0 - qn;
        let f_rate = n * qn / (1.0 + rt);
        let f_growth = -n * qn / (1.0 + g);
        let f_nper = -qn * Float::ln(q);
        Probe {
            grad: [
                p * (f_rate * d - f) / (d * d),
                p * (f_growth * d + f) / (d * d),
                p * f_nper / d,
                f / d,
            ],
            corner,
        }
    })
}

/// Present value of a payment that never ends, with an uncertainty on `rate` and `payment`.
///
/// The value has the bits of [`perpetuity`]. The slope in `rate` is infinite at 0, the edge of
/// the range: a nominal `rate` within 2 standard deviations of 0 gives the result with the
/// `near_limit` warning.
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
/// use ricemath_finite_math::{annuity::perpetuity_u, uncertain::Measured, When};
/// let r = Measured::new(0.05_f64, 0.002).unwrap();
/// let out = perpetuity_u(r, Measured::exact(100.0), When::End).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `perpetuity`.
pub fn perpetuity_u<T: Float>(
    rate: Measured<T>,
    payment: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, payment]);
    out(perpetuity_core(x, sd, None, when, false))
}

/// Like [`perpetuity_u`], with arrays, an optional correlation matrix and the full gradient.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`annuity_pv_propagate`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{annuity::perpetuity_propagate, When};
/// let p = perpetuity_propagate([0.05_f64, 100.0], [0.002, 0.0], None, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `perpetuity`.
pub fn perpetuity_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    when: When,
) -> Result<Propagated<T, 2>, UncertainError> {
    perpetuity_core(values, std_devs, correlation, when, true)
}

fn perpetuity_core<T: Float>(
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = perpetuity(x[0], x[1], when)?;
    let w = when.factor::<f64>();
    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "payment"],
        limits: [Some(lim(0.0, true)), None],
        promise,
    };
    propagate(&c, |v, _, _| {
        let (r, p) = (v[0], v[1]);
        Probe {
            grad: [-p / (r * r), (1.0 + r * w) / r],
            corner: None,
        }
    })
}

/// Present value of a growing payment that never ends, with an uncertainty on `rate`, `growth`
/// and `payment`.
///
/// The value has the bits of [`growing_perpetuity`]. The pole is at `rate = growth`, the edge of
/// the range: a nominal point within 2 standard deviations of `rate - growth` of the pole gives
/// the result with the `near_limit` warning on `rate`.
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
/// use ricemath_finite_math::{annuity::growing_perpetuity_u, uncertain::Measured};
/// let r = Measured::new(0.07_f64, 0.001).unwrap();
/// let out = growing_perpetuity_u(r, Measured::exact(0.03), Measured::exact(100.0)).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `growing_perpetuity`.
pub fn growing_perpetuity_u<T: Float>(
    rate: Measured<T>,
    growth: Measured<T>,
    payment: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, growth, payment]);
    out(growing_perpetuity_core(x, sd, None, false))
}

/// Like [`growing_perpetuity_u`], with arrays, an optional correlation matrix and the full
/// gradient.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`annuity_pv_propagate`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::annuity::growing_perpetuity_propagate;
/// let p = growing_perpetuity_propagate([0.07_f64, 0.03, 100.0], [0.001, 0.0, 0.0], None).unwrap();
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `growing_perpetuity`.
pub fn growing_perpetuity_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    growing_perpetuity_core(values, std_devs, correlation, true)
}

fn growing_perpetuity_core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    promise: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = growing_perpetuity(x[0], x[1], x[2])?;
    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "growth", "payment"],
        limits: [Some(lim(-1.0, true)), Some(lim(-1.0, true)), None],
        promise,
    };
    propagate(&c, |v, u, r| {
        let (rt, g, p) = (v[0], v[1], v[2]);
        let d = rt - g;
        let sdd = sd_diff(u, 0, 1, r[0][1]);
        Probe {
            grad: [-p / (d * d), p / (d * d), 1.0 / d],
            corner: (sdd > 0.0 && d - 2.0 * sdd <= 0.0).then_some("rate"),
        }
    })
}

/// Payment into a sinking fund with an uncertainty on `rate`, `nper` and `future_value`.
///
/// The value has the bits of [`sinking_fund_payment`]. `when` stays plain. Gives the
/// `near_limit` warning when `rate` is within 2 standard deviations of -1 or 0 (the formula
/// changes at 0), or `nper` of 0.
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
/// use ricemath_finite_math::{annuity::sinking_fund_payment_u, uncertain::Measured, When};
/// let r = Measured::new(0.05_f64, 0.01).unwrap();
/// let out = sinking_fund_payment_u(r, Measured::exact(10.0), Measured::exact(1000.0), When::End).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `sinking_fund_payment`.
pub fn sinking_fund_payment_u<T: Float>(
    rate: Measured<T>,
    nper: Measured<T>,
    future_value: Measured<T>,
    when: When,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, nper, future_value]);
    out(sinking_fund_payment_core(x, sd, None, when, false))
}

/// Like [`sinking_fund_payment_u`], with arrays, an optional correlation matrix and the full
/// gradient.
///
/// # Usage
/// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
///
/// # Precision
/// D45 rule: caller-type computation. The derivatives run in `f64`, and the result
/// is rounded once, to `T`, at the end.
///
/// # Errors
/// As [`annuity_pv_propagate`].
///
/// # Examples
/// ```
/// use ricemath_finite_math::{annuity::sinking_fund_payment_propagate, When};
/// let p = sinking_fund_payment_propagate([0.05_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None, When::End).unwrap();
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `sinking_fund_payment`.
pub fn sinking_fund_payment_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    when: When,
) -> Result<Propagated<T, 3>, UncertainError> {
    sinking_fund_payment_core(values, std_devs, correlation, when, true)
}

fn sinking_fund_payment_core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    when: When,
    promise: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = sinking_fund_payment(x[0], x[1], x[2], when)?;
    let w = when.factor::<f64>();
    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "nper", "future_value"],
        limits: [Some(lim(-1.0, true)), Some(lim(0.0, true)), None],
        promise,
    };
    propagate(&c, |v, u, _| {
        let (r, n, fv) = (v[0], v[1], v[2]);
        let (b, b_rate, b_nper) = accumulation(r, n);
        let cc = 1.0 + r * w;
        let s2 = (cc * b) * (cc * b);
        Probe {
            grad: [
                -fv * (w * b + cc * b_rate) / s2,
                -fv * cc * b_nper / s2,
                1.0 / (cc * b),
            ],
            corner: zero_corner(r, u[0]),
        }
    })
}
