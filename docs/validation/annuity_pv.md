# annuity_pv
Signature: pub fn annuity_pv<T: Float>(rate: T, nper: T, payment: T, when: When) -> Result<T, Error>

Annuities (ordinary and due), the growing annuity, perpetuities and the sinking fund payment (textbook sign convention: amounts are positive).

Computes the present value of equal payments made at the beginning or end of each period.

Formula: `pv = payment * (1 + rate*w) * (1 - (1+rate)^-nper) / rate = payment * (1 + rate*w) * -exp_m1(-nper*ln_1p(rate)) / rate; rate = 0: payment * nper`

Input rules: `I1, I2 (rate), I3 (nper >= 0)`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1. The indicated time, count, amount or tolerance must satisfy the bounds stated above.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows annuity_pv; |y - o| <= k * eps * scale (test: tests/annuity.rs)
- Route S: generator check, not in the closed form: the direct sum of the discounted payments, period by period (test: tests/annuity.rs)
- Route P: annuity_pv = -pv(rate, nper, payment, 0, when) of the tvm module within the route O bounds of both; every err: row gives its error (test: tests/annuity.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 39 | 3 | 3.303e-1 |
| f32 | 39 | 3 | 3.064e-1 |

Report rows: f64 39, f32 39; report errors: f64 3, f32 3

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
