# Compute the stationary distribution and absorption of a Markov chain

Find the steady state (stationary or long-run distribution) of a Markov chain with `stationary_distribution`, and the fundamental matrix, expected number of steps and absorption probabilities of an absorbing chain with `fundamental_matrix`, `expected_steps` and `absorption_probabilities`. `is_row_stochastic` and `distribution_after` check a transition matrix and step a distribution forward. Matrices are row-major slices with caller-owned output and scratch slices.

## Compute the steady state and the absorption of a chain

```rust
use ricemath_finite_math::Error;

fn main() -> Result<(), Error> {
    use ricemath_finite_math::{
        absorption_probabilities, expected_steps, is_row_stochastic, stationary_distribution,
    };
    let p = [0.9_f64, 0.1, 0.5, 0.5]; // 2 states, row-major, rows sum to 1
    assert!(is_row_stochastic(2, &p, 1e-12)?);
    let mut pi = [0.0; 2];
    let mut work = [0.0; 10]; // 2 * n * n + n scratch values
    stationary_distribution(2, &p, &mut pi, &mut work)?;
    // Random walk on 0..3 with absorbing ends: transient states 1 and 2.
    let q = [0.0, 0.5, 0.5, 0.0]; // transient to transient
    let r = [0.5, 0.0, 0.0, 0.5]; // transient to absorbing
    let mut steps = [0.0_f64; 2];
    expected_steps(2, &q, &mut steps, &mut [0.0; 10])?;
    let mut b = [0.0_f64; 4];
    absorption_probabilities(2, 2, &q, &r, &mut b, &mut [0.0; 12])?;
    println!("pi: {pi:?}; steps: {steps:?}; absorption: {b:?}");
    assert!((pi[0] - 5.0 / 6.0).abs() <= 64.0 * f64::EPSILON);
    assert!((pi[0] + pi[1] - 1.0).abs() <= 64.0 * f64::EPSILON);
    assert!((steps[0] - 2.0).abs() <= 64.0 * f64::EPSILON * 2.0);
    assert!((b[0] - 2.0 / 3.0).abs() <= 64.0 * f64::EPSILON);
    assert!(matches!(
        expected_steps(1, &[1.0_f64], &mut [0.0], &mut [0.0; 3]),
        Err(Error::Singular)
    ));
    Ok(())
}
```

The example prints state probabilities, the expected number of steps to absorption from each transient state, and the probability of each absorbing end. All are unitless except steps.

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `n`, `t`, `a` | Count of states | At least 1 | `InvalidInput` |
| `p` | Probability, `n x n` | Finite, row-major; rows sum to 1 | `InvalidInput`, `LengthMismatch` |
| `q`, `r` | Probability, `t x t` and `t x a` | Finite, row-major | `InvalidInput`, `LengthMismatch` |
| `work` | Scratch values | `2n² + n` (stationary); `2t²` (fundamental); `2t² + t` (steps); `3t²` (absorption) | `LengthMismatch` |
| `steps`, `start` | Count; probabilities | `u32`-sized steps; `start` has `n` values | `InvalidInput` |

`tol` of `is_row_stochastic` is a probability, finite and at least 0.

## Handle errors

Use `?` to propagate errors. `Singular` means `I - Q` (or the stationary system) has a pivot at or below `n * EPSILON * max |a_ij|`: the chain has no unique answer, for example a transient block that never leaves. `LengthMismatch` names the slice and the expected length. `NoValue` means non-finite arithmetic. Errors may leave the output partly written. Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

Measured maxima from the [validation report](../validation-report.json), in units of `eps * scale`, for `f64` and `f32`: `stationary_distribution` 0.3481 and 0.3022; `fundamental_matrix` 0.2727 and 0.1818; `expected_steps` 0.1 and 0.1; `absorption_probabilities` 0.1744 and 0.1429; `distribution_after` 7.2 and 11.66. These are observed errors against mpmath at 80 digits, not universal bounds. See the [stationary spec](../../spec/stationary_distribution.yaml) and the [fundamental matrix spec](../../spec/fundamental_matrix.yaml).

## Pitfalls

`stationary_distribution` does not check that the chain is regular; a periodic irreducible chain also has an answer. `distribution_after` does not check that the matrix is stochastic; call `is_row_stochastic` first. For an absorbing chain you must split the matrix into the canonical form yourself: `Q` for transient to transient and `R` for transient to absorbing. These functions follow the notation of Kemeny and Snell, *Finite Markov Chains* (1960); the spec cites it with `read: none`.

## Related

Use [`solve` and `inverse`](matrix-solve-determinant-inverse.md) for general linear systems. See the [function index](../../README.md#function-index).
