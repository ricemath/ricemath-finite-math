# Compute interest rate and number of periods

Compute an interest rate (RATE, fraction per payment period) or number of periods (NPER) with `rate` and `nper`. They solve the numpy-financial time value of money equation for a level payment and a target future value.

## Compute a rate and repayment duration

```rust
fn main() -> Result<(), Error> {
    use ricemath_finite_math::{Error, When, nper, pmt, rate};
    let monthly = 0.01_f64; // fraction per month
    let months = 12.0;
    let principal = 1000.0; // currency units
    let payment = pmt(monthly, months, principal, 0.0, When::End)?;
    let solved_rate = rate(months, payment, principal, 0.0, When::End)?;
    let periods = nper(monthly, payment, principal, 0.0, When::End)?;
    println!("Rate/month: {solved_rate}; months: {periods}");
    assert!((periods - months).abs() <= 64.0 * f64::EPSILON * months);
    assert!(solved_rate > 0.0);
    Ok(())
}
```

Import `ricemath_finite_math::Error` above `main` to run this standalone. The printed rate is a fraction per month, and the duration is in months.

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `rate` (NPER only) | Fraction per period | Finite, > -1 | `InvalidInput` |
| `nper` (RATE only) | Periods | Finite, > 0 | `InvalidInput` |
| `pmt` | Money per period | Any finite amount | `InvalidInput` |
| `pv`, `fv` | Money | Any finite amount | `InvalidInput` |
| `when` | None | `When::End` or `When::Begin` | Enum restricts values |

Cash received is positive; cash paid out is negative. The target `fv` is an input to both functions.

## Handle errors

Use `?` to propagate errors. Correct the named input on `InvalidInput`. NPER returns `NoValue` for a zero denominator, an invalid real logarithm, or a nonfinite result; at zero rate the payment must be nonzero. RATE returns `NoSolution` if the search grid finds no root, and `NoValue` for a nonfinite returned rate. Recheck cash flow signs and whether the target can be reached. Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

Measured maxima from the [validation report](../validation-report.json), in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `nper` | 0.4702 | 0.5113 |
| `rate` | 0.2745 | 0.2976 |

`eps` is machine epsilon; `scale` is the fixture's condition scale. These are observed errors against mpmath at 80 digits, not universal bounds. See the [NPER spec](../../spec/nper.yaml) and [RATE spec](../../spec/rate.yaml).

## Pitfalls

NPER may return a fractional period; it does not round to a payment count. Match the rate's time unit to the payment interval. RATE searches in `ln(1+r)` from -40 to 14 and refines the first sign change on each side of zero, selecting the smallest absolute rate found. Two roots within one grid cell may be missed. This differs from numpy-financial's Newton iteration. Prefer `f64` when `f32` input rounding could change a small residual. Zero rate is supported.

## Related

Use [`pmt`, `fv`, and `pv`](loan-payment-future-value-present-value.md) when rate and duration are known. Use [`irr`](net-present-value-and-irr.md) for unequal periodic cash flows. See the [function index](../../README.md#function-index).
