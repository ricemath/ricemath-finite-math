# Compute compound interest, effective annual rate and doubling time

Compute the balance after compound interest (`compound_amount`, `continuous_amount`), simple interest (`simple_interest`), the effective annual rate from the nominal rate or APR to EAR (`effective_rate`, `nominal_rate`), and the time to double money (`time_to_multiple`, the rule of 72 made exact).

## Compute a balance, the effective rate and the doubling time

```rust
use ricemath_finite_math::Error;

fn main() -> Result<(), Error> {
    use ricemath_finite_math::{
        compound_amount, effective_rate, nominal_rate, simple_interest, time_to_multiple,
    };
    let principal = 1000.0_f64; // currency units
    let apr = 0.06; // nominal rate per year, as a fraction
    let amount = compound_amount(principal, apr, 12, 1.0)?; // monthly, one year
    let ear = effective_rate(apr, 12)?;
    let back = nominal_rate(ear, 12)?;
    let doubling = time_to_multiple(0.07, 2.0)?; // periods (years) at 7 % per period
    let earned = simple_interest(principal, apr, 2.0)?; // interest only, two years
    println!("Balance: {amount}; EAR: {ear}; doubling time: {doubling}; simple: {earned}");
    assert!((amount - principal * (1.0 + ear)).abs() <= 64.0 * f64::EPSILON * amount);
    assert!((back - apr).abs() <= 64.0 * f64::EPSILON * apr);
    assert!(doubling > 10.0 && doubling < 11.0);
    assert!(matches!(
        effective_rate(apr, 0),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}
```

The example prints the balance in currency units, the effective annual rate as a fraction per year, and the doubling time in periods.

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `principal` | Money | Finite | `InvalidInput` |
| `annual_rate`, `nominal_rate` | Fraction per year | Finite; `rate / periods_per_year > -1` | `InvalidInput` |
| `effective_rate` (input of `nominal_rate`) | Fraction per year | Finite, > -1 | `InvalidInput` |
| `periods_per_year` | Count | At least 1 | `InvalidInput` |
| `years`, `time` | Years, or the unit of `rate` | Finite, >= 0 | `InvalidInput` |
| `rate`, `multiple` (`time_to_multiple`) | Fraction per period; ratio | Rate finite, > -1; multiple finite, > 0 | `InvalidInput` |

Pass a decimal rate: 0.06 is 6 %. `continuous_amount` takes a continuous annual rate and any finite value.

## Handle errors

Use `?` to propagate errors. `InvalidInput` names the input to correct. `NoValue` means the result is not finite, or, for `time_to_multiple`, that the rate is 0. Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

Measured maxima from the [validation report](../validation-report.json), in units of `eps * scale`, for `f64` and `f32`: `simple_interest` 0.1907 and 0.05402; `compound_amount` 0.5477 and 0.4162; `continuous_amount` 0.4638 and 0.1321; `effective_rate` 0.4768 and 0.3401; `nominal_rate` 0.4768 and 0.4457; `time_to_multiple` 0.2544 and 0.1357. These are observed errors against mpmath at 80 digits, not universal bounds. See the [compound amount spec](../../spec/compound_amount.yaml) and the [effective rate spec](../../spec/effective_rate.yaml).

## Pitfalls

Do not pass an effective rate where a nominal rate is expected. Do not pass months as years; use `periods_per_year` of 12 and `years` for time. `compound_amount` returns principal plus interest, and `simple_interest` returns interest alone. `time_to_multiple` can return a negative value when the rate is negative and the multiple is above 1. A multiple of 2 gives the doubling time.

## Related

Use [`annuity_pv` and `annuity_fv`](annuity-and-perpetuity.md) for repeated payments and [`rate`](interest-rate-and-number-of-periods.md) to solve for a rate. See the [function index](../../README.md#function-index).
