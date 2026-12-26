//! Uncertain forms of the loan functions (`_u` and `_propagate`), re-exported by
//! [`crate::amortization`]. The gradients are exact partial derivatives, calculated in `f64`.
//! Source: the formulas of `spec/balance_after.yaml` and its siblings, differentiated by hand.
//! `schedule` has no uncertain form: it returns an iterator (see `docs/uncertainty-scope.md`).

use crate::Float;
use crate::amortization::{balance_after, total_interest, total_paid};
use crate::annuity_u::{accumulation, lim, ordinary, out, split, zero_corner};
use crate::uncertain::{Measured, Probe, Propagated, Uncertain, UncertainError};
use crate::uncertain_core::{Call, propagate};

#[derive(Clone, Copy)]
enum Kind {
    Balance(u32, u32),
    Interest(u32),
    Paid(u32),
}

fn core<T: Float>(
    kind: Kind,
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    promise: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = match kind {
        Kind::Balance(n, k) => balance_after(x[0], n, x[1], k)?,
        Kind::Interest(n) => total_interest(x[0], n, x[1])?,
        Kind::Paid(n) => total_paid(x[0], n, x[1])?,
    };
    let c = Call {
        plain,
        x,
        sd,
        corr,
        names: ["rate", "principal"],
        limits: [Some(lim(-1.0, true)), None],
        promise,
    };
    propagate(&c, |v, u, _| {
        let (r, p) = (v[0], v[1]);
        let grad = match kind {
            Kind::Balance(n, k) => {
                let (first, slope_first, _) = accumulation(r, f64::from(k));
                let (total, slope_total, _) = accumulation(r, f64::from(n));
                let ratio = 1.0 - first / total;
                [
                    -p * (slope_first * total - first * slope_total) / (total * total),
                    ratio,
                ]
            }
            Kind::Interest(n) | Kind::Paid(n) => {
                let nf = f64::from(n);
                let (a, a_rate, _) = ordinary(r, nf);
                let minus = if matches!(kind, Kind::Interest(_)) {
                    1.0
                } else {
                    0.0
                };
                [-nf * p * a_rate / (a * a), nf / a - minus]
            }
        };
        Probe {
            grad,
            corner: zero_corner(r, u[0]),
        }
    })
}

/// Remaining balance of a loan after `k` payments, with an uncertainty on `rate` and `principal`.
///
/// The value has the bits of [`balance_after`]. `nper` and `k` stay plain. Gives the
/// `near_limit` warning when `rate` is within 2 standard deviations of -1 or 0 (the formula
/// changes at 0, and the two sides have the same slope).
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
/// use ricemath_finite_math::{amortization::balance_after_u, uncertain::Measured};
/// let r = Measured::new(0.05_f64, 0.01).unwrap();
/// let out = balance_after_u(r, 12, Measured::exact(1000.0), 6).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `balance_after`.
pub fn balance_after_u<T: Float>(
    rate: Measured<T>,
    nper: u32,
    principal: Measured<T>,
    k: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, principal]);
    out(core(Kind::Balance(nper, k), x, sd, None, false))
}

/// Like [`balance_after_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input), in the order `rate`, `principal`.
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
/// use ricemath_finite_math::amortization::balance_after_propagate;
/// let p = balance_after_propagate([0.05_f64, 1000.0], [0.01, 0.0], None, 12, 6).unwrap();
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `balance_after`.
pub fn balance_after_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    nper: u32,
    k: u32,
) -> Result<Propagated<T, 2>, UncertainError> {
    core(Kind::Balance(nper, k), values, std_devs, correlation, true)
}

/// Total interest of a loan, with an uncertainty on `rate` and `principal`.
///
/// The value has the bits of [`total_interest`]. `nper` stays plain. Gives the
/// `near_limit` warning when `rate` is within 2 standard deviations of -1 or 0 (the formula
/// changes at 0, and the two sides have the same slope).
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
/// use ricemath_finite_math::{amortization::total_interest_u, uncertain::Measured};
/// let r = Measured::new(0.05_f64, 0.01).unwrap();
/// let out = total_interest_u(r, 12, Measured::exact(1000.0)).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `total_interest`.
pub fn total_interest_u<T: Float>(
    rate: Measured<T>,
    nper: u32,
    principal: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, principal]);
    out(core(Kind::Interest(nper), x, sd, None, false))
}

/// Like [`total_interest_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input), in the order `rate`, `principal`.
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
/// use ricemath_finite_math::amortization::total_interest_propagate;
/// let p = total_interest_propagate([0.05_f64, 1000.0], [0.01, 0.0], None, 12).unwrap();
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `total_interest`.
pub fn total_interest_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    nper: u32,
) -> Result<Propagated<T, 2>, UncertainError> {
    core(Kind::Interest(nper), values, std_devs, correlation, true)
}

/// Total of all payments of a loan, with an uncertainty on `rate` and `principal`.
///
/// The value has the bits of [`total_paid`]. `nper` stays plain. Gives the
/// `near_limit` warning when `rate` is within 2 standard deviations of -1 or 0 (the formula
/// changes at 0, and the two sides have the same slope).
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
/// use ricemath_finite_math::{amortization::total_paid_u, uncertain::Measured};
/// let r = Measured::new(0.05_f64, 0.01).unwrap();
/// let out = total_paid_u(r, 12, Measured::exact(1000.0)).unwrap();
/// assert!(out.std_dev > 0.0);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `total_paid`.
pub fn total_paid_u<T: Float>(
    rate: Measured<T>,
    nper: u32,
    principal: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, sd) = split([rate, principal]);
    out(core(Kind::Paid(nper), x, sd, None, false))
}

/// Like [`total_paid_u`], with arrays of values and standard deviations, an optional correlation
/// matrix and the full gradient (also of an exact input), in the order `rate`, `principal`.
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
/// use ricemath_finite_math::amortization::total_paid_propagate;
/// let p = total_paid_propagate([0.05_f64, 1000.0], [0.01, 0.0], None, 12).unwrap();
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # See also
/// The plain call of the same name, and the [`crate::uncertain`] types.
///
/// # References
///
/// Same method as `total_paid`.
pub fn total_paid_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    nper: u32,
) -> Result<Propagated<T, 2>, UncertainError> {
    core(Kind::Paid(nper), values, std_devs, correlation, true)
}
