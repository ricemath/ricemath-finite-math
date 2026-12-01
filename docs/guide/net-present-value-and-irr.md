# Compute net present value and internal rate of return

Compute net present value (NPV, money), internal rate of return (IRR), and modified internal rate of return (MIRR, fractions per period) for equally spaced cash flows with `npv`, `irr`, and `mirr`. These discounted cash flow functions follow numpy-financial's time-zero convention.

## Compute investment value and rates of return

```rust
fn main() -> Result<(), Error> {
    use ricemath_finite_math::{Error, irr, mirr, npv};
    let values = [-200.0_f64, 220.0]; // currency units at years 0 and 1
    let discount = 0.01; // fraction per year
    let value = npv(discount, &values)?;
    let internal = irr(&values)?;
    let modified = mirr(&values, discount, discount)?;
    println!("NPV: {value}; IRR/year: {internal}; MIRR/year: {modified}");
    assert!(value > 0.0);
    assert!(npv(internal, &values)?.abs() <= 256.0 * f64::EPSILON * 220.0);
    assert!(matches!(irr(&[100.0_f64, 50.0]), Err(Error::NoSolution { .. })));
    Ok(())
}
```

Import `ricemath_finite_math::Error` above `main` to run this standalone. The example prints NPV in currency units and both returns as fractions per year.

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `values` | Money at equal intervals | All finite; at least one for NPV, two for IRR/MIRR | `InvalidInput` |
| `rate` (NPV) | Fraction per interval | Finite, > -1 | `InvalidInput` |
| `finance_rate` (MIRR) | Fraction per interval | Finite, > -1 | `InvalidInput` |
| `reinvest_rate` (MIRR) | Fraction per interval | Finite, > -1 | `InvalidInput` |

Use one currency. Payments are negative and receipts positive. IRR and MIRR need both signs.

## Handle errors

Use `?` to propagate errors. Correct the input named by `InvalidInput`. On `NoSolution`, check for both positive and negative flows; IRR also needs a root that the search grid can find. On `NoValue`, the calculation has no finite result; reconsider magnitudes and rates. Include a fallback arm when matching the non-exhaustive `Error` enum. The example explicitly checks the one-sign failure case.

## Accuracy

Measured maxima from the [validation report](../validation-report.json), in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `npv` | 0.1933 | 0.1106 |
| `irr` | 0.1790 | 0.3236 |
| `mirr` | 1.413 | 0.7627 |

`eps` is machine epsilon; `scale` is the fixture's condition scale. These are observed errors against mpmath at 80 digits, not universal bounds. See the [NPV](../../spec/npv.yaml), [IRR](../../spec/irr.yaml), and [MIRR](../../spec/mirr.yaml) specs.

## Pitfalls

`values[0]` occurs now and is not discounted. Keep zero entries to preserve time positions. Rates must match the interval; there are no date or day-count inputs. NPV supports zero rate and then sums the flows. IRR searches in `ln(1+r)` from -40 to 14, refining the first sign change on either side of zero and choosing the smallest absolute rate found. Two roots in one grid cell can be missed. Its selection rule differs from numpy-financial's root filtering. Cancellation can make NPV small relative to the flows; prefer `f64` over `f32` when that matters. MIRR uses separate financing and reinvestment rates.

## Related

Use [`pmt`, `fv`, and `pv`](loan-payment-future-value-present-value.md) for level payments and [`rate`](interest-rate-and-number-of-periods.md) for the rate of a level-payment equation. See the [function index](../../README.md#function-index).
