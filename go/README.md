# finitemath, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with the questions that people ask about loans, savings, interest and the value of equipment. It also helps with chances that change over time, such as the share of customers that move between shops. You use it when you write a program and you want correct answers without writing the formulas yourself. Students, teachers, and people who write business or finance software use it. For example, you give the library a loan of 10 000, a yearly rate of 6 % and 60 monthly payments. It tells you the amount of each payment and how much interest you pay in total. The library gives the same answer on every computer.

## Install

Install the Go module with `go get ricemath.com/finite-math@v0.1.2`. You can also build it from a checkout of the repository:

```text
git clone https://github.com/ricemath/ricemath-finite-math.git
mkdir myprog
cd myprog
go mod init example.com/myprog
go work init . ../ricemath-finite-math/go
```

- Go version: 1.24 or later.
- Platforms: all platforms that Go supports. The package has no cgo and needs no other module. It builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- Import line: `import finitemath "ricemath.com/finite-math"`. The package name is `finitemath`.
- To check the checkout, run `go test ./...` in its `go` folder.

## Quick start

This program gets a result. It saves 100 now and 100 a month for 10 years at 5 % a year. Then it finds the payment of a loan of that amount.

```go
package main

import (
	"fmt"

	finitemath "ricemath.com/finite-math"
)

func main() {
	// Save 100 now and 100 a month for 10 years at 5 % a year.
	v, err := finitemath.Fv(0.05/12, 120.0, -100.0, -100.0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("future value: %.2f\n", v)
	// A loan of that amount (received: positive) is paid back with negative payments.
	p, err := finitemath.Pmt(0.05/12, 120.0, v, 0.0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("payment: %.2f\n", p)
}
```

```text
future value: 15692.93
payment: -166.45
```

This program shows an error. The rate -2 is below the limit, so the call fails.

```go
package main

import (
	"errors"
	"fmt"

	finitemath "ricemath.com/finite-math"
)

func main() {
	_, err := finitemath.Fv(-2.0, 120.0, -100.0, 0.0, finitemath.WhenEnd)
	var invalid *finitemath.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Println("bad input:", invalid.Name)
	}
	fmt.Println(errors.Is(err, finitemath.ErrInvalidInput))
	fmt.Println(err)
}
```

```text
bad input: rate
true
invalid input rate: must be finite and greater than -1
```

## Functions

Every function is generic over `Float` (`float32` or `float64`). Money that you pay out is negative. Money that you receive is positive. A `rate` is a decimal rate for one period (0.05 means 5 %). `WhenEnd` means a payment at the end of each period. `WhenBegin` means a payment at the start. Every function gives an `error` as its last result. Each example below is the body of a `main` function. It uses `fmt` and `finitemath`.

| Function | What it does |
|---|---|
| [`Fv`](#fv) | Tells you how much money you will have at the end, when you save a fixed amount each period. |
| [`Pv`](#pv) | Tells you what a series of future payments is worth today. |
| [`Pmt`](#pmt) | Tells you the payment to make in each period to pay off a loan, or to reach a savings goal. |
| [`Nper`](#nper) | Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment. |
| [`Rate`](#rate) | Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts. |
| [`Ipmt`](#ipmt) | Tells you how much of one payment is interest. |
| [`Ppmt`](#ppmt) | Tells you how much of one payment reduces the loan. |
| [`Npv`](#npv) | Tells you what a list of payments and receipts is worth today. |
| [`Irr`](#irr) | Tells you the return of a project: the rate at which its payments and receipts cancel out. |
| [`Mirr`](#mirr) | Tells you the return of a project when you borrow at one rate and invest the gains at another rate. |
| [`SimpleInterest`](#simpleinterest) | Tells you how much interest you earn when the interest is not added to the amount. |
| [`CompoundAmount`](#compoundamount) | Tells you how much money you have after interest is added to the amount again and again. |
| [`ContinuousAmount`](#continuousamount) | Tells you how much money you have when interest is added at every moment. |
| [`EffectiveRate`](#effectiverate) | Tells you the real yearly rate that you get when interest is added several times a year. |
| [`NominalRate`](#nominalrate) | Tells you the quoted yearly rate that gives a known real yearly rate. |
| [`TimeToMultiple`](#timetomultiple) | Tells you how long it takes for money to double, triple or grow by any other factor. |
| [`AnnuityPv`](#annuitypv) | Tells you what a series of equal payments is worth today. |
| [`AnnuityFv`](#annuityfv) | Tells you how much a series of equal payments grows to by the end. |
| [`GrowingAnnuityPv`](#growingannuitypv) | Tells you what a series of payments is worth today when each payment is larger than the one before. |
| [`Perpetuity`](#perpetuity) | Tells you what a payment that never ends is worth today. |
| [`GrowingPerpetuity`](#growingperpetuity) | Tells you what a never-ending payment that grows each period is worth today. |
| [`SinkingFundPayment`](#sinkingfundpayment) | Tells you how much to save in each period to reach a target amount. |
| [`NewSchedule`](#newschedule) | Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe. |
| [`BalanceAfter`](#balanceafter) | Tells you how much you still owe on a loan after some payments. |
| [`TotalInterest`](#totalinterest) | Tells you how much interest you pay over the whole life of a loan. |
| [`TotalPaid`](#totalpaid) | Tells you the total of all payments of a loan. |
| [`StraightLine`](#straightline) | Tells you the loss of value of an asset in each period when it loses the same amount every period. |
| [`DecliningBalance`](#decliningbalance) | Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period. |
| [`DoubleDecliningBalance`](#doubledecliningbalance) | Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line. |
| [`SumOfYearsDigits`](#sumofyearsdigits) | Tells you the loss of value of an asset in one period when it loses more in the early years. |
| [`Add`](#add) | Adds two tables of numbers, cell by cell. |
| [`Multiply`](#multiply) | Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities. |
| [`Power`](#power) | Applies a table of numbers to itself several times. |
| [`Determinant`](#determinant) | Tells you one number that sums up a square table. |
| [`Solve`](#solve) | Finds the unknown amounts that satisfy several linked equations at once. |
| [`Inverse`](#inverse) | Finds the table that undoes another table. |
| [`IsRowStochastic`](#isrowstochastic) | Checks that a table of chances is valid: no chance is below 0, and each row sums to 1. |
| [`DistributionAfter`](#distributionafter) | Tells you how likely each state is after a number of steps. |
| [`StationaryDistribution`](#stationarydistribution) | Tells you the long-term share of time in each state, when the chain runs for a very long time. |
| [`FundamentalMatrix`](#fundamentalmatrix) | Tells you how often the chain visits each transient state before it stops. |
| [`ExpectedSteps`](#expectedsteps) | Tells you how many steps the chain takes, on average, before it stops, from each transient state. |
| [`AbsorptionProbabilities`](#absorptionprobabilities) | Tells you the chance that the chain ends in each absorbing state, from each start state. |

### `Fv`

- **In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
- **Call:** `func Fv[T Float](rate, nper, pmt, pv T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | `T` (`float32` or `float64`) | periods | number of periods | finite, 0 or more |
| `pmt` | `T` (`float32` or `float64`) | currency | payment in each period, in your currency | finite |
| `pv` | `T` (`float32` or `float64`) | currency | amount at the start, in your currency | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The future value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Fv(0.05/12, 120.0, -100.0, -100.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
15692.93
```

- **Method:** Closed form of compound growth, with a stable form when the rate is near 0.

### `Pv`

- **In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
- **Call:** `func Pv[T Float](rate, nper, pmt, fv T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | `T` (`float32` or `float64`) | periods | number of periods | finite, 0 or more |
| `pmt` | `T` (`float32` or `float64`) | currency | payment in each period | finite |
| `fv` | `T` (`float32` or `float64`) | currency | amount at the end | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The present value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Pv(0.05/12, 120.0, -100.0, 0.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
9428.14
```

- **Method:** Closed form of discounting, with a stable form when the rate is near 0.

### `Pmt`

- **In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
- **Call:** `func Pmt[T Float](rate, nper, pv, fv T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | `T` (`float32` or `float64`) | periods | number of periods | finite, greater than 0 |
| `pv` | `T` (`float32` or `float64`) | currency | amount at the start | finite |
| `fv` | `T` (`float32` or `float64`) | currency | amount at the end | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The payment in each period, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Pmt(0.05/12, 360.0, 200000.0, 0.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
-1073.64
```

- **Method:** Solves the time value of money equation for the payment.

### `Nper`

- **In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
- **Call:** `func Nper[T Float](rate, pmt, pv, fv T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `pmt` | `T` (`float32` or `float64`) | currency | payment in each period | finite |
| `pv` | `T` (`float32` or `float64`) | currency | amount at the start | finite |
| `fv` | `T` (`float32` or `float64`) | currency | amount at the end | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The number of periods. It can have a fraction.
- **Errors:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Nper(0.05/12, -100.0, 5000.0, 0.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
56.18
```

- **Method:** Solves the time value of money equation for the number of periods with a logarithm.

### `Rate`

- **In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
- **Call:** `func Rate[T Float](nper, pmt, pv, fv T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nper` | `T` (`float32` or `float64`) | periods | number of periods | finite, greater than 0 |
| `pmt` | `T` (`float32` or `float64`) | currency | payment in each period | finite |
| `pv` | `T` (`float32` or `float64`) | currency | amount at the start | finite |
| `fv` | `T` (`float32` or `float64`) | currency | amount at the end | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The rate for one period, as a decimal.
- **Errors:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoSolution` (type `*NoSolutionError`, field `Reason`). The search found no answer. Check the signs of the amounts and the sizes of the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Rate(120.0, -100.0, 9500.0, 0.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6f\n", v)
```

```text
0.004030
```

- **Method:** Searches for the root of the time value of money equation on a grid, then refines it.

### `Ipmt`

- **In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
- **Call:** `func Ipmt[T Float](rate T, per uint32, nper, pv, fv T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `per` | `uint32` | payment number | the payment number | a whole number from 1 to `nper` |
| `nper` | `T` (`float32` or `float64`) | periods | number of periods | finite, greater than 0 |
| `pv` | `T` (`float32` or `float64`) | currency | loan amount | finite |
| `fv` | `T` (`float32` or `float64`) | currency | amount left at the end | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The interest part of payment number `per`.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Ipmt(0.05/12, 1, 360.0, 200000.0, 0.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
-833.33
```

- **Method:** Takes the balance before the payment and multiplies it by the rate.

### `Ppmt`

- **In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
- **Call:** `func Ppmt[T Float](rate T, per uint32, nper, pv, fv T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `per` | `uint32` | payment number | the payment number | a whole number from 1 to `nper` |
| `nper` | `T` (`float32` or `float64`) | periods | number of periods | finite, greater than 0 |
| `pv` | `T` (`float32` or `float64`) | currency | loan amount | finite |
| `fv` | `T` (`float32` or `float64`) | currency | amount left at the end | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The principal part of payment number `per`.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Ppmt(0.05/12, 1, 360.0, 200000.0, 0.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
-240.31
```

- **Method:** Takes the whole payment and subtracts the interest part.

### `Npv`

- **In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
- **Call:** `func Npv[T Float](rate T, values []T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per step | finite, greater than -1 |
| `values` | `[]T` | currency | the amounts | at least one, all finite |

- **Result:** `(T, error)`. The net present value, in your currency.
- **Errors:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Npv(0.1, []float64{-1000, 300, 400, 500})
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
-21.04
```

- **Method:** Divides each amount by the growth factor of its time step and adds them.

### `Irr`

- **In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.
- **Call:** `func Irr[T Float](values []T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | currency | the amounts | at least two, all finite, with both a negative and a positive amount |

- **Result:** `(T, error)`. The internal rate of return per time step, as a decimal.
- **Errors:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoSolution` (type `*NoSolutionError`, field `Reason`). The search found no answer. Check the signs of the amounts and the sizes of the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Irr([]float64{-1000, 300, 400, 500})
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6f\n", v)
```

```text
0.088963
```

- **Method:** Searches for the rate where the net present value is 0.

### `Mirr`

- **In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
- **Call:** `func Mirr[T Float](values []T, financeRate, reinvestRate T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | currency | the amounts | at least two, all finite, with both signs |
| `financeRate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate that you pay on money you borrow | finite, greater than -1 |
| `reinvestRate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate that you earn on gains | finite, greater than -1 |

- **Result:** `(T, error)`. The modified internal rate of return per time step.
- **Errors:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoSolution` (type `*NoSolutionError`, field `Reason`). The search found no answer. Check the signs of the amounts and the sizes of the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Mirr([]float64{-1000, 300, 400, 500}, 0.1, 0.12)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6f\n", v)
```

```text
0.098157
```

- **Method:** Compares the grown receipts with the discounted payments and takes a root.

### `SimpleInterest`

- **In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
- **Call:** `func SimpleInterest[T Float](principal, rate, time T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `T` (`float32` or `float64`) | currency | starting amount | finite |
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per time unit | finite |
| `time` | `T` (`float32` or `float64`) | time units | number of time units | finite, 0 or more |

- **Result:** `(T, error)`. The interest earned, in your currency.
- **Errors:** An input is not finite or `time` is below 0. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.SimpleInterest(1000.0, 0.05, 3.0)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
150.00
```

- **Method:** Multiplies principal, rate and time.

### `CompoundAmount`

- **In plain words:** Tells you how much money you have after interest is added to the amount again and again.
- **Call:** `func CompoundAmount[T Float](principal, annualRate T, periodsPerYear uint32, years T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `T` (`float32` or `float64`) | currency | starting amount | finite |
| `annualRate` | `T` (`float32` or `float64`) | rate per year, decimal | decimal yearly rate | finite |
| `periodsPerYear` | `uint32` | times a year | how many times a year interest is added | a whole number, 1 or more |
| `years` | `T` (`float32` or `float64`) | years | time in years | finite, 0 or more |

- **Result:** `(T, error)`. The total amount, in your currency.
- **Errors:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.CompoundAmount(1000.0, 0.05, 12, 3.0)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
1161.47
```

- **Method:** Raises the growth factor of one period to the number of periods.

### `ContinuousAmount`

- **In plain words:** Tells you how much money you have when interest is added at every moment.
- **Call:** `func ContinuousAmount[T Float](principal, annualRate, years T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `T` (`float32` or `float64`) | currency | starting amount | finite |
| `annualRate` | `T` (`float32` or `float64`) | rate per year, decimal | decimal yearly rate | finite |
| `years` | `T` (`float32` or `float64`) | years | time in years | finite, 0 or more |

- **Result:** `(T, error)`. The total amount, in your currency.
- **Errors:** An input is not finite or `years` is below 0. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.ContinuousAmount(1000.0, 0.05, 3.0)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
1161.83
```

- **Method:** Multiplies the principal by the exponential of rate times years.

### `EffectiveRate`

- **In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.
- **Call:** `func EffectiveRate[T Float](nominalRate T, periodsPerYear uint32) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominalRate` | `T` (`float32` or `float64`) | rate per year, decimal | the quoted decimal yearly rate | finite |
| `periodsPerYear` | `uint32` | times a year | how many times a year interest is added | a whole number, 1 or more |

- **Result:** `(T, error)`. The effective yearly rate, as a decimal.
- **Errors:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.EffectiveRate(0.12, 12)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6f\n", v)
```

```text
0.126825
```

- **Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### `NominalRate`

- **In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
- **Call:** `func NominalRate[T Float](effectiveRate T, periodsPerYear uint32) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveRate` | `T` (`float32` or `float64`) | rate per year, decimal | the real decimal yearly rate | finite, greater than -1 |
| `periodsPerYear` | `uint32` | times a year | how many times a year interest is added | a whole number, 1 or more |

- **Result:** `(T, error)`. The quoted yearly rate, as a decimal.
- **Errors:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.NominalRate(0.126825, 12)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6f\n", v)
```

```text
0.120000
```

- **Method:** Takes the root of the growth factor and scales the result.

### `TimeToMultiple`

- **In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.
- **Call:** `func TimeToMultiple[T Float](rate, multiple T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per time unit | finite, greater than -1 |
| `multiple` | `T` (`float32` or `float64`) | factor (2 means double) | the growth factor you want (2 means double) | finite, greater than 0 |

- **Result:** `(T, error)`. The time, in the time unit of the rate.
- **Errors:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.TimeToMultiple(0.07, 2.0)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", v)
```

```text
10.2448
```

- **Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

### `AnnuityPv`

- **In plain words:** Tells you what a series of equal payments is worth today.
- **Call:** `func AnnuityPv[T Float](rate, nper, payment T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | `T` (`float32` or `float64`) | periods | number of payments | finite, 0 or more |
| `payment` | `T` (`float32` or `float64`) | currency | amount of each payment | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The present value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.AnnuityPv(0.01, 12.0, 100.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
1125.51
```

- **Method:** Sums the discounted payments with a closed form.

### `AnnuityFv`

- **In plain words:** Tells you how much a series of equal payments grows to by the end.
- **Call:** `func AnnuityFv[T Float](rate, nper, payment T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | `T` (`float32` or `float64`) | periods | number of payments | finite, 0 or more |
| `payment` | `T` (`float32` or `float64`) | currency | amount of each payment | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The future value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.AnnuityFv(0.01, 12.0, 100.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
1268.25
```

- **Method:** Sums the grown payments with a closed form.

### `GrowingAnnuityPv`

- **In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.
- **Call:** `func GrowingAnnuityPv[T Float](rate, growth, nper, payment T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `growth` | `T` (`float32` or `float64`) | rate per period, decimal | decimal growth of the payment per period | finite, greater than -1 |
| `nper` | `T` (`float32` or `float64`) | periods | number of payments | finite, 0 or more |
| `payment` | `T` (`float32` or `float64`) | currency | the first payment | finite |

- **Result:** `(T, error)`. The present value, in your currency.
- **Errors:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.GrowingAnnuityPv(0.08, 0.03, 10.0, 100.0)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
755.01
```

- **Method:** Sums the discounted growing payments with a closed form.

### `Perpetuity`

- **In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
- **Call:** `func Perpetuity[T Float](rate, payment T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than 0 |
| `payment` | `T` (`float32` or `float64`) | currency | amount of each payment | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The present value, in your currency.
- **Errors:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.Perpetuity(0.05, 100.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
2000.00
```

- **Method:** Divides the payment by the rate.

### `GrowingPerpetuity`

- **In plain words:** Tells you what a never-ending payment that grows each period is worth today.
- **Call:** `func GrowingPerpetuity[T Float](rate, growth, payment T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `growth` | `T` (`float32` or `float64`) | rate per period, decimal | decimal growth per period | finite, greater than -1; less than `rate` |
| `payment` | `T` (`float32` or `float64`) | currency | the first payment | finite |

- **Result:** `(T, error)`. The present value, in your currency.
- **Errors:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.GrowingPerpetuity(0.08, 0.03, 100.0)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
2000.00
```

- **Method:** Divides the first payment by the rate minus the growth.

### `SinkingFundPayment`

- **In plain words:** Tells you how much to save in each period to reach a target amount.
- **Call:** `func SinkingFundPayment[T Float](rate, nper, futureValue T, when When) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | `T` (`float32` or `float64`) | periods | number of payments | finite, greater than 0 |
| `futureValue` | `T` (`float32` or `float64`) | currency | the target amount | finite |
| `when` | `When` | none | `WhenEnd` or `WhenBegin` | none |

- **Result:** `(T, error)`. The payment in each period, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.SinkingFundPayment(0.01, 12.0, 10000.0, finitemath.WhenEnd)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
788.49
```

- **Method:** Divides the target by the growth factor of an annuity.

### `NewSchedule`

- **In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
- **Call:** `func NewSchedule[T Float](rate T, nper uint32, principal T) (*Schedule[T], error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | `uint32` | periods | number of payments | a whole number, 1 or more |
| `principal` | `T` (`float32` or `float64`) | currency | loan amount | finite |

- **Result:** `(*Schedule[T], error)`. `Schedule` gives one `Period` at a time with `Next` or `All`. `Len` gives the number of payments left. A `Period` has the fields `Number` (`uint32`), `Payment`, `Interest`, `Principal` and `Balance` (each `T`, in your currency).
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
s, err := finitemath.NewSchedule(0.01, 3, 1000.0)
if err != nil {
	fmt.Println(err)
	return
}
for p := range s.All() {
	fmt.Printf("%d %.2f %.2f %.2f %.2f\n", p.Number, p.Payment, p.Interest, p.Principal, p.Balance)
}
```

```text
1 340.02 10.00 330.02 669.98
2 340.02 6.70 333.32 336.66
3 340.02 3.37 336.66 0.00
```

- **Method:** Computes the level payment, then steps through the periods one by one.

### `BalanceAfter`

- **In plain words:** Tells you how much you still owe on a loan after some payments.
- **Call:** `func BalanceAfter[T Float](rate T, nper uint32, principal T, k uint32) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | `uint32` | periods | number of payments | a whole number, 1 or more |
| `principal` | `T` (`float32` or `float64`) | currency | loan amount | finite |
| `k` | `uint32` | payments | the number of payments made | a whole number from 0 to `nper` |

- **Result:** `(T, error)`. The balance, in your currency. It is 0 when `k` equals `nper`.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.BalanceAfter(0.01, 12, 1000.0, 6)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
514.92
```

- **Method:** Uses a closed form for the balance of a level-payment loan.

### `TotalInterest`

- **In plain words:** Tells you how much interest you pay over the whole life of a loan.
- **Call:** `func TotalInterest[T Float](rate T, nper uint32, principal T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | `uint32` | periods | number of payments | a whole number, 1 or more |
| `principal` | `T` (`float32` or `float64`) | currency | loan amount | finite |

- **Result:** `(T, error)`. The total interest, in your currency.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.TotalInterest(0.01, 12, 1000.0)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
66.19
```

- **Method:** Multiplies the level payment by `nper` and subtracts the principal.

### `TotalPaid`

- **In plain words:** Tells you the total of all payments of a loan.
- **Call:** `func TotalPaid[T Float](rate T, nper uint32, principal T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` (`float32` or `float64`) | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | `uint32` | periods | number of payments | a whole number, 1 or more |
| `principal` | `T` (`float32` or `float64`) | currency | loan amount | finite |

- **Result:** `(T, error)`. The sum of all payments, in your currency.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.TotalPaid(0.01, 12, 1000.0)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
1066.19
```

- **Method:** Multiplies the level payment by `nper`.

### `StraightLine`

- **In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.
- **Call:** `func StraightLine[T Float](cost, salvage T, life uint32) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `T` (`float32` or `float64`) | currency | price of the asset | finite, greater than 0 |
| `salvage` | `T` (`float32` or `float64`) | currency | value at the end of life | finite, from 0 to `cost` |
| `life` | `uint32` | periods | number of periods | a whole number, 1 or more |

- **Result:** `(T, error)`. The depreciation of one period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.StraightLine(10000.0, 1000.0, 9)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
1000.00
```

- **Method:** Subtracts the salvage from the cost and divides by the life.

### `DecliningBalance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
- **Call:** `func DecliningBalance[T Float](cost, salvage T, life, period uint32) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `T` (`float32` or `float64`) | currency | price of the asset | finite, greater than 0 |
| `salvage` | `T` (`float32` or `float64`) | currency | value at the end of life | finite, from 0 to `cost` |
| `life` | `uint32` | periods | number of periods | a whole number, 1 or more |
| `period` | `uint32` | period number | the period you ask about | a whole number from 1 to `life` |

- **Result:** `(T, error)`. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.DecliningBalance(10000.0, 1000.0, 5, 1)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
3690.43
```

- **Method:** Uses the fixed rate that takes the cost down to the salvage.

### `DoubleDecliningBalance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
- **Call:** `func DoubleDecliningBalance[T Float](cost, salvage T, life, period uint32) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `T` (`float32` or `float64`) | currency | price of the asset | finite, greater than 0 |
| `salvage` | `T` (`float32` or `float64`) | currency | value at the end of life | finite, from 0 to `cost` |
| `life` | `uint32` | periods | number of periods | a whole number, 1 or more |
| `period` | `uint32` | period number | the period you ask about | a whole number from 1 to `life` |

- **Result:** `(T, error)`. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.DoubleDecliningBalance(10000.0, 1000.0, 5, 1)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
4000.00
```

- **Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

### `SumOfYearsDigits`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.
- **Call:** `func SumOfYearsDigits[T Float](cost, salvage T, life, period uint32) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `T` (`float32` or `float64`) | currency | price of the asset | finite, greater than 0 |
| `salvage` | `T` (`float32` or `float64`) | currency | value at the end of life | finite, from 0 to `cost` |
| `life` | `uint32` | periods | number of periods | a whole number, 1 or more |
| `period` | `uint32` | period number | the period you ask about | a whole number from 1 to `life` |

- **Result:** `(T, error)`. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
v, err := finitemath.SumOfYearsDigits(10000.0, 1000.0, 5, 1)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
3000.00
```

- **Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

### `Add`

- **In plain words:** Adds two tables of numbers, cell by cell.
- **Call:** `func Add[T Float](rows, cols int, a, b, out []T) error`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rows` | `int` | none | the size of both matrices | 1 or more |
| `cols` | `int` | none | the size of both matrices | 1 or more |
| `a` | `[]T` | none | the matrices | `rows * cols` finite numbers each |
| `b` | `[]T` | none | the matrices | `rows * cols` finite numbers each |
| `out` | `[]T` | none | the result | `rows * cols` numbers |

- **Result:** Only an `error`. The sum is written to `out`.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
a := []float64{1, 2, 3, 4}
b := []float64{5, 6, 7, 8}
out := make([]float64, 4)
err := finitemath.Add(2, 2, a, b, out)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", out)
```

```text
[6.0000 8.0000 10.0000 12.0000]
```

- **Method:** Adds each pair of cells.

### `Multiply`

- **In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
- **Call:** `func Multiply[T Float](m, k, p int, a, b, out []T) error`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `int` | none | `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns | each 1 or more |
| `k` | `int` | payments | `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns | each 1 or more |
| `p` | `int` | chance (0 to 1) | `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns | each 1 or more |
| `a` | `[]T` | none | the matrices, finite | none |
| `b` | `[]T` | none | the matrices, finite | none |
| `out` | `[]T` | none | the result | `m * p` numbers |

- **Result:** Only an `error`. The product is written to `out`.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
a := []float64{1, 2, 3, 4}
b := []float64{5, 6, 7, 8}
out := make([]float64, 4)
err := finitemath.Multiply(2, 2, 2, a, b, out)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", out)
```

```text
[19.0000 22.0000 43.0000 50.0000]
```

- **Method:** Takes the sum of products of each row of `a` with each column of `b`.

### `Power`

- **In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.
- **Call:** `func Power[T Float](n int, a []T, e uint32, out, work []T) error`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the size of the square matrix | 1 or more |
| `a` | `[]T` | none | the matrix | `n * n` finite numbers |
| `e` | `uint32` | none | the power | a whole number, 0 or more |
| `out` | `[]T` | none | the result | `n * n` numbers |
| `work` | `[]T` | none | scratch space | none |

- **Result:** Only an `error`. The matrix to the power `e` is written to `out`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
a := []float64{1, 1, 1, 0}
out := make([]float64, 4)
work := make([]float64, 8)
err := finitemath.Power(2, a, 10, out, work)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", out)
```

```text
[89.0000 55.0000 55.0000 34.0000]
```

- **Method:** Multiplies by repeated squaring.

### `Determinant`

- **In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
- **Call:** `func Determinant[T Float](n int, a, work []T) (T, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the size | 1 or more |
| `a` | `[]T` | none | the matrix | `n * n` finite numbers |
| `work` | `[]T` | none | scratch space | none |

- **Result:** `(T, error)`. The determinant.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
a := []float64{4, 3, 6, 3}
work := make([]float64, 4)
v, err := finitemath.Determinant(2, a, work)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.2f\n", v)
```

```text
-6.00
```

- **Method:** Eliminates row by row with pivots and multiplies the pivots.

### `Solve`

- **In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
- **Call:** `func Solve[T Float](n int, a, b, x, work []T) error`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the number of unknowns | 1 or more |
| `a` | `[]T` | none | the coefficient matrix | `n * n` finite numbers |
| `b` | `[]T` | none | the right-hand side | `n` finite numbers |
| `x` | `[]T` | none | the result | `n` numbers |
| `work` | `[]T` | none | scratch space | none |

- **Result:** Only an `error`. The unknowns are written to `x`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer). The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  - `ErrSingular` (no type, no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
a := []float64{2, 1, 1, 3}
b := []float64{3, 5}
x := make([]float64, 2)
work := make([]float64, 4)
err := finitemath.Solve(2, a, b, x, work)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", x)
```

```text
[0.8000 1.4000]
```

- **Method:** Eliminates with pivots, then solves backwards.

### `Inverse`

- **In plain words:** Finds the table that undoes another table.
- **Call:** `func Inverse[T Float](n int, a, out, work []T) error`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the size | 1 or more |
| `a` | `[]T` | none | the matrix | `n * n` finite numbers |
| `out` | `[]T` | none | the result | `n * n` numbers |
| `work` | `[]T` | none | scratch space | none |

- **Result:** Only an `error`. The inverse is written to `out`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  - `ErrSingular` (no type, no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
a := []float64{4, 7, 2, 6}
out := make([]float64, 4)
work := make([]float64, 4)
err := finitemath.Inverse(2, a, out, work)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", out)
```

```text
[0.6000 -0.7000 -0.2000 0.4000]
```

- **Method:** Eliminates with pivots on the matrix next to the identity matrix.

### `IsRowStochastic`

- **In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
- **Call:** `func IsRowStochastic[T Float](n int, p []T, tol T) (bool, error)`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the number of states | 1 or more |
| `p` | `[]T` | chance (0 to 1) | the matrix | `n * n` finite numbers |
| `tol` | `T` (`float32` or `float64`) | row sum | the allowed error of a row sum | finite, 0 or more |

- **Result:** `(bool, error)`. `true` when the matrix is valid, `false` when it is not.
- **Errors:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
p := []float64{0.9, 0.1, 0.5, 0.5}
ok, err := finitemath.IsRowStochastic(2, p, 1e-9)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(ok)
```

```text
true
```

- **Method:** Checks each entry and compares each row sum with 1.

### `DistributionAfter`

- **In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
- **Call:** `func DistributionAfter[T Float](n int, p, start []T, steps uint32, out, work []T) error`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the number of states | 1 or more |
| `p` | `[]T` | chance (0 to 1) | the transition matrix | `n * n` finite numbers |
| `start` | `[]T` | chance (0 to 1) | the chances at the start | `n` finite numbers |
| `steps` | `uint32` | steps | the number of steps | a whole number, 0 or more |
| `out` | `[]T` | none | the result | `n` numbers |
| `work` | `[]T` | none | scratch space | none |

- **Result:** Only an `error`. The chances after `steps` are written to `out`.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  - `ErrNoValue` (type `*NoValueError`, field `Reason`). The inputs are valid, but no finite result exists. Read `Reason`, then change the inputs.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
p := []float64{0.9, 0.1, 0.5, 0.5}
start := []float64{1, 0}
out := make([]float64, 2)
work := make([]float64, 2)
err := finitemath.DistributionAfter(2, p, start, 3, out, work)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", out)
```

```text
[0.8440 0.1560]
```

- **Method:** Multiplies the start vector by the matrix power.

### `StationaryDistribution`

- **In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.
- **Call:** `func StationaryDistribution[T Float](n int, p, out, work []T) error`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the number of states | 1 or more |
| `p` | `[]T` | chance (0 to 1) | the transition matrix | `n * n` finite numbers |
| `out` | `[]T` | none | the result | `n` numbers |
| `work` | `[]T` | none | scratch space | none |

- **Result:** Only an `error`. The long-term chances are written to `out`.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  - `ErrSingular` (no type, no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
p := []float64{0.9, 0.1, 0.5, 0.5}
out := make([]float64, 2)
work := make([]float64, 10)
err := finitemath.StationaryDistribution(2, p, out, work)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", out)
```

```text
[0.8333 0.1667]
```

- **Method:** Solves the balance equations together with the rule that the chances sum to 1.

### `FundamentalMatrix`

- **In plain words:** Tells you how often the chain visits each transient state before it stops.
- **Call:** `func FundamentalMatrix[T Float](t int, q, out, work []T) error`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `int` | none | the number of transient states | 1 or more |
| `q` | `[]T` | chance (0 to 1) | the transient matrix | `t * t` finite numbers |
| `out` | `[]T` | none | the result | `t * t` numbers |
| `work` | `[]T` | none | scratch space | none |

- **Result:** Only an `error`. The fundamental matrix is written to `out`.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  - `ErrSingular` (no type, no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
q := []float64{0.5, 0.25, 0.25, 0.5}
out := make([]float64, 4)
work := make([]float64, 8)
err := finitemath.FundamentalMatrix(2, q, out, work)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", out)
```

```text
[2.6667 1.3333 1.3333 2.6667]
```

- **Method:** Inverts the identity matrix minus `q`.

### `ExpectedSteps`

- **In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.
- **Call:** `func ExpectedSteps[T Float](t int, q, out, work []T) error`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `int` | none | the number of transient states | 1 or more |
| `q` | `[]T` | chance (0 to 1) | the transient matrix | `t * t` finite numbers |
| `out` | `[]T` | none | the result | `t` numbers |
| `work` | `[]T` | none | scratch space | none |

- **Result:** Only an `error`. The expected number of steps for each start state is written to `out`.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  - `ErrSingular` (no type, no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
q := []float64{0.5, 0.25, 0.25, 0.5}
out := make([]float64, 2)
work := make([]float64, 10)
err := finitemath.ExpectedSteps(2, q, out, work)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", out)
```

```text
[4.0000 4.0000]
```

- **Method:** Sums each row of the fundamental matrix.

### `AbsorptionProbabilities`

- **In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.
- **Call:** `func AbsorptionProbabilities[T Float](t, a int, q, r, out, work []T) error`. With `float32` arguments, the same call gives a `float32` result.
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `int` | none | the number of transient states | 1 or more |
| `a` | `int` | none | the number of absorbing states | 1 or more |
| `q` | `[]T` | chance (0 to 1) | the transient matrix | `t * t` finite numbers |
| `r` | `[]T` | chance (0 to 1) | the exit matrix | `t * a` finite numbers |
| `out` | `[]T` | none | the result | `t * a` numbers |
| `work` | `[]T` | none | scratch space | none |

- **Result:** Only an `error`. The chances are written to `out`.
- **Errors:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The error kinds are:
  - `ErrInvalidInput` (type `*InvalidInputError`, fields `Name` and `Reason`). An input is outside its limits. `Name` names the input. Correct that input.
  - `ErrLengthMismatch` (type `*LengthMismatchError`, fields `Name`, `Expected` and `Found`). A slice has the wrong length. Make the slice as long as `Expected`.
  - `ErrSingular` (no type, no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Test the kind with `errors.Is(err, finitemath.ErrInvalidInput)`. Read the fields with `errors.As`.
- **Example:**

```go
q := []float64{0.5, 0.25, 0.25, 0.5}
r := []float64{0.25, 0.25}
out := make([]float64, 2)
work := make([]float64, 12)
err := finitemath.AbsorptionProbabilities(2, 1, q, r, out, work)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f\n", out)
```

```text
[1.0000 1.0000]
```

- **Method:** Multiplies the fundamental matrix by `r`.

## Errors

Every error is a Go `error`. Each kind has a sentinel value:

| Sentinel | Type and fields | Text |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError`: `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrLengthMismatch` | `*LengthMismatchError`: `Name`, `Expected`, `Found` | `slice {name} has length {found}, the dimensions need {expected}` |
| `ErrSingular` | none | `the matrix is singular` |
| `ErrNoValue` | `*NoValueError`: `Reason` | `no value: {reason}` |
| `ErrNoSolution` | `*NoSolutionError`: `Reason` | `no solution: {reason}` |

- Use `errors.Is(err, finitemath.ErrSingular)` to test the kind.
- Use `errors.As(err, &invalid)` with `var invalid *finitemath.InvalidInputError` to read the fields.
- The second quick start program above shows both calls.

## Number types

- Every function is generic over `Float`. `Float` is `float32` or `float64`, or a type whose underlying type is one of them.
- All arguments of one call have the same float type.
- A count that must be a whole number is a `uint32` or an `int`. See the call line of each function.
- A matrix is a slice in row-major order: element `(i, j)` of a matrix with `cols` columns is at index `i*cols+j`.
- You make the `out` slice and the `work` slice. The sizes are in the table: `Power` needs `2*n*n`, `Solve`, `Inverse` and `Determinant` need `n*n`, `DistributionAfter` needs `n`, `StationaryDistribution` needs `2*n*n+n`, `FundamentalMatrix` needs `2*t*t`, `ExpectedSteps` needs `2*t*t+t` and `AbsorptionProbabilities` needs `3*t*t`.
- `When` is `WhenEnd` or `WhenBegin`. Its `String` method gives `end` or `begin`.
- The package works on floats only. It has no money type. Round an amount to cents in your own code.
- For `float32`, the four math functions (`log`, `log1p`, `exp` and `expm1`) are computed through `float64` and the result is rounded to `float32`.

## Accuracy

The validation report covers 42 functions in both float types. It has 3118 `float64` rows (348 of them error cases) and 3094 `float32` rows (395 error cases). The reference is a calculation at 80 digits (mpmath). The largest error is 7.2 for `float64` and 11.66 for `float32`, both in `distribution_after`. The unit is `eps * scale`: `eps` is the machine epsilon of the type, and `scale` is the condition scale of the case. These values are maxima over the test cases. They are not limits for all inputs. The full report is [docs/validation-report.json](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/validation-report.json).

The Go package takes the same steps as the Rust library. It uses the Go `math` package for `log`, `log1p`, `exp` and `expm1`. The last bit of some results can differ from the Rust result.

## Whole tasks in one call

- `LoanSummary(principal, ratePercentPerYear, paymentsPerYear, payments, firstPayment)` gives the payment, the total paid, the total interest, the first interest and principal, the date of the last payment and the schedule of a loan.
- `LoanCompare(a, b)` takes two `LoanTerms` and tells which loan costs less (`CheaperFirst`, `CheaperSecond` or `CheaperEqual`), with the payment and the total cost (payments plus fees) of each.
- `ExtraPaymentEffect(principal, ratePercentPerYear, paymentsPerYear, payments, extraPayment)` tells how many payments and how much interest an extra payment in each period saves.
- `SavingsGoal(target, startBalance, ratePercentPerYear, depositsPerYear, deposits, when)` tells the deposit in each period that reaches a target.
- `ErrorKind(code)` and `ErrorKindName(code)` give the kind of an error code of the C library, and its name such as `invalid_input`.

The rate is a nominal percent a year (6.4 is 6.4 %). Payments a year are 1, 2, 3, 4, 6, 12, 26 or 52. The tests compare these results with the shared reference table.

## Numbers with an uncertainty

The plain calls above do not change. For an input that comes from a measurement, use the function with the suffix `U`, with one `Measured` (`Value`, `StdDev`) for each input, in the order of the plain function: `PmtU(rate, nper, pv, fv, when)` takes the place of `Pmt`. The result has `Value`, `StdDev` and `Warning`. Read the [guide](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

- **0.1.2 (in the repository, no tag yet):** the Go package has all 42 functions in `float32` and `float64`. The version is the version of the Rust crate.
- The Rust crate `ricemath-finite-math` is on crates.io. Releases: 0.1.0 and 0.1.1, both on 2026-12-08. The Go package has the same functions.
- Go release tags have the form `go/vX.Y.Z`. Version v0 makes no promise of stability.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md).

## Help

If you find a fault or have a question, open an issue: [issues page](https://github.com/ricemath/ricemath-finite-math/issues).

## Technical notes

- The package is a pure Go port of the Rust library. It has no cgo and no call into Rust. Arguments follow the order of the Rust function.
- A product that feeds a sum is written `T(x*y) + z`. The conversion rounds the product first, so that Go does not fuse it into one operation (FMA) on some processors.
- The tests of the `go` folder replay the reference rows in both precisions with the check `|y - o| <= k * eps * scale`. Run them with `go test ./...` in the `go` folder.
- The optional cgo package `ricemath.com/finite-math/cgo` calls the Rust library through its C interface. It needs a C compiler and the static library built with `cargo build --release -p ricemath-finite-math-capi`. The pure Go package is the default.
- The page examples are run by `go/page_examples_test.go`. It compares each output with the text block after the example.
- More detail: [docs/go.md](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
