# Compute annuity present value, annuity due, perpetuity and sinking fund payment

Compute the present value and future value of an ordinary annuity or annuity due (`annuity_pv`, `annuity_fv`), a growing annuity (`growing_annuity_pv`), a perpetuity (`perpetuity`, `growing_perpetuity`), and the deposit per period that reaches a target amount (`sinking_fund_payment`). Amounts are positive in these functions.

## Compute annuity values and a sinking fund deposit

```rust
use ricemath_finite_math::Error;

fn main() -> Result<(), Error> {
    use ricemath_finite_math::{
        annuity_fv, annuity_pv, perpetuity, sinking_fund_payment, When,
    };
    let rate = 0.005_f64; // per month, as a fraction
    let months = 360.0;
    let payment = 1000.0; // currency units per month
    let ordinary = annuity_pv(rate, months, payment, When::End)?;
    let due = annuity_pv(rate, months, payment, When::Begin)?;
    let target = annuity_fv(rate, months, payment, When::End)?;
    let deposit = sinking_fund_payment(rate, months, target, When::End)?;
    let forever = perpetuity(rate, payment, When::End)?;
    println!("PV: {ordinary}; due: {due}; deposit: {deposit}; perpetuity: {forever}");
    assert!((due - ordinary * (1.0 + rate)).abs() <= 256.0 * f64::EPSILON * due);
    assert!((deposit - payment).abs() <= 256.0 * f64::EPSILON * payment);
    assert!(forever > ordinary);
    assert!(matches!(
        perpetuity(0.0_f64, payment, When::End),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}
```

The example prints values in currency units. The perpetuity is `payment / rate`, so it is larger than any finite annuity at the same rate.

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `rate` | Fraction per period | Finite, > -1 | `InvalidInput` |
| `growth` | Fraction per period | Finite, > -1; `rate` must exceed it | `InvalidInput`, `NoValue` |
| `nper` | Periods | >= 0; > 0 for `sinking_fund_payment` | `InvalidInput` |
| `payment`, `future_value` | Money per period; money | Finite | `InvalidInput` |
| `when` | `When::End` (default) or `When::Begin` | Not used by `growing_*` | None |

`perpetuity` needs `rate > 0`. `growing_perpetuity` needs `rate > growth`.

## Handle errors

Use `?` to propagate errors. `InvalidInput` names the input to correct. `NoValue` means the result is not finite, a perpetuity rate is 0 or below, or `rate <= growth`. Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

Measured maxima from the [validation report](../validation-report.json), in units of `eps * scale`, for `f64` and `f32`: `annuity_pv` 0.3303 and 0.3064; `annuity_fv` 0.3428 and 0.2272; `growing_annuity_pv` 0.4551 and 0.3104; `perpetuity` 0 and 0.3426; `growing_perpetuity` 0 and 0.07726; `sinking_fund_payment` 0.3045 and 0.3977. These are observed errors against mpmath at 80 digits, not universal bounds. See the [annuity PV spec](../../spec/annuity_pv.yaml) and the [sinking fund spec](../../spec/sinking_fund_payment.yaml).

## Pitfalls

Annuity functions take positive amounts and return positive values. The sign rule of [`pv` and `fv`](loan-payment-future-value-present-value.md) does not apply. The first payment of a growing annuity is at the end of period 1. Rate, `nper` and payment must use the same period.

## Related

Use [`pmt`](loan-payment-future-value-present-value.md) for a loan payment with the sign rule and [`schedule`](loan-amortization-schedule.md) for the interest and principal parts. See the [function index](../../README.md#function-index).
