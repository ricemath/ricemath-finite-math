# growing_perpetuity
Signature: pub fn growing_perpetuity<T: Float>(rate: T, growth: T, payment: T) -> Result<T, Error>

Annuities (ordinary and due), the growing annuity, perpetuities and the sinking fund payment (textbook sign convention: amounts are positive).

Computes the present value of payments that grow at a constant rate and continue indefinitely.

Formula: `pv = payment / (rate - growth)`

Input rules: `I1, I2 (rate, growth); NoValue when rate <= growth`

Float inputs must be finite; NaN and infinity are refused. The indicated rate must be greater than -1.

## Sources

- source: A standard textbook formula of finite mathematics (no textbook was read for the seed).; locator: missing; read: none

## Validation routes

- Route O: mpmath at 80 digits from the formula, tests/fixtures/finite.tsv and finite_f32.tsv, rows growing_perpetuity; |y - o| <= k * eps * scale (test: tests/annuity.rs)
- Route S: generator check, not in the closed form: mpmath nsum of the infinite series payment*(1+g)^(t-1)/(1+r)^t (test: tests/annuity.rs)
- Route P: growth = 0 gives perpetuity(rate, payment, End) within 4 * k * eps * scale; every err: row gives its error (test: tests/annuity.rs)

## Fixture rows

| type | fixture rows | error rows | largest error / tol |
| --- | --- | --- | --- |
| f64 | 26 | 3 | 2.893e-1 |
| f32 | 26 | 3 | 1.626e-1 |

Report rows: f64 26, f32 26; report errors: f64 3, f32 3

The table copies max_o_err from docs/validation-report.json verbatim. Its units are eps * scale, as defined in tests/common/mod.rs; the route O bound is k * eps * scale. Error rows expect the named error and have no numerical error measurement.

## Limits

None stated in the spec.
