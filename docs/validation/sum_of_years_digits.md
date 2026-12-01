# sum_of_years_digits
Signature: pub fn sum_of_years_digits<T: Float>(cost: T, salvage: T, life: u32, period: u32) -> Result<T, Error>

Depreciation for teaching: straight line, declining balance, double declining balance and sum of the years' digits.

Computes depreciation for a specified period using the sum of the years digits method.

Formula: `dep_k = (cost - salvage) * (life - k + 1) * 2 / (life * (life + 1))`

Input rules: `as declining_balance`

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows sum_of_years_digits; |y - o| <= k * eps * scale (test: tests/depreciation.rs)
- Route S: generator check, not in the closed form: (cost - salvage) * (life - k + 1) / (1 + 2 + ... + life), the sum made by a loop (test: tests/depreciation.rs)
- Route P: the sum over the periods is cost - salvage within 4 * k * eps * life * cost; every err: row gives its error (test: tests/depreciation.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 13 | 5 | 2.560e-1 |
| f32 | 13 | 5 | 3.840e-1 |

Report rows: f64 13, f32 13; report errors: f64 5, f32 5

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
