//! Markov chains with row-major matrices and caller-owned output and scratch slices.
use crate::input::{at, at_mut, check_dim, check_len, check_non_negative, check_values, value};
use crate::{Error, Float};

fn dimension(n: usize) -> Result<usize, Error> {
    check_dim("n", n)?;
    n.checked_mul(n).ok_or(Error::InvalidInput {
        name: "n",
        reason: "matrix size overflows usize",
    })
}

/// Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
///
/// Returns true when every entry is nonnegative and every row sum differs from 1
/// by at most `tol`. Requires `n >= 1`, exactly `n*n` finite entries, and finite `tol >= 0`.
/// Source: Kemeny and Snell, Finite Markov Chains (1960), as cited in
/// `spec/is_row_stochastic.yaml` (read: none; locator: missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Check a transition matrix before using [`distribution_after`] or
/// [`stationary_distribution`]; those functions do not validate stochasticity.
/// `n >= 1` counts states; `p` contains exactly `n*n` finite, row-major probabilities.
/// `tol` is a finite, nonnegative absolute tolerance on each dimensionless row sum.
/// Negative entries or row sums outside tolerance return `false`, rather than an error.
/// Do not supply column-major transitions or treat `tol` as a relative tolerance.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid dimensions, entries or tolerance,
/// and [`Error::LengthMismatch`] for an incorrect matrix length.
///
/// # Examples
/// ```
/// use ricemath_finite_math::is_row_stochastic;
/// assert_eq!(is_row_stochastic(2, &[0.5_f64; 4], 1e-12), Ok(true));
/// ```
///
/// # How it fits
///
/// Call this before [`distribution_after`] or [`stationary_distribution`]. Those two do not check
/// the matrix themselves. For the method, see [stochastic
/// matrix](https://en.wikipedia.org/wiki/Stochastic_matrix).
///
/// # See also
///
/// [`distribution_after`] evolves a starting vector; [`stationary_distribution`]
/// solves for a stationary vector.
///
/// # References
///
/// a definition. Method: docs/methods/markov.md#is_row_stochastic.
pub fn is_row_stochastic<T: Float>(n: usize, p: &[T], tol: T) -> Result<bool, Error> {
    let size = dimension(n)?;
    check_len("p", p, size)?;
    check_values("p", p, size)?;
    check_non_negative("tol", tol)?;
    for row in p.chunks_exact(n) {
        let mut sum = T::ZERO;
        for &v in row {
            if v < T::ZERO {
                return Ok(false);
            }
            sum = sum + v;
        }
        if !sum.is_finite() || (sum - T::ONE).abs() > tol {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Tells you how likely each state is after a number of steps. For example, it tells you the
/// share of customers that use each shop next year.
///
/// Computes the row vector `out = start * p^steps` by repeated vector-matrix products.
/// Requires `n >= 1`, `p` of length `n*n`, and `start`, `out`, `work` of length `n`.
/// Inputs `p` and `start` must be finite; stochasticity is not required.
/// Zero steps copies `start`. Initial output and scratch values are ignored.
/// Source: Kemeny and Snell, Finite Markov Chains (1960), as cited in
/// `spec/distribution_after.yaml` (read: none; locator: missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this for the state probabilities after `steps` transitions from `start`;
/// use [`stationary_distribution`] for a stationary vector instead.
/// `n >= 1` counts states; finite row-major `p` has `n*n` entries and finite `start`
/// has `n`. Both `out` and scratch `work` must have exactly `n` entries.
/// `steps` is a nonnegative integer; zero copies `start`. Buffer contents are ignored.
/// Use [`is_row_stochastic`] to check probabilities: this function also accepts
/// nonstochastic matrices and unnormalized starting vectors.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid dimensions or nonfinite inputs,
/// [`Error::LengthMismatch`] for slice lengths, and [`Error::NoValue`] for nonfinite
/// results. Arithmetic errors may leave output and scratch partially written.
///
/// # Examples
/// ```
/// use ricemath_finite_math::distribution_after;
/// let mut out = [0.0_f64; 2];
/// distribution_after(2, &[0.5; 4], &[1.0, 0.0], 1, &mut out, &mut [0.0; 2]).unwrap();
/// assert_eq!(out, [0.5, 0.5]);
/// ```
///
/// # How it fits
///
/// [`stationary_distribution`] is the limit when `steps` grows without bound.
/// [`is_row_stochastic`] checks `p` first. For the method, see [Markov
/// chain](https://en.wikipedia.org/wiki/Markov_chain).
///
/// # See also
///
/// [`is_row_stochastic`] checks transition probabilities; [`stationary_distribution`]
/// finds a stationary vector; [`crate::power`] forms the full matrix power.
///
/// # References
///
/// Kemeny, J. G., Snell, J. L. (1960), Finite Markov Chains, missing (see-also; not read by the authors). Method: docs/methods/markov.md#distribution_after.
pub fn distribution_after<T: Float>(
    n: usize,
    p: &[T],
    start: &[T],
    steps: u32,
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let size = dimension(n)?;
    check_len("p", p, size)?;
    check_len("start", start, n)?;
    check_len("out", out, n)?;
    check_len("work", work, n)?;
    check_values("p", p, size)?;
    check_values("start", start, n)?;
    out.copy_from_slice(start);
    for _ in 0..steps {
        for (chunk, dst) in work.chunks_mut(crate::batch::BATCH_CHUNK).enumerate() {
            let mut acc = [T::ZERO; crate::batch::BATCH_CHUNK];
            let (acc, _) = acc.split_at_mut(dst.len());
            for (&s, row) in out.iter().zip(p.chunks_exact(n)) {
                let (_, tail) = row.split_at(chunk * crate::batch::BATCH_CHUNK);
                let (x, _) = tail.split_at(dst.len());
                crate::batch::kernel::axpy(acc, s, x);
            }
            for (dst, &sum) in dst.iter_mut().zip(acc.iter()) {
                *dst = value(sum)?;
            }
        }
        out.copy_from_slice(work);
    }
    Ok(())
}

/// Tells you the long-term share of time in each state, when the chain runs for a very long time.
///
/// Solves `(p^T - I) * pi = 0`, replacing the last equation with `sum(pi) = 1`.
/// Requires `n >= 1`, finite `p` of length `n*n`, `out` of length `n`, and
/// `work` of length `2*n*n + n`. Initial output and scratch values are ignored.
/// Regularity is not checked: a periodic irreducible chain also has a solution.
/// Source: Kemeny and Snell, Finite Markov Chains (1960), as cited in
/// `spec/stationary_distribution.yaml` (read: none; locator: missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
///
/// Use this for a normalized stationary row vector; use [`distribution_after`]
/// for a specified starting vector and number of transitions.
/// `n >= 1` counts states; finite row-major `p` has exactly `n*n` entries,
/// `out` has `n`, and scratch `work` has `2*n*n + n`; buffer contents are ignored.
/// Use [`is_row_stochastic`] to check transition probabilities separately.
/// Regularity is not checked: a periodic irreducible chain still has a solution,
/// while two closed classes can make the system singular.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid dimensions or nonfinite inputs,
/// [`Error::LengthMismatch`] for slice lengths, [`Error::Singular`] for a pivot
/// `|pivot| <= n * EPSILON * max |a_ij|` in the replaced system, and
/// [`Error::NoValue`] for nonfinite arithmetic. Errors may partially write buffers.
///
/// # Examples
/// ```
/// use ricemath_finite_math::stationary_distribution;
/// let mut out = [0.0_f64; 2];
/// stationary_distribution(2, &[0.0, 1.0, 1.0, 0.0], &mut out, &mut [0.0; 10]).unwrap();
/// assert_eq!(out, [0.5, 0.5]);
/// ```
///
/// # How it fits
///
/// [`distribution_after`] shows how a chain gets there from a chosen start. [`is_row_stochastic`]
/// checks the matrix. The solver is the same one as in [`solve`](crate::solve). For the method,
/// see [stationary distribution](https://en.wikipedia.org/wiki/Stationary_distribution).
///
/// # See also
///
/// [`distribution_after`] evolves a starting vector; [`is_row_stochastic`] checks
/// transition probabilities; [`crate::solve`] solves a general linear system.
///
/// # References
///
/// Kemeny, J. G., Snell, J. L. (1960), Finite Markov Chains, missing (see-also; not read by the authors). Method: docs/methods/markov.md#stationary_distribution.
pub fn stationary_distribution<T: Float>(
    n: usize,
    p: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let size = dimension(n)?;
    let work_size =
        size.checked_mul(2)
            .and_then(|v| v.checked_add(n))
            .ok_or(Error::InvalidInput {
                name: "n",
                reason: "scratch size overflows usize",
            })?;
    check_len("p", p, size)?;
    check_len("out", out, n)?;
    check_len("work", work, work_size)?;
    check_values("p", p, size)?;
    let (a, rest) = work.split_at_mut(size);
    let (rhs, scratch) = rest.split_at_mut(n);
    for i in 0..n {
        for j in 0..n {
            *at_mut(a, i * n + j)? = if i == n - 1 {
                T::ONE
            } else {
                value(at(p, j * n + i)? - if i == j { T::ONE } else { T::ZERO })?
            };
        }
    }
    rhs.fill(T::ZERO);
    *at_mut(rhs, n - 1)? = T::ONE;
    crate::linsys::solve(n, a, rhs, out, scratch)
}
