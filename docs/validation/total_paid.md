# total_paid
Signature: pub fn total_paid<T: Float>(rate: T, nper: u32, principal: T) -> Result<T, Error>

A loan amortization schedule as an iterator with no allocation, and its totals.

Computes the total of all loan payments.

Formula: `total paid = nper * payment`

Input rules: `as schedule`

As for schedule, the rate must be finite and greater than -1, the principal must be finite, and nper must be at least 1.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows total_paid; |y - o| <= k * eps * scale (test: tests/amortization.rs)
- Route S: generator check, not in the closed form: the sum of the interest parts plus the principal (test: tests/amortization.rs)
- Route P: total_paid = nper * pmt magnitude of tvm::pmt(rate, nper, principal, 0, End) within 4 * k * eps * scale; every err: row gives its error (test: tests/amortization.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 31 | 1 | 7.670e-1 |
| f32 | 31 | 1 | 4.604e-1 |

Report rows: f64 31, f32 31; report errors: f64 1, f32 1

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
