# time_to_multiple
Signature: pub fn time_to_multiple<T: Float>(rate: T, multiple: T) -> Result<T, Error>

Simple, compound and continuous interest, effective and nominal annual rates, and the time to reach a multiple.

Computes the time needed for an amount to grow to the specified multiple.

Formula: `t = ln(multiple) / ln_1p(rate) (periods; multiple = 2 gives the doubling time)`

Input rules: `I2 (rate), I3 (multiple > 0); NoValue when rate = 0`

The indicated rate must be greater than -1. The indicated time, count, amount or tolerance must satisfy the bounds stated above.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows time_to_multiple; |y - o| <= k * eps * scale (test: tests/interest.rs)
- Route S: generator check, not in the closed form: the residual (1 + rate)^o - multiple is 0 within 1e-45 (test: tests/interest.rs)
- Route P: compound_amount(1, rate, 1, y) = multiple within 4 * k * eps * multiple * (1 + |y * ln_1p(rate)|); every err: row gives its error (test: tests/interest.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 23 | 3 | 2.544e-1 |
| f32 | 23 | 3 | 1.357e-1 |

Report rows: f64 23, f32 23; report errors: f64 3, f32 3

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
