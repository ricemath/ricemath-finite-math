# Compute loan payment, future value and present value

Compute a loan payment (PMT), future value (FV), or present value (PV) in one currency with `pmt`, `fv`, and `pv`. These time value of money functions use numpy-financial's sign and payment timing rules.

## Compute a payment and recover the loan amount

```rust
fn main() -> Result<(), Error> {
    use ricemath_finite_math::{Error, When, fv, pmt, pv};
    let rate = 0.01_f64; // fraction per month
    let months = 12.0;
    let principal = 1000.0; // currency units received
    let payment = pmt(rate, months, principal, 0.0, When::End)?;
    let present = pv(rate, months, payment, 0.0, When::End)?;
    let future = fv(rate, months, payment, principal, When::End)?;
    println!("Payment/month: {payment}; present: {present}; future: {future}");
    assert!(payment < 0.0);
    assert!((present - principal).abs() <= 64.0 * f64::EPSILON * principal);
    Ok(())
}
```

Import `ricemath_finite_math::Error` above `main` when running this as a standalone program. The example prints the payment, recovered present value, and residual future value in currency units.

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `rate` | Fraction per payment period | Finite, > -1 | `InvalidInput` |
| `nper` | Periods | Finite, >= 0 for FV/PV; > 0 for PMT | `InvalidInput` |
| `pmt` | Money per period | Any finite amount (FV/PV) | `InvalidInput` |
| `pv`, `fv` | Money | Any finite amount, where supplied | `InvalidInput` |
| `when` | None | `When::End` or `When::Begin` | Enum restricts values |

Use one currency throughout. Received money is positive; money paid out is negative.

## Handle errors

Propagate errors with `?`, as above, or match `Error::InvalidInput { name, reason }` to identify an input to correct. `Error::NoValue { reason }` means the calculation has no finite result, including overflow; revise the amounts or horizon. `Error` is non-exhaustive, so include a fallback arm when matching.

## Accuracy

Measured maxima from the [validation report](../validation-report.json), in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `pmt` | 0.6570 | 0.5030 |
| `fv` | 0.5689 | 0.4257 |
| `pv` | 0.6400 | 0.5840 |

Here `eps` is the type's machine epsilon and `scale` is the fixture's condition scale. These are observed errors against mpmath at 80 digits, not bounds for all inputs. Input rules and validation routes: [PMT spec](../../spec/pmt.yaml), [FV spec](../../spec/fv.yaml), [PV spec](../../spec/pv.yaml).

## Pitfalls

Use a fractional rate per payment period, not an annual percentage. `When::Begin` means payment before interest; `When::End` means after interest. Zero rate is supported. At zero periods FV/PV still have values, but PMT is invalid. `f32` has less precision than `f64`; neither type rounds to cents. Stable `ln_1p` and `exp_m1` forms handle rates near zero.

## Related

Use [`rate` and `nper`](interest-rate-and-number-of-periods.md) to solve for rate or duration. Use [`schedule`, `ipmt`, and `ppmt`](loan-amortization-schedule.md) for balances and payment parts. See the [function index](../../README.md#function-index) for all signatures and units.
