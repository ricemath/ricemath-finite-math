# ricemath-finite-math for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

## What it does

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with loans, savings, interest, the value of equipment, matrices and chances that change over time. The Kotlin package `com.ricemath.finitemath.kotlin` gives you all of them as functions of the objects `FiniteMath` and `LinearProgramming`.

The package is a thin layer over the Java package `com.ricemath.finitemath`. It adds named arguments and default arguments (`when` is `When.END` unless you say `When.BEGIN`). It does no calculation. It makes no native call of its own: each function calls the Java method of the same name, and that method calls the C library `ricemath_finite_math_capi`. Each result is a Java `record`, so you read its parts by field name, for example `first.interest`.

The package runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

Build the Kotlin and Java packages from the source folder with `javac` and `kotlinc`. Run these steps in the repository root:

1. `cargo build --release -p ricemath-finite-math-capi` makes the C library in `target/release/`.
2. `javac --release 22 -d out/java $(find java/src/main/java -name '*.java')` builds the Java classes.
3. `kotlinc -jvm-target 22 -cp out/java -d out/kotlin kotlin/src/main/kotlin/com/ricemath/finitemath/kotlin/*.kt` builds the Kotlin layer.
4. Compile your program with `kotlinc -jvm-target 22 -cp out/kotlin:out/java`.
5. Run it with `java --enable-native-access=ALL-UNNAMED -Dricemath.finite-math.lib=<full path of the C library>` and the class path `out/kotlin:out/java:` followed by your classes and `kotlin-stdlib.jar` (it is in the `lib` folder of your Kotlin install).

You need Java 22 or later and a Kotlin compiler. The Java package page [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) tells how the library is loaded.

## A complete example

```kotlin
import com.ricemath.finitemath.FiniteMathException
import com.ricemath.finitemath.Measured
import com.ricemath.finitemath.When
import com.ricemath.finitemath.kotlin.FiniteMath
import java.util.Locale

fun money(x: Double): String = String.format(Locale.ROOT, "%.2f", x)

fun main() {
    // A loan of 200000 at 6 % a year, paid every month for 30 years.
    val payment = FiniteMath.pmt(rate = 0.06 / 12, nper = 360.0, pv = 200000.0, fv = 0.0)
    println("Monthly payment: ${money(payment)}")

    val table = FiniteMath.schedule(rate = 0.06 / 12, nper = 360, principal = 200000.0)
    val first = table[0]
    println("Payment ${first.number}: interest ${money(first.interest)}, principal ${money(first.principal)}, balance ${money(first.balance)}")

    // The same payment, when the rate and the loan are measured.
    val measured = FiniteMath.pmt(
        rate = Measured(0.06 / 12, 0.0002),
        nper = Measured.exact(360.0),
        pv = Measured(200000.0, 1000.0),
        fv = Measured.exact(0.0),
        `when` = When.END,
    )
    println("Measured payment: ${money(measured.value())} +/- ${money(measured.stdDev())}")
    println("Warnings: ${measured.warnings()}")

    try {
        FiniteMath.pmt(rate = -1.0, nper = 360.0, pv = 200000.0, fv = 0.0)
    } catch (e: FiniteMathException) {
        println("Error kind: ${e.kind()}")
        println("Input: ${e.field()}")
        println("Reason: ${e.reason()}")
    }
}
```

Run it with the class path of the steps above. The class is `ExampleKt`. It prints:

```text
Monthly payment: -1199.10
Payment 1: interest 1000.00, principal 199.10, balance 199800.90
Measured payment: -1199.10 +/- 31.44
Warnings: []
Error kind: INVALID_INPUT
Input: rate
Reason: must be finite and greater than -1
```

Money that you pay out is negative, so the payment is negative. A rate is a decimal for one period: 0.005 means 0.5 % a month. A period count and a rate must use the same step.

## How to read an error

A function throws `FiniteMathException` when the library rejects an input. Kotlin has no checked exceptions, so you catch it where you want it. The exception has these functions:

- `kind()`: the `ErrorKind`: `INVALID_INPUT`, `LENGTH_MISMATCH`, `SINGULAR`, `NO_VALUE`, `NO_SOLUTION`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `field()`: the name of the input that the library names, for example `rate`.
- `reason()`: a short text.
- `position()`: the place of the argument in the call of the C function, or -1.
- `function()`: the name of the function that failed.

The error stops only the call. Your program goes on, and you can call the next function.

## How to read a result with a standard deviation and its note

When an input comes from a measurement, give it as a `Measured` value: a number and its standard deviation, in the unit of the number. Use `Measured.exact(x)` for an exact input. The function then returns an `UncertainResult`:

- `value()` is the value. It has the bits of the plain call.
- `stdDev()` is the standard deviation of the result, in the unit of the result.
- `gradient()` gives the partial derivatives.
- `warnings()` is a list. A warning has a `kind` and the `input` that it concerns. The kind `near_limit` means that an input is close to a limit of its range: the result is given, but treat the standard deviation with care.
- `unavailableReason` is the note when the library cannot give the result. Then `isAvailable()` is false, and a call of `value()` throws `FiniteMathException` with the kind `UNAVAILABLE_OUTPUT`.

Each function with a `propagate` name takes the values, the standard deviations and, if you have it, a correlation matrix as arrays. Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Functions

A function with `Double` inputs has a `Float` form (single precision) and a `Measured` form (inputs with a standard deviation) under the same name, when the table says so. A `uint32` input is a Kotlin `Long` in the range 0 to 4294967295. A slice is a `DoubleArray` or a `FloatArray`. The input `when` is a Kotlin keyword, so you write it in back quotes: `` `when` = When.BEGIN ``. The table has one line for each function. The sections after it say what the main functions do. The functions of `LinearProgramming` are in the same table.

The C functions that this package does not have are in the file [not-in-this-package.tsv](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/not-in-this-package.tsv), each with a reason.

<!-- BEGIN GENERATED FUNCTIONS -->

## Function table

| Function | Inputs, with units | Result, with unit | Forms |
|---|---|---|---|
| `version` | none | the version text, for example `0.1.2` | Double |
| `errorKindName` | `code` (C error kind or encoded error code) | lower case C name, or `unknown` | Double |
| `statusName` | `status` (raw C status; encoded argument codes give `unknown`) | lower case C name, including `ok` for zero | Double |
| `loanSummary` | `principal` (amount borrowed, above zero); `ratePercentPerYear` (nominal annual rate in percent, from 0 to 1000); `paymentsPerYear` (frequency: 1, 2, 3, 4, 6, 12, 26 or 52); `payments` (number of payments, from 1 to 10000); `firstDate` (date of the first payment; year from 1 to 9999) | the loan summary; use [schedule] for its table | Double |
| `loanCompare` | `a` (terms of the first loan; fees are finite and nonnegative); `b` (terms of the second loan; the ranges of [loanSummary] apply to both loans) | payments, costs, signed differences and the cheaper loan | Double |
| `extraPaymentEffect` | `principal` (amount borrowed, above zero); `ratePercentPerYear` (nominal annual rate in percent, from 0 to 1000); `paymentsPerYear` (frequency: 1, 2, 3, 4, 6, 12, 26 or 52); `payments` (number of payments, from 1 to 10000); `extraPayment` (finite extra amount, zero or more) | payment counts, interest saved and final payment | Double |
| `savingsGoal` | `target` (finite target, above zero); `startBalance` (finite initial balance, zero or more); `ratePercentPerYear` (nominal annual rate in percent, from 0 to 1000); `depositsPerYear` (frequency: 1, 2, 3, 4, 6, 12, 26 or 52); `deposits` (deposit count, from 1 to 10000); `when` (whether deposits occur at the start or end of each period) | deposit, totals and whether the goal needs no deposits | Double |
| `fv` | `rate` (decimal rate per period; finite, greater than -1); `nper` (number of periods; finite, 0 or more); `pmt` (payment in each period, in your currency; finite); `pv` (amount at the start, in your currency; finite); `when` (when the payment is made) | The future value, in your currency. | Double, Float, Measured |
| `pv` | `rate` (decimal rate per period; finite, greater than -1); `nper` (number of periods; finite, 0 or more); `pmt` (payment in each period; finite); `fv` (amount at the end; finite); `when` (when the payment is made) | The present value, in your currency. | Double, Float, Measured |
| `pmt` | `rate` (decimal rate per period; finite, greater than -1); `nper` (number of periods; finite, greater than 0); `pv` (amount at the start; finite); `fv` (amount at the end; finite); `when` (when the payment is made) | The payment in each period, in your currency. | Double, Float, Measured |
| `nper` | `rate` (decimal rate per period; finite, greater than -1); `pmt` (payment in each period; finite); `pv` (amount at the start; finite); `fv` (amount at the end; finite); `when` (when the payment is made) | The number of periods. It can have a fraction. | Double, Float, Measured |
| `rate` | `nper` (number of periods; finite, greater than 0); `pmt` (payment in each period; finite); `pv` (amount at the start; finite); `fv` (amount at the end; finite); `when` (when the payment is made) | The rate for one period, as a decimal. | Double, Float, Measured |
| `ipmt` | `rate` (decimal rate per period; finite, greater than -1); `per` (the payment number; a whole number from 1 to `nper`); `nper` (number of periods; finite, greater than 0); `pv` (loan amount; finite); `fv` (amount left at the end; finite); `when` (when the payment is made) | The interest part of payment number `per`. | Double, Float, Measured |
| `ppmt` | `rate` (decimal rate per period; finite, greater than -1); `per` (the payment number; a whole number from 1 to `nper`); `nper` (number of periods; finite, greater than 0); `pv` (loan amount; finite); `fv` (amount left at the end; finite); `when` (when the payment is made) | The principal part of payment number `per`. | Double, Float, Measured |
| `simpleInterest` | `principal` (starting amount; finite); `rate` (decimal rate per time unit; finite); `time` (number of time units; finite, 0 or more) | The interest earned, in your currency. | Double, Float, Measured |
| `compoundAmount` | `principal` (starting amount; finite); `annualRate` (the annualRate input); `periodsPerYear` (the periodsPerYear input); `years` (time in years; finite, 0 or more) | The total amount, in your currency. | Double, Float, Measured |
| `continuousAmount` | `principal` (starting amount; finite); `annualRate` (the annualRate input); `years` (time in years; finite, 0 or more) | The total amount, in your currency. | Double, Float, Measured |
| `effectiveRate` | `nominalRate` (the nominalRate input); `periodsPerYear` (the periodsPerYear input) | The effective yearly rate, as a decimal. | Double, Float, Measured |
| `nominalRate` | `effectiveRate` (the effectiveRate input); `periodsPerYear` (the periodsPerYear input) | The quoted yearly rate, as a decimal. | Double, Float, Measured |
| `timeToMultiple` | `rate` (decimal rate per time unit; finite, greater than -1); `multiple` (the growth factor you want (2 means double); finite, greater than 0) | The time, in the time unit of the rate. | Double, Float, Measured |
| `annuityPv` | `rate` (decimal rate per period; finite, greater than -1); `nper` (number of payments; finite, 0 or more); `payment` (amount of each payment; finite); `when` (when the payment is made) | The present value, in your currency. | Double, Float, Measured |
| `annuityFv` | `rate` (decimal rate per period; finite, greater than -1); `nper` (number of payments; finite, 0 or more); `payment` (amount of each payment; finite); `when` (when the payment is made) | The future value, in your currency. | Double, Float, Measured |
| `growingAnnuityPv` | `rate` (decimal rate per period; finite, greater than -1); `growth` (decimal growth of the payment per period; finite, greater than -1); `nper` (number of payments; finite, 0 or more); `payment` (the first payment; finite) | The present value, in your currency. | Double, Float, Measured |
| `perpetuity` | `rate` (decimal rate per period; finite, greater than 0); `payment` (amount of each payment; finite); `when` (when the payment is made) | The present value, in your currency. | Double, Float, Measured |
| `growingPerpetuity` | `rate` (decimal rate per period; finite, greater than -1); `growth` (decimal growth per period; finite, greater than -1; less than `rate`); `payment` (the first payment; finite) | The present value, in your currency. | Double, Float, Measured |
| `sinkingFundPayment` | `rate` (decimal rate per period; finite, greater than -1); `nper` (number of payments; finite, greater than 0); `futureValue` (the futureValue input); `when` (when the payment is made) | The payment in each period, in your currency. | Double, Float, Measured |
| `straightLine` | `cost` (price of the asset; finite, greater than 0); `salvage` (value at the end of life; finite, from 0 to `cost`); `life` (number of periods; a whole number, 1 or more) | The depreciation of one period, in your currency. | Double, Float, Measured |
| `decliningBalance` | `cost` (price of the asset; finite, greater than 0); `salvage` (value at the end of life; finite, from 0 to `cost`); `life` (number of periods; a whole number, 1 or more); `period` (the period you ask about; a whole number from 1 to `life`) | The depreciation of that period, in your currency. | Double, Float, Measured |
| `doubleDecliningBalance` | `cost` (price of the asset; finite, greater than 0); `salvage` (value at the end of life; finite, from 0 to `cost`); `life` (number of periods; a whole number, 1 or more); `period` (the period you ask about; a whole number from 1 to `life`) | The depreciation of that period, in your currency. | Double, Float, Measured |
| `sumOfYearsDigits` | `cost` (price of the asset; finite, greater than 0); `salvage` (value at the end of life; finite, from 0 to `cost`); `life` (number of periods; a whole number, 1 or more); `period` (the period you ask about; a whole number from 1 to `life`) | The depreciation of that period, in your currency. | Double, Float, Measured |
| `balanceAfter` | `rate` (decimal rate per period; finite, greater than -1); `nper` (number of payments; a whole number, 1 or more); `principal` (loan amount; finite); `k` (the number of payments made; a whole number from 0 to `nper`) | The balance, in your currency. It is 0 when `k` equals `nper`. | Double, Float, Measured |
| `totalInterest` | `rate` (decimal rate per period; finite, greater than -1); `nper` (number of payments; a whole number, 1 or more); `principal` (loan amount; finite) | The total interest, in your currency. | Double, Float, Measured |
| `totalPaid` | `rate` (decimal rate per period; finite, greater than -1); `nper` (number of payments; a whole number, 1 or more); `principal` (loan amount; finite) | The sum of all payments, in your currency. | Double, Float, Measured |
| `npv` | `rate` (decimal rate per step; finite, greater than -1); `values` (the amounts; at least one, all finite) | The net present value, in your currency. | Double, Float |
| `irr` | `values` (the amounts; at least two, all finite, with both a negative and a positive amount) | The internal rate of return per time step, as a decimal. | Double, Float |
| `mirr` | `values` (the amounts; at least two, all finite, with both signs); `financeRate` (the financeRate input); `reinvestRate` (the reinvestRate input) | The modified internal rate of return per time step. | Double, Float |
| `add` | `rows` (the rows input); `cols` (the cols input); `a` (the a input); `b` (the b input) | The sum is written to `out`. | Double, Float |
| `multiply` | `m` (the m input); `k` (the k input); `p` (the p input); `a` (the a input); `b` (the b input) | The product is written to `out`. | Double, Float |
| `power` | `n` (the size of the square matrix; 1 or more); `a` (the matrix; `n * n` finite numbers); `e` (the power; a whole number, 0 or more) | The matrix to the power `e` is written to `out`. | Double, Float |
| `determinant` | `n` (the size; 1 or more); `a` (the matrix; `n * n` finite numbers) | The determinant. | Double, Float |
| `solve` | `n` (the number of unknowns; 1 or more); `a` (the coefficient matrix; `n * n` finite numbers); `b` (the right-hand side; `n` finite numbers) | The unknowns are written to `x`. | Double, Float |
| `inverse` | `n` (the size; 1 or more); `a` (the matrix; `n * n` finite numbers) | The inverse is written to `out`. | Double, Float |
| `isRowStochastic` | `n` (the number of states; 1 or more); `p` (the matrix; `n * n` finite numbers); `tol` (the allowed error of a row sum; finite, 0 or more) | `true` when the matrix is valid, `false` when it is not. | Double, Float |
| `distributionAfter` | `n` (the number of states; 1 or more); `p` (the transition matrix; `n * n` finite numbers); `start` (the chances at the start; `n` finite numbers); `steps` (the number of steps; a whole number, 0 or more) | The chances after `steps` are written to `out`. | Double, Float |
| `stationaryDistribution` | `n` (the number of states; 1 or more); `p` (the transition matrix; `n * n` finite numbers) | The long-term chances are written to `out`. | Double, Float |
| `fundamentalMatrix` | `t` (the number of transient states; 1 or more); `q` (the transient matrix; `t * t` finite numbers) | The fundamental matrix is written to `out`. | Double, Float |
| `expectedSteps` | `t` (the number of transient states; 1 or more); `q` (the transient matrix; `t * t` finite numbers) | The expected number of steps for each start state is written to `out`. | Double, Float |
| `absorptionProbabilities` | `t` (the number of transient states; 1 or more); `a` (the number of absorbing states; 1 or more); `q` (the transient matrix; `t * t` finite numbers); `r` (the exit matrix; `t * a` finite numbers) | The chances are written to `out`. | Double, Float |
| `schedule` | `rate` (decimal rate per period; finite, greater than -1); `nper` (number of payments; a whole number, 1 or more); `principal` (loan amount; finite) | one [Period] for each payment, in order | Double, Float |
| `fvPropagate` | `value` (the real input values, in the plain order (rate, nper, pmt, pv)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `pvPropagate` | `value` (the real input values, in the plain order (rate, nper, pmt, fv)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `pmtPropagate` | `value` (the real input values, in the plain order (rate, nper, pv, fv)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `nperPropagate` | `value` (the real input values, in the plain order (rate, pmt, pv, fv)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `ratePropagate` | `value` (the real input values, in the plain order (nper, pmt, pv, fv)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `ipmtPropagate` | `value` (the real input values, in the plain order (rate, nper, pv, fv)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `per` (the exact selector, not measured); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `ppmtPropagate` | `value` (the real input values, in the plain order (rate, nper, pv, fv)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `per` (the exact selector, not measured); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `simpleInterestPropagate` | `value` (the real input values, in the plain order (principal, rate, time)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity) | the value, standard deviation, gradient and warnings | Double |
| `compoundAmountPropagate` | `value` (the real input values, in the plain order (principal, annualRate, years)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `periodsPerYear` (the exact selector, not measured) | the value, standard deviation, gradient and warnings | Double |
| `continuousAmountPropagate` | `value` (the real input values, in the plain order (principal, annualRate, years)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity) | the value, standard deviation, gradient and warnings | Double |
| `effectiveRatePropagate` | `value` (the real input values, in the plain order (nominalRate)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `periodsPerYear` (the exact selector, not measured) | the value, standard deviation, gradient and warnings | Double |
| `nominalRatePropagate` | `value` (the real input values, in the plain order (effectiveRate)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `periodsPerYear` (the exact selector, not measured) | the value, standard deviation, gradient and warnings | Double |
| `timeToMultiplePropagate` | `value` (the real input values, in the plain order (rate, multiple)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity) | the value, standard deviation, gradient and warnings | Double |
| `annuityPvPropagate` | `value` (the real input values, in the plain order (rate, nper, payment)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `annuityFvPropagate` | `value` (the real input values, in the plain order (rate, nper, payment)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `growingAnnuityPvPropagate` | `value` (the real input values, in the plain order (rate, growth, nper, payment)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity) | the value, standard deviation, gradient and warnings | Double |
| `perpetuityPropagate` | `value` (the real input values, in the plain order (rate, payment)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `growingPerpetuityPropagate` | `value` (the real input values, in the plain order (rate, growth, payment)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity) | the value, standard deviation, gradient and warnings | Double |
| `sinkingFundPaymentPropagate` | `value` (the real input values, in the plain order (rate, nper, futureValue)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `when` (when the payment is made) | the value, standard deviation, gradient and warnings | Double |
| `straightLinePropagate` | `value` (the real input values, in the plain order (cost, salvage)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `life` (the exact selector, not measured) | the value, standard deviation, gradient and warnings | Double |
| `decliningBalancePropagate` | `value` (the real input values, in the plain order (cost, salvage)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `life` (the exact selector, not measured); `period` (the exact selector, not measured) | the value, standard deviation, gradient and warnings | Double |
| `doubleDecliningBalancePropagate` | `value` (the real input values, in the plain order (cost, salvage)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `life` (the exact selector, not measured); `period` (the exact selector, not measured) | the value, standard deviation, gradient and warnings | Double |
| `sumOfYearsDigitsPropagate` | `value` (the real input values, in the plain order (cost, salvage)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `life` (the exact selector, not measured); `period` (the exact selector, not measured) | the value, standard deviation, gradient and warnings | Double |
| `balanceAfterPropagate` | `value` (the real input values, in the plain order (rate, principal)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `nper` (the exact selector, not measured); `k` (the exact selector, not measured) | the value, standard deviation, gradient and warnings | Double |
| `totalInterestPropagate` | `value` (the real input values, in the plain order (rate, principal)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `nper` (the exact selector, not measured) | the value, standard deviation, gradient and warnings | Double |
| `totalPaidPropagate` | `value` (the real input values, in the plain order (rate, principal)); `stdDev` (the standard deviations of the real inputs); `corr` (the row-major correlation matrix, or `null` for the identity); `nper` (the exact selector, not measured) | the value, standard deviation, gradient and warnings | Double |
| `bondPrice` | `face` (the face value); `couponRate` (the coupon rate a year); `frequency` (the coupons a year; 1 or more); `periods` (the coupons left; 1 or more); `redemption` (the redemption value); `nextCouponFraction` (the part of a period to the next coupon; above 0, at most 1); `yieldRate` (the yield a year, compounded `frequency` times a year) | the dirty price, accrued interest and clean price | Double, Float |
| `bondYield` | `dirtyPrice` (the dirty price); `face` (the face value); `couponRate` (the coupon rate a year); `frequency` (the coupons a year; 1 or more); `periods` (the coupons left; 1 or more); `redemption` (the redemption value); `nextCouponFraction` (the part of a period to the next coupon; above 0, at most 1) | the yield a year | Double, Float |
| `bondDuration` | `face` (the face value); `couponRate` (the coupon rate a year); `frequency` (the coupons a year; 1 or more); `periods` (the coupons left; 1 or more); `redemption` (the redemption value); `nextCouponFraction` (the part of a period to the next coupon; above 0, at most 1); `yieldRate` (the yield a year) | Macaulay and modified duration, convexity and the price change for one basis point | Double, Float |
| `zeroCouponPrice` | `face` (the face value); `yieldRate` (the yield a year, compounded `frequency` times a year); `frequency` (the compounding periods a year; 1 or more); `years` (the years to maturity; 0 or more) | the price | Double, Float |
| `zeroCouponYield` | `price` (the price); `face` (the face value); `frequency` (the compounding periods a year; 1 or more); `years` (the years to maturity; above 0) | the yield a year | Double, Float |
| `dayCountFactor` | `start` (the start date as {year, month, day}); `end` (the end date as {year, month, day}); `convention` (the convention); `nextCoupon` (the next coupon date as {year, month, day}; used only by Actual/Actual ICMA, else `null`); `frequency` (the coupons a year; used only by Actual/Actual ICMA) | the exact fraction and its value | Double |
| `dayCountFactorF32` | `start` (the start date as {year, month, day}); `end` (the end date as {year, month, day}); `convention` (the convention); `nextCoupon` (the next coupon date as {year, month, day}; used only by Actual/Actual ICMA, else `null`); `frequency` (the coupons a year; used only by Actual/Actual ICMA) | the exact fraction and its value | Double |
| `daysBetween` | `start` (the start date as {year, month, day}); `end` (the end date as {year, month, day}) | the days from start to end; negative when end is earlier | Double |
| `isLeapYear` | `year` (the year) | `true` for a leap year | Double |
| `npvDated` | `rate` (decimal rate per year; finite, greater than -1); `amounts` (the amounts; at least one, all finite); `times` (the time of each amount in years; same length as `amounts`) | The net present value, in your currency. | Double, Float |
| `irrDated` | `amounts` (the amounts; one positive and one negative at least); `times` (the time of each amount in years; same length as `amounts`) | The rate per year, as a decimal. | Double, Float |
| `xnpv` | `rate` (decimal rate per year; finite, greater than -1); `amounts` (the amounts; at least one, all finite); `dayNumbers` (the day of each amount as a whole day number; none before the first) | The present value at the first day. | Double, Float |
| `xnpvWith` | `rate` (decimal rate per year; finite, greater than -1); `amounts` (the amounts); `dayNumbers` (the day of each amount as a whole day number); `yearDays` (the number of days in a year; finite, above 0) | The present value at the first day. | Double, Float |
| `xirr` | `amounts` (the amounts; one positive and one negative at least); `dayNumbers` (the day of each amount as a whole day number); `guess` (the starting rate; 0.1 is usual) | The rate per year, as a decimal. | Double, Float |
| `xirrAll` | `amounts` (the amounts); `dayNumbers` (the day of each amount as a whole day number); `low` (the lowest rate; finite); `high` (the highest rate; above `low`) | The rates found, from low to high; an empty array when there is none. | Double, Float |
| `xnpvU` | `rate` (decimal rate per year); `rateStdDev` (standard deviation of the rate; 0 or more); `amounts` (the amounts); `amountStdDevs` (standard deviation of each amount; same length as `amounts`); `dayNumbers` (the day of each amount as a whole day number) | The value and its standard deviation. | Double, Float |
| `xirrU` | `amounts` (the amounts); `amountStdDevs` (standard deviation of each amount; same length as `amounts`); `dayNumbers` (the day of each amount as a whole day number); `guess` (the starting rate) | The rate and its standard deviation. | Double, Float |
| `solveExact` | `sense` (maximize or minimize); `c` (objective coefficients, n values); `a` (constraint matrix, m*n values, row-major); `relations` (one relation per row); `b` (right sides, m values) | the result | Double |
| `solveSteps` | `sense` (maximize or minimize); `c` (objective coefficients, n values); `a` (constraint matrix, m*n values, row-major); `relations` (one relation per row); `b` (right sides, m values); `callback` (gets each tableau; return true to stop (the call then throws). An exception stops the solve and is thrown again here, never across the C call) | the end state | Double |

### loanSummary

**In plain words:** Tells you the whole picture of a loan in one record.

**Kotlin:** `FiniteMath.loanSummary(principal: Double, ratePercentPerYear: Double, paymentsPerYear: Long, payments: Long, firstDate: LocalDate): LoanSummary`. The `Float` and `Measured` forms, when they exist, have the same name.

### loanCompare

**In plain words:** Tells you which of two loans costs less.

**Kotlin:** `FiniteMath.loanCompare(a: LoanTerms, b: LoanTerms): LoanComparison`. The `Float` and `Measured` forms, when they exist, have the same name.

### extraPaymentEffect

**In plain words:** Tells you how much sooner a loan ends, and how much interest you save, with an extra payment each period.

**Kotlin:** `FiniteMath.extraPaymentEffect(principal: Double, ratePercentPerYear: Double, paymentsPerYear: Long, payments: Long, extraPayment: Double): ExtraPaymentEffect`. The `Float` and `Measured` forms, when they exist, have the same name.

### savingsGoal

**In plain words:** Tells you the deposit that reaches a savings target.

**Kotlin:** `FiniteMath.savingsGoal(target: Double, startBalance: Double, ratePercentPerYear: Double, depositsPerYear: Long, deposits: Long, `when`: When = When.END): SavingsGoal`. The `Float` and `Measured` forms, when they exist, have the same name.

### fv

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

**Kotlin:** `FiniteMath.fv(rate: Double, nper: Double, pmt: Double, pv: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### pv

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

**Kotlin:** `FiniteMath.pv(rate: Double, nper: Double, pmt: Double, fv: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### pmt

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

**Kotlin:** `FiniteMath.pmt(rate: Double, nper: Double, pv: Double, fv: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### nper

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

**Kotlin:** `FiniteMath.nper(rate: Double, pmt: Double, pv: Double, fv: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### rate

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

**Kotlin:** `FiniteMath.rate(nper: Double, pmt: Double, pv: Double, fv: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### ipmt

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

**Kotlin:** `FiniteMath.ipmt(rate: Double, per: Long, nper: Double, pv: Double, fv: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### ppmt

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

**Kotlin:** `FiniteMath.ppmt(rate: Double, per: Long, nper: Double, pv: Double, fv: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### simpleInterest

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**Kotlin:** `FiniteMath.simpleInterest(principal: Double, rate: Double, time: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### compoundAmount

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

**Kotlin:** `FiniteMath.compoundAmount(principal: Double, annualRate: Double, periodsPerYear: Long, years: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### continuousAmount

**In plain words:** Tells you how much money you have when interest is added at every moment.

**Kotlin:** `FiniteMath.continuousAmount(principal: Double, annualRate: Double, years: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### effectiveRate

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**Kotlin:** `FiniteMath.effectiveRate(nominalRate: Double, periodsPerYear: Long): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### nominalRate

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**Kotlin:** `FiniteMath.nominalRate(effectiveRate: Double, periodsPerYear: Long): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### timeToMultiple

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

**Kotlin:** `FiniteMath.timeToMultiple(rate: Double, multiple: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### annuityPv

**In plain words:** Tells you what a series of equal payments is worth today.

**Kotlin:** `FiniteMath.annuityPv(rate: Double, nper: Double, payment: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### annuityFv

**In plain words:** Tells you how much a series of equal payments grows to by the end.

**Kotlin:** `FiniteMath.annuityFv(rate: Double, nper: Double, payment: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### growingAnnuityPv

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

**Kotlin:** `FiniteMath.growingAnnuityPv(rate: Double, growth: Double, nper: Double, payment: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### perpetuity

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**Kotlin:** `FiniteMath.perpetuity(rate: Double, payment: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### growingPerpetuity

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**Kotlin:** `FiniteMath.growingPerpetuity(rate: Double, growth: Double, payment: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### sinkingFundPayment

**In plain words:** Tells you how much to save in each period to reach a target amount.

**Kotlin:** `FiniteMath.sinkingFundPayment(rate: Double, nper: Double, futureValue: Double, `when`: When = When.END): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### straightLine

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**Kotlin:** `FiniteMath.straightLine(cost: Double, salvage: Double, life: Long): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### decliningBalance

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

**Kotlin:** `FiniteMath.decliningBalance(cost: Double, salvage: Double, life: Long, period: Long): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### doubleDecliningBalance

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

**Kotlin:** `FiniteMath.doubleDecliningBalance(cost: Double, salvage: Double, life: Long, period: Long): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### sumOfYearsDigits

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

**Kotlin:** `FiniteMath.sumOfYearsDigits(cost: Double, salvage: Double, life: Long, period: Long): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### balanceAfter

**In plain words:** Tells you how much you still owe on a loan after some payments.

**Kotlin:** `FiniteMath.balanceAfter(rate: Double, nper: Long, principal: Double, k: Long): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### totalInterest

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**Kotlin:** `FiniteMath.totalInterest(rate: Double, nper: Long, principal: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### totalPaid

**In plain words:** Tells you the total of all payments of a loan.

**Kotlin:** `FiniteMath.totalPaid(rate: Double, nper: Long, principal: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### npv

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**Kotlin:** `FiniteMath.npv(rate: Double, values: DoubleArray): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### irr

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**Kotlin:** `FiniteMath.irr(values: DoubleArray): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### mirr

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

**Kotlin:** `FiniteMath.mirr(values: DoubleArray, financeRate: Double, reinvestRate: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### add

**In plain words:** Adds two tables of numbers, cell by cell.

**Kotlin:** `FiniteMath.add(rows: Int, cols: Int, a: DoubleArray, b: DoubleArray): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### multiply

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**Kotlin:** `FiniteMath.multiply(m: Int, k: Int, p: Int, a: DoubleArray, b: DoubleArray): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### power

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

**Kotlin:** `FiniteMath.power(n: Int, a: DoubleArray, e: Long): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### determinant

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**Kotlin:** `FiniteMath.determinant(n: Int, a: DoubleArray): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### solve

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

**Kotlin:** `FiniteMath.solve(n: Int, a: DoubleArray, b: DoubleArray): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### inverse

**In plain words:** Finds the table that undoes another table.

**Kotlin:** `FiniteMath.inverse(n: Int, a: DoubleArray): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### isRowStochastic

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**Kotlin:** `FiniteMath.isRowStochastic(n: Int, p: DoubleArray, tol: Double): Boolean`. The `Float` and `Measured` forms, when they exist, have the same name.

### distributionAfter

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

**Kotlin:** `FiniteMath.distributionAfter(n: Int, p: DoubleArray, start: DoubleArray, steps: Long): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### stationaryDistribution

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

**Kotlin:** `FiniteMath.stationaryDistribution(n: Int, p: DoubleArray): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### fundamentalMatrix

**In plain words:** Tells you how often the chain visits each transient state before it stops.

**Kotlin:** `FiniteMath.fundamentalMatrix(t: Int, q: DoubleArray): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### expectedSteps

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

**Kotlin:** `FiniteMath.expectedSteps(t: Int, q: DoubleArray): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### absorptionProbabilities

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

**Kotlin:** `FiniteMath.absorptionProbabilities(t: Int, a: Int, q: DoubleArray, r: DoubleArray): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### schedule

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**Kotlin:** `FiniteMath.schedule(rate: Double, nper: Long, principal: Double): Array<Period>`. The `Float` and `Measured` forms, when they exist, have the same name.

### bondPrice

**In plain words:** Tells you what a bond is worth at a yield: the dirty price, the accrued interest and the clean price.

**Kotlin:** `FiniteMath.bondPrice(face: Double, couponRate: Double, frequency: Long, periods: Long, redemption: Double, nextCouponFraction: Double, yieldRate: Double): Price`. The `Float` and `Measured` forms, when they exist, have the same name.

### bondYield

**In plain words:** Tells you the yield that a given dirty price means.

**Kotlin:** `FiniteMath.bondYield(dirtyPrice: Double, face: Double, couponRate: Double, frequency: Long, periods: Long, redemption: Double, nextCouponFraction: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### bondDuration

**In plain words:** Tells you how much the price of a bond moves when the yield moves.

**Kotlin:** `FiniteMath.bondDuration(face: Double, couponRate: Double, frequency: Long, periods: Long, redemption: Double, nextCouponFraction: Double, yieldRate: Double): Duration`. The `Float` and `Measured` forms, when they exist, have the same name.

### zeroCouponPrice

**In plain words:** Tells you what a bond without coupons is worth now.

**Kotlin:** `FiniteMath.zeroCouponPrice(face: Double, yieldRate: Double, frequency: Long, years: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### zeroCouponYield

**In plain words:** Tells you the yield of a bond without coupons, from its price.

**Kotlin:** `FiniteMath.zeroCouponYield(price: Double, face: Double, frequency: Long, years: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### dayCountFactor

**In plain words:** Tells you what part of a year lies between two dates, by the rule that a bond or loan contract names.

**Kotlin:** `FiniteMath.dayCountFactor(start: IntArray, end: IntArray, convention: Convention, nextCoupon: IntArray? = null, frequency: Long): DayCount`. The `Float` and `Measured` forms, when they exist, have the same name.

### daysBetween

**In plain words:** Tells you how many days there are from one date to another.

**Kotlin:** `FiniteMath.daysBetween(start: IntArray, end: IntArray): Long`. The `Float` and `Measured` forms, when they exist, have the same name.

### isLeapYear

**In plain words:** Tells you whether a year has 366 days.

**Kotlin:** `FiniteMath.isLeapYear(year: Int): Boolean`. The `Float` and `Measured` forms, when they exist, have the same name.

### npvDated

**In plain words:** Tells you what money paid at given times is worth now, when the times are in years.

**Kotlin:** `FiniteMath.npvDated(rate: Double, amounts: DoubleArray, times: DoubleArray): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### irrDated

**In plain words:** Tells you the yearly rate of return of money paid at given times in years.

**Kotlin:** `FiniteMath.irrDated(amounts: DoubleArray, times: DoubleArray): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### xnpv

**In plain words:** Tells you what money paid on given days is worth on the first day (the spreadsheet function XNPV).

**Kotlin:** `FiniteMath.xnpv(rate: Double, amounts: DoubleArray, dayNumbers: LongArray): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### xnpvWith

**In plain words:** Tells you the same as `xnpv`, with a year of another length.

**Kotlin:** `FiniteMath.xnpvWith(rate: Double, amounts: DoubleArray, dayNumbers: LongArray, yearDays: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### xirr

**In plain words:** Tells you the yearly rate of return of money paid on given days (the spreadsheet function XIRR).

**Kotlin:** `FiniteMath.xirr(amounts: DoubleArray, dayNumbers: LongArray, guess: Double): Double`. The `Float` and `Measured` forms, when they exist, have the same name.

### xirrAll

**In plain words:** Tells you every yearly rate of return in a range, when there may be more than one.

**Kotlin:** `FiniteMath.xirrAll(amounts: DoubleArray, dayNumbers: LongArray, low: Double, high: Double): DoubleArray`. The `Float` and `Measured` forms, when they exist, have the same name.

### xnpvU

**In plain words:** Tells you `xnpv` with the uncertainty that comes from an uncertain rate and uncertain amounts.

**Kotlin:** `FiniteMath.xnpvU(rate: Double, rateStdDev: Double, amounts: DoubleArray, amountStdDevs: DoubleArray, dayNumbers: LongArray): Measured`. The `Float` and `Measured` forms, when they exist, have the same name.

### xirrU

**In plain words:** Tells you `xirr` with the uncertainty that comes from uncertain amounts.

**Kotlin:** `FiniteMath.xirrU(amounts: DoubleArray, amountStdDevs: DoubleArray, dayNumbers: LongArray, guess: Double): Measured`. The `Float` and `Measured` forms, when they exist, have the same name.

<!-- END GENERATED FUNCTIONS -->

## Release notes

- **Kotlin 0.1.0:** First release of the Kotlin package, a thin layer over the Java package. Build it from the source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
