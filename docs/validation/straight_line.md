# straight_line
Signature: pub fn straight_line<T: Float>(cost: T, salvage: T, life: u32) -> Result<T, Error>

Depreciation for teaching: straight line, declining balance, double declining balance and sum of the years' digits.

Computes the equal depreciation charge for each year of the asset life.

Formula: `depreciation per period = (cost - salvage) / life`

Input rules: `I3 (cost > 0, salvage >= 0), salvage <= cost (name salvage), I4 (life >= 1)`

The indicated time, count, amount or tolerance must satisfy the bounds stated above. Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows straight_line; |y - o| <= k * eps * scale (test: tests/depreciation.rs)
- Route S: generator check, not in the closed form: cost/life - salvage/life (test: tests/depreciation.rs)
- Route P: life * straight_line = cost - salvage within 4 * k * eps * scale; every err: row gives its error (test: tests/depreciation.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 26 | 3 | 3.096e-1 |
| f32 | 26 | 3 | 1.733e-1 |

Report rows: f64 26, f32 26; report errors: f64 3, f32 3

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
