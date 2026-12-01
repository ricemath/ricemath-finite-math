# double_declining_balance
Signature: pub fn double_declining_balance<T: Float>(cost: T, salvage: T, life: u32, period: u32) -> Result<T, Error>

Depreciation for teaching: straight line, declining balance, double declining balance and sum of the years' digits.

Computes depreciation for a specified period using twice the straight line rate, subject to salvage value.

Formula: `book_0 = cost; dep_k = min(book_(k-1) * 2/life, max(book_(k-1) - salvage, 0)); book_k = book_(k-1) - dep_k (no change to straight line)`

Input rules: `as declining_balance`

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows double_declining_balance; |y - o| <= k * eps * scale (test: tests/depreciation.rs)
- Route S: generator check, not in the closed form: the book value loop at 80 digits (test: tests/depreciation.rs)
- Route P: the sum over the periods is at most cost - salvage plus 4 * k * eps * life * cost, and the book value never falls below salvage; every err: row gives its error (test: tests/depreciation.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 25 | 5 | 4.768e-1 |
| f32 | 25 | 5 | 4.874e-1 |

Report rows: f64 25, f32 25; report errors: f64 5, f32 5

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
