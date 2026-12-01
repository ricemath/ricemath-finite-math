# simple_interest
Signature: pub fn simple_interest<T: Float>(principal: T, rate: T, time: T) -> Result<T, Error>

Simple, compound and continuous interest, effective and nominal annual rates, and the time to reach a multiple.

Computes the interest earned without compounding.

Formula: `interest = principal * rate * time`

Input rules: `I1, I3 (time >= 0)`

Float inputs must be finite; NaN and infinity are refused. The indicated time, count, amount or tolerance must satisfy the bounds stated above.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows simple_interest; |y - o| <= k * eps * scale (test: tests/interest.rs)
- Route S: generator check, not in the closed form: principal * (1 + rate * time) - principal (test: tests/interest.rs)
- Route P: simple_interest is linear in time: f(2t) = 2 f(t) within 4 * k * eps * scale; every err: row gives its error (test: tests/interest.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 26 | 2 | 1.907e-1 |
| f32 | 26 | 2 | 5.402e-2 |

Report rows: f64 26, f32 26; report errors: f64 2, f32 2

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
