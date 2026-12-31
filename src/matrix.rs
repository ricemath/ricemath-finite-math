//! Small matrices in row order, stored in caller slices without allocation.
//! Formulas and validation routes are specified in `spec/add.yaml`,
//! `spec/multiply.yaml`, and `spec/power.yaml`.

use crate::input::{at_mut, check_dim, check_len, check_values, value};
use crate::{Error, Float};

fn length(name: &'static str, rows: usize, cols: usize) -> Result<usize, Error> {
    rows.checked_mul(cols).ok_or(Error::InvalidInput {
        name,
        reason: "dimension product exceeds usize",
    })
}

/// Adds two tables of numbers, cell by cell.
///
/// Adds two `rows` by `cols` matrices: `out[i,j] = a[i,j] + b[i,j]`.
///
/// Dimensions must be positive, all slices must have exactly `rows * cols`
/// elements, and `a` and `b` must be finite. Checks occur in that order.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this for elementwise matrix addition; use [`multiply`] for a matrix product.
/// `rows, cols >= 1` count rows and columns. Finite `a` and `b`, and output `out`,
/// each have exactly `rows * cols` entries in row-major order.
/// The entries of `a` and `b` must use compatible units; `out` has those same units.
/// Do not confuse elementwise addition with multiplication or pass column-major data.
/// Initial output values are ignored.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid dimensions (including an
/// overflowing size) or values, [`Error::LengthMismatch`] for slice lengths,
/// and [`Error::NoValue`] for a non-finite sum. On arithmetic failure, `out`
/// may be partially written.
/// Source: standard textbook formula, `spec/add.yaml`; no textbook was read,
/// locator missing (`read: none`).
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::add;
/// let mut out = [0.0; 1];
/// add(1, 1, &[2.0], &[3.0], &mut out)?;
/// assert_eq!(out, [5.0]);
/// # Ok::<(), ricemath_finite_math::Error>(())
/// ```
///
/// # How it fits
///
/// [`multiply`] is the matrix product, which is a different operation. [`power`] repeats the
/// product. For the method, see [Matrix addition](https://en.wikipedia.org/wiki/Matrix_addition).
///
/// # See also
///
/// [`multiply`] computes a matrix product; [`power`] raises a square matrix
/// to an integer power.
///
/// # References
///
/// Method: `docs/methods/matrix.md#add`.
pub fn add<T: Float>(
    rows: usize,
    cols: usize,
    a: &[T],
    b: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    check_dim("rows", rows)?;
    check_dim("cols", cols)?;
    let len = length("rows", rows, cols)?;
    check_len("a", a, len)?;
    check_len("b", b, len)?;
    check_len("out", out, len)?;
    check_values("a", a, len)?;
    check_values("b", b, len)?;
    for ((dst, &x), &y) in out.iter_mut().zip(a).zip(b) {
        *dst = value(x + y)?;
    }
    Ok(())
}

/// Combines two tables of numbers into one, for example to apply a set of prices to a set of
/// quantities.
///
/// Multiplies an `m` by `k` matrix by a `k` by `p` matrix.
/// Each entry is `out[i,j] = sum(a[i,h] * b[h,j], h = 0..k)`.
///
/// Dimensions must be positive, `a`, `b`, and `out` must have exactly
/// `m*k`, `k*p`, and `m*p` elements respectively, and inputs must be finite.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this for a matrix product; use [`power`] for an integer power of one
/// square matrix, or [`add`] for elementwise addition.
/// `m, k, p >= 1` count dimensions: finite `a` is `m` by `k`, finite `b` is
/// `k` by `p`, and `out` is `m` by `p`, all stored in row-major order.
/// Slice lengths must be exactly `m*k`, `k*p`, and `m*p`, respectively.
/// Output units are products of input units; initial output values are ignored.
/// The inner dimensions must agree; this is not elementwise multiplication.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid dimensions (including size
/// overflow) or values, [`Error::LengthMismatch`] for lengths checked in
/// signature order, or [`Error::NoValue`] for a non-finite sum.
/// Arithmetic failure may partially write `out`.
/// Source: standard textbook formula, `spec/multiply.yaml`; no textbook was
/// read, locator missing (`read: none`).
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::multiply;
/// let mut out = [0.0; 1];
/// multiply(1, 2, 1, &[2.0, 3.0], &[4.0, 5.0], &mut out)?;
/// assert_eq!(out, [23.0]);
/// # Ok::<(), ricemath_finite_math::Error>(())
/// ```
///
/// # How it fits
///
/// [`add`] adds two matrices of the same size. [`power`] multiplies a square matrix by itself.
/// [`distribution_after`](crate::distribution_after) uses this product for Markov chains. For the
/// method, see [Matrix multiplication](https://en.wikipedia.org/wiki/Matrix_multiplication).
///
/// # See also
///
/// [`add`] adds entries; [`power`] repeats a square matrix product;
/// [`crate::distribution_after`] multiplies a starting row vector by transitions.
///
/// # References
///
/// Method: `docs/methods/matrix.md#multiply`.
pub fn multiply<T: Float>(
    m: usize,
    k: usize,
    p: usize,
    a: &[T],
    b: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    check_dim("m", m)?;
    check_dim("k", k)?;
    check_dim("p", p)?;
    let (al, bl, ol) = (length("m", m, k)?, length("k", k, p)?, length("m", m, p)?);
    check_len("a", a, al)?;
    check_len("b", b, bl)?;
    check_len("out", out, ol)?;
    check_values("a", a, al)?;
    check_values("b", b, bl)?;
    product(m, k, p, a, b, out)
}

// Inputs and lengths have already been checked by the public entry point.
fn product<T: Float>(
    m: usize,
    k: usize,
    p: usize,
    a: &[T],
    b: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    for (row, dst) in a.chunks_exact(k).take(m).zip(out.chunks_exact_mut(p)) {
        for (chunk, dst) in dst.chunks_mut(crate::batch::BATCH_CHUNK).enumerate() {
            let mut acc = [T::ZERO; crate::batch::BATCH_CHUNK];
            let (acc, _) = acc.split_at_mut(dst.len());
            for (&s, brow) in row.iter().zip(b.chunks_exact(p)) {
                let (_, tail) = brow.split_at(chunk * crate::batch::BATCH_CHUNK);
                let (x, _) = tail.split_at(dst.len());
                crate::batch::kernel::axpy(acc, s, x);
            }
            for (dst, &sum) in dst.iter_mut().zip(acc.iter()) {
                *dst = value(sum)?;
            }
        }
    }
    Ok(())
}

/// Applies a table of numbers to itself several times. Use it to look many steps ahead.
///
/// Computes `out = a^e` by repeated squaring; `a^0` is the identity.
/// Uses the two halves of `work` as the current base and product buffer.
///
/// `n` must be positive. `a` and `out` must each have exactly `n*n`
/// elements, and `work` must have exactly `2*n*n`. Only `a` must contain
/// finite values; output and workspace contents are overwritten.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this for a nonnegative integer power of a square matrix; use [`multiply`]
/// for a product of different matrices or [`crate::distribution_after`] to apply
/// transitions to a starting row vector without forming the full power.
/// `n >= 1` counts rows and columns; finite row-major `a` and output `out` each
/// have exactly `n*n` entries; scratch `work` has exactly `2*n*n` entries.
/// The exponent `e` is dimensionless. Zero gives the identity but still checks `a`.
/// Initial buffers are ignored. Negative powers are not accepted.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid dimensions (including size
/// overflow) or values, [`Error::LengthMismatch`] for lengths checked in
/// signature order, and [`Error::NoValue`] for non-finite computed sums.
/// Inputs are checked even for exponent zero. Arithmetic failure may leave
/// `out` and `work` partially written.
/// Source: standard textbook formula, `spec/power.yaml`; no textbook was
/// read, locator missing (`read: none`).
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::power;
/// let mut out = [0.0; 4];
/// let mut work = [0.0; 8];
/// power(2, &[2.0, 0.0, 0.0, 3.0], 0, &mut out, &mut work)?;
/// assert_eq!(out, [1.0, 0.0, 0.0, 1.0]);
/// # Ok::<(), ricemath_finite_math::Error>(())
/// ```
///
/// # How it fits
///
/// [`multiply`] is the single product. [`distribution_after`](crate::distribution_after) looks
/// ahead in a Markov chain without forming the full matrix power. For the method, see
/// [exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring).
///
/// # See also
///
/// [`multiply`] computes a general matrix product; [`crate::inverse`] computes
/// an inverse; [`crate::distribution_after`] evolves a row vector.
///
/// # References
///
/// Method: `docs/methods/matrix.md#power`.
pub fn power<T: Float>(
    n: usize,
    a: &[T],
    e: u32,
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_dim("n", n)?;
    let len = length("n", n, n)?;
    let work_len = length("n", 2, len)?;
    check_len("a", a, len)?;
    check_len("out", out, len)?;
    check_len("work", work, work_len)?;
    check_values("a", a, len)?;
    out.fill(T::ZERO);
    for i in 0..n {
        *at_mut(out, i * n + i)? = T::ONE;
    }
    let (base, buffer) = work.split_at_mut(len);
    base.copy_from_slice(a);
    let mut exponent = e;
    while exponent != 0 {
        if exponent & 1 != 0 {
            product(n, n, n, out, base, buffer)?;
            out.copy_from_slice(buffer);
        }
        exponent >>= 1;
        if exponent != 0 {
            product(n, n, n, base, base, buffer)?;
            base.copy_from_slice(buffer);
        }
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/matrix.rs"]
mod forms;
pub use forms::*;
