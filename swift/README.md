# ricemath-finite-math for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

## What it does

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with loans, savings, interest, the value of equipment, matrices and chances that change over time. The Swift package `RiceMathFiniteMath` gives you all of them as static functions of the type `FiniteMath`.

The package is a thin layer over the C library `ricemath_finite_math_capi`. It does no calculation of its own. Each function that can fail throws an error, so you read the result with `try`. A function has a `Double` form and a `Float` form (single precision) under the same name. A result with several parts is a `Sendable` struct, so you can pass it between threads.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. The package has no other dependency, and the manifest has no unsafe flag.

## Install

The package is not in a package index. Use it as a path dependency on the `swift/` folder of the source. Run these steps in the repository root:

1. `cargo build --release -p ricemath-finite-math-capi` makes the C library `target/release/libricemath_finite_math_capi.so`.
2. In your `Package.swift`, add the dependency `.package(path: "<path of the swift folder>")` and the product `RiceMathFiniteMath` to your target.
3. Build and test with the path of the C library: `swift build -Xlinker -L<full path of target/release> -Xlinker -rpath -Xlinker <full path of target/release>`. Use the same two linker options with `swift test` and `swift run`.

You need Swift 6 (tools version 6.0) and Cargo. The package reads the two C headers of the folder `capi/include/` by a relative path, so keep the `swift/` folder inside the source tree.

## A complete example

```swift
import Foundation
import RiceMathFiniteMath

func money(_ x: Double) -> String {
    String(format: "%.2f", x)
}

do {
    // A loan of 200000 at 6 % a year, paid every month for 30 years.
    let rate = 0.06 / 12
    let payment = try FiniteMath.pmt(rate: rate, nper: 360, pv: 200000, fv: 0)
    print("Monthly payment: " + money(payment))

    let table = try FiniteMath.schedule(rate: rate, nper: 360, principal: 200000)
    let first = table[0]
    print(
        "Payment 1: interest " + money(first.interest) + ", principal " + money(first.principal)
            + ", balance " + money(first.balance))

    let measured = try FiniteMath.pmt(
        rate: Measured(value: rate, stdDev: 0.0002), nper: .exact(360),
        pv: Measured(value: 200000, stdDev: 1000), fv: .exact(0))
    print("Measured payment: " + money(measured.value) + " +/- " + money(measured.stdDev))
    print("Note: \(measured.note)")
} catch {
    print("Unexpected error: \(error)")
}

do {
    _ = try FiniteMath.pmt(rate: -1, nper: 360, pv: 200000, fv: 0)
} catch let error as FiniteMathError {
    print("Error kind: \(error.kind)")
    print("Input: \(error.field)")
    print("Reason: \(error.reason)")
} catch {
    print("Unexpected error: \(error)")
}
```

Run it with `swift run RiceMathFiniteMathExample` and the linker options of the install steps. It prints:

```text
Monthly payment: -1199.10
Payment 1: interest 1000.00, principal 199.10, balance 199800.90
Measured payment: -1199.10 +/- 31.44
Note: 0
Error kind: invalidInput
Input: rate
Reason: must be finite and greater than -1
```

Money that you pay out is negative, so the payment is negative. A rate is a decimal for one period: 0.005 means 0.5 % a month. A period count and a rate must use the same step.

## How to read an error

A function throws a `FiniteMathError` when the library rejects an input. The error has these fields:

- `kind`: the `ErrorKind`: `invalidInput`, `lengthMismatch`, `singular`, `noValue`, `noSolution`, `nullPointer`, `panic`, `unknownError` or `invalidStdDev`.
- `field`: the name of the input that the library names, for example `rate`. It is empty when the library names none.
- `reason`: a short text.
- `position`: the place of the argument in the call of the C function, or -1.
- `function`: the name of the Swift function that failed.
- `kindName`: the name of the kind in the C library.

The error stops only the call. Your program goes on, and you can call the next function. An array of the wrong length gives `lengthMismatch` before the C library runs. A negative size gives `invalidInput`.

## How to read a result with a standard deviation and its note

When an input comes from a measurement, give it as a `Measured` value: a number and its standard deviation, in the unit of the number. Use `Measured.exact(x)` for an exact input. A function with `Measured` inputs returns a `MeasuredResult`:

- `value` is the value. It has the bits of the plain call.
- `stdDev` is the standard deviation of the result, in the unit of the result.
- `note` is 0 when there is nothing to report. Read it after every call. A note of kind 1 means that an input is close to a limit of its range: the result is given, but treat the standard deviation with care. A note of kind 2 means that the library cannot give the result: then `value` and `stdDev` are not a number.
- `noteText` is the text of the note.

A standard deviation that is negative or not finite throws an error of the kind `invalidStdDev`. The `Float` form uses `MeasuredF32` and `MeasuredResultF32`.

A function with the name ending `Propagate` takes the values, the standard deviations and, if you have it, a correlation matrix as arrays. It returns a `Propagated` value with `value`, `stdDev`, `note` and `gradient` (the partial derivatives). The calls `xnpvU` and `xirrU` return a `Measured` value. Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for notes and for correlated inputs.

## Functions

Names are in lowerCamelCase, and each input has its name as a label, for example `FiniteMath.pmt(rate:nper:pv:fv:when:)`. A `when` input is `.end` unless you say `.begin`. A whole number input is a `UInt32`. A matrix is a flat `[Double]` in row order, with its size as `Int` inputs. When you use a number with no type, Swift takes `Double`.

The C functions that this package does not have are in the file [not-in-this-package.tsv](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/not-in-this-package.tsv), each with a reason. The table has one line for each of them.

<!-- BEGIN GENERATED FUNCTIONS -->

## Function table

| Function | Inputs, with units | Result, with unit | Forms |
|---|---|---|---|
| `fv` | `rate`: Double (decimal rate per period; finite, greater than -1.); `nper`: Double (number of periods; finite, 0 or more.); `pmt`: Double (payment in each period, in your currency; finite.); `pv`: Double (amount at the start, in your currency; finite.); `when`: When (`.end` or `.begin`.) | The future value, in your currency. | Double; Float; `fvPropagate` Double with std dev; `fvPropagate` Float with std dev; Measured Double; Measured Float |
| `pv` | `rate`: Double (decimal rate per period; finite, greater than -1.); `nper`: Double (number of periods; finite, 0 or more.); `pmt`: Double (payment in each period; finite.); `fv`: Double (amount at the end; finite.); `when`: When (`.end` or `.begin`.) | The present value, in your currency. | Double; Float; `pvPropagate` Double with std dev; `pvPropagate` Float with std dev; Measured Double; Measured Float |
| `pmt` | `rate`: Double (decimal rate per period; finite, greater than -1.); `nper`: Double (number of periods; finite, greater than 0.); `pv`: Double (amount at the start; finite.); `fv`: Double (amount at the end; finite.); `when`: When (`.end` or `.begin`.) | The payment in each period, in your currency. | Double; Float; `pmtPropagate` Double with std dev; `pmtPropagate` Float with std dev; Measured Double; Measured Float |
| `nper` | `rate`: Double (decimal rate per period; finite, greater than -1.); `pmt`: Double (payment in each period; finite.); `pv`: Double (amount at the start; finite.); `fv`: Double (amount at the end; finite.); `when`: When (`.end` or `.begin`.) | The number of periods. It can have a fraction. | Double; Float; `nperPropagate` Double with std dev; `nperPropagate` Float with std dev; Measured Double; Measured Float |
| `rate` | `nper`: Double (number of periods; finite, greater than 0.); `pmt`: Double (payment in each period; finite.); `pv`: Double (amount at the start; finite.); `fv`: Double (amount at the end; finite.); `when`: When (`.end` or `.begin`.) | The rate for one period, as a decimal. | Double; Float; `ratePropagate` Double with std dev; `ratePropagate` Float with std dev; Measured Double; Measured Float |
| `ipmt` | `rate`: Double (decimal rate per period; finite, greater than -1.); `per`: UInt32 (the payment number; a whole number from 1 to `nper`.); `nper`: Double (number of periods; finite, greater than 0.); `pv`: Double (loan amount; finite.); `fv`: Double (amount left at the end; finite.); `when`: When (`.end` or `.begin`.) | The interest part of payment number `per`. | Double; Float; `ipmtPropagate` Double with std dev; `ipmtPropagate` Float with std dev; Measured Double; Measured Float |
| `ppmt` | `rate`: Double (decimal rate per period; finite, greater than -1.); `per`: UInt32 (the payment number; a whole number from 1 to `nper`.); `nper`: Double (number of periods; finite, greater than 0.); `pv`: Double (loan amount; finite.); `fv`: Double (amount left at the end; finite.); `when`: When (`.end` or `.begin`.) | The principal part of payment number `per`. | Double; Float; `ppmtPropagate` Double with std dev; `ppmtPropagate` Float with std dev; Measured Double; Measured Float |
| `simple_interest` | `principal`: Double (starting amount; finite.); `rate`: Double (decimal rate per time unit; finite.); `time`: Double (number of time units; finite, 0 or more.) | The interest earned, in your currency. | Double; Float; `simpleInterestPropagate` Double with std dev; `simpleInterestPropagate` Float with std dev; Measured Double; Measured Float |
| `compound_amount` | `principal`: Double (starting amount; finite.); `annualRate`: Double (decimal yearly rate; finite.); `periodsPerYear`: UInt32 (how many times a year interest is added; a whole number, 1 or more.); `years`: Double (time in years; finite, 0 or more.) | The total amount, in your currency. | Double; Float; `compoundAmountPropagate` Double with std dev; `compoundAmountPropagate` Float with std dev; Measured Double; Measured Float |
| `continuous_amount` | `principal`: Double (starting amount; finite.); `annualRate`: Double (decimal yearly rate; finite.); `years`: Double (time in years; finite, 0 or more.) | The total amount, in your currency. | Double; Float; `continuousAmountPropagate` Double with std dev; `continuousAmountPropagate` Float with std dev; Measured Double; Measured Float |
| `effective_rate` | `nominalRate`: Double (the quoted decimal yearly rate; finite.); `periodsPerYear`: UInt32 (how many times a year interest is added; a whole number, 1 or more.) | The effective yearly rate, as a decimal. | Double; Float; `effectiveRatePropagate` Double with std dev; `effectiveRatePropagate` Float with std dev; Measured Double; Measured Float |
| `nominal_rate` | `effectiveRate`: Double (the real decimal yearly rate; finite, greater than -1.); `periodsPerYear`: UInt32 (how many times a year interest is added; a whole number, 1 or more.) | The quoted yearly rate, as a decimal. | Double; Float; `nominalRatePropagate` Double with std dev; `nominalRatePropagate` Float with std dev; Measured Double; Measured Float |
| `time_to_multiple` | `rate`: Double (decimal rate per time unit; finite, greater than -1.); `multiple`: Double (the growth factor you want (2 means double); finite, greater than 0.) | The time, in the time unit of the rate. | Double; Float; `timeToMultiplePropagate` Double with std dev; `timeToMultiplePropagate` Float with std dev; Measured Double; Measured Float |
| `annuity_pv` | `rate`: Double (decimal rate per period; finite, greater than -1.); `nper`: Double (number of payments; finite, 0 or more.); `payment`: Double (amount of each payment; finite.); `when`: When (`.end` or `.begin`.) | The present value, in your currency. | Double; Float; `annuityPvPropagate` Double with std dev; `annuityPvPropagate` Float with std dev; Measured Double; Measured Float |
| `annuity_fv` | `rate`: Double (decimal rate per period; finite, greater than -1.); `nper`: Double (number of payments; finite, 0 or more.); `payment`: Double (amount of each payment; finite.); `when`: When (`.end` or `.begin`.) | The future value, in your currency. | Double; Float; `annuityFvPropagate` Double with std dev; `annuityFvPropagate` Float with std dev; Measured Double; Measured Float |
| `growing_annuity_pv` | `rate`: Double (decimal rate per period; finite, greater than -1.); `growth`: Double (decimal growth of the payment per period; finite, greater than -1.); `nper`: Double (number of payments; finite, 0 or more.); `payment`: Double (the first payment; finite.) | The present value, in your currency. | Double; Float; `growingAnnuityPvPropagate` Double with std dev; `growingAnnuityPvPropagate` Float with std dev; Measured Double; Measured Float |
| `perpetuity` | `rate`: Double (decimal rate per period; finite, greater than 0.); `payment`: Double (amount of each payment; finite.); `when`: When (`.end` or `.begin`.) | The present value, in your currency. | Double; Float; `perpetuityPropagate` Double with std dev; `perpetuityPropagate` Float with std dev; Measured Double; Measured Float |
| `growing_perpetuity` | `rate`: Double (decimal rate per period; finite, greater than -1.); `growth`: Double (decimal growth per period; finite, greater than -1; less than `rate`.); `payment`: Double (the first payment; finite.) | The present value, in your currency. | Double; Float; `growingPerpetuityPropagate` Double with std dev; `growingPerpetuityPropagate` Float with std dev; Measured Double; Measured Float |
| `sinking_fund_payment` | `rate`: Double (decimal rate per period; finite, greater than -1.); `nper`: Double (number of payments; finite, greater than 0.); `futureValue`: Double (the target amount; finite.); `when`: When (`.end` or `.begin`.) | The payment in each period, in your currency. | Double; Float; `sinkingFundPaymentPropagate` Double with std dev; `sinkingFundPaymentPropagate` Float with std dev; Measured Double; Measured Float |
| `straight_line` | `cost`: Double (price of the asset; finite, greater than 0.); `salvage`: Double (value at the end of life; finite, from 0 to `cost`.); `life`: UInt32 (number of periods; a whole number, 1 or more.) | The depreciation of one period, in your currency. | Double; Float; `straightLinePropagate` Double with std dev; `straightLinePropagate` Float with std dev; Measured Double; Measured Float |
| `declining_balance` | `cost`: Double (price of the asset; finite, greater than 0.); `salvage`: Double (value at the end of life; finite, from 0 to `cost`.); `life`: UInt32 (number of periods; a whole number, 1 or more.); `period`: UInt32 (the period you ask about; a whole number from 1 to `life`.) | The depreciation of that period, in your currency. | Double; Float; `decliningBalancePropagate` Double with std dev; `decliningBalancePropagate` Float with std dev; Measured Double; Measured Float |
| `double_declining_balance` | `cost`: Double (price of the asset; finite, greater than 0.); `salvage`: Double (value at the end of life; finite, from 0 to `cost`.); `life`: UInt32 (number of periods; a whole number, 1 or more.); `period`: UInt32 (the period you ask about; a whole number from 1 to `life`.) | The depreciation of that period, in your currency. | Double; Float; `doubleDecliningBalancePropagate` Double with std dev; `doubleDecliningBalancePropagate` Float with std dev; Measured Double; Measured Float |
| `sum_of_years_digits` | `cost`: Double (price of the asset; finite, greater than 0.); `salvage`: Double (value at the end of life; finite, from 0 to `cost`.); `life`: UInt32 (number of periods; a whole number, 1 or more.); `period`: UInt32 (the period you ask about; a whole number from 1 to `life`.) | The depreciation of that period, in your currency. | Double; Float; `sumOfYearsDigitsPropagate` Double with std dev; `sumOfYearsDigitsPropagate` Float with std dev; Measured Double; Measured Float |
| `balance_after` | `rate`: Double (decimal rate per period; finite, greater than -1.); `nper`: UInt32 (number of payments; a whole number, 1 or more.); `principal`: Double (loan amount; finite.); `k`: UInt32 (the number of payments made; a whole number from 0 to `nper`.) | The balance, in your currency. It is 0 when `k` equals `nper`. | Double; Float; `balanceAfterPropagate` Double with std dev; `balanceAfterPropagate` Float with std dev; Measured Double; Measured Float |
| `total_interest` | `rate`: Double (decimal rate per period; finite, greater than -1.); `nper`: UInt32 (number of payments; a whole number, 1 or more.); `principal`: Double (loan amount; finite.) | The total interest, in your currency. | Double; Float; `totalInterestPropagate` Double with std dev; `totalInterestPropagate` Float with std dev; Measured Double; Measured Float |
| `total_paid` | `rate`: Double (decimal rate per period; finite, greater than -1.); `nper`: UInt32 (number of payments; a whole number, 1 or more.); `principal`: Double (loan amount; finite.) | The sum of all payments, in your currency. | Double; Float; `totalPaidPropagate` Double with std dev; `totalPaidPropagate` Float with std dev; Measured Double; Measured Float |
| `npv` | `rate`: Double (decimal rate per step; finite, greater than -1.); `values`: [Double] (the amounts; at least one, all finite.) | The net present value, in your currency. | Double; Float |
| `irr` | `values`: [Double] (the amounts; at least two, all finite, with both a negative and a positive amount.) | The internal rate of return per time step, as a decimal. | Double; Float |
| `mirr` | `values`: [Double] (the amounts; at least two, all finite, with both signs.); `financeRate`: Double (decimal rate that you pay on money you borrow; finite, greater than -1.); `reinvestRate`: Double (decimal rate that you earn on gains; finite, greater than -1.) | The modified internal rate of return per time step. | Double; Float |
| `bond_price` | `face`: Double (a number); `couponRate`: Double (a number); `frequency`: UInt32 (a whole number); `periods`: UInt32 (a whole number); `redemption`: Double (a number); `nextCouponFraction`: Double (a number); `yieldRate`: Double (yearly yield as a decimal, compounded `frequency` times a year; finite and more than `-frequency`.) | `BondPrice` with `dirty`, `accrued` and `clean`, in the currency of `face`. | Double; Float |
| `bond_yield` | `dirtyPrice`: Double (more than 0, in the currency of `face`.); `face`: Double (a number); `couponRate`: Double (a number); `frequency`: UInt32 (a whole number); `periods`: UInt32 (a whole number); `redemption`: Double (a number); `nextCouponFraction`: Double (a number) | The yearly yield as a decimal, compounded `frequency` times a year. | Double; Float |
| `bond_duration` | `face`: Double (a number); `couponRate`: Double (a number); `frequency`: UInt32 (a whole number); `periods`: UInt32 (a whole number); `redemption`: Double (a number); `nextCouponFraction`: Double (a number); `yieldRate`: Double (yearly yield; finite and more than `-frequency`.) | `BondDuration` with `macaulay`, `modified` (years), `convexity` (years squared) and `price_change_1bp` (currency). | Double; Float |
| `zero_coupon_price` | `face`: Double (more than 0.); `yieldRate`: Double (yearly yield, compounded `frequency` times a year; more than `-frequency`.); `frequency`: UInt32 (at least 1.); `years`: Double (time to payment, at least 0.) | The price, in the currency of `face`. | Double; Float |
| `zero_coupon_yield` | `price`: Double (more than 0.); `face`: Double (more than 0.); `frequency`: UInt32 (at least 1.); `years`: Double (more than 0.) | The yearly yield as a decimal, compounded `frequency` times a year. | Double; Float |
| `days_between` | `startYear`: Int32 (a whole number); `startMonth`: UInt32 (a whole number); `startDay`: UInt32 (a whole number); `endYear`: Int32 (a whole number); `endMonth`: UInt32 (a whole number); `endDay`: UInt32 (a whole number) | The number of days, a whole number. | Double |
| `is_leap_year` | `year`: Int32 (a calendar year.) | `true` or `false`. | Double |
| `add` | `rows`: Int (a whole number); `cols`: Int (a whole number); `a`: [Double] (a number); `b`: [Double] (a number) | The sum is the result. | Double; Float |
| `multiply` | `m`: Int (a whole number); `k`: Int (a whole number); `p`: Int (a whole number); `a`: [Double] (a number); `b`: [Double] (a number) | The product is the result. | Double; Float |
| `power` | `n`: Int (the size of the square matrix; 1 or more.); `a`: [Double] (the matrix; `n * n` finite numbers.); `e`: UInt32 (the power; a whole number, 0 or more.) | The matrix to the power `e` is the result. | Double; Float |
| `determinant` | `n`: Int (the size; 1 or more.); `a`: [Double] (the matrix; `n * n` finite numbers.) | The determinant. | Double; Float |
| `solve` | `n`: Int (the number of unknowns; 1 or more.); `a`: [Double] (the coefficient matrix; `n * n` finite numbers.); `b`: [Double] (the right-hand side; `n` finite numbers.) | The unknowns are written to `x`. | Double; Float |
| `inverse` | `n`: Int (the size; 1 or more.); `a`: [Double] (the matrix; `n * n` finite numbers.) | The inverse is the result. | Double; Float |
| `is_row_stochastic` | `n`: Int (the number of states; 1 or more.); `p`: [Double] (the matrix; `n * n` finite numbers.); `tol`: Double (the allowed error of a row sum; finite, 0 or more.) | `true` when the matrix is valid, `false` when it is not. | Double; Float |
| `distribution_after` | `n`: Int (the number of states; 1 or more.); `p`: [Double] (the transition matrix; `n * n` finite numbers.); `start`: [Double] (the chances at the start; `n` finite numbers.); `steps`: UInt32 (the number of steps; a whole number, 0 or more.) | The chances after `steps` are the result. | Double; Float |
| `stationary_distribution` | `n`: Int (the number of states; 1 or more.); `p`: [Double] (the transition matrix; `n * n` finite numbers.) | The long-term chances are the result. | Double; Float |
| `fundamental_matrix` | `t`: Int (the number of transient states; 1 or more.); `q`: [Double] (the transient matrix; `t * t` finite numbers.) | The fundamental matrix is the result. | Double; Float |
| `expected_steps` | `t`: Int (the number of transient states; 1 or more.); `q`: [Double] (the transient matrix; `t * t` finite numbers.) | The expected number of steps for each start state is the result. | Double; Float |
| `absorption_probabilities` | `t`: Int (the number of transient states; 1 or more.); `a`: Int (the number of absorbing states; 1 or more.); `q`: [Double] (the transient matrix; `t * t` finite numbers.); `r`: [Double] (the exit matrix; `t * a` finite numbers.) | The chances are the result. | Double; Float |
| `npv_dated` | `rate`: Double (yearly rate as a decimal; finite and more than -1.); `amounts`: [Double] (at least 1 finite amount.); `times`: [Double] (years from today, one for each amount; finite and at least 0.) | The present value, in the currency of the amounts. | Double; Float |
| `irr_dated` | `amounts`: [Double] (one flow above 0 and one below 0.); `times`: [Double] (years, one for each amount, at least 0.) | The rate as a decimal. | Double; Float |
| `xnpv` | `rate`: Double (yearly rate as a decimal; finite and more than -1.); `amounts`: [Double] (at least 1 finite amount.); `dayNumbers`: [Int64] (whole day numbers in any one scale, none before the first.) | The present value on the first day. | Double; Float |
| `xnpv_with` | `rate`: Double (a number); `amounts`: [Double] (a number); `dayNumbers`: [Int64] (a whole number); `yearDays`: Double (a number) | The present value on the first day. | Double; Float |
| `xirr` | `amounts`: [Double] (one flow above 0 and one below 0.); `dayNumbers`: [Int64] (a whole number); `guess`: Double (start of the search, more than -1 (0.1 is usual).) | The rate as a decimal. | Double; Float |
| `xnpv_u` | `rate`: Double (a number); `rateStdDev`: Double (a number); `amounts`: [Double] (a number); `amountStdDevs`: [Double] (a number); `dayNumbers`: [Int64] (a whole number) | A `DatedUncertain` with `value` and `std_dev`. | `xnpvU` with std dev |
| `xirr_u` | `amounts`: [Double] (a number); `amountStdDevs`: [Double] (a number); `dayNumbers`: [Int64] (a whole number); `guess`: Double (a number) | A `DatedUncertain` with `value` and `std_dev`. | `xirrU` with std dev |
| `schedule` | `rate`: Double (decimal rate per period; finite, greater than -1.); `nper`: UInt32 (number of payments; a whole number, 1 or more.); `principal`: Double (loan amount; finite.) | A list of `Period` values, one for each payment. A `Period` has `number`, `payment`, `interest`, `principal` and `balance`, in your currency. | Double; Float |
| `day_count_factor` | none | none | Not in this package: It has two outputs; this release of the Swift package has not. |
| `xirr_all` | none | none | Not in this package: It writes a list of roots of unknown length; call xirr for one root. |
| `loan_summary` | none | none | Not in this package: It gives a record of several results; the single functions that it joins are in this package. |
| `loan_compare` | none | none | Not in this package: It gives a record of several results; the single functions that it joins are in this package. |
| `extra_payment_effect` | none | none | Not in this package: It gives a record of several results; the single functions that it joins are in this package. |
| `savings_goal` | none | none | Not in this package: It gives a record of several results; the single functions that it joins are in this package. |
| `lp_solve` | none | none | Not in this package: Linear programming is not in this release of the Swift package. |
| `lp_solve_exact` | none | none | Not in this package: Linear programming is not in this release of the Swift package. |
| `lp_solve_steps` | none | none | Not in this package: It takes a callback; this release of the Swift package has none. |
| `balance_after_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `balance_after_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `total_interest_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `total_interest_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `total_paid_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `total_paid_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `annuity_pv_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `annuity_pv_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `annuity_fv_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `annuity_fv_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `growing_annuity_pv_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `growing_annuity_pv_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `perpetuity_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `perpetuity_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `growing_perpetuity_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `growing_perpetuity_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `sinking_fund_payment_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `sinking_fund_payment_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `zero_coupon_price_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `zero_coupon_price_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `zero_coupon_yield_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `zero_coupon_yield_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `straight_line_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `straight_line_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `declining_balance_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `declining_balance_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `double_declining_balance_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `double_declining_balance_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `sum_of_years_digits_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `sum_of_years_digits_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `simple_interest_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `simple_interest_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `compound_amount_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `compound_amount_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `continuous_amount_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `continuous_amount_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `effective_rate_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `effective_rate_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `nominal_rate_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `nominal_rate_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `time_to_multiple_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `time_to_multiple_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `ipmt_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `ipmt_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `ppmt_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `ppmt_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `nper_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `nper_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `rate_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `rate_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `fv_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `fv_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `pv_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `pv_i64` | none | none | Not in this package: the forms of this language come with its own task |
| `pmt_ratio` | none | none | Not in this package: the forms of this language come with its own task |
| `pmt_i64` | none | none | Not in this package: the forms of this language come with its own task |

### fv

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

**Swift:** `FiniteMath.fv(rate:nper:pmt:pv:when:)`

### pv

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

**Swift:** `FiniteMath.pv(rate:nper:pmt:fv:when:)`

### pmt

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

**Swift:** `FiniteMath.pmt(rate:nper:pv:fv:when:)`

### nper

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

**Swift:** `FiniteMath.nper(rate:pmt:pv:fv:when:)`

### rate

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

**Swift:** `FiniteMath.rate(nper:pmt:pv:fv:when:)`

### ipmt

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

**Swift:** `FiniteMath.ipmt(rate:per:nper:pv:fv:when:)`

### ppmt

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

**Swift:** `FiniteMath.ppmt(rate:per:nper:pv:fv:when:)`

### simple_interest

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**Swift:** `FiniteMath.simpleInterest(principal:rate:time:)`

### compound_amount

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

**Swift:** `FiniteMath.compoundAmount(principal:annualRate:periodsPerYear:years:)`

### continuous_amount

**In plain words:** Tells you how much money you have when interest is added at every moment.

**Swift:** `FiniteMath.continuousAmount(principal:annualRate:years:)`

### effective_rate

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**Swift:** `FiniteMath.effectiveRate(nominalRate:periodsPerYear:)`

### nominal_rate

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**Swift:** `FiniteMath.nominalRate(effectiveRate:periodsPerYear:)`

### time_to_multiple

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

**Swift:** `FiniteMath.timeToMultiple(rate:multiple:)`

### annuity_pv

**In plain words:** Tells you what a series of equal payments is worth today.

**Swift:** `FiniteMath.annuityPv(rate:nper:payment:when:)`

### annuity_fv

**In plain words:** Tells you how much a series of equal payments grows to by the end.

**Swift:** `FiniteMath.annuityFv(rate:nper:payment:when:)`

### growing_annuity_pv

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

**Swift:** `FiniteMath.growingAnnuityPv(rate:growth:nper:payment:)`

### perpetuity

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**Swift:** `FiniteMath.perpetuity(rate:payment:when:)`

### growing_perpetuity

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**Swift:** `FiniteMath.growingPerpetuity(rate:growth:payment:)`

### sinking_fund_payment

**In plain words:** Tells you how much to save in each period to reach a target amount.

**Swift:** `FiniteMath.sinkingFundPayment(rate:nper:futureValue:when:)`

### straight_line

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**Swift:** `FiniteMath.straightLine(cost:salvage:life:)`

### declining_balance

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

**Swift:** `FiniteMath.decliningBalance(cost:salvage:life:period:)`

### double_declining_balance

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

**Swift:** `FiniteMath.doubleDecliningBalance(cost:salvage:life:period:)`

### sum_of_years_digits

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

**Swift:** `FiniteMath.sumOfYearsDigits(cost:salvage:life:period:)`

### balance_after

**In plain words:** Tells you how much you still owe on a loan after some payments.

**Swift:** `FiniteMath.balanceAfter(rate:nper:principal:k:)`

### total_interest

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**Swift:** `FiniteMath.totalInterest(rate:nper:principal:)`

### total_paid

**In plain words:** Tells you the total of all payments of a loan.

**Swift:** `FiniteMath.totalPaid(rate:nper:principal:)`

### npv

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**Swift:** `FiniteMath.npv(rate:values:)`

### irr

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**Swift:** `FiniteMath.irr(values:)`

### mirr

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

**Swift:** `FiniteMath.mirr(values:financeRate:reinvestRate:)`

### bond_price

**In plain words:** Tells you what a bond is worth at a yield: the dirty price, the accrued interest and the clean price.

**Swift:** `FiniteMath.bondPrice(face:couponRate:frequency:periods:redemption:nextCouponFraction:yieldRate:)`

### bond_yield

**In plain words:** Tells you the yield that a given dirty price means.

**Swift:** `FiniteMath.bondYield(dirtyPrice:face:couponRate:frequency:periods:redemption:nextCouponFraction:)`

### bond_duration

**In plain words:** Tells you how much the price of a bond moves when the yield moves.

**Swift:** `FiniteMath.bondDuration(face:couponRate:frequency:periods:redemption:nextCouponFraction:yieldRate:)`

### zero_coupon_price

**In plain words:** Tells you what a bond without coupons is worth now.

**Swift:** `FiniteMath.zeroCouponPrice(face:yieldRate:frequency:years:)`

### zero_coupon_yield

**In plain words:** Tells you the yield of a bond without coupons, from its price.

**Swift:** `FiniteMath.zeroCouponYield(price:face:frequency:years:)`

### days_between

**In plain words:** Tells you how many days there are from one date to another.

**Swift:** `FiniteMath.daysBetween(startYear:startMonth:startDay:endYear:endMonth:endDay:)`

### is_leap_year

**In plain words:** Tells you whether a year has 366 days.

**Swift:** `FiniteMath.isLeapYear(year:)`

### add

**In plain words:** Adds two tables of numbers, cell by cell.

**Swift:** `FiniteMath.add(rows:cols:a:b:)`

### multiply

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**Swift:** `FiniteMath.multiply(m:k:p:a:b:)`

### power

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

**Swift:** `FiniteMath.power(n:a:e:)`

### determinant

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**Swift:** `FiniteMath.determinant(n:a:)`

### solve

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

**Swift:** `FiniteMath.solve(n:a:b:)`

### inverse

**In plain words:** Finds the table that undoes another table.

**Swift:** `FiniteMath.inverse(n:a:)`

### is_row_stochastic

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**Swift:** `FiniteMath.isRowStochastic(n:p:tol:)`

### distribution_after

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

**Swift:** `FiniteMath.distributionAfter(n:p:start:steps:)`

### stationary_distribution

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

**Swift:** `FiniteMath.stationaryDistribution(n:p:)`

### fundamental_matrix

**In plain words:** Tells you how often the chain visits each transient state before it stops.

**Swift:** `FiniteMath.fundamentalMatrix(t:q:)`

### expected_steps

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

**Swift:** `FiniteMath.expectedSteps(t:q:)`

### absorption_probabilities

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

**Swift:** `FiniteMath.absorptionProbabilities(t:a:q:r:)`

### npv_dated

**In plain words:** Tells you what money paid at given times is worth now, when the times are in years.

**Swift:** `FiniteMath.npvDated(rate:amounts:times:)`

### irr_dated

**In plain words:** Tells you the yearly rate of return of money paid at given times in years.

**Swift:** `FiniteMath.irrDated(amounts:times:)`

### xnpv

**In plain words:** Tells you what money paid on given days is worth on the first day (the spreadsheet function XNPV).

**Swift:** `FiniteMath.xnpv(rate:amounts:dayNumbers:)`

### xnpv_with

**In plain words:** Tells you the same as `xnpv`, with a year of another length.

**Swift:** `FiniteMath.xnpvWith(rate:amounts:dayNumbers:yearDays:)`

### xirr

**In plain words:** Tells you the yearly rate of return of money paid on given days (the spreadsheet function XIRR).

**Swift:** `FiniteMath.xirr(amounts:dayNumbers:guess:)`

### xnpv_u

**In plain words:** Tells you `xnpv` with the uncertainty that comes from an uncertain rate and uncertain amounts.

**Swift:** `FiniteMath.xnpvU(rate:rateStdDev:amounts:amountStdDevs:dayNumbers:)`

### xirr_u

**In plain words:** Tells you `xirr` with the uncertainty that comes from uncertain amounts.

**Swift:** `FiniteMath.xirrU(amounts:amountStdDevs:dayNumbers:guess:)`

### schedule

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**Swift:** `FiniteMath.schedule(rate:nper:principal:)`

### day_count_factor

**In plain words:** Tells you what part of a year lies between two dates, by the rule that a bond or loan contract names.

This function is not in this package. It has two outputs; this release of the Swift package has not.

### xirr_all

**In plain words:** Tells you every yearly rate of return in a range, when there may be more than one.

This function is not in this package. It writes a list of roots of unknown length; call xirr for one root.

### loan_summary

**In plain words:** Tells you the whole picture of a loan in one record.

This function is not in this package. It gives a record of several results; the single functions that it joins are in this package.

### loan_compare

**In plain words:** Tells you which of two loans costs less.

This function is not in this package. It gives a record of several results; the single functions that it joins are in this package.

### extra_payment_effect

**In plain words:** Tells you how much sooner a loan ends, and how much interest you save, with an extra payment each period.

This function is not in this package. It gives a record of several results; the single functions that it joins are in this package.

### savings_goal

**In plain words:** Tells you the deposit that reaches a savings target.

This function is not in this package. It gives a record of several results; the single functions that it joins are in this package.

### lp_solve

**In plain words:** Finds the best value of a linear goal, such as a profit, when the rows limit what you can do. It gives the answer in exact fractions, with the shadow price of each row.

This function is not in this package. Linear programming is not in this release of the Swift package.

### lp_solve_steps

**In plain words:** Solves the same problem as `lp_solve` and shows you every table of the work, so you can print each step as in a textbook.

This function is not in this package. It takes a callback; this release of the Swift package has none.

Not in this language: `xnpv_dates`, `lp_solve_f64`.

<!-- END GENERATED FUNCTIONS -->

## Release notes

The package follows the version of the C library (call `FiniteMath.version()`). This is the first Swift release.

- It has the functions of the C library for Swift 6 on Linux, in `Double` and `Float` forms, with errors that throw.
- It has the `Measured` forms and the `Propagate` forms.
- It has no part for iPhone and Mac.
- It has no linear programming and no loan summary record yet (see the file of omitted functions).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
