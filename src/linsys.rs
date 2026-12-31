//! Determinant, linear solve and inverse by elimination with partial pivoting.
//! Caller-owned slices hold row-major matrices; no allocation is performed.

use crate::float::count_to_f64;
use crate::input::{at, at_mut, check_dim, check_len, check_values, value};
use crate::{Error, Float};

fn dimension(n: usize) -> Result<usize, Error> {
    check_dim("n", n)?;
    n.checked_mul(n).ok_or(Error::InvalidInput {
        name: "n",
        reason: "matrix size overflows usize",
    })
}

fn pivot_row<T: Float>(n: usize, a: &[T], k: usize) -> Result<usize, Error> {
    let mut pivot = k;
    for i in k + 1..n {
        if at(a, i * n + k)?.abs() > at(a, pivot * n + k)?.abs() {
            pivot = i;
        }
    }
    Ok(pivot)
}

// Subtract multiples of row `k` from the rows below it, on the matrix and every right-hand side.
fn clear_below<T: Float>(
    n: usize,
    a: &mut [T],
    rhs: &mut [T],
    cols: usize,
    k: usize,
    p: T,
) -> Result<(), Error> {
    for i in k + 1..n {
        let factor = at(a, i * n + k)? / p;
        *at_mut(a, i * n + k)? = T::ZERO;
        for j in k + 1..n {
            let next = value(at(a, i * n + j)? - factor * at(a, k * n + j)?)?;
            *at_mut(a, i * n + j)? = next;
        }
        for j in 0..cols {
            let next = value(at(rhs, i * cols + j)? - factor * at(rhs, k * cols + j)?)?;
            *at_mut(rhs, i * cols + j)? = next;
        }
    }
    Ok(())
}

// Apply each row operation to all right-hand sides as well as the matrix.
fn eliminate<T: Float>(
    n: usize,
    a: &mut [T],
    rhs: &mut [T],
    cols: usize,
    singular_check: bool,
) -> Result<T, Error> {
    let max = a
        .iter()
        .fold(T::ZERO, |m, v| if v.abs() > m { v.abs() } else { m });
    let threshold = (T::from_f64(count_to_f64(n)) * T::EPSILON) * max;
    let mut det = T::ONE;
    for k in 0..n {
        let pivot = pivot_row(n, a, k)?;
        let p = at(a, pivot * n + k)?;
        if singular_check && p.abs() <= threshold {
            return Err(Error::Singular);
        }
        if p == T::ZERO {
            return Ok(T::ZERO);
        }
        if pivot != k {
            for j in 0..n {
                a.swap(k * n + j, pivot * n + j);
            }
            for j in 0..cols {
                rhs.swap(k * cols + j, pivot * cols + j);
            }
            det = -det;
        }
        // Solve and inverse do not need the determinant, which might overflow.
        if !singular_check {
            det = det * p;
        }
        clear_below(n, a, rhs, cols, k, p)?;
    }
    Ok(det)
}

fn back_substitute<T: Float>(n: usize, a: &[T], rhs: &mut [T], cols: usize) -> Result<(), Error> {
    for i in (0..n).rev() {
        for j in 0..cols {
            let mut v = at(rhs, i * cols + j)?;
            for k in i + 1..n {
                v = v - at(a, i * n + k)? * at(rhs, k * cols + j)?;
            }
            let next = value(v / at(a, i * n + i)?)?;
            *at_mut(rhs, i * cols + j)? = next;
        }
    }
    Ok(())
}

/// Tells you one number that sums up a square table. A value of 0 means that the table cannot be
/// reversed.
///
/// Computes `det(a)` as the signed product of partial-pivot elimination pivots.
///
/// `n >= 1`; `a` and `work` must have exactly `n*n` elements, and `a` must be finite.
/// An exact zero pivot returns zero; the I7 singularity threshold is not applied.
/// Source: standard textbook formula, `spec/determinant.yaml` (read: none; locator: missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use for the signed determinant of a square matrix; use [`solve`] for a system
/// of equations rather than a determinant-based formula. `n >= 1` is the matrix order;
/// finite `a` and scratch `work` each have exactly `n * n` elements in row-major order.
/// Scratch initial values are ignored and overwritten. An exact zero pivot gives zero;
/// this function does not apply the near-singular pivot threshold used by [`solve`].
/// Do not use a small determinant alone as a test of numerical solvability.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for dimensions or nonfinite inputs,
/// [`Error::LengthMismatch`] for lengths, and [`Error::NoValue`] for nonfinite arithmetic.
/// An overflowing `n*n` returns [`Error::InvalidInput`] with name `n` before slice checks.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::determinant;
/// assert_eq!(determinant(2, &[0.0_f64, 1.0, 1.0, 0.0], &mut [0.0; 4]), Ok(-1.0));
/// ```
///
/// # How it fits
///
/// [`solve`] and [`inverse`] fail when the matrix is singular. Do not use a small determinant as
/// the only test for that: the pivot test inside them is the better check. For the method, see
/// [determinant](https://en.wikipedia.org/wiki/Determinant).
///
/// # See also
///
/// [`solve`] solves a linear system; [`inverse`] computes the inverse matrix.
///
/// # References
///
/// Method: `docs/methods/linsys.md#determinant`.
/// Not complete: textbook method (elimination with partial pivoting); no textbook was read and the section has no full derivation yet.
pub fn determinant<T: Float>(n: usize, a: &[T], work: &mut [T]) -> Result<T, Error> {
    let size = dimension(n)?;
    check_len("a", a, size)?;
    check_len("work", work, size)?;
    check_values("a", a, size)?;
    work.copy_from_slice(a);
    value(eliminate(n, work, &mut [], 0, false)?)
}

/// Finds the unknown amounts that satisfy several linked equations at once. For example, it finds
/// the prices when you know the totals of several baskets.
///
/// Solves `a*x = b` by partial-pivot elimination and back substitution.
///
/// `n >= 1`; `a, work` have length `n*n`, and `b, x` length `n`.
/// Inputs `a, b` must be finite. Scratch and output initial values are ignored.
/// Source: standard textbook formula, `spec/solve.yaml` (read: none; locator: missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use to solve `a * x = b` directly; use [`inverse`] when the inverse matrix itself
/// is needed. `n >= 1` is the matrix order; finite `a` and scratch `work` each have
/// exactly `n * n` elements, while finite `b` and output `x` each have exactly `n`.
/// Matrices use row-major order; `x` has the solution's units implied by `a` and `b`.
/// Initial `x` and `work` values are ignored and overwritten. Do not pass column-major
/// data; a near-singular system can be rejected even if its determinant is nonzero.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for dimensions or nonfinite inputs,
/// [`Error::LengthMismatch`] for lengths, [`Error::Singular`] for a pivot
/// `|p| <= n * EPSILON * max |a_ij|`, and [`Error::NoValue`] for nonfinite arithmetic.
/// An overflowing `n*n` returns [`Error::InvalidInput`] with name `n` before slice checks.
/// Output and scratch may be partially written on an arithmetic or singularity error.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::solve;
/// let mut x = [0.0_f64; 2];
/// solve(2, &[0.0, 1.0, 1.0, 0.0], &[2.0, 3.0], &mut x, &mut [0.0; 4]).unwrap();
/// assert_eq!(x, [3.0, 2.0]);
/// ```
///
/// # How it fits
///
/// [`inverse`] gives the whole inverse matrix, which costs more. [`determinant`] tells you if the
/// matrix is singular. [`stationary_distribution`](crate::stationary_distribution) uses this
/// solver. For the method, see [system of linear
/// equations](https://en.wikipedia.org/wiki/System_of_linear_equations).
///
/// # See also
///
/// [`inverse`] computes the full inverse; [`determinant`] returns the signed determinant.
///
/// # References
///
/// Method: `docs/methods/linsys.md#solve`.
/// Not complete: textbook method (elimination with partial pivoting); no textbook was read and the section has no full derivation yet.
pub fn solve<T: Float>(
    n: usize,
    a: &[T],
    b: &[T],
    x: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let size = dimension(n)?;
    check_len("a", a, size)?;
    check_len("work", work, size)?;
    check_len("b", b, n)?;
    check_len("x", x, n)?;
    check_values("a", a, size)?;
    check_values("b", b, n)?;
    work.copy_from_slice(a);
    x.copy_from_slice(b);
    eliminate(n, work, x, 1, true)?;
    back_substitute(n, work, x, 1)
}

/// Finds the table that undoes another table.
///
/// Computes `out = a^-1` by solving `a*out = I` with partial pivoting.
///
/// `n >= 1`; all slices have length `n*n`, and `a` must be finite.
/// Scratch and output initial values are ignored.
/// Source: standard textbook formula, `spec/inverse.yaml` (read: none; locator: missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use when the inverse matrix itself is needed; use [`solve`] to solve `a * x = b`
/// directly. `n >= 1` is the matrix order; finite `a`, output `out`, and scratch `work`
/// each have exactly `n * n` elements in row-major order. Output and scratch initial
/// values are ignored and overwritten; their entries need not be finite on entry.
/// Do not pass column-major data; near-singular matrices can be rejected even when
/// their determinant is nonzero.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for dimensions or nonfinite inputs,
/// [`Error::LengthMismatch`] for lengths, [`Error::Singular`] for a pivot
/// `|p| <= n * EPSILON * max |a_ij|`, and [`Error::NoValue`] for nonfinite arithmetic.
/// Output and scratch may be partially written on an arithmetic or singularity error.
///
/// # Examples
///
/// ```
/// use ricemath_finite_math::inverse;
/// let mut out = [0.0_f64; 4];
/// inverse(2, &[0.0, 1.0, 1.0, 0.0], &mut out, &mut [0.0; 4]).unwrap();
/// assert_eq!(out, [0.0, 1.0, 1.0, 0.0]);
/// ```
///
/// # How it fits
///
/// [`solve`] answers one right-hand side directly. [`determinant`] checks for a singular matrix.
/// [`fundamental_matrix`](crate::fundamental_matrix) is an inverse of `I - Q`. For the method,
/// see [inverse matrix](https://en.wikipedia.org/wiki/Invertible_matrix).
///
/// # See also
///
/// [`solve`] solves a system without forming an inverse; [`determinant`] returns a scalar determinant.
///
/// # References
///
/// Method: `docs/methods/linsys.md#inverse`.
/// Not complete: textbook method (elimination with partial pivoting); no textbook was read and the section has no full derivation yet.
pub fn inverse<T: Float>(n: usize, a: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error> {
    let size = dimension(n)?;
    check_len("a", a, size)?;
    check_len("out", out, size)?;
    check_len("work", work, size)?;
    check_values("a", a, size)?;
    work.copy_from_slice(a);
    out.fill(T::ZERO);
    for i in 0..n {
        *at_mut(out, i * n + i)? = T::ONE;
    }
    eliminate(n, work, out, n, true)?;
    back_substitute(n, work, out, n)
}

#[rustfmt::skip]
#[path = "generated/linsys.rs"]
mod forms;
pub use forms::*;
