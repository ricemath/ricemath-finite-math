# total_interest
Signature: pub fn total_interest<T: Float>(rate: T, nper: u32, principal: T) -> Result<T, Error>

A loan amortization schedule as an iterator with no allocation, and its totals.

Computes the total interest paid over the loan.

Formula: `total interest = nper * payment - principal`

Input rules: `as schedule`

As for schedule, the rate must be finite and greater than -1, the principal must be finite, and nper must be at least 1.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows total_interest; |y - o| <= k * eps * scale (test: tests/amortization.rs)
- Route S: generator check, not in the closed form: the sum of the interest parts of the period-by-period recurrence (test: tests/amortization.rs)
- Route P: total_interest + principal = total_paid within 4 * k * eps * scale; every err: row gives its error (test: tests/amortization.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 31 | 1 | 7.886e-1 |
| f32 | 31 | 1 | 5.300e-1 |

Report rows: f64 31, f32 31; report errors: f64 1, f32 1

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
