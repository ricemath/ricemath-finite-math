# is_row_stochastic
Signature: pub fn is_row_stochastic<T: Float>(n: usize, p: &[T], tol: T) -> Result<bool, Error>

Markov chains: the row-stochastic check, the distribution after n steps and the stationary distribution.

Checks that each matrix entry is nonnegative and each row sums to one within the specified tolerance.

Formula: `true when every entry is >= 0 and every row sum is within tol of 1 (the fixture value is 1 for true, 0 for false)`

Input rules: `I4 (n >= 1), I6 (p: n*n), I5, I3 (tol >= 0)`

The indicated time, count, amount or tolerance must satisfy the bounds stated above. Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable. Value slices must contain only finite values and have the minimum length stated above where applicable. Slice lengths must equal the lengths required by the dimensions; a mismatch gives LengthMismatch.

## Sources

- source: Kemeny, J. G., and J. L. Snell. Finite Markov Chains. Van Nostrand, 1960.; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows is_row_stochastic; |y - o| <= k * eps * scale (test: tests/markov.rs)
- Route S: generator check, not in the closed form: the same rule on the exact row sums (test: tests/markov.rs)
- Route P: a matrix with one entry changed by 2 * tol is not row-stochastic; every err: row gives its error (test: tests/markov.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 30 | 2 | 0.000e0 |
| f32 | 30 | 2 | 0.000e0 |

Report rows: f64 30, f32 30; report errors: f64 2, f32 2

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
