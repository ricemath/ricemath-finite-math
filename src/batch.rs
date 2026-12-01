//! Allocation-free batch arithmetic with scalar validation for every lane.
use crate::input::{check_count, check_finite, check_non_negative, check_positive, value};
use crate::{Error, Float};
use core::fmt;
pub(crate) mod kernel;

/// Maximum number of lanes in a stack-resident kernel chunk.
pub const BATCH_CHUNK: usize = 64;

/// A batch shape error; lane errors are written to the output instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input length differs from the output length.
    LengthMismatch {
        /// First mismatched input in signature order.
        name: &'static str,
        /// Output length.
        expected: usize,
        /// Input length.
        found: usize,
    },
}
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                name,
                expected,
                found,
            } => write!(f, "slice {name} has length {found}, expected {expected}"),
        }
    }
}
impl core::error::Error for BatchError {}

/// Reports the active arithmetic kernel.
/// ```
/// assert_eq!(ricemath_finite_math::batch::batch_kernel(), "scalar");
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Computes simple interest per lane, bit for bit as [`crate::simple_interest`].
/// Empty batches succeed. Lengths are checked before any output is written.
/// # Errors
/// Returns [`BatchError`] for the first mismatched input length. Invalid inputs
/// and nonfinite results are stored as scalar [`Error`] values in their lanes.
/// ```
/// use ricemath_finite_math::batch::simple_interest_batch;
/// let mut out = [Ok(0.0)];
/// simple_interest_batch(&[100.0], &[0.05], &[2.0], &mut out)?;
/// assert_eq!(out, [Ok(10.0)]);
/// # Ok::<(), ricemath_finite_math::batch::BatchError>(())
/// ```
pub fn simple_interest_batch<T: Float>(
    principal: &[T],
    rate: &[T],
    time: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(
        (principal, rate, time),
        ("principal", "rate", "time"),
        out,
        |a, b, c| {
            check_finite("principal", a)?;
            check_finite("rate", b)?;
            check_non_negative("time", c)?;
            Ok(c)
        },
        kernel::mul3,
    )
}

/// Computes depreciation per lane, bit for bit as [`crate::straight_line`].
/// Empty batches succeed. Lengths are checked before any output is written.
/// # Errors
/// Returns [`BatchError`] for the first mismatched input length. Invalid asset
/// inputs and nonfinite results are stored as scalar [`Error`] values per lane.
/// ```
/// use ricemath_finite_math::batch::straight_line_batch;
/// let mut out = [Ok(0.0)];
/// straight_line_batch(&[120.0], &[20.0], &[5], &mut out)?;
/// assert_eq!(out, [Ok(20.0)]);
/// # Ok::<(), ricemath_finite_math::batch::BatchError>(())
/// ```
pub fn straight_line_batch<T: Float>(
    cost: &[T],
    salvage: &[T],
    life: &[u32],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(
        (cost, salvage, life),
        ("cost", "salvage", "life"),
        out,
        |a, b, c| {
            check_positive("cost", a)?;
            check_non_negative("salvage", b)?;
            if b > a {
                return Err(Error::InvalidInput {
                    name: "salvage",
                    reason: "must not exceed cost",
                });
            }
            check_count("life", c, 1, u32::MAX)?;
            Ok(T::from_u32(c))
        },
        kernel::sub_div,
    )
}

type Kernel<T> = fn(&[T], &[T], &[T], &mut [T]);
fn run<T: Float, U: Copy>(
    inputs: (&[T], &[T], &[U]),
    names: (&'static str, &'static str, &'static str),
    out: &mut [Result<T, Error>],
    check: impl Fn(T, T, U) -> Result<T, Error>,
    kernel: Kernel<T>,
) -> Result<(), BatchError> {
    let (a, b, c) = inputs;
    for (name, found) in [(names.0, a.len()), (names.1, b.len()), (names.2, c.len())] {
        if found != out.len() {
            return Err(BatchError::LengthMismatch {
                name,
                expected: out.len(),
                found,
            });
        }
    }
    for (((a, b), c), dst) in a
        .chunks(BATCH_CHUNK)
        .zip(b.chunks(BATCH_CHUNK))
        .zip(c.chunks(BATCH_CHUNK))
        .zip(out.chunks_mut(BATCH_CHUNK))
    {
        let (mut x, mut y, mut z, mut result) = (
            [T::ZERO; BATCH_CHUNK],
            [T::ZERO; BATCH_CHUNK],
            [T::ZERO; BATCH_CHUNK],
            [T::ZERO; BATCH_CHUNK],
        );
        for ((((((&a, &b), &c), status), x), y), z) in a
            .iter()
            .zip(b)
            .zip(c)
            .zip(dst.iter_mut())
            .zip(x.iter_mut())
            .zip(y.iter_mut())
            .zip(z.iter_mut())
        {
            *status = check(a, b, c);
            if let Ok(d) = *status {
                *x = a;
                *y = b;
                *z = d;
            }
        }
        let (result, _) = result.split_at_mut(dst.len());
        kernel(&x, &y, &z, result);
        for (status, &v) in dst.iter_mut().zip(result.iter()) {
            if status.is_ok() {
                *status = value(v);
            }
        }
    }
    Ok(())
}
