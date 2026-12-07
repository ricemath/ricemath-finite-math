# add
Signature: pub fn add<T: Float>(rows: usize, cols: usize, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>

Small matrices in row order in caller slices: add, multiply, power by repeated squaring.

Adds two matrices of the same dimensions into the output slice.

Formula: `out_ij = a_ij + b_ij (row order)`

Input rules: `I4 (rows, cols >= 1), I6 (a, b, out have rows*cols values), I5 (a, b finite); NoValue when a sum overflows`

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable. Value slices must contain only finite values and have the minimum length stated above where applicable. Slice lengths must equal the lengths required by the dimensions; a mismatch gives LengthMismatch.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows add; |y - o| <= k * eps * scale (test: tests/matrix.rs)
- Route S: generator check, not in the closed form: b_ij + a_ij in mpmath (test: tests/matrix.rs)
- Route X: numpy a + b in the type of the file; |y - x| <= k * eps * scale + |x - o| (test: tests/matrix.rs)
- Route P: add(a, b) = add(b, a) exactly; every err: row gives its error (test: tests/matrix.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 26 | 4 | 0.000e0 |
| f32 | 26 | 4 | 4.901e-1 |

Report rows: f64 26, f32 26; report errors: f64 4, f32 4

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
