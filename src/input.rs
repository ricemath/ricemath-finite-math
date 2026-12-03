//! The error type of every function, the `When` input, and the shared input and result checks.
//!
//! Design points M2 to M4 and the input rules I1 to I7 (`PLAN.md`). The checks are
//! crate-internal: a function row calls the checks of its inputs first and [`value`] last.
//! Some checks are used only by the rows of `PLAN.md`; until those rows exist they are unused
//! in the library, so this module allows dead code (the report row removes that line).

use core::fmt;

use crate::float::Float;

/// When a payment is made in its period (the `when` argument of numpy-financial).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum When {
    /// At the end of each period (an ordinary annuity; numpy-financial `'end'`, 0).
    #[default]
    End,
    /// At the start of each period (an annuity due; numpy-financial `'begin'`, 1).
    Begin,
}

impl When {
    /// 0 for [`When::End`], 1 for [`When::Begin`].
    ///
    /// # Usage
    /// Convert payment timing to a numeric factor of the chosen float type.
    /// This takes no amount or rate and always returns either zero or one.
    ///
    /// # Examples
    /// ```
    /// use ricemath_finite_math::When;
    /// assert_eq!(When::End.factor::<f64>(), 0.0);
    /// assert_eq!(When::Begin.factor::<f32>(), 1.0);
    /// ```
    ///
    /// # See also
    /// [`crate::fv`], [`crate::pv`] and [`crate::pmt`] accept payment timing.
    #[inline]
    #[must_use]
    pub fn factor<T: Float>(self) -> T {
        match self {
            Self::End => T::ZERO,
            Self::Begin => T::ONE,
        }
    }
}

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example
    /// `rate <= -1` or `nper < 0`). Rules I1 to I5 of `PLAN.md`.
    InvalidInput {
        /// The name of the input (`"rate"`, `"nper"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// A slice does not have the length that the stated dimensions need (rule I6).
    LengthMismatch {
        /// The name of the slice (`"a"`, `"out"`, `"work"`, ...).
        name: &'static str,
        /// The length that the dimensions need.
        expected: usize,
        /// The length of the slice.
        found: usize,
    },
    /// The matrix is singular: elimination with partial pivoting found a pivot with
    /// `|pivot| <= n * EPSILON * max |a_ij|` (rule I7).
    Singular,
    /// The inputs are valid, but the formula has no finite value there (an overflow, a
    /// division by 0, a logarithm of a value that is not positive).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// The equation has no root that the function can return (rate, internal rate of
    /// return: no sign change of the equation, or all cash flows of one sign).
    NoSolution {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::LengthMismatch {
                name,
                expected,
                found,
            } => write!(
                f,
                "slice {name} has length {found}, the dimensions need {expected}"
            ),
            Self::Singular => write!(f, "the matrix is singular"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoSolution { reason } => write!(f, "no solution: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Rule I1: `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Rule I2: a rate is finite and greater than -1.
pub(crate) fn check_rate<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > -T::ONE {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than -1"))
    }
}

/// Rule I3: `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Rule I3: `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Rule I4: an integer input is in `lo..=hi`.
pub(crate) fn check_count(name: &'static str, v: u32, lo: u32, hi: u32) -> Result<(), Error> {
    if (lo..=hi).contains(&v) {
        Ok(())
    } else {
        Err(invalid(name, "is outside its range"))
    }
}

/// Rule I4: a dimension is at least 1.
pub(crate) fn check_dim(name: &'static str, n: usize) -> Result<(), Error> {
    if n >= 1 {
        Ok(())
    } else {
        Err(invalid(name, "must be at least 1"))
    }
}

/// Rule I6: a slice has the length `expected`.
pub(crate) fn check_len<T>(name: &'static str, s: &[T], expected: usize) -> Result<(), Error> {
    if s.len() == expected {
        Ok(())
    } else {
        Err(Error::LengthMismatch {
            name,
            expected,
            found: s.len(),
        })
    }
}

/// Rules I5 and I1: every value of a slice is finite (and the slice has at least `least` values).
pub(crate) fn check_values<T: Float>(
    name: &'static str,
    s: &[T],
    least: usize,
) -> Result<(), Error> {
    if s.len() < least {
        return Err(invalid(name, "has too few values"));
    }
    if s.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "must hold only finite values"))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`].
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the formula gives no finite value for these inputs",
        })
    }
}

/// Reads `s[i]`, or gives [`Error::InvalidInput`] when `i` is out of range.
pub(crate) fn at<T: Copy>(s: &[T], i: usize) -> Result<T, Error> {
    s.get(i).copied().ok_or(invalid("index", "index is out of range"))
}

/// Gives `&mut s[i]`, or [`Error::InvalidInput`] when `i` is out of range.
pub(crate) fn at_mut<T>(s: &mut [T], i: usize) -> Result<&mut T, Error> {
    s.get_mut(i).ok_or(invalid("index", "index is out of range"))
}

/// Converts a count or an index to a float; a slice length is below 2^53, so it is exact.
#[expect(
    clippy::cast_precision_loss,
    reason = "a slice length or an index is below 2^53, so the conversion is exact"
)]
pub(crate) fn count_to_f64(n: usize) -> f64 {
    n as f64
}

#[cfg(test)]
mod tests {
    use super::{Error, When, check_count, check_len, check_rate, check_values, value};

    #[test]
    fn checks() {
        assert_eq!(check_rate("rate", 0.0_f64), Ok(()));
        assert!(matches!(
            check_rate("rate", -1.0_f64),
            Err(Error::InvalidInput { name: "rate", .. })
        ));
        assert!(check_rate("rate", f32::NAN).is_err());
        assert_eq!(check_count("k", 3, 1, 3), Ok(()));
        assert!(check_count("k", 0, 1, 3).is_err());
        assert!(matches!(
            check_len("a", &[1.0_f64], 2),
            Err(Error::LengthMismatch {
                name: "a",
                expected: 2,
                found: 1
            })
        ));
        assert!(check_values("v", &[1.0_f64, f64::INFINITY], 1).is_err());
        assert!(check_values::<f64>("v", &[], 1).is_err());
        assert_eq!(value(-0.5_f64), Ok(-0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert_eq!(When::default(), When::End);
        assert_eq!(When::Begin.factor::<f32>(), 1.0);
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std;
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "rate",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input rate: x");
        assert_eq!(Error::Singular.to_string(), "the matrix is singular");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
