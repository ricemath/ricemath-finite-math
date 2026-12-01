# determinant
Signature: pub fn determinant<T: Float>(n: usize, a: &[T], work: &mut [T]) -> Result<T, Error>

Determinant, the solution of a linear system and the inverse, by elimination with partial pivoting.

Computes the determinant of a square matrix.

Formula: `det(a) by elimination with partial pivoting (a singular matrix gives its computed value, often 0; no error); scale = the Hadamard bound prod_i ||row_i||_2`

Input rules: `I4 (n >= 1), I6 (a, work: n*n), I5`

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable. Value slices must contain only finite values and have the minimum length stated above where applicable. Slice lengths must equal the lengths required by the dimensions; a mismatch gives LengthMismatch.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows determinant; |y - o| <= k * eps * scale (test: tests/linsys.rs)
- Route S: generator check, not in the closed form: the Laplace expansion (exact for these small inputs); O is the Laplace value, S mpmath.det (test: tests/linsys.rs)
- Route X: numpy.linalg.det in the type of the file; |y - x| <= k * eps * scale + |x - o| (test: tests/linsys.rs)
- Route P: determinant(a * b) = determinant(a) * determinant(b) within 4 * k * eps * (scale_a * scale_b); every err: row gives its error (test: tests/linsys.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 10 | 3 | 6.560e-3 |
| f32 | 10 | 3 | 1.633e-1 |

Report rows: f64 10, f32 10; report errors: f64 3, f32 3

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
