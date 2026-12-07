# distribution_after
Signature: pub fn distribution_after<T: Float>(n: usize, p: &[T], start: &[T], steps: u32, out: &mut [T], work: &mut [T]) -> Result<(), Error>

Markov chains: the row-stochastic check, the distribution after n steps and the stationary distribution.

Computes the state distribution after the specified number of transitions.

Formula: `out = start * p^steps (a row vector); work has n values; scale_j = (|start| |p|^steps)_j; k at least 2 * n * (steps + 1)`

Input rules: `I4 (n >= 1), I6 (p: n*n; start, out, work: n), I5. The function does not check that p is row-stochastic`

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable. Value slices must contain only finite values and have the minimum length stated above where applicable. Slice lengths must equal the lengths required by the dimensions; a mismatch gives LengthMismatch.

## Sources

- source: Kemeny, J. G., and J. L. Snell. Finite Markov Chains. Van Nostrand, 1960.; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows distribution_after; |y - o| <= k * eps * scale (test: tests/markov.rs)
- Route S: generator check, not in the closed form: steps vector-matrix products in mpmath (test: tests/markov.rs)
- Route X: numpy start @ matrix_power(p, steps) in the type of the file; |y - x| <= k * eps * scale + |x - o| (test: tests/markov.rs)
- Route P: the sum of out is the sum of start within 4 * k * eps * n for a row-stochastic p; every err: row gives its error (test: tests/markov.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 29 | 2 | 2.935e1 |
| f32 | 29 | 2 | 2.715e1 |

Report rows: f64 29, f32 29; report errors: f64 2, f32 2

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
