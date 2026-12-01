# pmt
Signature: pub fn pmt<T: Float>(rate: T, nper: T, pv: T, fv: T, when: When) -> Result<T, Error>

Future value, present value and payment (seed).

Computes the equal periodic payment for an initial and final balance.

Formula: `pmt = -(fv + pv*(1+rate)^nper) * rate / ((1+rate*w)*((1+rate)^nper - 1)); rate = 0: pmt = -(fv + pv)/nper`

Input rules: `I1, I2 (rate), I3 (nper > 0); NoValue on overflow`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1. The indicated time, count, amount or tolerance must satisfy the bounds stated above.

## Sources

- source: numpy-financial (BSD-3-Clause), function pmt; locator: function pmt in numpy_financial/_financial.py (docstring and code); read: direct
- source: Wheeler, D. A., E. Rathke, and R. Weir (Eds.) (2009). Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12. OASIS.; locator: missing; read: via; via: numpy-financial (BSD-3-Clause), numpy_financial/_financial.py, sha256 e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f (main branch, read 2026-11-30), the references of pmt; the source was not read

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows pmt; |y - o| <= k * eps * scale (test: tests/tvm.rs)
- Route S: generator check, not in the closed form: the period-by-period balance of a unit present value and of a unit payment, then the linear solve for pmt (test: tests/tvm.rs)
- Route P: fv(rate, nper, y, pv, when) gives back the input fv within p_tol of the row; every err: row gives its error (test: tests/tvm.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 721 | 152 | 6.570e-1 |
| f32 | 711 | 152 | 5.030e-1 |

Report rows: f64 721, f32 711; report errors: f64 152, f32 152

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
