#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Absorbing Markov chains in canonical form, with caller-owned row-major slices.
//! Scratch and output initial values are ignored; errors during computation may leave
//! them partially written. The caller supplies the transient blocks of the chain.

use crate::input::{check_dim, check_len, check_values, value};
use crate::{Error, Float};

fn size_error(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "matrix or workspace size overflows usize",
    }
}

fn dimensions(t: usize, factor: usize, extra: usize) -> Result<(usize, usize), Error> {
    check_dim("t", t)?;
    let n = t.checked_mul(t).ok_or(size_error("t"))?;
    let work = n
        .checked_mul(factor)
        .and_then(|v| v.checked_add(extra))
        .ok_or(size_error("t"))?;
    Ok((n, work))
}

fn identity_minus<T: Float>(t: usize, q: &[T], matrix: &mut [T]) -> Result<(), Error> {
    for i in 0..t {
        for j in 0..t {
            let identity = if i == j { T::ONE } else { T::ZERO };
            matrix[i * t + j] = value(identity - q[i * t + j])?;
        }
    }
    Ok(())
}

/// Computes the fundamental matrix `N = (I - Q)^-1`.
///
/// `t >= 1`; `q` and `out` have exactly `t*t` elements, and `work` has `2*t*t`.
/// All entries of `q` must be finite. The caller supplies the transient block `Q`.
/// Source: Kemeny and Snell, *Finite Markov Chains* (1960), as cited in
/// `spec/fundamental_matrix.yaml` (read: none; locator: missing).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid or overflowing dimensions or nonfinite
/// inputs, [`Error::LengthMismatch`] for lengths, [`Error::Singular`] under the I7
/// pivot threshold for `I - Q`, and [`Error::NoValue`] for nonfinite arithmetic.
///
/// # Examples
/// ```
/// use ricemath_finite_math::absorbing::fundamental_matrix;
/// let mut n = [0.0_f64];
/// fundamental_matrix(1, &[0.5], &mut n, &mut [0.0; 2]).unwrap();
/// assert_eq!(n, [2.0]);
/// ```
pub fn fundamental_matrix<T: Float>(
    t: usize,
    q: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let (n, workspace) = dimensions(t, 2, 0)?;
    check_len("q", q, n)?;
    check_len("out", out, n)?;
    check_len("work", work, workspace)?;
    check_values("q", q, n)?;
    let (matrix, scratch) = work.split_at_mut(n);
    identity_minus(t, q, matrix)?;
    crate::linsys::inverse(t, matrix, out, scratch)
}

/// Computes expected steps to absorption, `N * 1`, by solving `(I - Q) * x = 1`.
///
/// `t >= 1`; `q` has `t*t` elements, `out` has `t`, and `work` has `2*t*t + t`.
/// All entries of the supplied transient block `q` must be finite.
/// Source: Kemeny and Snell, *Finite Markov Chains* (1960), as cited in
/// `spec/expected_steps.yaml` (read: none; locator: missing).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid or overflowing dimensions or nonfinite
/// inputs, [`Error::LengthMismatch`] for lengths, [`Error::Singular`] under the I7
/// pivot threshold for `I - Q`, and [`Error::NoValue`] for nonfinite arithmetic.
///
/// # Examples
/// ```
/// use ricemath_finite_math::absorbing::expected_steps;
/// let mut steps = [0.0_f64];
/// expected_steps(1, &[0.5], &mut steps, &mut [0.0; 3]).unwrap();
/// assert_eq!(steps, [2.0]);
/// ```
pub fn expected_steps<T: Float>(
    t: usize,
    q: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let (n, workspace) = dimensions(t, 2, t)?;
    check_len("q", q, n)?;
    check_len("out", out, t)?;
    check_len("work", work, workspace)?;
    check_values("q", q, n)?;
    let (matrix, rest) = work.split_at_mut(n);
    let (scratch, ones) = rest.split_at_mut(n);
    identity_minus(t, q, matrix)?;
    ones.fill(T::ONE);
    crate::linsys::solve(t, matrix, ones, out, scratch)
}

/// Computes absorption probabilities `B = N * R`, where `N = (I - Q)^-1`.
///
/// `t, a >= 1`; `q` has `t*t` elements, `r` and `out` have `t*a`, and `work`
/// has `3*t*t`. Inputs `q, r` must be finite and are the transient-to-transient
/// and transient-to-absorbing blocks of the canonical form.
/// Source: Kemeny and Snell, *Finite Markov Chains* (1960), as cited in
/// `spec/absorption_probabilities.yaml` (read: none; locator: missing).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid or overflowing dimensions or nonfinite
/// inputs, [`Error::LengthMismatch`] for lengths, [`Error::Singular`] under the I7
/// pivot threshold for `I - Q`, and [`Error::NoValue`] for nonfinite arithmetic.
///
/// # Examples
/// ```
/// use ricemath_finite_math::absorbing::absorption_probabilities;
/// let mut b = [0.0_f64; 2];
/// absorption_probabilities(1, 2, &[0.5], &[0.25, 0.25], &mut b,
///     &mut [0.0; 3]).unwrap();
/// assert_eq!(b, [0.5, 0.5]);
/// ```
pub fn absorption_probabilities<T: Float>(
    t: usize,
    a: usize,
    q: &[T],
    r: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_dim("t", t)?;
    check_dim("a", a)?;
    let (n, workspace) = dimensions(t, 3, 0)?;
    let output = t.checked_mul(a).ok_or(size_error("a"))?;
    check_len("q", q, n)?;
    check_len("r", r, output)?;
    check_len("out", out, output)?;
    check_len("work", work, workspace)?;
    check_values("q", q, n)?;
    check_values("r", r, output)?;
    let (inverse, scratch) = work.split_at_mut(n);
    fundamental_matrix(t, q, inverse, scratch)?;
    for i in 0..t {
        for j in 0..a {
            let mut sum = T::ZERO;
            for k in 0..t {
                sum = sum + inverse[i * t + k] * r[k * a + j];
            }
            out[i * a + j] = value(sum)?;
        }
    }
    Ok(())
}
