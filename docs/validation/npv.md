# npv
Signature: pub fn npv<T: Float>(rate: T, values: &[T]) -> Result<T, Error>

Net present value, internal rate of return and modified internal rate of return of a cash flow series.

Computes the value of a cash flow series discounted to its first period.

Formula: `npv = sum over t = 0..m of values[t] / (1 + rate)^t (the first value is at t = 0, as numpy-financial)`

Input rules: `I1, I2 (rate), I5 (values: at least 1, all finite)`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1. Value slices must contain only finite values and have the minimum length stated above where applicable.

## Sources

- source: numpy-financial (BSD-3-Clause), function npv; locator: function npv in numpy_financial/_financial.py (docstring and code); read: direct
- source: L. J. Gitman, Principles of Managerial Finance, Brief, 3rd ed., Addison-Wesley, 2003.; locator: missing; read: via; via: numpy-financial (BSD-3-Clause), numpy_financial/_financial.py, sha256 e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f (main branch, read 2026-11-30), the references of npv; the source was not read

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows npv; |y - o| <= k * eps * scale (test: tests/cash_flows.rs)
- Route S: generator check, not in the closed form: Horner's rule in 1/(1 + rate) at 80 digits (test: tests/cash_flows.rs)
- Route P: npv(irr(values), values) = 0 within 4 * k * eps * sum |values[t] / (1 + irr)^t| (rows of irr); every err: row gives its error (test: tests/cash_flows.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 34 | 4 | 1.933e-1 |
| f32 | 34 | 4 | 1.106e-1 |

Report rows: f64 34, f32 34; report errors: f64 4, f32 4

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
