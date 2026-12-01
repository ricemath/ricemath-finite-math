# continuous_amount
Signature: pub fn continuous_amount<T: Float>(principal: T, annual_rate: T, years: T) -> Result<T, Error>

Simple, compound and continuous interest, effective and nominal annual rates, and the time to reach a multiple.

Computes the final amount when interest compounds continuously.

Formula: `amount = principal * exp(annual_rate * years)`

Input rules: `I1, I3 (years >= 0); NoValue on overflow`

Float inputs must be finite; NaN and infinity are refused. The indicated time, count, amount or tolerance must satisfy the bounds stated above.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows continuous_amount; |y - o| <= k * eps * scale (test: tests/interest.rs)
- Route S: generator check, not in the closed form: the power series of exp summed term by term at 140 digits (test: tests/interest.rs)
- Route P: continuous_amount is the limit of compound_amount: |compound_amount(m = 8760) - continuous_amount| <= |annual_rate^2 * years| / (2 * 8760) * amount + the route O bounds; every err: row gives its error (test: tests/interest.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 22 | 2 | 4.638e-1 |
| f32 | 22 | 3 | 1.321e-1 |

Report rows: f64 22, f32 22; report errors: f64 2, f32 3

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
