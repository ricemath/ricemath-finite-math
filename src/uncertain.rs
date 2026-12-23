//! Numbers with an uncertainty: the types of the `_u` and `_propagate` calls.
//!
//! A plain call does not change. A `_u` call takes one [`Measured`] number (value and standard
//! deviation) for each real input, in the order of the plain call, and returns an [`Uncertain`]
//! number. The value has the same bits as the plain result. The standard deviation is
//! `sqrt(sum g[i] g[j] u[i] u[j] r[i][j])`, with `g` the exact partial derivatives, `u` the
//! standard deviations and `r` the correlation matrix (the identity when none is given).
//! A `_propagate` call takes arrays and also returns the gradient.
//!
//! `f32` calls calculate the derivatives in `f64` and round once at the end.

use crate::Float;
use core::fmt;

/// A value with its standard deviation. The standard deviation is checked by [`Measured::new`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured number. The value is not checked here: the function that gets it
    /// checks its range, as the plain call does.
    ///
    /// # Usage
    /// Pass measured numbers, in the order of the plain call; an exact number has std_dev 0.
    ///
    /// # Errors
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    /// ```
    /// use ricemath_finite_math::uncertain::Measured;
    /// let m = Measured::new(0.05_f64, 0.01).unwrap();
    /// assert_eq!(m.value(), 0.05);
    /// assert!(Measured::new(0.05_f64, -1.0).is_err());
    /// ```
    ///
    /// # See also
    /// The plain call of the same name, and the [`crate::uncertain`] types.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_nan() || !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }

    /// Makes an exact number: the standard deviation is 0.
    ///
    /// # Usage
    /// Pass measured numbers, in the order of the plain call; an exact number has std_dev 0.
    ///
    /// # Examples
    /// ```
    /// use ricemath_finite_math::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// The plain call of the same name, and the [`crate::uncertain`] types.
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
}

impl<T: Copy> Measured<T> {
    /// The nominal value.
    ///
    /// # Usage
    /// Pass measured numbers, in the order of the plain call; an exact number has std_dev 0.
    ///
    /// # Examples
    /// ```
    /// use ricemath_finite_math::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// The plain call of the same name, and the [`crate::uncertain`] types.
    pub fn value(&self) -> T {
        self.value
    }
    /// The standard deviation.
    ///
    /// # Usage
    /// Pass measured numbers, in the order of the plain call; an exact number has std_dev 0.
    ///
    /// # Examples
    /// ```
    /// use ricemath_finite_math::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// The plain call of the same name, and the [`crate::uncertain`] types.
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value, plus or minus 2 standard deviations, leaves the range of an input
    /// or reaches a corner where the formula changes.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// What kind of warning.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with an uncertainty.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more than one output.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or an empty text.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not
    /// positive semidefinite.
    BadCorrelation {
        /// Why.
        reason: &'static str,
    },
    /// The output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave this error.
    Plain(crate::Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input } if input.is_empty() => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<crate::Error> for UncertainError {
    fn from(e: crate::Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` call with one output.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The full partial derivative of each input, also of an exact input.
    pub gradient: [T; N],
}

/// A lower limit of an input: the value must be above (`strict`) or at least this.
#[derive(Clone, Copy)]
pub(crate) struct Limit {
    pub at: f64,
    pub strict: bool,
}

/// What a function says about a point.
pub(crate) struct Probe<const N: usize> {
    /// The partial derivatives, in `f64`.
    pub grad: [f64; N],
    /// An input that is near a corner of the formula, within 2 standard deviations.
    pub corner: Option<&'static str>,
}

fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if r[i][i] != 1.0 {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            if r[i][j].is_nan() || r[i][j] != r[j][i] {
                return bad("is not symmetric");
            }
        }
    }
    // LDL^T with a tolerance: a pivot below -tol, or a zero pivot with a non-zero column, fails.
    let tol = 1e-12;
    let mut l = [[0.0_f64; N]; N];
    let mut d = [0.0_f64; N];
    for j in 0..N {
        let mut dj = r[j][j];
        for k in 0..j {
            dj -= l[j][k] * l[j][k] * d[k];
        }
        if dj < -tol {
            return bad("is not positive semidefinite");
        }
        d[j] = if dj < tol { 0.0 } else { dj };
        for i in (j + 1)..N {
            let mut s = r[i][j];
            for k in 0..j {
                s -= l[i][k] * l[j][k] * d[k];
            }
            if d[j] == 0.0 {
                if s.abs() > 1e-9 {
                    return bad("is not positive semidefinite");
                }
                l[i][j] = 0.0;
            } else {
                l[i][j] = s / d[j];
            }
        }
    }
    Ok(())
}

/// The inputs of one shared calculation.
pub(crate) struct Call<'a, T, const N: usize> {
    /// The result of the plain call; its bits are the value.
    pub plain: T,
    pub x: [T; N],
    pub sd: [T; N],
    pub corr: Option<&'a [[T; N]; N]>,
    pub names: [&'static str; N],
    pub limits: [Option<Limit>; N],
    /// True for a `_propagate` call: the gradient is promised also for an exact input.
    pub promise: bool,
}

/// The shared calculation of a call with one output.
pub(crate) fn propagate<T: Float, const N: usize>(
    c: &Call<'_, T, N>,
    probe: impl Fn(&[f64; N], &[f64; N], &[[f64; N]; N]) -> Probe<N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let mut u = [0.0_f64; N];
    let mut xv = [0.0_f64; N];
    for i in 0..N {
        let s = c.sd[i].to_f64();
        if s.is_nan() || !s.is_finite() || s < 0.0 {
            return Err(UncertainError::BadStdDev { input: c.names[i] });
        }
        u[i] = s;
        xv[i] = c.x[i].to_f64();
    }
    let mut r = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..N {
            r[i][j] = match c.corr {
                Some(m) => m[i][j].to_f64(),
                None => f64::from(u8::from(i == j)),
            };
        }
    }
    if c.corr.is_some() {
        check_correlation(&r)?;
    }
    let p = probe(&xv, &u, &r);
    let mut var = 0.0_f64;
    for i in 0..N {
        if !p.grad[i].is_finite() && (u[i] > 0.0 || c.promise) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: c.names[i],
            }));
        }
        if u[i] == 0.0 {
            continue;
        }
        for j in 0..N {
            if u[j] != 0.0 {
                var += p.grad[i] * p.grad[j] * u[i] * u[j] * r[i][j];
            }
        }
    }
    if var < 0.0 {
        var = 0.0;
    }
    let std = <f64 as Float>::sqrt(var);
    if !std.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    let mut warning = None;
    for i in 0..N {
        if let (Some(l), true) = (c.limits[i], u[i] > 0.0) {
            let lo = xv[i] - 2.0 * u[i];
            if lo < l.at || (l.strict && lo == l.at) {
                warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: c.names[i],
                });
                break;
            }
        }
    }
    if let (None, Some(name)) = (warning, p.corner) {
        warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: name,
        });
    }
    let mut gradient = [T::ZERO; N];
    for i in 0..N {
        gradient[i] = T::from_f64(p.grad[i]);
    }
    Ok(Propagated {
        output: Uncertain {
            value: c.plain,
            std_dev: T::from_f64(std),
            warning,
        },
        gradient,
    })
}

/// Standard deviation of `a - b` for inputs `i` and `j` with the correlation `rho`.
pub(crate) fn sd_diff(u: &[f64], i: usize, j: usize, rho: f64) -> f64 {
    let v = u[i] * u[i] + u[j] * u[j] - 2.0 * rho * u[i] * u[j];
    <f64 as Float>::sqrt(if v < 0.0 { 0.0 } else { v })
}
