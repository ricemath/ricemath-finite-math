# sinking_fund_payment
Signature: pub fn sinking_fund_payment<T: Float>(rate: T, nper: T, future_value: T, when: When) -> Result<T, Error>

Annuities (ordinary and due), the growing annuity, perpetuities and the sinking fund payment (textbook sign convention: amounts are positive).

Computes the equal periodic deposit needed to reach a future amount.

Formula: `payment = future_value * rate / ((1 + rate*w) * ((1+rate)^nper - 1)); rate = 0: future_value / nper`

Input rules: `I1, I2 (rate), I3 (nper > 0)`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1. The indicated time, count, amount or tolerance must satisfy the bounds stated above.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows sinking_fund_payment; |y - o| <= k * eps * scale (test: tests/annuity.rs)
- Route S: generator check, not in the closed form: the period-by-period balance of unit payments, then future_value / balance (test: tests/annuity.rs)
- Route P: annuity_fv(rate, nper, y, when) = future_value within 4 * k * eps * scale; every err: row gives its error (test: tests/annuity.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 32 | 2 | 3.045e-1 |
| f32 | 32 | 2 | 3.977e-1 |

Report rows: f64 32, f32 32; report errors: f64 2, f32 2

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
