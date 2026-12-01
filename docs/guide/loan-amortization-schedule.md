# Compute a loan amortization schedule

Compute a loan amortization schedule with payment, interest, principal repaid, and remaining balance in currency units using `schedule`. Use `balance_after`, `total_interest`, and `total_paid` for individual summaries, or numpy-financial's IPMT/PPMT functions for signed payment parts.

## Compute each payment and the remaining balance

```rust
fn main() -> Result<(), Error> {
    use ricemath_finite_math::{Error, balance_after, schedule, total_interest, total_paid};
    let rate = 0.01_f64; // fraction per month
    let months = 12; // integer payment count
    let principal = 1000.0; // currency units
    for period in schedule(rate, months, principal)? {
        println!("{period:?}"); // number, payment, interest, principal, balance
    }
    let remaining = balance_after(rate, months, principal, months)?;
    let interest = total_interest(rate, months, principal)?;
    let paid = total_paid(rate, months, principal)?;
    println!("Final balance: {remaining}; total interest: {interest}; total paid: {paid}");
    assert_eq!(remaining.to_bits(), 0.0_f64.to_bits());
    assert!(paid > principal);
    Ok(())
}
```

Import `ricemath_finite_math::Error` above `main` to run this standalone. Each printed `Period` contains a period number and four money amounts. The iterator allocates nothing.

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `rate` | Fraction per period | Finite, > -1 | `InvalidInput` |
| `nper` | Payment count | `u32`, >= 1 for schedule/balance/totals | `InvalidInput` at 0 |
| `principal` | Money | Any finite amount; positive for a loan | `InvalidInput` if nonfinite |
| `k` (`balance_after`) | Payments made | `u32`, 0 through `nper` | `InvalidInput` |
| `per` (IPMT/PPMT) | Payment number | `u32`, 1 through `nper` | `InvalidInput` |
| `nper` (IPMT/PPMT) | Periods | Finite float, > 0 | `InvalidInput` |
| `pv`, `fv` (IPMT/PPMT) | Money | Any finite amount | `InvalidInput` |
| `when` (IPMT/PPMT) | None | `When::End` or `When::Begin` | Enum restricts values |

## Handle errors

Propagate `Error` with `?`. On `InvalidInput`, correct the named input. `NoValue` means a required calculation has no finite result; reconsider the amounts, rate, or horizon. Schedule construction checks the payment and interest; iteration yields `Period` values rather than `Result` items. Include a fallback when matching the non-exhaustive error enum.

## Accuracy

Measured maxima from the [validation report](../validation-report.json), in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `schedule`, `balance_after` | 0.7536 | 1.027 |
| `total_interest` | 0.7886 | 0.4294 |
| `total_paid` | 0.7670 | 0.4294 |
| `ipmt` | 0.4939 | 0.6941 |
| `ppmt` | 0.4144 | 0.4795 |

`eps` is machine epsilon; `scale` is the fixture's condition scale. These are observed errors against mpmath at 80 digits, not bounds for all loans. See the [schedule](../../spec/schedule.yaml), [balance](../../spec/balance_after.yaml), [interest total](../../spec/total_interest.yaml), [paid total](../../spec/total_paid.yaml), [IPMT](../../spec/ipmt.yaml), and [PPMT](../../spec/ppmt.yaml) specs.

## Pitfalls

The schedule uses end-of-period payments and positive amounts for positive principal. IPMT/PPMT use the cash flow sign rule: repayments of positive `pv` are negative. With `When::Begin`, the first IPMT is zero. Zero rate is supported. The last schedule payment adjusts principal to close the balance exactly at zero. Totals use the level payment formula; summing rounded schedule payments need not give the same total. No currency rounding is applied. `f32` can lose detail in balances; use `f64` if needed.

## Related

Use [`pmt`](loan-payment-future-value-present-value.md) for a single signed payment and [`rate`/`nper`](interest-rate-and-number-of-periods.md) for unknown loan terms. See the [function index](../../README.md#function-index).
