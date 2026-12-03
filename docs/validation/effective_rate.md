# effective_rate
Signature: pub fn effective_rate<T: Float>(nominal_rate: T, periods_per_year: u32) -> Result<T, Error>

Simple, compound and continuous interest, effective and nominal annual rates, and the time to reach a multiple.

Converts a nominal annual rate to its effective annual rate.

Formula: `effective = (1 + j/m)^m - 1 = exp_m1(m * ln_1p(j/m))`

Input rules: `I2 (j/m > -1, name nominal_rate), I4 (m >= 1, name periods_per_year)`

The indicated rate must be greater than -1. Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows effective_rate; |y - o| <= k * eps * scale (test: tests/interest.rs)
- Route S: generator check, not in the closed form: (1 + j/m)^m - 1 by binary powering at 140 digits (test: tests/interest.rs)
- Route P: nominal_rate(i, m) = j within generated p_tol = 4 * k * eps * (|j| + (|o| + scale) * |1 + j/m| / (1 + i)), i = o rounded to the type; skip the inverse if i rounds to -1; every err: row gives its error. Forward rounding is amplified by the inverse derivative near -1. (test: tests/interest.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 40 | 2 | 4.768e-1 |
| f32 | 40 | 2 | 3.401e-1 |

Report rows: f64 40, f32 40; report errors: f64 2, f32 2

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
