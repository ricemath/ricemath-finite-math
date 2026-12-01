# growing_annuity_pv
Signature: pub fn growing_annuity_pv<T: Float>(rate: T, growth: T, nper: T, payment: T) -> Result<T, Error>

Annuities (ordinary and due), the growing annuity, perpetuities and the sinking fund payment (textbook sign convention: amounts are positive).

Computes the present value of a finite series of payments that grow at a constant rate.

Formula: `pv = payment * (1 - ((1+g)/(1+r))^n) / (r - g) = payment * -exp_m1(n * ln_1p((g - r)/(1 + r))) / (r - g); r = g: payment * n / (1 + r). The first payment is at the end of period 1`

Input rules: `I1, I2 (rate, growth), I3 (nper >= 0)`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1. The indicated time, count, amount or tolerance must satisfy the bounds stated above.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows growing_annuity_pv; |y - o| <= k * eps * scale (test: tests/annuity.rs)
- Route S: generator check, not in the closed form: the direct sum of payment*(1+g)^(t-1)/(1+r)^t for t = 1..n (test: tests/annuity.rs)
- Route P: growth = 0 gives annuity_pv(rate, nper, payment, End) within 4 * k * eps * scale; every err: row gives its error (test: tests/annuity.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 20 | 2 | 4.551e-1 |
| f32 | 20 | 2 | 3.104e-1 |

Report rows: f64 20, f32 20; report errors: f64 2, f32 2

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
