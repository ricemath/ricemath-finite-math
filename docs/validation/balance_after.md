# balance_after
Signature: pub fn balance_after<T: Float>(rate: T, nper: u32, principal: T, k: u32) -> Result<T, Error>

A loan amortization schedule as an iterator with no allocation, and its totals.

Computes the remaining loan balance after the specified number of payments.

Formula: `B_k = principal * (1+rate)^k * ((1+rate)^(nper-k) - 1) / ((1+rate)^nper - 1); rate = 0: principal * (nper - k) / nper; B_nper = 0 exactly`

Input rules: `as schedule, and I4 (k <= nper, name k)`

As for schedule, the rate must be finite and greater than -1, the principal must be finite, and nper must be at least 1.

Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows balance_after; |y - o| <= k * eps * scale (test: tests/amortization.rs)
- Route S: generator check, not in the closed form: the period-by-period recurrence at 80 digits (test: tests/amortization.rs)
- Route P: balance_after(k) equals the balance of item k of schedule within 2 * k * eps * scale; every err: row gives its error (test: tests/amortization.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 48 | 2 | 7.536e-1 |
| f32 | 48 | 2 | 1.027e0 |

Report rows: f64 48, f32 48; report errors: f64 2, f32 2

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
