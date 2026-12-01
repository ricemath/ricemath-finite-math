# Solve a linear system, and compute a determinant, inverse, matrix product and power

Solve `A x = b` with `solve`, and compute the determinant (`determinant`) and the matrix inverse (`inverse`) by Gaussian elimination with partial pivoting. Add, multiply and raise matrices to a power with `add`, `multiply` and `power`. Matrices are row-major slices; you give the output and scratch slices, so the functions do not allocate.

## Compute a solution, determinant and inverse, and check them

```rust
use ricemath_finite_math::Error;

fn main() -> Result<(), Error> {
    use ricemath_finite_math::{determinant, inverse, multiply, solve};
    let a = [2.0_f64, 1.0, 1.0, 3.0]; // 2 x 2, row-major
    let b = [3.0, 5.0];
    let mut x = [0.0; 2];
    let mut work = [0.0; 4]; // n * n scratch values
    solve(2, &a, &b, &mut x, &mut work)?;
    let det = determinant(2, &a, &mut work)?;
    let mut inv = [0.0; 4];
    inverse(2, &a, &mut inv, &mut work)?;
    let mut product = [0.0; 4];
    multiply(2, 2, 2, &a, &inv, &mut product)?;
    println!("x: {x:?}; det: {det}; A * inverse: {product:?}");
    assert!((2.0 * x[0] + x[1] - 3.0).abs() <= 64.0 * f64::EPSILON * 3.0);
    assert!((x[0] + 3.0 * x[1] - 5.0).abs() <= 64.0 * f64::EPSILON * 5.0);
    assert!((det - 5.0).abs() <= 64.0 * f64::EPSILON * 5.0);
    assert!((product[0] - 1.0).abs() <= 64.0 * f64::EPSILON);
    let singular = [1.0_f64, 2.0, 2.0, 4.0];
    assert!(matches!(
        solve(2, &singular, &b, &mut x, &mut work),
        Err(Error::Singular)
    ));
    Ok(())
}
```

The example prints the solution vector, the determinant and the product of the matrix with its inverse, which is the identity matrix.

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `n` | Count | At least 1; `n * n` must not overflow | `InvalidInput` |
| `a`, `b` | Entries in any one unit | `n * n` and `n` finite values | `InvalidInput`, `LengthMismatch` |
| `work` | Scratch values | `n * n` for `solve`, `determinant`, `inverse`; `2 * n * n` for `power` | `LengthMismatch` |
| `out`, `x` | Result | Exact length of the result | `LengthMismatch` |
| `e` (`power`) | Count | Integer, `u32` | None |

`multiply` takes `m`, `k`, `p` for an `m x k` and a `k x p` matrix. `add` takes `rows` and `cols`.

## Handle errors

Use `?` to propagate errors. `Singular` means a pivot is at or below `n * EPSILON * max |a_ij|` in `solve` and `inverse`. Fix the matrix, or treat the system as having no unique solution. `LengthMismatch` names the slice and gives the expected length. `NoValue` means the arithmetic overflowed. `determinant` does not return `Singular`; a singular matrix gives a determinant near 0. Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

Measured maxima from the [validation report](../validation-report.json), in units of `eps * scale`, for `f64` and `f32`: `add` 0 and 0.1705; `multiply` 0.9545 and 0.614; `power` 2.234 and 1.375; `determinant` 0.00656 and 0.1633; `solve` 0.08333 and 0.1667; `inverse` 0.2045 and 0.1818. These are observed errors on the test cases against mpmath at 80 digits, not universal bounds. See the [solve spec](../../spec/solve.yaml) and the [determinant spec](../../spec/determinant.yaml).

## Pitfalls

Entries are row-major: entry `(i, j)` is at `i * n + j`. Each function needs the exact scratch length. An ill-conditioned matrix can pass the pivot test and still give a large error in `x`. These functions are for small dense matrices.

## Related

Use [`stationary_distribution` and `fundamental_matrix`](markov-chain-stationary-and-absorbing.md) for Markov chains, which solve linear systems inside. See the [function index](../../README.md#function-index).
