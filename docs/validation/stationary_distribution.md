# stationary_distribution
Signature: pub fn stationary_distribution<T: Float>(n: usize, p: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error>

Markov chains: the row-stochastic check, the distribution after n steps and the stationary distribution.

Computes a stationary distribution that is unchanged by a transition.

Formula: `the solution pi of (p^T - I) pi = 0 with the last equation replaced by sum pi = 1; work has 2*n*n + n values; scale = the solve scale of that system`

Input rules: `I4 (n >= 1), I6 (p: n*n; out: n; work: 2*n*n + n), I5, I7 (Singular when the replaced system is singular, for example a chain with two closed classes). The function does not check regularity: a periodic irreducible chain gives its unique stationary distribution`

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable. Value slices must contain only finite values and have the minimum length stated above where applicable. Slice lengths must equal the lengths required by the dimensions; a mismatch gives LengthMismatch. Elimination refuses a pivot whose magnitude is at most n * EPSILON * max |a_ij| with Singular.

## Sources

- source: Kemeny, J. G., and J. L. Snell. Finite Markov Chains. Van Nostrand, 1960.; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows stationary_distribution; |y - o| <= k * eps * scale (test: tests/markov.rs)
- Route S: generator check, not in the closed form: the fixed-point residual pi * p - pi (first n - 1 columns) and sum pi - 1 are 0 within 1e-45 (test: tests/markov.rs)
- Route X: the numpy.linalg.eig left eigenvector of eigenvalue 1, scaled to sum 1; |y - x| <= k * eps * scale + |x - o| (test: tests/markov.rs)
- Route P: y * p = y within 4 * k * eps * n * max y for a row-stochastic p; every err: row gives its error (test: tests/markov.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 27 | 3 | 8.994e-1 |
| f32 | 27 | 3 | 1.463e0 |

Report rows: f64 27, f32 27; report errors: f64 3, f32 3

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
