# pv
Signature: pub fn pv<T: Float>(rate: T, nper: T, pmt: T, fv: T, when: When) -> Result<T, Error>

Future value, present value and payment (seed).

Computes the present value of equal periodic payments and a final balance.

Formula: `pv = -(fv + pmt*(1+rate*w)*((1+rate)^nper - 1)/rate) / (1+rate)^nper; rate = 0: pv = -(fv + pmt*nper)`

Input rules: `I1, I2 (rate), I3 (nper >= 0); NoValue on overflow`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1. The indicated time, count, amount or tolerance must satisfy the bounds stated above.

## Sources

- source: numpy-financial (BSD-3-Clause), function pv; locator: function pv in numpy_financial/_financial.py (docstring and code); read: direct
- source: Wheeler, D. A., E. Rathke, and R. Weir (Eds.) (2009). Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12. OASIS.; locator: missing; read: via; via: numpy-financial (BSD-3-Clause), numpy_financial/_financial.py, sha256 e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f (main branch, read 2026-11-30), the references of pv; the source was not read

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows pv; |y - o| <= k * eps * scale (test: tests/tvm.rs)
- Route S: generator check, not in the closed form: the period-by-period balance of a unit present value and of a unit payment, then the linear solve for pv (test: tests/tvm.rs)
- Route P: fv(rate, nper, pmt, y, when) gives back the input fv within p_tol of the row; every err: row gives its error (test: tests/tvm.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 726 | 32 | 6.400e-1 |
| f32 | 716 | 40 | 5.840e-1 |

Report rows: f64 726, f32 716; report errors: f64 32, f32 40

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
