# inverse
Signature: pub fn inverse<T: Float>(n: usize, a: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error>

Determinant, the solution of a linear system and the inverse, by elimination with partial pivoting.

Computes the inverse of a square matrix into the output slice.

Formula: `out = a^-1 by elimination with partial pivoting; scale_ij = (|a^-1| |a| |a^-1|)_ij`

Input rules: `I4 (n >= 1), I6 (a, out, work: n*n), I5, I7 (Singular)`

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable. Value slices must contain only finite values and have the minimum length stated above where applicable. Slice lengths must equal the lengths required by the dimensions; a mismatch gives LengthMismatch. Elimination refuses a pivot whose magnitude is at most n * EPSILON * max |a_ij| with Singular.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows inverse; |y - o| <= k * eps * scale (test: tests/linsys.rs)
- Route S: generator check, not in the closed form: the product check a * o = I within 1e-45 (test: tests/linsys.rs)
- Route X: numpy.linalg.inv in the type of the file; |y - x| <= k * eps * scale + |x - o| (test: tests/linsys.rs)
- Route P: a * y = I within 4 * k * eps * (|a| |y|); every err: row gives its error (test: tests/linsys.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 26 | 4 | 5.506e-1 |
| f32 | 26 | 4 | 8.821e-1 |

Report rows: f64 26, f32 26; report errors: f64 4, f32 4

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
