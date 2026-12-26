//! Numbers with an uncertainty: the types of the `_u` and `_propagate` calls.
//!
//! A plain call does not change. A `_u` call takes one [`Measured`] number (value and standard
//! deviation) for each real input, in the order of the plain call, and returns an [`Uncertain`]
//! number. The value has the same bits as the plain result. The standard deviation is
//! `sqrt(sum g[i] g[j] u[i] u[j] r[i][j])`, with `g` the exact partial derivatives, `u` the
//! standard deviations and `r` the correlation matrix (the identity when none is given).
//! A `_propagate` call takes arrays and also returns the gradient.
//!
//! The types `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are the shared
//! types of `ricemath-core`, the same in each ricemath library.
//!
//! `f32` calls calculate the derivatives in `f64` and round once at the end.

use core::fmt;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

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

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        match e {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(u) => Self::Unavailable(u),
            _ => Self::BadStdDev { input: "" },
        }
    }
}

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
