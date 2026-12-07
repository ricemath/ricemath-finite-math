# absorption_probabilities
Signature: pub fn absorption_probabilities<T: Float>(t: usize, a: usize, q: &[T], r: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error>

Absorbing Markov chains in canonical form: the fundamental matrix, the expected steps to absorption and the absorption probabilities.

Computes the probability of reaching each absorbing state from each transient state.

Formula: `B = N * R (t x a), R the transient-to-absorbing block; work has 3*t*t values`

Input rules: `I4 (t, a >= 1), I6 (q: t*t; r, out: t*a; work: 3*t*t), I5, I7`

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable. Value slices must contain only finite values and have the minimum length stated above where applicable. Slice lengths must equal the lengths required by the dimensions; a mismatch gives LengthMismatch. Elimination refuses a pivot whose magnitude is at most n * EPSILON * max |a_ij| with Singular.

## Sources

- source: Kemeny, J. G., and J. L. Snell. Finite Markov Chains. Van Nostrand, 1960.; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows absorption_probabilities; |y - o| <= k * eps * scale (test: tests/absorbing.rs)
- Route S: generator check, not in the closed form: the residual (I - Q) * o - R is 0 within 1e-45 (test: tests/absorbing.rs)
- Route X: numpy.linalg.solve(I - Q, R) in the type of the file; |y - x| <= k * eps * scale + |x - o| (test: tests/absorbing.rs)
- Route P: each row of B sums to 1 within 4 * k * eps * t when each row of [Q R] sums to 1; every err: row gives its error (test: tests/absorbing.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 26 | 3 | 3.349e-1 |
| f32 | 26 | 3 | 3.235e-1 |

Report rows: f64 26, f32 26; report errors: f64 3, f32 3

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
