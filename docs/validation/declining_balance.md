# declining_balance
Signature: pub fn declining_balance<T: Float>(cost: T, salvage: T, life: u32, period: u32) -> Result<T, Error>

Depreciation for teaching: straight line, declining balance, double declining balance and sum of the years' digits.

Computes depreciation for a specified period using a constant declining balance rate.

Formula: `d = 1 - (salvage/cost)^(1/life) = -exp_m1(ln(salvage/cost)/life); depreciation of period k = cost * (salvage/cost)^((k-1)/life) * d; salvage = 0: cost in period 1, 0 after. No rounding of d (Excel DB rounds d to 3 digits; this crate does not)`

Input rules: `as straight_line, and I4 (1 <= period <= life, name period)`

As for straight_line, cost and salvage must be finite, cost must be positive, salvage must lie between 0 and cost, and life must be at least 1.

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows declining_balance; |y - o| <= k * eps * scale (test: tests/depreciation.rs)
- Route S: generator check, not in the closed form: the book value loop: book = book - book * d, with d = 1 - root(salvage/cost, life) (test: tests/depreciation.rs)
- Route P: the sum over the periods is cost - salvage within 4 * k * eps * life * cost; every err: row gives its error (test: tests/depreciation.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 25 | 5 | 4.377e-1 |
| f32 | 25 | 5 | 2.665e-1 |

Report rows: f64 25, f32 25; report errors: f64 5, f32 5

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
