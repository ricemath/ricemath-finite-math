# schedule
Signature: pub fn schedule<T: Float>(rate: T, nper: u32, principal: T) -> Result<Schedule<T>, Error>

A loan amortization schedule as an iterator with no allocation, and its totals.

Produces each loan payment with its interest, principal, and remaining balance.

Formula: `payment = principal * rate / (1 - (1+rate)^-nper) (rate = 0: principal/nper); interest_k = rate * B_(k-1); principal_k = payment - interest_k; B_k = principal * (1+rate)^k * ((1+rate)^(nper-k) - 1) / ((1+rate)^nper - 1); the last item has principal = B_(nper-1), payment = B_(nper-1) + interest and balance exactly 0`

Input rules: `I2 (rate), I1 (principal), I4 (nper >= 1); the iterator gives exactly nper items. Textbook sign convention: principal and payment are positive`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1. Integer inputs and the relation between cost and salvage must satisfy the bounds stated above where applicable.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows schedule; |y - o| <= k * eps * scale (test: tests/amortization.rs)
- Route S: generator check, not in the closed form: the period-by-period recurrence B_k = B_(k-1) + interest_k - payment at 80 digits (test: tests/amortization.rs)
- Route P: each item: interest + principal = payment within 4 * k * eps * scale; the balance of the last item is exactly 0; the sum of the principal parts is the principal within 4 * k * eps * nper * scale; every err: row gives its error (test: tests/amortization.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 43 | 3 | 7.536e-1 |
| f32 | 43 | 3 | 1.027e0 |

Report rows: f64 43, f32 43; report errors: f64 3, f32 3

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
