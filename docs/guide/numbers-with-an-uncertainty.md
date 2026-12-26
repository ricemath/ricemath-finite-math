# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#vb)

## When to use it

Use a number with an uncertainty when an input comes from a measurement or an estimate and you want to know how much the result can change. A rate of 1 % that is really 1 % plus or minus 0.2 % is an example.

If you only need a result for exact inputs, skip this page. The plain calls do all the work and stay as they are.

## Without uncertainty nothing changes

The plain call keeps its signature, its type hints, its error messages and its return type. The result has the same bits as before. It is no slower. There is no new argument, and there is nothing more to install.

An uncertain call is a different call. You choose it by giving a measured number, so a plain call never pays for it.

## What `std_dev` means

A measured number is a pair: a value and a `std_dev`, the standard deviation. A `std_dev` has the unit of its value. For a temperature it is a difference. A `std_dev` of 0 means that the input is exact. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

The result has the same value, to the bit, as the plain call. Its `std_dev` is the square root of the sum over all pairs `i` and `j` of `g[i] g[j] u[i] u[j] r[i][j]`. Here `g` are the partial derivatives of the result, `u` are the standard deviations of the inputs, and `r` is the correlation matrix. When you give no matrix, the inputs are independent, and `r` is the identity matrix. When all inputs are exact, the result `std_dev` is 0.

The method is first order. It uses the slope at the nominal point. For a large `std_dev`, or a bent curve, the true spread can differ.

## One example, in each language

The most used function is `pmt`, the loan payment. The plain call comes first. The uncertain call has one measured number for the rate: value 0.01 and `std_dev` 0.002. The other inputs stay as they were. Give the same inputs in the same order.

Rust, plain and uncertain:

```rust
use ricemath_finite_math::{When, pmt, tvm::pmt_u, uncertain::Measured};

fn main() {
    let plain: f64 = pmt(0.01, 12.0, 1000.0, 0.0, When::End).unwrap();
    let rate = Measured::new(0.01_f64, 0.002).unwrap();
    let measured = pmt_u(
        rate,
        Measured::exact(12.0),
        Measured::exact(1000.0),
        Measured::exact(0.0),
        When::End,
    )
    .unwrap();
    println!("plain: {plain}");
    println!("uncertain: {measured}");
}
```

The example prints:

```text
plain: -88.8487886783417
uncertain: -88.8487886783417 +/- 1.1227414279648855
```

Python, plain and uncertain (`rate` is a measured number):

```python
plain = fm.fv(0.05, 10, -100, -1000)
measured = fm.fv(rate, 10, -100, -1000)
```

Java, plain and uncertain:

```java
double plain = FiniteMath.pmt(0.06 / 12, 360, 200000.0, 0.0, When.END);
UncertainResult measured = FiniteMath.pmt(
        new Measured(0.06 / 12, 0.0002), Measured.exact(360),
        new Measured(200000.0, 1000.0), Measured.exact(0.0), When.END);
```

C#, plain and uncertain:

```csharp
double plain = Calc.Pmt(0.06 / 12, 360, 200000.0, 0.0, When.End);
MeasuredResult measured = Calc.Pmt(
    new Measured(0.06 / 12, 0.0005), Measured.Exact(360.0),
    Measured.Exact(200000.0), Measured.Exact(0.0), When.End);
```

JavaScript, plain and uncertain. The inputs count as independent here:

```js
const plain = f64.simpleInterest(1000, 0.05, 2);
const measured = f64.simpleInterest({ value: 1000, stdDev: 10 }, { value: 0.05, stdDev: 0.01 }, { value: 2, stdDev: 0.1 });
```

R, plain and uncertain:

```r
fv(0.05, 10, -100, -1000)
fv(rate_measured, 10, -100, -1000)
```

Perl and MATLAB also count the inputs as independent. See their pages for the call. For the other languages, see the page of your language.

## A warning

A value that is close to its limit gives a warning, and not a failure. The warning is `near_limit`. It means that the nominal value plus or minus 2 standard deviations leaves the range of an input. You get the full result and a warning that names the input. A nominal value outside the range is an error, as in the plain call.

In Rust the warning is part of the result. Here the rate is 0.01 and its `std_dev` is 0.6:

```text
uncertain: -88.8487886783417 +/- 336.8224283894656 (warning: near_limit: rate)
```

In Python it is a `NearLimitWarning`. In R it is a condition of class `near_limit`. In Java it is in `warnings()`. In C# it is in `Warnings`, and `ToString()` shows it.

Near a corner, where the formula changes, the result also has the `near_limit` warning. The `std_dev` that you get is the larger one: the library takes the step of the value across the corner and adds it to the `std_dev`.

## An output that is unavailable

At a jump, where the value changes by a step that is larger than the `std_dev` can cover, there is no correct `+/-`. That output is unavailable, and the call gives the reason. The other outputs are normal. A function with one output gives an error.

What to do: move the input away from the jump, or use the plain call and test the inputs on both sides of the jump yourself.

## Correlated inputs

Two inputs can have a link, for example two amounts that come from one source. Give the correlation matrix, or the covariance, where the language lets you. The variance is the sum above. With a positive link, the result `std_dev` of a sum is larger than for independent inputs. A matrix with a diagonal other than 1, or one that is not symmetric, gives an error.

## Related

See [functions](../pages/functions.md) for the uncertain form of each function. Each language page has its own section.

## Release notes

- **0.1.2:** numbers with an uncertainty are in the libraries. Plain calls do not change.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The `Measured` type is shared by the ricemath libraries (`ricemath_core::measured`): a measured value of one library goes into a `_u` function of another with no conversion.
