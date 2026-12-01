# compound_amount
Signature: pub fn compound_amount<T: Float>(principal: T, annual_rate: T, periods_per_year: u32, years: T) -> Result<T, Error>

Simple, compound and continuous interest, effective and nominal annual rates, and the time to reach a multiple.

Computes the final amount when interest compounds a specified number of times per year.

Formula: `amount = principal * (1 + annual_rate/m)^(m*years) = principal * exp(m*years*ln_1p(annual_rate/m))`

Input rules: `I1, I2 (annual_rate/m > -1, name annual_rate), I3 (years >= 0), I4 (m >= 1, name periods_per_year); NoValue on overflow`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1. The indicated time, count, amount or tolerance must satisfy the bounds stated above. Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows compound_amount; |y - o| <= k * eps * scale (test: tests/interest.rs)
- Route S: generator check, not in the closed form: binary powering of (1 + annual_rate/m) to the integer m*years at 120 digits (test: tests/interest.rs)
- Route P: compound_amount with m = 1 equals -fv(annual_rate, years, 0, principal, End) within the route O bounds; every err: row gives its error (test: tests/interest.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 99 | 3 | 5.477e-1 |
| f32 | 99 | 7 | 4.162e-1 |

Report rows: f64 99, f32 99; report errors: f64 3, f32 7

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
