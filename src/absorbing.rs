//! Absorbing Markov chains in canonical form, with caller-owned row-major slices.
//! Scratch and output initial values are ignored; errors during computation may leave
//! them partially written. The caller supplies the transient blocks of the chain.
//!
//! # Numerical accuracy
//! All three functions use partial pivoting on `I - Q`. Near singularity, small
//! changes in the entries of `Q` can cause large changes in the result, so an
//! absolute error or a fixed number of ULPs alone does not describe accuracy.
//! The specifications use componentwise condition scales for oracle comparisons.
//! The corresponding residual checks are `(I - Q) * N = I`,
//! `(I - Q) * steps = 1`, and `(I - Q) * B = R`, respectively.
//! For valid absorbing chains, expected steps are at least one and each row of
//! absorption probabilities sums to one, up to floating-point error.

use crate::input::{at, at_mut, check_dim, check_len, check_values, value};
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
            *at_mut(matrix, i * t + j)? = value(identity - at(q, i * t + j)?)?;
        }
    }
    Ok(())
}

/// Tells you how often the chain visits each transient state before it stops.
///
/// Computes the fundamental matrix `N = (I - Q)^-1`.
///
/// `t >= 1`; `q` and `out` have exactly `t*t` elements, and `work` has `2*t*t`.
/// All entries of `q` must be finite. The caller supplies the transient block `Q`.
/// Source: Kemeny and Snell, *Finite Markov Chains* (1960), as cited in
/// `spec/fundamental_matrix.yaml` (read: none; locator: missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this for expected visits to each transient state; use [`expected_steps`]
/// if you only need the time to absorption. `t >= 1` is the transient-state count.
/// `q` and `out` are row-major `t*t` matrices; `work` has exactly `2*t*t` entries.
/// Supply finite transition probabilities in `Q`, not the full transition matrix.
/// The caller must supply a valid transient block; stochasticity is not checked.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for zero dimensions, size overflow, or nonfinite
/// inputs; [`Error::LengthMismatch`] for any slice length differing from Usage;
/// [`Error::Singular`] for a pivot `|p| <= t * EPSILON * max |(I - Q)_ij|`;
/// and [`Error::NoValue`] for nonfinite arithmetic.
///
/// # Examples
/// ```
/// use ricemath_finite_math::fundamental_matrix;
/// let mut n = [0.0_f64];
/// fundamental_matrix(1, &[0.5], &mut n, &mut [0.0; 2]).unwrap();
/// assert_eq!(n, [2.0]);
/// ```
///
/// # How it fits
///
/// [`expected_steps`] sums each row of `N`. [`absorption_probabilities`] multiplies `N` by `r`.
/// [`inverse`](crate::inverse) is the general matrix inverse. For the method, see [absorbing
/// Markov chain](https://en.wikipedia.org/wiki/Absorbing_Markov_chain).
///
/// # See also
/// [`expected_steps`] gives absorption times; [`absorption_probabilities`] gives destinations.
///
/// # References
///
/// Kemeny, J. G., Snell, J. L. (1960), Finite Markov Chains, missing (see-also; not read by the authors). Method: docs/methods/absorbing.md#fundamental_matrix.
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

/// Tells you how many steps the chain takes, on average, before it stops, from each transient
/// state.
///
/// Computes expected steps to absorption, `N * 1`, by solving `(I - Q) * x = 1`.
///
/// `t >= 1`; `q` has `t*t` elements, `out` has `t`, and `work` has `2*t*t + t`.
/// All entries of the supplied transient block `q` must be finite.
/// Source: Kemeny and Snell, *Finite Markov Chains* (1960), as cited in
/// `spec/expected_steps.yaml` (read: none; locator: missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this for the expected number of transitions before absorption from each
/// transient state; use [`fundamental_matrix`] for visits to individual states.
/// `t >= 1`; finite `q` is the row-major transient block with `t*t` entries.
/// `out` has `t` entries (in steps); `work` has exactly `2*t*t + t` entries.
/// Do not pass the full transition matrix; validity of the transient block is the
/// caller's responsibility.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for zero dimensions, size overflow, or nonfinite
/// inputs; [`Error::LengthMismatch`] for any slice length differing from Usage;
/// [`Error::Singular`] for a pivot `|p| <= t * EPSILON * max |(I - Q)_ij|`;
/// and [`Error::NoValue`] for nonfinite arithmetic.
///
/// # Examples
/// ```
/// use ricemath_finite_math::expected_steps;
/// let mut steps = [0.0_f64];
/// expected_steps(1, &[0.5], &mut steps, &mut [0.0; 3]).unwrap();
/// assert_eq!(steps, [2.0]);
/// ```
///
/// # How it fits
///
/// [`fundamental_matrix`] gives the visits to each state. [`absorption_probabilities`] tells you
/// where the chain ends.
///
/// # See also
/// [`fundamental_matrix`] gives expected visits; [`absorption_probabilities`] gives destinations.
///
/// # References
///
/// Kemeny, J. G., Snell, J. L. (1960), Finite Markov Chains, missing (see-also; not read by the authors). Method: docs/methods/absorbing.md#expected_steps.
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

/// Tells you the chance that the chain ends in each absorbing state, from each start state.
///
/// Computes absorption probabilities `B = N * R`, where `N = (I - Q)^-1`.
///
/// `t, a >= 1`; `q` has `t*t` elements, `r` and `out` have `t*a`, and `work`
/// has `3*t*t`. Inputs `q, r` must be finite and are the transient-to-transient
/// and transient-to-absorbing blocks of the canonical form.
/// Source: Kemeny and Snell, *Finite Markov Chains* (1960), as cited in
/// `spec/absorption_probabilities.yaml` (read: none; locator: missing).
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,
/// and the result is rounded once, by the final operation in `T`.
/// # Usage
/// Use this for the probability of ending in each absorbing state; use
/// [`expected_steps`] for the time until absorption. State counts `t, a >= 1`.
/// Finite row-major `q` has `t*t` entries; finite `r` and `out` have `t*a`.
/// `work` has exactly `3*t*t` entries. Output probabilities are dimensionless.
/// Pass the transient blocks `Q` and `R`, not the full transition matrix.
/// The caller must ensure these blocks describe a valid absorbing chain.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for zero dimensions, size overflow, or nonfinite
/// inputs; [`Error::LengthMismatch`] for any slice length differing from Usage;
/// [`Error::Singular`] for a pivot `|p| <= t * EPSILON * max |(I - Q)_ij|`;
/// and [`Error::NoValue`] for nonfinite arithmetic.
///
/// # Examples
/// ```
/// use ricemath_finite_math::absorption_probabilities;
/// let mut b = [0.0_f64; 2];
/// absorption_probabilities(1, 2, &[0.5], &[0.25, 0.25], &mut b,
///     &mut [0.0; 3]).unwrap();
/// assert_eq!(b, [0.5, 0.5]);
/// ```
///
/// # How it fits
///
/// [`fundamental_matrix`] is the first step. [`expected_steps`] tells you how long it takes.
///
/// # See also
/// [`fundamental_matrix`] gives expected visits; [`expected_steps`] gives absorption times.
///
/// # References
///
/// Kemeny, J. G., Snell, J. L. (1960), Finite Markov Chains, missing (see-also; not read by the authors). Method: docs/methods/absorbing.md#absorption_probabilities.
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
                sum = sum + at(inverse, i * t + k)? * at(r, k * a + j)?;
            }
            *at_mut(out, i * a + j)? = value(sum)?;
        }
    }
    Ok(())
}
