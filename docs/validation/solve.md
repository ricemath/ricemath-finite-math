# solve
Signature: pub fn solve<T: Float>(n: usize, a: &[T], b: &[T], x: &mut [T], work: &mut [T]) -> Result<(), Error>

Determinant, the solution of a linear system and the inverse, by elimination with partial pivoting.

Solves a square linear system for the supplied right hand side.

Formula: `x = a^-1 b by elimination with partial pivoting; scale_i = (|a^-1| (|a| |x| + |b|))_i`

Input rules: `I4 (n >= 1), I6 (a, work: n*n; b, x: n), I5, I7 (Singular)`

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable. Value slices must contain only finite values and have the minimum length stated above where applicable. Slice lengths must equal the lengths required by the dimensions; a mismatch gives LengthMismatch. Elimination refuses a pivot whose magnitude is at most n * EPSILON * max |a_ij| with Singular.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows solve; |y - o| <= k * eps * scale (test: tests/linsys.rs)
- Route S: generator check, not in the closed form: the residual a * o - b is 0 within 1e-45 (test: tests/linsys.rs)
- Route X: numpy.linalg.solve in the type of the file; |y - x| <= k * eps * scale + |x - o| (test: tests/linsys.rs)
- Route P: a * y - b is 0 within 4 * k * eps * (|a| |y| + |b|); every err: row gives its error (test: tests/linsys.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 10 | 5 | 8.333e-2 |
| f32 | 10 | 5 | 1.667e-1 |

Report rows: f64 10, f32 10; report errors: f64 5, f32 5

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
