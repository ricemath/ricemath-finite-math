# power
Signature: pub fn power<T: Float>(n: usize, a: &[T], e: u32, out: &mut [T], work: &mut [T]) -> Result<(), Error>

Small matrices in row order in caller slices: add, multiply, power by repeated squaring.

Raises a square matrix to a nonnegative integer power.

Formula: `out = a^e by repeated squaring (a^0 = I); work has 2*n*n values; scale = (|a|^e)_ij; k at least 8 * n * (bits(e) + 1)`

Input rules: `I4 (n >= 1), I6 (a, out: n*n; work: 2*n*n), I5`

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable. Value slices must contain only finite values and have the minimum length stated above where applicable. Slice lengths must equal the lengths required by the dimensions; a mismatch gives LengthMismatch.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows power; |y - o| <= k * eps * scale (test: tests/matrix.rs)
- Route S: generator check, not in the closed form: e repeated products in mpmath (test: tests/matrix.rs)
- Route X: numpy.linalg.matrix_power in the type of the file; |y - x| <= k * eps * scale + |x - o| (test: tests/matrix.rs)
- Route P: each row of a power of a row-stochastic matrix sums to 1 within 4 * k * eps * n; every err: row gives its error (test: tests/matrix.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 31 | 2 | 2.234e0 |
| f32 | 31 | 2 | 2.000e0 |

Report rows: f64 31, f32 31; report errors: f64 2, f32 2

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
