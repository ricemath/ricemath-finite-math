# Compute depreciation: straight line, declining balance, double declining balance and sum of the years' digits

Compute the depreciation expense of one period for an asset with `straight_line`, `declining_balance`, `double_declining_balance` (DDB) and `sum_of_years_digits` (SYD). Each function returns the expense in money for the period you ask for, without rounding to a currency unit.

## Compute the expense of each method

```rust
use ricemath_finite_math::Error;

fn main() -> Result<(), Error> {
    use ricemath_finite_math::{
        declining_balance, double_declining_balance, straight_line, sum_of_years_digits,
    };
    let cost = 10_000.0_f64; // currency units
    let salvage = 1_000.0;
    let life = 5; // periods
    let level = straight_line(cost, salvage, life)?;
    let mut syd_total = 0.0;
    let mut ddb_total = 0.0;
    for period in 1..=life {
        syd_total += sum_of_years_digits(cost, salvage, life, period)?;
        ddb_total += double_declining_balance(cost, salvage, life, period)?;
    }
    let first = declining_balance(cost, salvage, life, 1)?;
    println!("SL: {level}; DB first: {first}; SYD total: {syd_total}; DDB total: {ddb_total}");
    assert!((level * 5.0 - 9_000.0).abs() <= 16.0 * f64::EPSILON * cost);
    assert!((syd_total - 9_000.0).abs() <= 256.0 * f64::EPSILON * cost);
    assert!(ddb_total <= 9_000.0 + 256.0 * f64::EPSILON * cost);
    assert!(matches!(
        straight_line(cost, salvage, 0),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}
```

The example prints amounts in currency units. The straight line and SYD expenses add up to cost minus salvage. DDB stops at the salvage value.

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `cost` | Money | Finite, >= salvage | `InvalidInput` |
| `salvage` | Money | Finite, 0 <= salvage <= cost | `InvalidInput` |
| `life` | Periods | Integer, >= 1 | `InvalidInput` |
| `period` | Period number, starting at 1 | Integer, 1 to `life` | `InvalidInput` |

Use one currency. The result is the expense of that period, not the total so far.

## Handle errors

Use `?` to propagate errors. `InvalidInput` names the input to correct, for example a `period` above `life`. Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

Measured maxima from the [validation report](../validation-report.json), in units of `eps * scale`, for `f64` and `f32`: `straight_line` 0 and 0.125; `declining_balance` 0.4377 and 0.2665; `double_declining_balance` 0.4768 and 0.4874; `sum_of_years_digits` 0.256 and 0.384. These are observed errors against mpmath at 80 digits, not universal bounds. See the [straight line spec](../../spec/straight_line.yaml) and the [DDB spec](../../spec/double_declining_balance.yaml).

## Pitfalls

Periods start at 1, not 0. `declining_balance` does not round its rate as the Excel DB function does. DDB uses the rate `2 / life` and caps each expense so that the book value does not fall below salvage; it does not switch to straight line. Call a function once per period to build a table.

## Related

Use [`schedule`](loan-amortization-schedule.md) for loan balances and [`npv`](net-present-value-and-irr.md) to discount the tax effect of an expense. See the [function index](../../README.md#function-index).
