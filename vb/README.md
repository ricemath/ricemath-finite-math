# ricemath-finite-math for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

## What it does

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with loans, savings, interest, the value of equipment, matrices and chances that change over time. A Visual Basic program calls all of them as shared methods of the class `Calc` in the namespace `RiceMath.FiniteMath`. Each method has a `Double` form and a `Single` form.

There is no second package for Visual Basic. Visual Basic calls the .NET assembly `RiceMath.FiniteMath`, the same assembly that the page [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) describes. The assembly calls the C library `ricemath_finite_math_capi`.

This page is for VB.NET with .NET 10 or newer. It does not cover VBA in Office. For Excel, read the page [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md).

## Install

The package is not in a package index. Build it from the source folder. Run these steps in the repository root:

1. `cargo build --release -p ricemath-finite-math-capi` makes the C library in `target/release/`.
2. Add a project reference to the assembly: `dotnet add <your-project> reference csharp/src/RiceMath.FiniteMath.csproj`.
3. Set the environment variable `RICEMATH_FINITE_MATH_LIB` to the full path of the built C library. The file name is `libricemath_finite_math_capi.so` on Linux, `libricemath_finite_math_capi.dylib` on macOS and `ricemath_finite_math_capi.dll` on Windows.

If no library is found, the first call throws a `DllNotFoundException` whose message names the variable and the file name.

## A complete example

```vb
Imports System
Imports System.Globalization
Imports RiceMath.FiniteMath

Module Example
    Sub Main()
        Dim c As CultureInfo = CultureInfo.InvariantCulture

        ' A loan of 200000 at 6 % a year, paid every month for 30 years.
        Dim payment As Double = Calc.Pmt(0.06 / 12, 360.0, 200000.0, 0.0, [When].End)
        Console.WriteLine("Monthly payment: " & payment.ToString("F2", c))

        Dim table As Period() = Calc.Schedule(0.06 / 12, 360UI, 200000.0)
        Dim first As Period = table(0)
        Console.WriteLine("Payment 1: interest " & first.Interest.ToString("F2", c) & ", principal " & first.Principal.ToString("F2", c) & ", balance " & first.Balance.ToString("F2", c))

        ' The rate is known to +/- 0.0005 a month.
        Dim result As MeasuredResult = Calc.Pmt(New Measured(0.06 / 12, 0.0005), Measured.Exact(360.0), Measured.Exact(200000.0), Measured.Exact(0.0), [When].End)
        Console.WriteLine("With a standard deviation: " & result.Value.ToString("F2", c) & " +/- " & result.StdDev.ToString("F2", c))

        Try
            Calc.Pmt(-1.0, 360.0, 200000.0, 0.0, [When].End)
        Catch e As FiniteMathException
            Console.WriteLine("Error kind: " & e.Kind.ToString())
            Console.WriteLine("Input: " & e.Field)
            Console.WriteLine("Reason: " & e.Reason)
        End Try
    End Sub
End Module
```

It prints:

```text
Monthly payment: -1199.10
Payment 1: interest 1000.00, principal 199.10, balance 199800.90
With a standard deviation: -1199.10 +/- 77.15
Error kind: InvalidInput
Input: rate
Reason: must be finite and greater than -1
```

Money that you pay out is negative, so the payment is negative. A rate is a decimal for one period: 0.005 means 0.5 % a month. A period count and a rate must use the same step. Write `360.0` and not `360` for a number of periods, so that Visual Basic chooses the `Double` form. Write a whole-number input of type `UInteger` with the suffix `UI`, for example `360UI`. The word `When` is a keyword of Visual Basic, so write the type in brackets: `[When].End` and `[When].Begin`. Option Strict On and Option Explicit On are fine for all calls.

## How to read an error

A method throws `FiniteMathException` when the library rejects an input. Catch it with `Try` and `Catch e As FiniteMathException`. The exception has these members:

- `Kind`: the `ErrorKind`: `InvalidInput`, `LengthMismatch`, `Singular`, `NoValue`, `NoSolution`, `NullPointer`, `Panic`, `UnknownError` or `InvalidStdDev`.
- `Field`: the name of the input that the library names, for example `rate`.
- `Reason`: a short text.
- `Position`: the place of the argument in the call of the C function, or -1.
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`: extra numbers; each is `Nothing` when the library did not set it.
- `Function`: the method that failed.

The error stops only the call. Your program goes on, and you can call the next method. An array of the wrong length gives `LengthMismatch` before the C library runs. A negative size gives `InvalidInput`.

## How to read a result with a standard deviation and its note

When an input comes from a measurement, give it as `New Measured(value, stdDev)`: a number and its standard deviation, in the unit of the number. Use `Measured.Exact(x)` for an exact input. Give one `Measured` for each real input, in the order of the plain method. Integers and `[When]` stay as they are. The method then returns a `MeasuredResult`:

- `Value` is the value. It has the bits of the plain call.
- `StdDev` is the standard deviation of the result, in the unit of the result.
- `Gradient` gives the partial derivatives.
- `Warnings` is a list of notes. The note `near_limit: rate` means that the input `rate` is close to a limit of its range: the result is given, but treat the standard deviation with care.
- `IsAvailable` is `False` when the library cannot give the result. A read of `Value` then throws `FiniteMathException` with the reason.

A standard deviation that is negative, infinite or not a number throws `FiniteMathException` with `Kind` equal to `InvalidStdDev` and `Field` equal to `std_dev`.

For linked inputs, call the method that ends in `Propagate`. It takes spans and a row-by-row correlation matrix. Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Memory and threads

Each call uses its own memory and keeps none after it returns. The methods keep no state, so you can call them from many threads at the same time.

## Functions

Names are in PascalCase: the function `simple_interest` is `Calc.SimpleInterest`. A `uint32` input is a `UInteger`. A size is an `Integer`. A list of numbers is a `Double()` or a `Single()`; the methods take a `ReadOnlySpan(Of Double)` and an array converts to it. A result that is a list is an array. A row of a loan table is a `Period` (or `PeriodF32`), a structure. The text of each function below says what it does, what it needs and what it gives. `[when]` is optional and is `[When].End` if you leave it out.

The table has one line for each function. The sections after it say what each function does.

## Function table

| Function | Visual Basic call | Result |
|---|---|---|
| `Fv` | `Calc.Fv(rate As Double, nper As Double, pmt As Double, pv As Double, [when] As [When])` | `Double` |
| `Pv` | `Calc.Pv(rate As Double, nper As Double, pmt As Double, fv As Double, [when] As [When])` | `Double` |
| `Pmt` | `Calc.Pmt(rate As Double, nper As Double, pv As Double, fv As Double, [when] As [When])` | `Double` |
| `Nper` | `Calc.Nper(rate As Double, pmt As Double, pv As Double, fv As Double, [when] As [When])` | `Double` |
| `Rate` | `Calc.Rate(nper As Double, pmt As Double, pv As Double, fv As Double, [when] As [When])` | `Double` |
| `Ipmt` | `Calc.Ipmt(rate As Double, per As UInteger, nper As Double, pv As Double, fv As Double, [when] As [When])` | `Double` |
| `Ppmt` | `Calc.Ppmt(rate As Double, per As UInteger, nper As Double, pv As Double, fv As Double, [when] As [When])` | `Double` |
| `Npv` | `Calc.Npv(rate As Double, values As ReadOnlySpan(Of Double))` | `Double` |
| `Irr` | `Calc.Irr(values As ReadOnlySpan(Of Double))` | `Double` |
| `Mirr` | `Calc.Mirr(values As ReadOnlySpan(Of Double), financeRate As Double, reinvestRate As Double)` | `Double` |
| `SimpleInterest` | `Calc.SimpleInterest(principal As Double, rate As Double, time As Double)` | `Double` |
| `CompoundAmount` | `Calc.CompoundAmount(principal As Double, annualRate As Double, periodsPerYear As UInteger, years As Double)` | `Double` |
| `ContinuousAmount` | `Calc.ContinuousAmount(principal As Double, annualRate As Double, years As Double)` | `Double` |
| `EffectiveRate` | `Calc.EffectiveRate(nominalRate As Double, periodsPerYear As UInteger)` | `Double` |
| `NominalRate` | `Calc.NominalRate(effectiveRate As Double, periodsPerYear As UInteger)` | `Double` |
| `TimeToMultiple` | `Calc.TimeToMultiple(rate As Double, multiple As Double)` | `Double` |
| `AnnuityPv` | `Calc.AnnuityPv(rate As Double, nper As Double, payment As Double, [when] As [When])` | `Double` |
| `AnnuityFv` | `Calc.AnnuityFv(rate As Double, nper As Double, payment As Double, [when] As [When])` | `Double` |
| `GrowingAnnuityPv` | `Calc.GrowingAnnuityPv(rate As Double, growth As Double, nper As Double, payment As Double)` | `Double` |
| `Perpetuity` | `Calc.Perpetuity(rate As Double, payment As Double, [when] As [When])` | `Double` |
| `GrowingPerpetuity` | `Calc.GrowingPerpetuity(rate As Double, growth As Double, payment As Double)` | `Double` |
| `SinkingFundPayment` | `Calc.SinkingFundPayment(rate As Double, nper As Double, futureValue As Double, [when] As [When])` | `Double` |
| `Schedule` | `Calc.Schedule(rate As Double, nper As UInteger, principal As Double)` | `Period()` |
| `BalanceAfter` | `Calc.BalanceAfter(rate As Double, nper As UInteger, principal As Double, k As UInteger)` | `Double` |
| `TotalInterest` | `Calc.TotalInterest(rate As Double, nper As UInteger, principal As Double)` | `Double` |
| `TotalPaid` | `Calc.TotalPaid(rate As Double, nper As UInteger, principal As Double)` | `Double` |
| `StraightLine` | `Calc.StraightLine(cost As Double, salvage As Double, life As UInteger)` | `Double` |
| `DecliningBalance` | `Calc.DecliningBalance(cost As Double, salvage As Double, life As UInteger, period As UInteger)` | `Double` |
| `DoubleDecliningBalance` | `Calc.DoubleDecliningBalance(cost As Double, salvage As Double, life As UInteger, period As UInteger)` | `Double` |
| `SumOfYearsDigits` | `Calc.SumOfYearsDigits(cost As Double, salvage As Double, life As UInteger, period As UInteger)` | `Double` |
| `Add` | `Calc.Add(rows As Integer, cols As Integer, a As ReadOnlySpan(Of Double), b As ReadOnlySpan(Of Double))` | `Double()` |
| `Multiply` | `Calc.Multiply(m As Integer, k As Integer, p As Integer, a As ReadOnlySpan(Of Double), b As ReadOnlySpan(Of Double))` | `Double()` |
| `Power` | `Calc.Power(n As Integer, a As ReadOnlySpan(Of Double), e As UInteger)` | `Double()` |
| `Determinant` | `Calc.Determinant(n As Integer, a As ReadOnlySpan(Of Double))` | `Double` |
| `Solve` | `Calc.Solve(n As Integer, a As ReadOnlySpan(Of Double), b As ReadOnlySpan(Of Double))` | `Double()` |
| `Inverse` | `Calc.Inverse(n As Integer, a As ReadOnlySpan(Of Double))` | `Double()` |
| `IsRowStochastic` | `Calc.IsRowStochastic(n As Integer, p As ReadOnlySpan(Of Double), tol As Double)` | `Boolean` |
| `DistributionAfter` | `Calc.DistributionAfter(n As Integer, p As ReadOnlySpan(Of Double), start As ReadOnlySpan(Of Double), steps As UInteger)` | `Double()` |
| `StationaryDistribution` | `Calc.StationaryDistribution(n As Integer, p As ReadOnlySpan(Of Double))` | `Double()` |
| `FundamentalMatrix` | `Calc.FundamentalMatrix(t As Integer, q As ReadOnlySpan(Of Double))` | `Double()` |
| `ExpectedSteps` | `Calc.ExpectedSteps(t As Integer, q As ReadOnlySpan(Of Double))` | `Double()` |
| `AbsorptionProbabilities` | `Calc.AbsorptionProbabilities(t As Integer, a As Integer, q As ReadOnlySpan(Of Double), r As ReadOnlySpan(Of Double))` | `Double()` |

## Loans and savings over time

These functions use the sign rule: money that you pay out is negative, and money that you receive is positive. Each `rate` is the rate for one period (for example, the yearly rate divided by 12 for monthly payments), written as a decimal (0.05 means 5 %). `when` is `When.End` (pay at the end of each period, the default) or `When.Begin` (pay at the start).

### fv

**Visual Basic:** `Calc.Fv(rate As Double, nper As Double, pmt As Double, pv As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period, in your currency; finite.
- `pv`: amount at the start, in your currency; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The future value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type.

**Method:** Closed form of compound growth, with a stable form when the rate is near 0.

### pv

**Visual Basic:** `Calc.Pv(rate As Double, nper As Double, pmt As Double, fv As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period; finite.
- `fv`: amount at the end; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large.

**Method:** Closed form of discounting, with a stable form when the rate is near 0.

### pmt

**Visual Basic:** `Calc.Pmt(rate As Double, nper As Double, pv As Double, fv As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, greater than 0.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The payment in each period, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large.

**Method:** Solves the time value of money equation for the payment.

## Number of periods and rate

These functions find an unknown number of periods or an unknown rate. The sign rule of the first group applies.

### nper

**Visual Basic:** `Calc.Nper(rate As Double, pmt As Double, pv As Double, fv As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The number of periods. It can have a fraction.

**It fails when:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer.

**Method:** Solves the time value of money equation for the number of periods with a logarithm.

### rate

**Visual Basic:** `Calc.Rate(nper As Double, pmt As Double, pv As Double, fv As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

**Inputs:**

- `nper`: number of periods; finite, greater than 0.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The rate for one period, as a decimal.

**It fails when:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root.

**Method:** Searches for the root of the time value of money equation on a grid, then refines it.

## Interest and principal in a payment

These functions split one payment of a loan into interest and principal. The sign rule applies.

### ipmt

**Visual Basic:** `Calc.Ipmt(rate As Double, per As UInteger, nper As Double, pv As Double, fv As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The interest part of payment number `per`.

**It fails when:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`.

**Method:** Takes the balance before the payment and multiplies it by the rate.

### ppmt

**Visual Basic:** `Calc.Ppmt(rate As Double, per As UInteger, nper As Double, pv As Double, fv As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The principal part of payment number `per`.

**It fails when:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`.

**Method:** Takes the whole payment and subtracts the interest part.

## Cash flows

A cash flow list holds amounts at equal time steps. The first amount is today. A negative amount is a payment, and a positive amount is a receipt.

### npv

**Visual Basic:** `Calc.Npv(rate As Double, values As ReadOnlySpan(Of Double))` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**Inputs:**

- `rate`: decimal rate per step; finite, greater than -1.
- `values`: the amounts; at least one, all finite.

**Result:** The net present value, in your currency.

**It fails when:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite.

**Method:** Divides each amount by the growth factor of its time step and adds them.

### irr

**Visual Basic:** `Calc.Irr(values As ReadOnlySpan(Of Double))` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both a negative and a positive amount.

**Result:** The internal rate of return per time step, as a decimal.

**It fails when:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root.

**Method:** Searches for the rate where the net present value is 0.

### mirr

**Visual Basic:** `Calc.Mirr(values As ReadOnlySpan(Of Double), financeRate As Double, reinvestRate As Double)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both signs.
- `finance_rate`: decimal rate that you pay on money you borrow; finite, greater than -1.
- `reinvest_rate`: decimal rate that you earn on gains; finite, greater than -1.

**Result:** The modified internal rate of return per time step.

**It fails when:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign.

**Method:** Compares the grown receipts with the discounted payments and takes a root.

## Interest and rates

Rates are decimals (0.05 means 5 %). Match the time unit of the rate and the time.

### simple_interest

**Visual Basic:** `Calc.SimpleInterest(principal As Double, rate As Double, time As Double)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**Inputs:**

- `principal`: starting amount; finite.
- `rate`: decimal rate per time unit; finite.
- `time`: number of time units; finite, 0 or more.

**Result:** The interest earned, in your currency.

**It fails when:** An input is not finite or `time` is below 0.

**Method:** Multiplies principal, rate and time.

### compound_amount

**Visual Basic:** `Calc.CompoundAmount(principal As Double, annualRate As Double, periodsPerYear As UInteger, years As Double)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**It fails when:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less.

**Method:** Raises the growth factor of one period to the number of periods.

### continuous_amount

**Visual Basic:** `Calc.ContinuousAmount(principal As Double, annualRate As Double, years As Double)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how much money you have when interest is added at every moment.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**It fails when:** An input is not finite or `years` is below 0.

**Method:** Multiplies the principal by the exponential of rate times years.

### effective_rate

**Visual Basic:** `Calc.EffectiveRate(nominalRate As Double, periodsPerYear As UInteger)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**Inputs:**

- `nominal_rate`: the quoted decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The effective yearly rate, as a decimal.

**It fails when:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less.

**Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### nominal_rate

**Visual Basic:** `Calc.NominalRate(effectiveRate As Double, periodsPerYear As UInteger)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**Inputs:**

- `effective_rate`: the real decimal yearly rate; finite, greater than -1.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The quoted yearly rate, as a decimal.

**It fails when:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0.

**Method:** Takes the root of the growth factor and scales the result.

### time_to_multiple

**Visual Basic:** `Calc.TimeToMultiple(rate As Double, multiple As Double)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

**Inputs:**

- `rate`: decimal rate per time unit; finite, greater than -1.
- `multiple`: the growth factor you want (2 means double); finite, greater than 0.

**Result:** The time, in the time unit of the rate.

**It fails when:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0.

**Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

## Annuities

An annuity is a series of equal payments. `rate` is a decimal rate per period.

### annuity_pv

**Visual Basic:** `Calc.AnnuityPv(rate As Double, nper As Double, payment As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you what a series of equal payments is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large.

**Method:** Sums the discounted payments with a closed form.

### annuity_fv

**Visual Basic:** `Calc.AnnuityFv(rate As Double, nper As Double, payment As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how much a series of equal payments grows to by the end.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The future value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large.

**Method:** Sums the grown payments with a closed form.

### growing_annuity_pv

**Visual Basic:** `Calc.GrowingAnnuityPv(rate As Double, growth As Double, nper As Double, payment As Double)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth of the payment per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite.

**Method:** Sums the discounted growing payments with a closed form.

### perpetuity

**Visual Basic:** `Calc.Perpetuity(rate As Double, payment As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than 0.
- `payment`: amount of each payment; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below.

**Method:** Divides the payment by the rate.

### growing_perpetuity

**Visual Basic:** `Calc.GrowingPerpetuity(rate As Double, growth As Double, payment As Double)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth per period; finite, greater than -1; less than `rate`.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`.

**Method:** Divides the first payment by the rate minus the growth.

### sinking_fund_payment

**Visual Basic:** `Calc.SinkingFundPayment(rate As Double, nper As Double, futureValue As Double, [when] As [When])` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how much to save in each period to reach a target amount.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, greater than 0.
- `future_value`: the target amount; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The payment in each period, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below.

**Method:** Divides the target by the growth factor of an annuity.

## Loan tables

These functions work on a loan that you pay back with equal payments. `nper` is a whole number of payments.

### schedule

**Visual Basic:** `Calc.Schedule(rate As Double, nper As UInteger, principal As Double)` returns `Period()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** An array of `Period` records, one for each payment. A `Period` has `number`, `payment`, `interest`, `principal` and `balance`. The `float` form gives `PeriodF32` records.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Computes the level payment, then steps through the periods one by one.

### balance_after

**Visual Basic:** `Calc.BalanceAfter(rate As Double, nper As UInteger, principal As Double, k As UInteger)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how much you still owe on a loan after some payments.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.
- `k`: the number of payments made; a whole number from 0 to `nper`.

**Result:** The balance, in your currency. It is 0 when `k` equals `nper`.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`.

**Method:** Uses a closed form for the balance of a level-payment loan.

### total_interest

**Visual Basic:** `Calc.TotalInterest(rate As Double, nper As UInteger, principal As Double)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The total interest, in your currency.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Multiplies the level payment by `nper` and subtracts the principal.

### total_paid

**Visual Basic:** `Calc.TotalPaid(rate As Double, nper As UInteger, principal As Double)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the total of all payments of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The sum of all payments, in your currency.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Multiplies the level payment by `nper`.

## Depreciation

Depreciation spreads the cost of an asset over its life. `salvage` is the value at the end of the life.

### straight_line

**Visual Basic:** `Calc.StraightLine(cost As Double, salvage As Double, life As UInteger)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.

**Result:** The depreciation of one period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0.

**Method:** Subtracts the salvage from the cost and divides by the life.

### declining_balance

**Visual Basic:** `Calc.DecliningBalance(cost As Double, salvage As Double, life As UInteger, period As UInteger)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**Method:** Uses the fixed rate that takes the cost down to the salvage.

### double_declining_balance

**Visual Basic:** `Calc.DoubleDecliningBalance(cost As Double, salvage As Double, life As UInteger, period As UInteger)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

### sum_of_years_digits

**Visual Basic:** `Calc.SumOfYearsDigits(cost As Double, salvage As Double, life As UInteger, period As UInteger)` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

## Matrices

In Visual Basic you pass a matrix as a flat `Double()` (or `Single()`), row by row, together with its size. The method gives the result as a new array.

A matrix is a table of numbers. You pass it as one flat list, row by row. All sizes must be 1 or more. Each list must have exactly the right length. You pass an output list, and the function writes into it. Some functions also need a `work` list for scratch space.

### add

**Visual Basic:** `Calc.Add(rows As Integer, cols As Integer, a As ReadOnlySpan(Of Double), b As ReadOnlySpan(Of Double))` returns `Double()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Adds two tables of numbers, cell by cell.

**Inputs:**

- `rows`, `cols`: the size of both matrices; 1 or more.
- `a`, `b`: the matrices; `rows * cols` finite numbers each.
- `out`: the result; `rows * cols` numbers.

**Result:** The sum is written to `out`.

**It fails when:** A size is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Adds each pair of cells.

### multiply

**Visual Basic:** `Calc.Multiply(m As Integer, k As Integer, p As Integer, a As ReadOnlySpan(Of Double), b As ReadOnlySpan(Of Double))` returns `Double()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**Inputs:**

- `m`, `k`, `p`: `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns; each 1 or more.
- `a`, `b`: the matrices, finite.
- `out`: the result; `m * p` numbers.

**Result:** The product is written to `out`.

**It fails when:** A size is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Takes the sum of products of each row of `a` with each column of `b`.

### power

**Visual Basic:** `Calc.Power(n As Integer, a As ReadOnlySpan(Of Double), e As UInteger)` returns `Double()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

**Inputs:**

- `n`: the size of the square matrix; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `e`: the power; a whole number, 0 or more.
- `out`: the result; `n * n` numbers.
- `work`: scratch space.

**Result:** The matrix to the power `e` is written to `out`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Multiplies by repeated squaring.

## Linear systems

These functions work on a square matrix with `n` rows and `n` columns, in one flat list, row by row. They need a `work` list for scratch space.

### determinant

**Visual Basic:** `Calc.Determinant(n As Integer, a As ReadOnlySpan(Of Double))` returns `Double`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**Inputs:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `work`: scratch space.

**Result:** The determinant.

**It fails when:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows.

**Method:** Eliminates row by row with pivots and multiplies the pivots.

### solve

**Visual Basic:** `Calc.Solve(n As Integer, a As ReadOnlySpan(Of Double), b As ReadOnlySpan(Of Double))` returns `Double()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

**Inputs:**

- `n`: the number of unknowns; 1 or more.
- `a`: the coefficient matrix; `n * n` finite numbers.
- `b`: the right-hand side; `n` finite numbers.
- `x`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The unknowns are written to `x`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer).

**Method:** Eliminates with pivots, then solves backwards.

### inverse

**Visual Basic:** `Calc.Inverse(n As Integer, a As ReadOnlySpan(Of Double))` returns `Double()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Finds the table that undoes another table.

**Inputs:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `out`: the result; `n * n` numbers.
- `work`: scratch space.

**Result:** The inverse is written to `out`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular.

**Method:** Eliminates with pivots on the matrix next to the identity matrix.

## Markov chains

A Markov chain is a set of states with a chance to move from each state to each other state. The transition matrix `p` has `n * n` numbers, row by row. Row `i` holds the chances to move from state `i`. Each row sums to 1.

### is_row_stochastic

**Visual Basic:** `Calc.IsRowStochastic(n As Integer, p As ReadOnlySpan(Of Double), tol As Double)` returns `Boolean`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the matrix; `n * n` finite numbers.
- `tol`: the allowed error of a row sum; finite, 0 or more.

**Result:** `true` when the matrix is valid, `false` when it is not.

**It fails when:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite.

**Method:** Checks each entry and compares each row sum with 1.

### distribution_after

**Visual Basic:** `Calc.DistributionAfter(n As Integer, p As ReadOnlySpan(Of Double), start As ReadOnlySpan(Of Double), steps As UInteger)` returns `Double()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the transition matrix; `n * n` finite numbers.
- `start`: the chances at the start; `n` finite numbers.
- `steps`: the number of steps; a whole number, 0 or more.
- `out`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The chances after `steps` are written to `out`.

**It fails when:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid.

**Method:** Multiplies the start vector by the matrix power.

### stationary_distribution

**Visual Basic:** `Calc.StationaryDistribution(n As Integer, p As ReadOnlySpan(Of Double))` returns `Double()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the transition matrix; `n * n` finite numbers.
- `out`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The long-term chances are written to `out`.

**It fails when:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer.

**Method:** Solves the balance equations together with the rule that the chances sum to 1.

## Absorbing chains

An absorbing chain has states that it never leaves. The matrix `q` holds the chances to move between the other states (transient states). The matrix `r` holds the chances to move from a transient state into an absorbing state.

### fundamental_matrix

**Visual Basic:** `Calc.FundamentalMatrix(t As Integer, q As ReadOnlySpan(Of Double))` returns `Double()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how often the chain visits each transient state before it stops.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `out`: the result; `t * t` numbers.
- `work`: scratch space.

**Result:** The fundamental matrix is written to `out`.

**It fails when:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**Method:** Inverts the identity matrix minus `q`.

### expected_steps

**Visual Basic:** `Calc.ExpectedSteps(t As Integer, q As ReadOnlySpan(Of Double))` returns `Double()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `out`: the result; `t` numbers.
- `work`: scratch space.

**Result:** The expected number of steps for each start state is written to `out`.

**It fails when:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**Method:** Sums each row of the fundamental matrix.

### absorption_probabilities

**Visual Basic:** `Calc.AbsorptionProbabilities(t As Integer, a As Integer, q As ReadOnlySpan(Of Double), r As ReadOnlySpan(Of Double))` returns `Double()`. The same method with `Single` arguments gives the single precision form.

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `a`: the number of absorbing states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `r`: the exit matrix; `t * a` finite numbers.
- `out`: the result; `t * a` numbers.
- `work`: scratch space.

**Result:** The chances are written to `out`.

**It fails when:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**Method:** Multiplies the fundamental matrix by `r`.

## Release notes

No release yet.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
