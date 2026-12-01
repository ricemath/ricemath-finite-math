# mirr
Signature: pub fn mirr<T: Float>(values: &[T], finance_rate: T, reinvest_rate: T) -> Result<T, Error>

Net present value, internal rate of return and modified internal rate of return of a cash flow series.

Computes a modified return rate using separate financing and reinvestment rates.

Formula: `mirr = (|npv(reinvest_rate, positive values)| / |npv(finance_rate, negative values)|)^(1/(n-1)) * (1 + reinvest_rate) - 1, n = values.len()`

Input rules: `I5 (values: at least 2, all finite), I2 (finance_rate, reinvest_rate); NoSolution when the values are not of both signs`

The indicated rate must be greater than -1. Value slices must contain only finite values and have the minimum length stated above where applicable.

## Sources

- source: numpy-financial (BSD-3-Clause), function mirr; locator: function mirr in numpy_financial/_financial.py (docstring and code); read: direct
- source: Wheeler, D. A., E. Rathke, and R. Weir (Eds.) (2009). Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12. OASIS.; locator: missing; read: via; via: numpy-financial (BSD-3-Clause), numpy_financial/_financial.py, sha256 e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f (main branch, read 2026-11-30), the references of mirr; the source was not read

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows mirr; |y - o| <= k * eps * scale (test: tests/cash_flows.rs)
- Route S: generator check, not in the closed form: the forward compounding of the positive values and the backward discounting of the negative values, period by period, then the n-1 root (test: tests/cash_flows.rs)
- Route P: mirr with finance_rate = reinvest_rate = irr(values) of a series with one sign change gives irr within 4 * k * eps * scale; every err: row gives its error (test: tests/cash_flows.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 11 | 4 | 1.413e0 |
| f32 | 11 | 4 | 7.627e-1 |

Report rows: f64 11, f32 11; report errors: f64 4, f32 4

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
