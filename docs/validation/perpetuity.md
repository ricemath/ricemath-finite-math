# perpetuity
Signature: pub fn perpetuity<T: Float>(rate: T, payment: T, when: When) -> Result<T, Error>

Annuities (ordinary and due), the growing annuity, perpetuities and the sinking fund payment (textbook sign convention: amounts are positive).

Computes the present value of equal payments that continue indefinitely.

Formula: `pv = payment * (1 + rate*w) / rate`

Input rules: `I1, I2 (rate); NoValue when rate <= 0`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows perpetuity; |y - o| <= k * eps * scale (test: tests/annuity.rs)
- Route S: generator check, not in the closed form: mpmath nsum of the infinite series of discounted payments (test: tests/annuity.rs)
- Route P: perpetuity is the limit of annuity_pv: annuity_pv(rate, n) rises to perpetuity(rate) as n grows (n = 10, 100, 1000); every err: row gives its error (test: tests/annuity.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 31 | 5 | 2.968e-1 |
| f32 | 31 | 5 | 3.426e-1 |

Report rows: f64 31, f32 31; report errors: f64 5, f32 5

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
