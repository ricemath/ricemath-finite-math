# nominal_rate
Signature: pub fn nominal_rate<T: Float>(effective_rate: T, periods_per_year: u32) -> Result<T, Error>

Simple, compound and continuous interest, effective and nominal annual rates, and the time to reach a multiple.

Converts an effective annual rate to a nominal annual rate for the given compounding frequency.

Formula: `nominal = m * ((1 + i)^(1/m) - 1) = m * exp_m1(ln_1p(i)/m)`

Input rules: `I2 (effective_rate), I4 (m >= 1, name periods_per_year)`

The indicated rate must be greater than -1. Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows nominal_rate; |y - o| <= k * eps * scale (test: tests/interest.rs)
- Route S: generator check, not in the closed form: m * (mpmath.root(1 + i, m) - 1) at 140 digits (test: tests/interest.rs)
- Route P: effective_rate(nominal_rate(i, m), m) = i within 4 * k * eps * scale; every err: row gives its error (test: tests/interest.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 37 | 2 | 4.768e-1 |
| f32 | 37 | 2 | 4.457e-1 |

Report rows: f64 37, f32 37; report errors: f64 2, f32 2

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
