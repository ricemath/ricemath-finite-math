# ricemath-finite-math for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

## What it does

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with loans, savings, interest, the value of equipment, matrices and chances that change over time. The assembly `RiceMath.FiniteMath` gives you all of them as static methods of the class `Calc` in the namespace `RiceMath.FiniteMath`. Each method has a `double` form and a `float` form.

The assembly targets .NET 10 (`net10.0`). It calls the C library `ricemath_finite_math_capi` with P/Invoke. It uses no other package.

## Install

`bash csharp/pack.sh` builds and tests the package. The package is not on nuget.org today. To use it now, build it from the source (steps below).

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.FiniteMath
```

The package carries the C library for each platform that it supports. Platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. Not built, so not in the package: win-arm64 (the C library workflows do not build a Windows Arm library for release); on that platform set the variable below. To use a library file of your own, set the environment variable `RICEMATH_FINITE_MATH_LIB` to the path of the file. The expected file name is `libricemath_finite_math_capi.so` on Linux, `libricemath_finite_math_capi.dylib` on macOS and `ricemath_finite_math_capi.dll` on Windows. If no library is found, the first call throws a `DllNotFoundException` whose message names the variable and the file name.

From the source, run these steps in the repository root:

1. `cargo build --release -p ricemath-finite-math-capi`
2. `dotnet build csharp/src/RiceMath.FiniteMath.csproj`
3. `dotnet add <your-project> reference csharp/src/RiceMath.FiniteMath.csproj`
4. Set the environment variable `RICEMATH_FINITE_MATH_LIB` to the full path of the C library in `target/release/` (see the file names above).

## A complete example

```csharp
using System;
using System.Globalization;
using RiceMath.FiniteMath;

CultureInfo c = CultureInfo.InvariantCulture;

// A loan of 200000 at 6 % a year, paid every month for 30 years.
double payment = Calc.Pmt(0.06 / 12, 360, 200000.0, 0.0, When.End);
Console.WriteLine("Monthly payment: " + payment.ToString("F2", c));

Period[] table = Calc.Schedule(0.06 / 12, 360, 200000.0);
Period first = table[0];
Console.WriteLine("Payment 1: interest " + first.Interest.ToString("F2", c) + ", principal " + first.Principal.ToString("F2", c) + ", balance " + first.Balance.ToString("F2", c));

try
{
    Calc.Pmt(-1.0, 360, 200000.0, 0.0, When.End);
}
catch (FiniteMathException e)
{
    Console.WriteLine("Error kind: " + e.Kind);
    Console.WriteLine("Input: " + e.Field);
    Console.WriteLine("Reason: " + e.Reason);
}
```

It prints:

```text
Monthly payment: -1199.10
Payment 1: interest 1000.00, principal 199.10, balance 199800.90
Error kind: InvalidInput
Input: rate
Reason: must be finite and greater than -1
```

Money that you pay out is negative, so the payment is negative. A rate is a decimal for one period: 0.005 means 0.5 % a month. A period count and a rate must use the same step. If you write only whole numbers as arguments, C# may choose the `float` form; write `1.0` instead of `1` to get the `double` form.

## The same call in F# and Visual Basic

F#:

```fsharp
open RiceMath.FiniteMath

let payment = Calc.Pmt(0.06 / 12.0, 360.0, 200000.0, 0.0, When.End)
printfn "Monthly payment: %.2f" payment
```

Visual Basic:

```vb
Imports RiceMath.FiniteMath

Module Example
    Sub Main()
        Dim payment As Double = Calc.Pmt(0.06 / 12.0, 360.0, 200000.0, 0.0, When.End)
        Console.WriteLine("Monthly payment: " & payment.ToString("F2", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

Both print `Monthly payment: -1199.10`.

## How to read an error

A method throws `FiniteMathException` when the library rejects an input. The exception has these members:

- `Kind`: the `ErrorKind`: `InvalidInput`, `LengthMismatch`, `Singular`, `NoValue`, `NoSolution`, `NullPointer`, `Panic`, `UnknownError` or `InvalidStdDev`.
- `Field`: the name of the input that the library names, for example `rate`.
- `Reason`: a short text.
- `Position`: the place of the argument in the call of the C function, or -1.
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`: extra numbers; each is `null` when the library did not set it.
- `Function`: the C# method that failed.

The error stops only the call. Your program goes on, and you can call the next method. A method never gives you a status code as a number. An array of the wrong length gives `LengthMismatch` before the C library runs. A negative size gives `InvalidInput`.

## Memory and threads

Each call uses its own memory and keeps none after it returns. The methods keep no state, so you can call them from many threads at the same time.

## Callbacks

No function of the C library takes a callback, so no method takes a delegate.

## Functions

Names are in PascalCase: the function `simple_interest` is `Calc.SimpleInterest`. A `uint32` input is a C# `uint`. A size is an `int`. A slice is a `ReadOnlySpan<double>` or a `ReadOnlySpan<float>`; an array converts to it. A result that is a list is an array. A row of a loan table is a `Period` (or `PeriodF32`), a `readonly record struct`. The text of each function below says what it does, what it needs and what it gives. `when` is optional and is `When.End` if you leave it out.

## Loans and savings over time

These functions use the sign rule: money that you pay out is negative, and money that you receive is positive. Each `rate` is the rate for one period (for example, the yearly rate divided by 12 for monthly payments), written as a decimal (0.05 means 5 %). `when` is `When.End` (pay at the end of each period, the default) or `When.Begin` (pay at the start).

### fv

**C#:** `Calc.Fv(double rate, double nper, double pmt, double pv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Pv(double rate, double nper, double pmt, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Pmt(double rate, double nper, double pv, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Nper(double rate, double pmt, double pv, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Rate(double nper, double pmt, double pv, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Ipmt(double rate, uint per, double nper, double pv, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Ppmt(double rate, uint per, double nper, double pv, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Npv(double rate, ReadOnlySpan<double> values)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**Inputs:**

- `rate`: decimal rate per step; finite, greater than -1.
- `values`: the amounts; at least one, all finite.

**Result:** The net present value, in your currency.

**It fails when:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite.

**Method:** Divides each amount by the growth factor of its time step and adds them.

### irr

**C#:** `Calc.Irr(ReadOnlySpan<double> values)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both a negative and a positive amount.

**Result:** The internal rate of return per time step, as a decimal.

**It fails when:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root.

**Method:** Searches for the rate where the net present value is 0.

### mirr

**C#:** `Calc.Mirr(ReadOnlySpan<double> values, double financeRate, double reinvestRate)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.SimpleInterest(double principal, double rate, double time)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**Inputs:**

- `principal`: starting amount; finite.
- `rate`: decimal rate per time unit; finite.
- `time`: number of time units; finite, 0 or more.

**Result:** The interest earned, in your currency.

**It fails when:** An input is not finite or `time` is below 0.

**Method:** Multiplies principal, rate and time.

### compound_amount

**C#:** `Calc.CompoundAmount(double principal, double annualRate, uint periodsPerYear, double years)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.ContinuousAmount(double principal, double annualRate, double years)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much money you have when interest is added at every moment.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**It fails when:** An input is not finite or `years` is below 0.

**Method:** Multiplies the principal by the exponential of rate times years.

### effective_rate

**C#:** `Calc.EffectiveRate(double nominalRate, uint periodsPerYear)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**Inputs:**

- `nominal_rate`: the quoted decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The effective yearly rate, as a decimal.

**It fails when:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less.

**Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### nominal_rate

**C#:** `Calc.NominalRate(double effectiveRate, uint periodsPerYear)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**Inputs:**

- `effective_rate`: the real decimal yearly rate; finite, greater than -1.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The quoted yearly rate, as a decimal.

**It fails when:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0.

**Method:** Takes the root of the growth factor and scales the result.

### time_to_multiple

**C#:** `Calc.TimeToMultiple(double rate, double multiple)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.AnnuityPv(double rate, double nper, double payment, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.AnnuityFv(double rate, double nper, double payment, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.GrowingAnnuityPv(double rate, double growth, double nper, double payment)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Perpetuity(double rate, double payment, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than 0.
- `payment`: amount of each payment; finite.
- `when`: `When.End` or `When.Begin`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below.

**Method:** Divides the payment by the rate.

### growing_perpetuity

**C#:** `Calc.GrowingPerpetuity(double rate, double growth, double payment)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth per period; finite, greater than -1; less than `rate`.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`.

**Method:** Divides the first payment by the rate minus the growth.

### sinking_fund_payment

**C#:** `Calc.SinkingFundPayment(double rate, double nper, double futureValue, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Schedule(double rate, uint nper, double principal)` returns `Period[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** An array of `Period` records, one for each payment. A `Period` has `number`, `payment`, `interest`, `principal` and `balance`. The `float` form gives `PeriodF32` records.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Computes the level payment, then steps through the periods one by one.

### balance_after

**C#:** `Calc.BalanceAfter(double rate, uint nper, double principal, uint k)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.TotalInterest(double rate, uint nper, double principal)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The total interest, in your currency.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Multiplies the level payment by `nper` and subtracts the principal.

### total_paid

**C#:** `Calc.TotalPaid(double rate, uint nper, double principal)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.StraightLine(double cost, double salvage, uint life)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.

**Result:** The depreciation of one period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0.

**Method:** Subtracts the salvage from the cost and divides by the life.

### declining_balance

**C#:** `Calc.DecliningBalance(double cost, double salvage, uint life, uint period)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.DoubleDecliningBalance(double cost, double salvage, uint life, uint period)` returns `double`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.SumOfYearsDigits(double cost, double salvage, uint life, uint period)` returns `double`. The same method with `float` arguments gives the single precision form.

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

In C# you pass a matrix as a flat `double[]` (or `float[]`), row by row, together with its size. The method gives the result as a new array.

A matrix is a table of numbers. You pass it as one flat list, row by row. All sizes must be 1 or more. Each list must have exactly the right length. You pass an output list, and the function writes into it. Some functions also need a `work` list for scratch space.

### add

**C#:** `Calc.Add(int rows, int cols, ReadOnlySpan<double> a, ReadOnlySpan<double> b)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Adds two tables of numbers, cell by cell.

**Inputs:**

- `rows`, `cols`: the size of both matrices; 1 or more.
- `a`, `b`: the matrices; `rows * cols` finite numbers each.
- `out`: the result; `rows * cols` numbers.

**Result:** The sum is written to `out`.

**It fails when:** A size is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Adds each pair of cells.

### multiply

**C#:** `Calc.Multiply(int m, int k, int p, ReadOnlySpan<double> a, ReadOnlySpan<double> b)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**Inputs:**

- `m`, `k`, `p`: `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns; each 1 or more.
- `a`, `b`: the matrices, finite.
- `out`: the result; `m * p` numbers.

**Result:** The product is written to `out`.

**It fails when:** A size is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Takes the sum of products of each row of `a` with each column of `b`.

### power

**C#:** `Calc.Power(int n, ReadOnlySpan<double> a, uint e)` returns `double[]`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Determinant(int n, ReadOnlySpan<double> a)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**Inputs:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `work`: scratch space.

**Result:** The determinant.

**It fails when:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows.

**Method:** Eliminates row by row with pivots and multiplies the pivots.

### solve

**C#:** `Calc.Solve(int n, ReadOnlySpan<double> a, ReadOnlySpan<double> b)` returns `double[]`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.Inverse(int n, ReadOnlySpan<double> a)` returns `double[]`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.IsRowStochastic(int n, ReadOnlySpan<double> p, double tol)` returns `boolean`. The same method with `float` arguments gives the single precision form.

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the matrix; `n * n` finite numbers.
- `tol`: the allowed error of a row sum; finite, 0 or more.

**Result:** `true` when the matrix is valid, `false` when it is not.

**It fails when:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite.

**Method:** Checks each entry and compares each row sum with 1.

### distribution_after

**C#:** `Calc.DistributionAfter(int n, ReadOnlySpan<double> p, ReadOnlySpan<double> start, uint steps)` returns `double[]`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.StationaryDistribution(int n, ReadOnlySpan<double> p)` returns `double[]`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.FundamentalMatrix(int t, ReadOnlySpan<double> q)` returns `double[]`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.ExpectedSteps(int t, ReadOnlySpan<double> q)` returns `double[]`. The same method with `float` arguments gives the single precision form.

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

**C#:** `Calc.AbsorptionProbabilities(int t, int a, ReadOnlySpan<double> q, ReadOnlySpan<double> r)` returns `double[]`. The same method with `float` arguments gives the single precision form.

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


## Dated cash flows

Present value and rate of return for cash flows on dates. Each method has a `double` and a `float` form.
A date can be a `DateOnly` or a `DateTime` (a time of day is cut to its day), or a 64-bit day number
(the C library takes day numbers; only the days after the first day count). A year has 365 days.
A day before the first day is an error (`InvalidInput`, field `day_numbers`).
This is mathematics, not advice.

- `Calc.Xnpv(rate, amounts, dates)`: present value of `amounts` at the `dates`, discounted to the first date. Result: a number in the unit of the amounts.
- `Calc.XnpvWith(rate, amounts, dayNumbers, yearDays)`: the same with `yearDays` days in a year.
- `Calc.Xirr(amounts, dates, guess)`: the rate where the present value is 0, nearest to `guess` (0.1 is usual). It fails with `NoSolution` when the amounts do not have both signs or no rate is found.
- `Calc.XirrAll(amounts, dayNumbers, low, high, maxRoots)`: all rates between `low` and `high`, at most `maxRoots`.
- `Calc.NpvDated(rate, amounts, times)` and `Calc.IrrDated(amounts, times)`: the same with times in years.
- `Calc.XnpvU(rate, rateStdDev, amounts, amountStdDevs, dayNumbers)` and `Calc.XirrU(amounts, amountStdDevs, dayNumbers, guess)`: the result and its standard deviation as a tuple `(Value, StdDev)`; the inputs are independent.

`xnpv_dates` of the Rust crate has no own method: `Xnpv` with `DateOnly` dates does the same.

```csharp
double[] amounts = [-10000, 2750, 4250, 3250, 2750];
long[] days = [0, 60, 303, 411, 456];
Console.WriteLine("dated xnpv " + Calc.Xnpv(0.09, amounts, days).ToString("F6", CultureInfo.InvariantCulture));
Console.WriteLine("dated xirr " + Calc.Xirr(amounts, days, 0.1).ToString("F6", CultureInfo.InvariantCulture));
```

Output:

```text
dated xnpv 2086.647602
dated xirr 0.373363
```

## Bonds and day counts

These methods are mathematics, not advice. The plain call comes first: `Calc.BondPrice(new Bond(face, couponRate, frequency, periods, redemption, nextCouponFraction), yieldRate)` gives a `BondPriceResult` (`Dirty`, `Accrued`, `Clean`). `Calc.BondYield(dirtyPrice, bond)` gives the yield a year. `Calc.BondDuration(bond, yieldRate)` gives a `BondDurationResult` (`Macaulay`, `Modified`, `Convexity`, `PriceChange1Bp`). `Calc.ZeroCouponPrice(face, yieldRate, frequency, years)` and `Calc.ZeroCouponYield(price, face, frequency, years)` price a bond that pays only its face value. `Calc.DayCountFactor(start, end, convention, nextCoupon, frequency)` gives a `DayCountFactorResult` (`Numerator`, `Denominator`, `Factor`); a date is `new Date(year, month, day)`, and `nextCoupon` and `frequency` are read only by `Convention.ActualActualIcma`. `Calc.DaysBetween(start, end)` gives the days, and `Calc.IsLeapYear(year)` tells a leap year. The `float` forms take `BondF32` and `float` numbers. A bad input throws `FiniteMathException` with `ErrorKind.InvalidInput`. Example:

```csharp
var p = Calc.BondPrice(new Bond(100.0, 0.05, 2, 10, 100.0, 1.0), 0.04);
Console.WriteLine($"{p.Dirty:F6} {p.Clean:F6}");
```

Output:

```text
104.491293 104.491293
```

## Functions without a C# method

These functions of the C header have no C# method. Each has a reason.

- `rm_finite_day_count_factor_f32`: offered as `Calc.DayCountFactorF32`; the date arguments have no float type, so it cannot be an overload of `Calc.DayCountFactor`.
- `rm_finite_error_kind`: a status code never goes back to you as a number; the exception has the kind as an `ErrorKind`.
- `rm_finite_error_kind_name`: the name of an error kind is the name of the `ErrorKind` constant.
- `rm_finite_loan_summary`: It gives a record of several results; the single functions that it joins are in this language.
- `rm_finite_loan_compare`: It gives a record of several results; the single functions that it joins are in this language.
- `rm_finite_extra_payment_effect`: It gives a record of several results; the single functions that it joins are in this language.
- `rm_finite_savings_goal`: It gives a record of several results; the single functions that it joins are in this language.
- `rm_finite_status_name`: a status code never goes back to you as a number; the exception has the kind as an `ErrorKind`.

`Calc.Version` gives the version of the C library.

## Numbers with an uncertainty

Plain calls do not change: the same signatures, the same errors, the same result bits. This section is for the case that you know how exact each input is. For the idea and the other languages, see [numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md).

To change from a plain call to an uncertain call, give one `Measured(value, stdDev)` for each real input, in the order of the plain method. `Measured.Exact(x)` is an input with a standard deviation of 0. Integers and `When` stay as they are. The result is a `MeasuredResult` with `Value`, `StdDev`, `Gradient`, `Warnings` and `IsAvailable`. `Value` has the same bits as the plain call.

```csharp
// plain
double plain = Calc.Pmt(0.06 / 12, 360, 200000.0, 0.0, When.End);

// uncertain: the rate is known to +/- 0.0005 a month
MeasuredResult measured = Calc.Pmt(
    new Measured(0.06 / 12, 0.0005), Measured.Exact(360.0), Measured.Exact(200000.0), Measured.Exact(0.0), When.End);
Console.WriteLine("Monthly payment: " + measured.Value.ToString("F2", c) + " +/- " + measured.StdDev.ToString("F2", c));
```

It prints:

```text
Monthly payment: -1199.10 +/- 77.15
```

If the nominal value plus or minus 2 standard deviations of an input leaves its range, you get the full result and a warning that names the input. It is not an error. `Warnings` lists it, and `ToString()` shows it, in the form `value +/- std_dev (near_limit: rate)`. With a rate of 0.005 and a standard deviation of 0.6:

```csharp
MeasuredResult wide = Calc.Pmt(new Measured(0.06 / 12, 0.6), Measured.Exact(360.0), Measured.Exact(200000.0), Measured.Exact(0.0));
Console.WriteLine("Warnings: " + string.Join(", ", wide.Warnings));
```

```text
Warnings: near_limit: rate
```

A standard deviation that is negative, infinite or not a number throws `FiniteMathException` with `Kind` equal to `InvalidStdDev` and `Field` equal to `std_dev`. An output that is unavailable has `IsAvailable` equal to `false`; reading `Value` then throws the exception with the reason. A function with one output throws at once.

For linked inputs, call the method that ends in `Propagate`, for example `Calc.PmtPropagate(value, stdDev, corr, when)`. It takes spans and a row-by-row correlation matrix (an empty span is the identity).

## Release notes

- **C# 0.1.2:** First release of the C# and .NET assembly. It has all 42 functions, for `double` and `float`, and it replays the reference results of the library.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-finite-math/issues). The C# files are at https://github.com/ricemath/ricemath-finite-math/tree/main/csharp .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The C ratio and integer forms have separate language tasks:

- `rm_finite_annuity_fv_i64`: the forms of this language come with its own task.
- `rm_finite_annuity_fv_ratio`: the forms of this language come with its own task.
- `rm_finite_annuity_pv_i64`: the forms of this language come with its own task.
- `rm_finite_annuity_pv_ratio`: the forms of this language come with its own task.
- `rm_finite_balance_after_i64`: the forms of this language come with its own task.
- `rm_finite_balance_after_ratio`: the forms of this language come with its own task.
- `rm_finite_compound_amount_i64`: the forms of this language come with its own task.
- `rm_finite_compound_amount_ratio`: the forms of this language come with its own task.
- `rm_finite_continuous_amount_i64`: the forms of this language come with its own task.
- `rm_finite_continuous_amount_ratio`: the forms of this language come with its own task.
- `rm_finite_declining_balance_i64`: the forms of this language come with its own task.
- `rm_finite_declining_balance_ratio`: the forms of this language come with its own task.
- `rm_finite_double_declining_balance_i64`: the forms of this language come with its own task.
- `rm_finite_double_declining_balance_ratio`: the forms of this language come with its own task.
- `rm_finite_effective_rate_i64`: the forms of this language come with its own task.
- `rm_finite_effective_rate_ratio`: the forms of this language come with its own task.
- `rm_finite_fv_i64`: the forms of this language come with its own task.
- `rm_finite_fv_ratio`: the forms of this language come with its own task.
- `rm_finite_growing_annuity_pv_i64`: the forms of this language come with its own task.
- `rm_finite_growing_annuity_pv_ratio`: the forms of this language come with its own task.
- `rm_finite_growing_perpetuity_i64`: the forms of this language come with its own task.
- `rm_finite_growing_perpetuity_ratio`: the forms of this language come with its own task.
- `rm_finite_ipmt_i64`: the forms of this language come with its own task.
- `rm_finite_ipmt_ratio`: the forms of this language come with its own task.
- `rm_finite_nominal_rate_i64`: the forms of this language come with its own task.
- `rm_finite_nominal_rate_ratio`: the forms of this language come with its own task.
- `rm_finite_nper_i64`: the forms of this language come with its own task.
- `rm_finite_nper_ratio`: the forms of this language come with its own task.
- `rm_finite_perpetuity_i64`: the forms of this language come with its own task.
- `rm_finite_perpetuity_ratio`: the forms of this language come with its own task.
- `rm_finite_pmt_i64`: the forms of this language come with its own task.
- `rm_finite_pmt_ratio`: the forms of this language come with its own task.
- `rm_finite_ppmt_i64`: the forms of this language come with its own task.
- `rm_finite_ppmt_ratio`: the forms of this language come with its own task.
- `rm_finite_pv_i64`: the forms of this language come with its own task.
- `rm_finite_pv_ratio`: the forms of this language come with its own task.
- `rm_finite_rate_i64`: the forms of this language come with its own task.
- `rm_finite_rate_ratio`: the forms of this language come with its own task.
- `rm_finite_simple_interest_i64`: the forms of this language come with its own task.
- `rm_finite_simple_interest_ratio`: the forms of this language come with its own task.
- `rm_finite_sinking_fund_payment_i64`: the forms of this language come with its own task.
- `rm_finite_sinking_fund_payment_ratio`: the forms of this language come with its own task.
- `rm_finite_straight_line_i64`: the forms of this language come with its own task.
- `rm_finite_straight_line_ratio`: the forms of this language come with its own task.
- `rm_finite_sum_of_years_digits_i64`: the forms of this language come with its own task.
- `rm_finite_sum_of_years_digits_ratio`: the forms of this language come with its own task.
- `rm_finite_time_to_multiple_i64`: the forms of this language come with its own task.
- `rm_finite_time_to_multiple_ratio`: the forms of this language come with its own task.
- `rm_finite_total_interest_i64`: the forms of this language come with its own task.
- `rm_finite_total_interest_ratio`: the forms of this language come with its own task.
- `rm_finite_total_paid_i64`: the forms of this language come with its own task.
- `rm_finite_total_paid_ratio`: the forms of this language come with its own task.
- `rm_finite_zero_coupon_price_i64`: the forms of this language come with its own task.
- `rm_finite_zero_coupon_price_ratio`: the forms of this language come with its own task.
- `rm_finite_zero_coupon_yield_i64`: the forms of this language come with its own task.
- `rm_finite_zero_coupon_yield_ratio`: the forms of this language come with its own task.
