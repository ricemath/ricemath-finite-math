# irr
Signature: pub fn irr<T: Float>(values: &[T]) -> Result<T, Error>

Net present value, internal rate of return and modified internal rate of return of a cash flow series.

Finds the periodic rate that makes the net present value zero, using the root selection rule below.

Formula: `the root r > -1 of sum values[t] / (1 + r)^t = 0 with the smallest |r| among the sign changes on the search grid of crate::solver::nearest_root (mpmath polyroots in the generator)`

Input rules: `I5 (values: at least 2, all finite); NoSolution when all values have one sign or there is no sign change. Difference from numpy-financial: numpy first keeps the roots of the sign of the larger total and returns nan where this crate returns an error`

Value slices must contain only finite values and have the minimum length stated above where applicable.

## Sources

- source: numpy-financial (BSD-3-Clause), function irr; locator: function irr in numpy_financial/_financial.py (docstring and code); read: direct
- source: L. J. Gitman, Principles of Managerial Finance, Brief, 3rd ed., Addison-Wesley, 2003.; locator: missing; read: via; via: numpy-financial (BSD-3-Clause), numpy_financial/_financial.py, sha256 e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f (main branch, read 2026-11-30), the references of irr; the source was not read

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows irr; |y - o| <= k * eps * scale (test: tests/cash_flows.rs)
- Route S: generator check, not in the closed form: the residual of the Horner evaluation at o is 0 within 1e-45 and the sum changes sign at o (test: tests/cash_flows.rs)
- Route P: npv(y, values) = 0 within the bound of npv's route P; every err: row gives its error (test: tests/cash_flows.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 17 | 5 | 1.790e-1 |
| f32 | 17 | 5 | 3.236e-1 |

Report rows: f64 17, f32 17; report errors: f64 5, f32 5

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
