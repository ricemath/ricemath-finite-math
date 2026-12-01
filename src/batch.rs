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
        let Self::LengthMismatch {
            name,
            expected,
            found,
        } = self;
        write!(f, "slice {name} has length {found}, expected {expected}")
    }
}
impl core::error::Error for BatchError {}
/// Reports the active arithmetic kernel.
/// ```
/// use ricemath_finite_math::batch::batch_kernel;
/// #[cfg(all(feature = "std", target_arch = "x86_64"))]
/// let avx2 = std::env::var("RICEMATH_FINITE_MATH_BATCH_KERNEL").as_deref() != Ok("scalar")
///     && std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
/// #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
/// let avx2 = cfg!(all(target_arch = "x86_64", target_feature = "avx2"));
/// #[cfg(feature = "std")]
/// let neon = cfg!(all(target_arch = "aarch64", target_feature = "neon"))
///     && std::env::var("RICEMATH_FINITE_MATH_BATCH_KERNEL").as_deref() != Ok("scalar");
/// #[cfg(not(feature = "std"))]
/// let neon = cfg!(all(target_arch = "aarch64", target_feature = "neon"));
/// let expected = if neon { "aarch64 neon" } else if avx2 { "x86-64-v3 avx2" } else { "scalar" };
/// assert_eq!(batch_kernel(), expected);
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    crate::simd::kernel_name()
}
/// Computes simple interest per lane, bit for bit as [`crate::simple_interest`].
/// # Errors
/// Length errors leave output unchanged. Scalar errors are stored per lane. Empty batches succeed.
/// ```
/// use ricemath_finite_math::batch::simple_interest_batch;
/// let mut out = [Ok(0.0)];
/// assert_eq!(simple_interest_batch(&[100.0], &[0.05], &[2.0], &mut out), Ok(()));
/// assert_eq!(out, [Ok(10.0)]);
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
/// # Errors
/// Length errors leave output unchanged. Scalar errors are stored per lane. Empty batches succeed.
/// ```
/// use ricemath_finite_math::batch::straight_line_batch;
/// let mut out = [Ok(0.0)];
/// assert_eq!(straight_line_batch(&[120.0], &[20.0], &[5], &mut out), Ok(()));
/// assert_eq!(out, [Ok(20.0)]);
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
        let zero = [T::ZERO; BATCH_CHUNK];
        let (mut x, mut y, mut z, mut result) = (zero, zero, zero, zero);
        let lanes = a.iter().zip(b).zip(c).zip(dst.iter_mut());
        let scratch = x.iter_mut().zip(&mut y).zip(&mut z);
        for ((((&a, &b), &c), status), ((x, y), z)) in lanes.zip(scratch) {
            *status = check(a, b, c);
            if let Ok(d) = *status {
                *x = a;
                *y = b;
                *z = d;
            }
        }
        let (result, _) = result.split_at_mut(dst.len());
        let x = x.split_at(dst.len()).0;
        let y = y.split_at(dst.len()).0;
        let z = z.split_at(dst.len()).0;
        kernel(x, y, z, result);
        for (status, &v) in dst.iter_mut().zip(result.iter()) {
            if status.is_ok() {
                *status = value(v);
            }
        }
    }
    Ok(())
}
