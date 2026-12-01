# rate
Signature: pub fn rate<T: Float>(nper: T, pmt: T, pv: T, fv: T, when: When) -> Result<T, Error>

The number of periods and the rate per period of the time-value equation.

Finds a periodic interest rate that satisfies the balance equation.

Formula: `the root r > -1 of fv + pv*(1+r)^nper + pmt*(1+r*w)*((1+r)^nper - 1)/r = 0 with the smallest |r| among the sign changes on the search grid of crate::solver::nearest_root`

Input rules: `I1, I3 (nper > 0); NoSolution when the equation has no sign change on the grid (for example all of pmt, pv, fv of one sign). Difference from numpy-financial: numpy uses Newton from the guess 0.1 and returns nan when it does not converge`

Float inputs must be finite; NaN and infinity are refused. The indicated time, count, amount or tolerance must satisfy the bounds stated above.

## Sources

- source: numpy-financial (BSD-3-Clause), function rate; locator: function rate in numpy_financial/_financial.py (docstring and code); read: direct
- source: Wheeler, D. A., E. Rathke, and R. Weir (Eds.) (2009). Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12. OASIS.; locator: missing; read: via; via: numpy-financial (BSD-3-Clause), numpy_financial/_financial.py, sha256 e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f (main branch, read 2026-11-30), the references of rate; the source was not read

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows rate; |y - o| <= k * eps * scale (test: tests/periods_rate.rs)
- Route S: generator check, not in the closed form: the residual of the period-by-period balance at o is 0 within 1e-45 (test: tests/periods_rate.rs)
- Route P: pmt(y, nper, pv, fv, when) gives back the input pmt (a rate found by rate gives back the payment) within 4 * k * eps * scale of the row times |d pmt / d rate| plus the route O bound of pmt; every err: row gives its error (test: tests/periods_rate.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 22 | 6 | 2.745e-1 |
| f32 | 22 | 6 | 2.976e-1 |

Report rows: f64 22, f32 22; report errors: f64 6, f32 6

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
