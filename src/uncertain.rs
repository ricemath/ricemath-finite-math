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
    /// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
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
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measured-new`.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_nan() || !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }

    /// Makes an exact number: the standard deviation is 0.
    ///
    /// # Usage
    /// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
    ///
    /// # Examples
    /// ```
    /// use ricemath_finite_math::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// The plain call of the same name, and the [`crate::uncertain`] types.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measured-exact`.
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
    /// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
    ///
    /// # Examples
    /// ```
    /// use ricemath_finite_math::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// The plain call of the same name, and the [`crate::uncertain`] types.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measured-value`.
    pub fn value(&self) -> T {
        self.value
    }
    /// The standard deviation.
    ///
    /// # Usage
    /// Pass measured numbers, in the order of the plain call; an exact number has `std_dev` 0.
    ///
    /// # Examples
    /// ```
    /// use ricemath_finite_math::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// The plain call of the same name, and the [`crate::uncertain`] types.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measured-std_dev`.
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
            Self::BadStdDev { input: "" } => {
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
