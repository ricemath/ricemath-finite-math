# nper
Signature: pub fn nper<T: Float>(rate: T, pmt: T, pv: T, fv: T, when: When) -> Result<T, Error>

The number of periods and the rate per period of the time-value equation.

Computes the number of periods needed for the specified balances and payment.

Formula: `nper = ln_1p(-rate*(fv + pv)/(pmt*(1+rate*w) + pv*rate)) / ln_1p(rate); rate = 0: nper = -(fv + pv)/pmt`

Input rules: `I1, I2 (rate); negative period solutions are valid; NoValue when rate = 0 and pmt = 0, when the denominator pmt*(1+rate*w) + pv*rate is 0, or when the ln_1p argument is <= -1`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1.

## Sources

- source: numpy-financial (BSD-3-Clause), function nper; locator: function nper in numpy_financial/_financial.py (docstring and code); read: direct
- source: Wheeler, D. A., E. Rathke, and R. Weir (Eds.) (2009). Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12. OASIS.; locator: missing; read: via; via: numpy-financial (BSD-3-Clause), numpy_financial/_financial.py, sha256 e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f (main branch, read 2026-11-30), the references of nper; the source was not read

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows nper; |y - o| <= k * eps * scale (test: tests/periods_rate.rs)
- Route S: generator check, not in the closed form: the residual of the time-value equation at o is 0 within 1e-45 (relative to the sum of its terms) (test: tests/periods_rate.rs)
- Route P: For y >= 0, fv(rate, y, pmt, pv, when) gives back the input fv; for y < 0, evaluate the time-value residual directly because fv requires nonnegative periods; both checks use the bound 4 * k * eps * (|fv| + |pv * (1+rate)^y| + |pmt * (1+rate*w) * ((1+rate)^y - 1)/rate|); every err: row gives its error (test: tests/periods_rate.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 75 | 11 | 4.702e-1 |
| f32 | 75 | 11 | 5.113e-1 |

Report rows: f64 75, f32 75; report errors: f64 11, f32 11

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
