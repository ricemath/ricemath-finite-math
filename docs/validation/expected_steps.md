# expected_steps
Signature: pub fn expected_steps<T: Float>(t: usize, q: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error>

Absorbing Markov chains in canonical form: the fundamental matrix, the expected steps to absorption and the absorption probabilities.

Computes the expected number of transitions before absorption from each transient state.

Formula: `the expected number of steps to absorption from each transient state: N * 1; work has 2*t*t + t values`

Input rules: `as fundamental_matrix, work: 2*t*t + t`

## Sources

- source: Kemeny, J. G., and J. L. Snell. Finite Markov Chains. Van Nostrand, 1960.; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows expected_steps; |y - o| <= k * eps * scale (test: tests/absorbing.rs)
- Route S: generator check, not in the closed form: the residual (I - Q) * o - 1 is 0 within 1e-45 (test: tests/absorbing.rs)
- Route X: numpy.linalg.solve(I - Q, 1) in the type of the file; |y - x| <= k * eps * scale + |x - o| (test: tests/absorbing.rs)
- Route P: each value is at least 1; every err: row gives its error (test: tests/absorbing.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 26 | 3 | 2.246e-1 |
| f32 | 26 | 3 | 2.809e-1 |

Report rows: f64 26, f32 26; report errors: f64 3, f32 3

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
