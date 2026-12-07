# multiply
Signature: pub fn multiply<T: Float>(m: usize, k: usize, p: usize, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>

Small matrices in row order in caller slices: add, multiply, power by repeated squaring.

Multiplies two matrices into the output slice.

Formula: `out = a * b; scale_ij = (|a| |b|)_ij`

Input rules: `I4 (m, k, p >= 1), I6 (a: m*k, b: k*p, out: m*p), I5`

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable. Value slices must contain only finite values and have the minimum length stated above where applicable. Slice lengths must equal the lengths required by the dimensions; a mismatch gives LengthMismatch.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows multiply; |y - o| <= k * eps * scale (test: tests/matrix.rs)
- Route S: generator check, not in the closed form: the triple sum in mpmath (fsum) (test: tests/matrix.rs)
- Route X: numpy a @ b in the type of the file; |y - x| <= k * eps * scale + |x - o| (test: tests/matrix.rs)
- Route P: multiply by the identity gives the input exactly; every err: row gives its error (test: tests/matrix.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 28 | 2 | 9.575e-1 |
| f32 | 28 | 2 | 1.090e0 |

Report rows: f64 28, f32 28; report errors: f64 2, f32 2

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
