# ipmt
Signature: pub fn ipmt<T: Float>(rate: T, per: u32, nper: T, pv: T, fv: T, when: When) -> Result<T, Error>

The interest part and the principal part of payment `per`.

Computes the interest part of a payment in the specified period.

Formula: `ipmt = rate * fv(rate, per - 1, pmt(rate, nper, pv, fv, when), pv, when); begin: 0 for per = 1, divided by (1 + rate) for per > 1`

Input rules: `I1, I2 (rate), I3 (nper > 0), I4 (1 <= per <= nper, name per). Difference from numpy-financial: numpy gives nan for per < 1 and a value for per > nper`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1. The indicated time, count, amount or tolerance must satisfy the bounds stated above. Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable.

## Sources

- source: numpy-financial (BSD-3-Clause), function ipmt; locator: function ipmt in numpy_financial/_financial.py (docstring and code); read: direct
- source: Wheeler, D. A., E. Rathke, and R. Weir (Eds.) (2009). Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12. OASIS.; locator: missing; read: via; via: numpy-financial (BSD-3-Clause), numpy_financial/_financial.py, sha256 e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f (main branch, read 2026-11-30), the references of ipmt; the source was not read

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows ipmt; |y - o| <= k * eps * scale (test: tests/payment_parts.rs)
- Route S: generator check, not in the closed form: the period-by-period loan simulation: the interest of period per on the balance (begin: on the balance after the payment of the period before) (test: tests/payment_parts.rs)
- Route P: ipmt(...) + ppmt(...) = pmt(rate, nper, pv, fv, when) within 4 * k * eps * (scale of the ipmt row + scale of the ppmt row); every err: row gives its error (test: tests/payment_parts.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 68 | 4 | 4.939e-1 |
| f32 | 68 | 4 | 6.941e-1 |

Report rows: f64 68, f32 68; report errors: f64 4, f32 4

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
