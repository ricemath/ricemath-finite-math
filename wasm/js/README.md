# @ricemath/finite-math

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with the questions that people ask about loans, savings, interest and the value of equipment. It also helps with chances that change over time, such as the share of customers that move between shops. You use it when you write a program and you want correct answers without writing the formulas yourself. Students, teachers, and people who write business or finance software use it. For example, you give the library a loan of 10 000, a yearly rate of 6 % and 60 monthly payments. It tells you the amount of each payment and how much interest you pay in total. The library gives the same answer on every computer.

This package is the JavaScript and TypeScript form of the library. It has type declarations. Every number comes from the packaged `finite-math.wasm` file (a WebAssembly module made from the Rust code). The JavaScript wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/finite-math@0.1.2
```

If the registry does not have this version, build it from the source: see the steps in [the WebAssembly guide](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/wasm.md).

- The package needs Node 22 or later, or a browser with WebAssembly.
- The package is an ES module only.
- It has no runtime dependency and works on any platform that runs Node 22 or a current browser.

Import line:

```js
import { load, FiniteMathError, STATUS } from "@ricemath/finite-math";
```

## Quick start

Node: a program that gets results.

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(`pmt: ${m.f64.pmt(0.05 / 12, 360, 200000, 0).toPrecision(15)}`);
console.log(`irr: ${m.f64.irr([-100, 39, 59, 55, 20])}`);
```

```text
pmt: -1073.64324602428
irr: 0.2809484211599611
```

A positive loan principal gives a negative payment. Paid and received cash flows have opposite signs.

Node: a program that shows an error.

```js
import { load, FiniteMathError } from "@ricemath/finite-math";

const m = await load();
try {
  m.f64.fv(-1, 12, -100, -100);
} catch (error) {
  if (error instanceof FiniteMathError) console.log(`error: ${error.code} ${error.input}`);
}
```

```text
error: invalid_input rate
```

Browser: call `load()` with no argument. It fetches `finite-math.wasm` from the folder of `finite-math.js`.

A bundler can move the .wasm file. Then fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`:

```js
import { load } from "@ricemath/finite-math";

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
const compiled = await WebAssembly.compile(bytes);
const m2 = await load(compiled);
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. The `f64` and `f32` objects have the same functions. The `f64` object uses 64-bit floats (double precision). The `f32` object uses 32-bit floats (single precision).

Pass `"begin"` as the last argument of a function with `when` for payments at the start of each period. The default is `"end"`. The function `call(name, args, when?)` calls a module function by its snake_case name and returns a `Float64Array`.

Money that you receive is positive, and money that you pay is negative.

| Function | What it does |
|---|---|
| [`fv`](#fv) | Tells you how much money you will have at the end, when you save a fixed amount each period. |
| [`pv`](#pv) | Tells you what a series of future payments is worth today. |
| [`pmt`](#pmt) | Tells you the payment to make in each period to pay off a loan, or to reach a savings goal. |
| [`nper`](#nper) | Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment. |
| [`rate`](#rate) | Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts. |
| [`ipmt`](#ipmt) | Tells you how much of one payment is interest. |
| [`ppmt`](#ppmt) | Tells you how much of one payment reduces the loan. |
| [`npv`](#npv) | Tells you what a list of payments and receipts is worth today. |
| [`irr`](#irr) | Tells you the return of a project: the rate at which its payments and receipts cancel out. |
| [`mirr`](#mirr) | Tells you the return of a project when you borrow at one rate and invest the gains at another rate. |
| [`simpleInterest`](#simpleinterest) | Tells you how much interest you earn when the interest is not added to the amount. |
| [`compoundAmount`](#compoundamount) | Tells you how much money you have after interest is added to the amount again and again. |
| [`continuousAmount`](#continuousamount) | Tells you how much money you have when interest is added at every moment. |
| [`effectiveRate`](#effectiverate) | Tells you the real yearly rate that you get when interest is added several times a year. |
| [`nominalRate`](#nominalrate) | Tells you the quoted yearly rate that gives a known real yearly rate. |
| [`timeToMultiple`](#timetomultiple) | Tells you how long it takes for money to double, triple or grow by any other factor. |
| [`annuityPv`](#annuitypv) | Tells you what a series of equal payments is worth today. |
| [`annuityFv`](#annuityfv) | Tells you how much a series of equal payments grows to by the end. |
| [`growingAnnuityPv`](#growingannuitypv) | Tells you what a series of payments is worth today when each payment is larger than the one before. |
| [`perpetuity`](#perpetuity) | Tells you what a payment that never ends is worth today. |
| [`growingPerpetuity`](#growingperpetuity) | Tells you what a never-ending payment that grows each period is worth today. |
| [`sinkingFundPayment`](#sinkingfundpayment) | Tells you how much to save in each period to reach a target amount. |
| [`schedule`](#schedule) | Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe. |
| [`balanceAfter`](#balanceafter) | Tells you how much you still owe on a loan after some payments. |
| [`totalInterest`](#totalinterest) | Tells you how much interest you pay over the whole life of a loan. |
| [`totalPaid`](#totalpaid) | Tells you the total of all payments of a loan. |
| [`straightLine`](#straightline) | Tells you the loss of value of an asset in each period when it loses the same amount every period. |
| [`decliningBalance`](#decliningbalance) | Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period. |
| [`doubleDecliningBalance`](#doubledecliningbalance) | Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line. |
| [`sumOfYearsDigits`](#sumofyearsdigits) | Tells you the loss of value of an asset in one period when it loses more in the early years. |
| [`add`](#add) | Adds two tables of numbers, cell by cell. |
| [`multiply`](#multiply) | Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities. |
| [`power`](#power) | Applies a table of numbers to itself several times. |
| [`determinant`](#determinant) | Tells you one number that sums up a square table. |
| [`solve`](#solve) | Finds the unknown amounts that satisfy several linked equations at once. |
| [`inverse`](#inverse) | Finds the table that undoes another table. |
| [`isRowStochastic`](#isrowstochastic) | Checks that a table of chances is valid: no chance is below 0, and each row sums to 1. |
| [`distributionAfter`](#distributionafter) | Tells you how likely each state is after a number of steps. |
| [`stationaryDistribution`](#stationarydistribution) | Tells you the long-term share of time in each state, when the chain runs for a very long time. |
| [`fundamentalMatrix`](#fundamentalmatrix) | Tells you how often the chain visits each transient state before it stops. |
| [`expectedSteps`](#expectedsteps) | Tells you how many steps the chain takes, on average, before it stops, from each transient state. |
| [`absorptionProbabilities`](#absorptionprobabilities) | Tells you the chance that the chain ends in each absorbing state, from each start state. |
| [`isLeapYear`](#isleapyear) | Tells you whether a year has 366 days. |
| [`daysBetween`](#daysbetween) | Tells you how many days there are from one date to another. |
| [`dayCountFactor`](#daycountfactor) | Tells you what part of a year lies between two dates, by the rule that a bond or loan contract names. |
| [`bondPrice`](#bondprice) | Tells you what a bond is worth at a yield: the dirty price, the accrued interest and the clean price. |
| [`bondYield`](#bondyield) | Tells you the yield that a given dirty price means. |
| [`bondDuration`](#bondduration) | Tells you how much the price of a bond moves when the yield moves. |
| [`zeroCouponPrice`](#zerocouponprice) | Tells you what a bond without coupons is worth now. |
| [`zeroCouponYield`](#zerocouponyield) | Tells you the yield of a bond without coupons, from its price. |
| [`npvDated`](#npvdated) | Tells you what money paid at given times is worth now, when the times are in years. |
| [`irrDated`](#irrdated) | Tells you the yearly rate of return of money paid at given times in years. |
| [`xnpv`](#xnpv) | Tells you what money paid on given days is worth on the first day (the spreadsheet function XNPV). |
| [`xnpvWith`](#xnpvwith) | Tells you the same as `xnpv`, with a year of another length. |
| [`xirr`](#xirr) | Tells you the yearly rate of return of money paid on given days (the spreadsheet function XIRR). |
| [`xirrAll`](#xirrall) | Tells you every yearly rate of return in a range, when there may be more than one. |
| [`xnpvU`](#xnpvu) | Tells you `xnpv` with the uncertainty that comes from an uncertain rate and uncertain amounts. |
| [`xirrU`](#xirru) | Tells you `xirr` with the uncertainty that comes from uncertain amounts. |
| [`lpSolve`](#lpsolve) | Finds the best value of a linear goal, such as a profit, when the rows limit what you can do. It gives the answer in exact fractions, with the shadow price of each row. |
| [`lpSolveSteps`](#lpsolvesteps) | Solves the same problem as `lp_solve` and shows you every table of the work, so you can print each step as in a textbook. |

Not in this language: `xnpv_dates`, `lp_solve_f64`, `loan_summary`, `loan_compare`, `extra_payment_effect`, `savings_goal`.

### `fv`

- **In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
- **Call:** `m.f64.fv(rate: number, nper: number, pmt: number, pv: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of periods | finite, 0 or more |
  | `pmt` | `number` | currency | payment in each period, in your currency | finite |
  | `pv` | `number` | currency | amount at the start, in your currency | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The future value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.fv(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.fv(0.01, 12, -100, 0));
```

```text
1268.2503013196972
```

- **Method:** Closed form of compound growth, with a stable form when the rate is near 0.

### `pv`

- **In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
- **Call:** `m.f64.pv(rate: number, nper: number, pmt: number, fv: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of periods | finite, 0 or more |
  | `pmt` | `number` | currency | payment in each period | finite |
  | `fv` | `number` | currency | amount at the end | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The present value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.pv(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.pv(0.01, 12, -100, 0));
```

```text
1125.507747348463
```

- **Method:** Closed form of discounting, with a stable form when the rate is near 0.

### `pmt`

- **In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
- **Call:** `m.f64.pmt(rate: number, nper: number, pv: number, fv: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of periods | finite, greater than 0 |
  | `pv` | `number` | currency | amount at the start | finite |
  | `fv` | `number` | currency | amount at the end | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The payment in each period, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.pmt(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.pmt(0.05 / 12, 360, 200000, 0));
```

```text
-1073.6432460242781
```

- **Method:** Solves the time value of money equation for the payment.

### `nper`

- **In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
- **Call:** `m.f64.nper(rate: number, pmt: number, pv: number, fv: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `pmt` | `number` | currency | payment in each period | finite |
  | `pv` | `number` | currency | amount at the start | finite |
  | `fv` | `number` | currency | amount at the end | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The number of periods. It can have a fraction.
- **Errors:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.nper(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.nper(0.01, -100, 1000, 0));
```

```text
10.588644459423234
```

- **Method:** Solves the time value of money equation for the number of periods with a logarithm.

### `rate`

- **In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
- **Call:** `m.f64.rate(nper: number, pmt: number, pv: number, fv: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nper` | `number` | periods | number of periods | finite, greater than 0 |
  | `pmt` | `number` | currency | payment in each period | finite |
  | `pv` | `number` | currency | amount at the start | finite |
  | `fv` | `number` | currency | amount at the end | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The rate for one period, as a decimal.
- **Errors:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.rate(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.rate(60, -200, 10000, 0));
```

```text
0.006183413161253959
```

- **Method:** Searches for the root of the time value of money equation on a grid, then refines it.

### `ipmt`

- **In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
- **Call:** `m.f64.ipmt(rate: number, per: number, nper: number, pv: number, fv: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `per` | `number` | payment number | the payment number | a whole number from 1 to `nper` |
  | `nper` | `number` | periods | number of periods | finite, greater than 0 |
  | `pv` | `number` | currency | loan amount | finite |
  | `fv` | `number` | currency | amount left at the end | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The interest part of payment number `per`.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.ipmt(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.ipmt(0.01, 1, 12, 1000, 0));
```

```text
-10
```

- **Method:** Takes the balance before the payment and multiplies it by the rate.

### `ppmt`

- **In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
- **Call:** `m.f64.ppmt(rate: number, per: number, nper: number, pv: number, fv: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `per` | `number` | payment number | the payment number | a whole number from 1 to `nper` |
  | `nper` | `number` | periods | number of periods | finite, greater than 0 |
  | `pv` | `number` | currency | loan amount | finite |
  | `fv` | `number` | currency | amount left at the end | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The principal part of payment number `per`.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.ppmt(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.ppmt(0.01, 1, 12, 1000, 0));
```

```text
-78.8487886783417
```

- **Method:** Takes the whole payment and subtracts the interest part.

### `npv`

- **In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
- **Call:** `m.f64.npv(rate: number, values: ArrayLike<number>)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per step | finite, greater than -1 |
  | `values` | `ArrayLike<number>` | currency | the amounts | at least one, all finite |

- **Result:** `number`. The net present value, in your currency.
- **Errors:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.npv(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.npv(0.1, [-100, 60, 60]));
```

```text
4.132231404958681
```

- **Method:** Divides each amount by the growth factor of its time step and adds them.

### `irr`

- **In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.
- **Call:** `m.f64.irr(values: ArrayLike<number>)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `ArrayLike<number>` | currency | the amounts | at least two, all finite, with both a negative and a positive amount |

- **Result:** `number`. The internal rate of return per time step, as a decimal.
- **Errors:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.irr(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.irr([-100, 39, 59, 55, 20]));
```

```text
0.2809484211599611
```

- **Method:** Searches for the rate where the net present value is 0.

### `mirr`

- **In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
- **Call:** `m.f64.mirr(values: ArrayLike<number>, financeRate: number, reinvestRate: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `ArrayLike<number>` | currency | the amounts | at least two, all finite, with both signs |
  | `financeRate` | `number` | decimal (0.05 = 5 %) | decimal rate that you pay on money you borrow | finite, greater than -1 |
  | `reinvestRate` | `number` | decimal (0.05 = 5 %) | decimal rate that you earn on gains | finite, greater than -1 |

- **Result:** `number`. The modified internal rate of return per time step.
- **Errors:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.mirr(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.mirr([-100, 39, 59, 55, 20], 0.1, 0.12));
```

```text
0.20437673767455233
```

- **Method:** Compares the grown receipts with the discounted payments and takes a root.

### `simpleInterest`

- **In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
- **Call:** `m.f64.simpleInterest(principal: number, rate: number, time: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `principal` | `number` | currency | starting amount | finite |
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per time unit | finite |
  | `time` | `number` | same unit as the rate | number of time units | finite, 0 or more |

- **Result:** `number`. The interest earned, in your currency.
- **Errors:** An input is not finite or `time` is below 0. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.simpleInterest(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.simpleInterest(1000, 0.05, 2));
```

```text
100
```

- **Method:** Multiplies principal, rate and time.

### `compoundAmount`

- **In plain words:** Tells you how much money you have after interest is added to the amount again and again.
- **Call:** `m.f64.compoundAmount(principal: number, annualRate: number, periodsPerYear: number, years: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `principal` | `number` | currency | starting amount | finite |
  | `annualRate` | `number` | decimal (0.05 = 5 %) | decimal yearly rate | finite |
  | `periodsPerYear` | `number` | periods per year | how many times a year interest is added | a whole number, 1 or more |
  | `years` | `number` | years | time in years | finite, 0 or more |

- **Result:** `number`. The total amount, in your currency.
- **Errors:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.compoundAmount(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.compoundAmount(1000, 0.05, 12, 2));
```

```text
1104.9413355583274
```

- **Method:** Raises the growth factor of one period to the number of periods.

### `continuousAmount`

- **In plain words:** Tells you how much money you have when interest is added at every moment.
- **Call:** `m.f64.continuousAmount(principal: number, annualRate: number, years: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `principal` | `number` | currency | starting amount | finite |
  | `annualRate` | `number` | decimal (0.05 = 5 %) | decimal yearly rate | finite |
  | `years` | `number` | years | time in years | finite, 0 or more |

- **Result:** `number`. The total amount, in your currency.
- **Errors:** An input is not finite or `years` is below 0. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.continuousAmount(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.continuousAmount(1000, 0.05, 2));
```

```text
1105.1709180756477
```

- **Method:** Multiplies the principal by the exponential of rate times years.

### `effectiveRate`

- **In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.
- **Call:** `m.f64.effectiveRate(nominalRate: number, periodsPerYear: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nominalRate` | `number` | decimal (0.05 = 5 %) | the quoted decimal yearly rate | finite |
  | `periodsPerYear` | `number` | periods per year | how many times a year interest is added | a whole number, 1 or more |

- **Result:** `number`. The effective yearly rate, as a decimal.
- **Errors:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.effectiveRate(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.effectiveRate(0.05, 12));
```

```text
0.051161897881733184
```

- **Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### `nominalRate`

- **In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
- **Call:** `m.f64.nominalRate(effectiveRate: number, periodsPerYear: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveRate` | `number` | decimal (0.05 = 5 %) | the real decimal yearly rate | finite, greater than -1 |
  | `periodsPerYear` | `number` | periods per year | how many times a year interest is added | a whole number, 1 or more |

- **Result:** `number`. The quoted yearly rate, as a decimal.
- **Errors:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.nominalRate(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.nominalRate(0.05, 12));
```

```text
0.04888948540377963
```

- **Method:** Takes the root of the growth factor and scales the result.

### `timeToMultiple`

- **In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.
- **Call:** `m.f64.timeToMultiple(rate: number, multiple: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per time unit | finite, greater than -1 |
  | `multiple` | `number` | ratio | the growth factor you want (2 means double) | finite, greater than 0 |

- **Result:** `number`. The time, in the time unit of the rate.
- **Errors:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.timeToMultiple(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.timeToMultiple(0.07, 2));
```

```text
10.244768351058719
```

- **Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

### `annuityPv`

- **In plain words:** Tells you what a series of equal payments is worth today.
- **Call:** `m.f64.annuityPv(rate: number, nper: number, payment: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of payments | finite, 0 or more |
  | `payment` | `number` | currency | amount of each payment | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The present value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.annuityPv(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.annuityPv(0.05, 10, 100));
```

```text
772.1734929184812
```

- **Method:** Sums the discounted payments with a closed form.

### `annuityFv`

- **In plain words:** Tells you how much a series of equal payments grows to by the end.
- **Call:** `m.f64.annuityFv(rate: number, nper: number, payment: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of payments | finite, 0 or more |
  | `payment` | `number` | currency | amount of each payment | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The future value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.annuityFv(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.annuityFv(0.05, 10, 100));
```

```text
1257.7892535548829
```

- **Method:** Sums the grown payments with a closed form.

### `growingAnnuityPv`

- **In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.
- **Call:** `m.f64.growingAnnuityPv(rate: number, growth: number, nper: number, payment: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `growth` | `number` | decimal (0.05 = 5 %) | decimal growth of the payment per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of payments | finite, 0 or more |
  | `payment` | `number` | currency | the first payment | finite |

- **Result:** `number`. The present value, in your currency.
- **Errors:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.growingAnnuityPv(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.growingAnnuityPv(0.08, 0.03, 10, 100));
```

```text
755.0133691149123
```

- **Method:** Sums the discounted growing payments with a closed form.

### `perpetuity`

- **In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
- **Call:** `m.f64.perpetuity(rate: number, payment: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than 0 |
  | `payment` | `number` | currency | amount of each payment | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The present value, in your currency.
- **Errors:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.perpetuity(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.perpetuity(0.05, 100));
```

```text
2000
```

- **Method:** Divides the payment by the rate.

### `growingPerpetuity`

- **In plain words:** Tells you what a never-ending payment that grows each period is worth today.
- **Call:** `m.f64.growingPerpetuity(rate: number, growth: number, payment: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `growth` | `number` | decimal (0.05 = 5 %) | decimal growth per period | finite, greater than -1; less than `rate` |
  | `payment` | `number` | currency | the first payment | finite |

- **Result:** `number`. The present value, in your currency.
- **Errors:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.growingPerpetuity(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.growingPerpetuity(0.08, 0.03, 100));
```

```text
2000
```

- **Method:** Divides the first payment by the rate minus the growth.

### `sinkingFundPayment`

- **In plain words:** Tells you how much to save in each period to reach a target amount.
- **Call:** `m.f64.sinkingFundPayment(rate: number, nper: number, futureValue: number, when?: When)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of payments | finite, greater than 0 |
  | `futureValue` | `number` | currency | the target amount | finite |
  | `when` | `When` | none | when each payment is made | `"end"` (default) or `"begin"` |

- **Result:** `number`. The payment in each period, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.sinkingFundPayment(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.sinkingFundPayment(0.05, 10, 10000));
```

```text
795.0457496545671
```

- **Method:** Divides the target by the growth factor of an annuity.

### `schedule`

- **In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
- **Call:** `m.f64.schedule(rate: number, nper: number, principal: number)` returns `Period[]`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of payments | a whole number, 1 or more |
  | `principal` | `number` | currency | loan amount | finite |

- **Result:** `Period[]`. A `Schedule`, which gives one `Period` at a time. A `Period` has `number`, `payment`, `interest`, `principal` and `balance`.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.schedule(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
for (const p of m.f64.schedule(0.01, 3, 1000)) console.log(p.number, p.payment, p.interest, p.principal, p.balance);
```

```text
1 340.02211148146927 10 330.02211148146927 669.9778885185308
2 340.02211148146927 6.699778885185308 333.32233259628396 336.6555559222468
3 340.02211148146927 3.366555559222468 336.6555559222468 0
```

- **Method:** Computes the level payment, then steps through the periods one by one.

### `balanceAfter`

- **In plain words:** Tells you how much you still owe on a loan after some payments.
- **Call:** `m.f64.balanceAfter(rate: number, nper: number, principal: number, k: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of payments | a whole number, 1 or more |
  | `principal` | `number` | currency | loan amount | finite |
  | `k` | `number` | payments made | the number of payments made | a whole number from 0 to `nper` |

- **Result:** `number`. The balance, in your currency. It is 0 when `k` equals `nper`.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.balanceAfter(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.balanceAfter(0.01, 12, 1000, 6));
```

```text
514.9210645801995
```

- **Method:** Uses a closed form for the balance of a level-payment loan.

### `totalInterest`

- **In plain words:** Tells you how much interest you pay over the whole life of a loan.
- **Call:** `m.f64.totalInterest(rate: number, nper: number, principal: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of payments | a whole number, 1 or more |
  | `principal` | `number` | currency | loan amount | finite |

- **Result:** `number`. The total interest, in your currency.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.totalInterest(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.totalInterest(0.01, 12, 1000));
```

```text
66.18546414010052
```

- **Method:** Multiplies the level payment by `nper` and subtracts the principal.

### `totalPaid`

- **In plain words:** Tells you the total of all payments of a loan.
- **Call:** `m.f64.totalPaid(rate: number, nper: number, principal: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `number` | periods | number of payments | a whole number, 1 or more |
  | `principal` | `number` | currency | loan amount | finite |

- **Result:** `number`. The sum of all payments, in your currency.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.totalPaid(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.totalPaid(0.01, 12, 1000));
```

```text
1066.1854641401005
```

- **Method:** Multiplies the level payment by `nper`.

### `straightLine`

- **In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.
- **Call:** `m.f64.straightLine(cost: number, salvage: number, life: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cost` | `number` | currency | price of the asset | finite, greater than 0 |
  | `salvage` | `number` | currency | value at the end of life | finite, from 0 to `cost` |
  | `life` | `number` | periods | number of periods | a whole number, 1 or more |

- **Result:** `number`. The depreciation of one period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.straightLine(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.straightLine(10000, 1000, 5));
```

```text
1800
```

- **Method:** Subtracts the salvage from the cost and divides by the life.

### `decliningBalance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
- **Call:** `m.f64.decliningBalance(cost: number, salvage: number, life: number, period: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cost` | `number` | currency | price of the asset | finite, greater than 0 |
  | `salvage` | `number` | currency | value at the end of life | finite, from 0 to `cost` |
  | `life` | `number` | periods | number of periods | a whole number, 1 or more |
  | `period` | `number` | period number | the period you ask about | a whole number from 1 to `life` |

- **Result:** `number`. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.decliningBalance(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.decliningBalance(10000, 1000, 5, 1));
```

```text
3690.4265551980675
```

- **Method:** Uses the fixed rate that takes the cost down to the salvage.

### `doubleDecliningBalance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
- **Call:** `m.f64.doubleDecliningBalance(cost: number, salvage: number, life: number, period: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cost` | `number` | currency | price of the asset | finite, greater than 0 |
  | `salvage` | `number` | currency | value at the end of life | finite, from 0 to `cost` |
  | `life` | `number` | periods | number of periods | a whole number, 1 or more |
  | `period` | `number` | period number | the period you ask about | a whole number from 1 to `life` |

- **Result:** `number`. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.doubleDecliningBalance(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.doubleDecliningBalance(10000, 1000, 5, 1));
```

```text
4000
```

- **Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

### `sumOfYearsDigits`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.
- **Call:** `m.f64.sumOfYearsDigits(cost: number, salvage: number, life: number, period: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cost` | `number` | currency | price of the asset | finite, greater than 0 |
  | `salvage` | `number` | currency | value at the end of life | finite, from 0 to `cost` |
  | `life` | `number` | periods | number of periods | a whole number, 1 or more |
  | `period` | `number` | period number | the period you ask about | a whole number from 1 to `life` |

- **Result:** `number`. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.sumOfYearsDigits(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.sumOfYearsDigits(10000, 1000, 5, 1));
```

```text
3000
```

- **Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

### `add`

- **In plain words:** Adds two tables of numbers, cell by cell.
- **Call:** `m.f64.add(rows: number, cols: number, a: ArrayLike<number>, b: ArrayLike<number>)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rows` | `number` | none (size) |  | none |
  | `cols` | `number` | none (size) |  | none |
  | `a` | `ArrayLike<number>` | none |  | none |
  | `b` | `ArrayLike<number>` | none |  | none |

- **Result:** `Float64Array`. The sum is returned.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.add(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(Array.from(m.f64.add(2, 2, [1, 2, 3, 4], [5, 6, 7, 8])));
```

```text
[ 6, 8, 10, 12 ]
```

- **Method:** Adds each pair of cells.

### `multiply`

- **In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
- **Call:** `m.f64.multiply(m: number, k: number, p: number, a: ArrayLike<number>, b: ArrayLike<number>)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `number` | none (size) |  | none |
  | `k` | `number` | payments made |  | none |
  | `p` | `number` | none (size) |  | none |
  | `a` | `ArrayLike<number>` | none |  | none |
  | `b` | `ArrayLike<number>` | none |  | none |

- **Result:** `Float64Array`. The product is returned.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.multiply(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(Array.from(m.f64.multiply(2, 2, 2, [1, 2, 3, 4], [5, 6, 7, 8])));
```

```text
[ 19, 22, 43, 50 ]
```

- **Method:** Takes the sum of products of each row of `a` with each column of `b`.

### `power`

- **In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.
- **Call:** `m.f64.power(n: number, a: ArrayLike<number>, e: number)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none (size) | the size of the square matrix | 1 or more |
  | `a` | `ArrayLike<number>` | none | the matrix | `n * n` finite numbers |
  | `e` | `number` | none (exponent) | the power | a whole number, 0 or more |

- **Result:** `Float64Array`. The matrix to the power `e` is returned.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.power(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(Array.from(m.f64.power(2, [1, 1, 1, 0], 5)));
```

```text
[ 8, 5, 5, 3 ]
```

- **Method:** Multiplies by repeated squaring.

### `determinant`

- **In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
- **Call:** `m.f64.determinant(n: number, a: ArrayLike<number>)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none (size) | the size | 1 or more |
  | `a` | `ArrayLike<number>` | none | the matrix | `n * n` finite numbers |

- **Result:** `number`. The determinant.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.determinant(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.determinant(2, [4, 3, 6, 3]));
```

```text
-6
```

- **Method:** Eliminates row by row with pivots and multiplies the pivots.

### `solve`

- **In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
- **Call:** `m.f64.solve(n: number, a: ArrayLike<number>, b: ArrayLike<number>)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none (size) | the number of unknowns | 1 or more |
  | `a` | `ArrayLike<number>` | none | the coefficient matrix | `n * n` finite numbers |
  | `b` | `ArrayLike<number>` | none | the right-hand side | `n` finite numbers |

- **Result:** `Float64Array`. The unknowns are written to `x`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer). It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.solve(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(Array.from(m.f64.solve(2, [2, 1, 1, 3], [3, 5])));
```

```text
[ 0.8, 1.4 ]
```

- **Method:** Eliminates with pivots, then solves backwards.

### `inverse`

- **In plain words:** Finds the table that undoes another table.
- **Call:** `m.f64.inverse(n: number, a: ArrayLike<number>)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none (size) | the size | 1 or more |
  | `a` | `ArrayLike<number>` | none | the matrix | `n * n` finite numbers |

- **Result:** `Float64Array`. The inverse is returned.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.inverse(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(Array.from(m.f64.inverse(2, [4, 7, 2, 6])));
```

```text
[ 0.6000000000000001, -0.7000000000000001, -0.2, 0.4 ]
```

- **Method:** Eliminates with pivots on the matrix next to the identity matrix.

### `isRowStochastic`

- **In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
- **Call:** `m.f64.isRowStochastic(n: number, p: ArrayLike<number>, tol: number)` returns `boolean`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none (size) | the number of states | 1 or more |
  | `p` | `ArrayLike<number>` | none | the matrix | `n * n` finite numbers |
  | `tol` | `number` | same as the matrix entries | the allowed error of a row sum | finite, 0 or more |

- **Result:** `boolean`. `true` when the matrix is valid, `false` when it is not.
- **Errors:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.isRowStochastic(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.isRowStochastic(2, [0.9, 0.1, 0.5, 0.5], 1e-9));
```

```text
true
```

- **Method:** Checks each entry and compares each row sum with 1.

### `distributionAfter`

- **In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
- **Call:** `m.f64.distributionAfter(n: number, p: ArrayLike<number>, start: ArrayLike<number>, steps: number)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none (size) | the number of states | 1 or more |
  | `p` | `ArrayLike<number>` | none | the transition matrix | `n * n` finite numbers |
  | `start` | `ArrayLike<number>` | none | the chances at the start | `n` finite numbers |
  | `steps` | `number` | steps | the number of steps | a whole number, 0 or more |

- **Result:** `Float64Array`. The chances after `steps` are returned.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.distributionAfter(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(Array.from(m.f64.distributionAfter(2, [0.9, 0.1, 0.5, 0.5], [1, 0], 3)));
```

```text
[ 0.8440000000000001, 0.15600000000000003 ]
```

- **Method:** Multiplies the start vector by the matrix power.

### `stationaryDistribution`

- **In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.
- **Call:** `m.f64.stationaryDistribution(n: number, p: ArrayLike<number>)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none (size) | the number of states | 1 or more |
  | `p` | `ArrayLike<number>` | none | the transition matrix | `n * n` finite numbers |

- **Result:** `Float64Array`. The long-term chances are returned.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.stationaryDistribution(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(Array.from(m.f64.stationaryDistribution(2, [0.9, 0.1, 0.5, 0.5])));
```

```text
[ 0.8333333333333334, 0.16666666666666663 ]
```

- **Method:** Solves the balance equations together with the rule that the chances sum to 1.

### `fundamentalMatrix`

- **In plain words:** Tells you how often the chain visits each transient state before it stops.
- **Call:** `m.f64.fundamentalMatrix(t: number, q: ArrayLike<number>)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `number` | none (size) | the number of transient states | 1 or more |
  | `q` | `ArrayLike<number>` | none | the transient matrix | `t * t` finite numbers |

- **Result:** `Float64Array`. The fundamental matrix is returned.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.fundamentalMatrix(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(Array.from(m.f64.fundamentalMatrix(2, [0.5, 0.25, 0.25, 0.5])));
```

```text
[
  2.6666666666666665,
  1.3333333333333333,
  1.3333333333333333,
  2.6666666666666665
]
```

- **Method:** Inverts the identity matrix minus `q`.

### `expectedSteps`

- **In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.
- **Call:** `m.f64.expectedSteps(t: number, q: ArrayLike<number>)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `number` | none (size) | the number of transient states | 1 or more |
  | `q` | `ArrayLike<number>` | none | the transient matrix | `t * t` finite numbers |

- **Result:** `Float64Array`. The expected number of steps for each start state is returned.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.expectedSteps(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(Array.from(m.f64.expectedSteps(2, [0.5, 0.25, 0.25, 0.5])));
```

```text
[ 4, 4 ]
```

- **Method:** Sums each row of the fundamental matrix.

### `absorptionProbabilities`

- **In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.
- **Call:** `m.f64.absorptionProbabilities(t: number, a: number, q: ArrayLike<number>, r: ArrayLike<number>)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `number` | none (size) | the number of transient states | 1 or more |
  | `a` | `number` | none (size) | the number of absorbing states | 1 or more |
  | `q` | `ArrayLike<number>` | none | the transient matrix | `t * t` finite numbers |
  | `r` | `ArrayLike<number>` | none | the exit matrix | `t * a` finite numbers |

- **Result:** `Float64Array`. The chances are returned.
- **Errors:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Single precision:** `m.f32.absorptionProbabilities(...)` takes the same arguments, rounds each to 32 bits, and returns 32-bit values as exact JavaScript numbers.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(Array.from(m.f64.absorptionProbabilities(2, 1, [0.5, 0.25, 0.25, 0.5], [0.25, 0.25])));
```

```text
[ 1, 1 ]
```

- **Method:** Multiplies the fundamental matrix by `r`.

### `isLeapYear`

- **In plain words:** Tells you whether a year has 366 days.
- **Call:** `m.f64.isLeapYear(year: number)` returns `boolean`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `year` | `number` | calendar year | the year to test | a whole number |

- **Result:** `boolean`. `true` for a leap year.
- **Errors:** It never fails. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.isLeapYear(2000), m.f64.isLeapYear(1900));
```

```text
true false
```

- **Method:** The rule of the Gregorian calendar with integer remainders.

### `daysBetween`

- **In plain words:** Tells you how many days there are from one date to another.
- **Call:** `m.f64.daysBetween(start: Date3, end: Date3)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `start` | `[number, number, number]` | [year, month, day] | first date | a date that exists, year 1 to 9999 |
  | `end` | `[number, number, number]` | [year, month, day] | second date | a date that exists, year 1 to 9999 |

- **Result:** `number`. The whole number of days from `start` to `end`. It is negative when `end` comes first.
- **Errors:** A date does not exist (month 13, 30 February, year 0 or over 9999). It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.daysBetween([2024, 2, 28], [2024, 3, 1]));
```

```text
2
```

- **Method:** The difference of two day numbers, counted from 1 January of year 1.

### `dayCountFactor`

- **In plain words:** Tells you what part of a year lies between two dates, by the rule that a bond or loan contract names.
- **Call:** `m.f64.dayCountFactor(start: Date3, end: Date3, convention: DayCountConvention, icma?: { nextCoupon: Date3; frequency: number })` returns `DayCountFactor`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `start` | `[number, number, number]` | [year, month, day] | first date | a date that exists; not after `end` |
  | `end` | `[number, number, number]` | [year, month, day] | second date | a date that exists |
  | `convention` | `string` | none | the rule: `"30/360"`, `"30E/360"`, `"Actual/360"`, `"Actual/365"`, `"Actual/364"`, `"Actual/Actual ISDA"` or `"Actual/Actual ICMA"` | one of these seven names |
  | `icma` | `object` | none | only for `"Actual/Actual ICMA"`: `nextCoupon` (a date) and `frequency` (coupons a year) | `nextCoupon` after `start` and not before `end`; `frequency` at least 1 |

- **Result:** `DayCountFactor` with `numerator`, `denominator` (whole numbers) and `factor`, in years.
- **Errors:** A date does not exist, `end` is before `start`, or the ICMA data do not fit. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
const d = m.f64.dayCountFactor([2024, 1, 1], [2024, 7, 1], "Actual/360");
console.log(d.numerator, d.denominator, d.factor);
```

```text
182 360 0.5055555555555555
```

- **Method:** The rules of the article "Day count convention" of Wikipedia, as written in the task that added them.

### `bondPrice`

- **In plain words:** Tells you what a bond is worth at a yield: the dirty price, the accrued interest and the clean price.
- **Call:** `m.f64.bondPrice(bond: Bond, yieldRate: number)` returns `BondPrice`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bond` | ``Bond`` | see below | the terms of the bond: `face`, `couponRate`, `frequency`, `periods`, `redemption`, `nextCouponFraction` | `face` more than 0; `couponRate` and `redemption` at least 0; `frequency` and `periods` at least 1 |
  | `yieldRate` | `number` | decimal (0.06 = 6 %) | yearly yield, compounded `frequency` times a year | finite, more than `-frequency` |

- **Result:** `BondPrice` with `dirty`, `accrued` and `clean`, in the currency of `face`.
- **Errors:** An input is outside its range, or the result is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
const bond = { face: 100, couponRate: 0.05, frequency: 2, periods: 10, redemption: 100, nextCouponFraction: 1 };
console.log(m.f64.bondPrice(bond, 0.06));
```

```text
{ dirty: 95.73489858161209, accrued: 0, clean: 95.73489858161209 }
```

- **Method:** `P = sum of (F c / f) v^(w+i) for i = 0 to n-1, plus R v^(w+n-1)`, with `v = 1 / (1 + y / f)`.

### `bondYield`

- **In plain words:** Tells you the yield that a given dirty price means.
- **Call:** `m.f64.bondYield(dirtyPrice: number, bond: Bond)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dirtyPrice` | `number` | currency | the dirty price of the bond | more than 0 |
  | `bond` | ``Bond`` | see below | the terms of the bond: `face`, `couponRate`, `frequency`, `periods`, `redemption`, `nextCouponFraction` | `face` more than 0; `couponRate` and `redemption` at least 0; `frequency` and `periods` at least 1 |

- **Result:** `number`. The yearly yield as a decimal, compounded `frequency` times a year.
- **Errors:** An input is outside its range, or no yield gives the price. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
const bond = { face: 100, couponRate: 0.05, frequency: 2, periods: 10, redemption: 100, nextCouponFraction: 1 };
console.log(m.f64.bondYield(95.73489858161209, bond));
```

```text
0.05999999999999999
```

- **Method:** Newton steps in `ln(1 + y / f)` inside a bracket, with bisection when a step leaves it.

### `bondDuration`

- **In plain words:** Tells you how much the price of a bond moves when the yield moves.
- **Call:** `m.f64.bondDuration(bond: Bond, yieldRate: number)` returns `BondDuration`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bond` | ``Bond`` | see below | the terms of the bond: `face`, `couponRate`, `frequency`, `periods`, `redemption`, `nextCouponFraction` | `face` more than 0; `couponRate` and `redemption` at least 0; `frequency` and `periods` at least 1 |
  | `yieldRate` | `number` | decimal (0.05 = 5 %) | yearly yield | finite, more than `-frequency` |

- **Result:** `BondDuration` with `macaulay` and `modified` (years), `convexity` (years squared) and `priceChange1bp` (currency).
- **Errors:** An input is outside its range, or the price or a result is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
const bond = { face: 100, couponRate: 0.05, frequency: 2, periods: 10, redemption: 100, nextCouponFraction: 1 };
console.log(m.f64.bondDuration(bond, 0.05));
```

```text
{
  macaulay: 4.485432764622604,
  modified: 4.376031965485468,
  convexity: 22.61232218513058,
  priceChange1bp: -0.04376031965485468
}
```

- **Method:** Closed forms of the sums of `t v^t` and `t^2 v^t`, with series near a yield of 0.

### `zeroCouponPrice`

- **In plain words:** Tells you what a bond without coupons is worth now.
- **Call:** `m.f64.zeroCouponPrice(face: number, yieldRate: number, frequency: number, years: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `face` | `number` | currency | the payment at the end | more than 0 |
  | `yieldRate` | `number` | decimal | yearly yield, compounded `frequency` times a year | more than `-frequency` |
  | `frequency` | `number` | none (count a year) | compounding periods a year | at least 1 |
  | `years` | `number` | years | time to payment | at least 0 |

- **Result:** `number`. The price, in the currency of `face`.
- **Errors:** An input is outside its range, or the result is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.zeroCouponPrice(100, 0.04, 2, 5));
```

```text
82.03482998751552
```

- **Method:** `P = F (1 + y / f)^(-f t)`, computed with `ln_1p` and `exp`.

### `zeroCouponYield`

- **In plain words:** Tells you the yield of a bond without coupons, from its price.
- **Call:** `m.f64.zeroCouponYield(price: number, face: number, frequency: number, years: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `price` | `number` | currency | the price now | more than 0 |
  | `face` | `number` | currency | the payment at the end | more than 0 |
  | `frequency` | `number` | none (count a year) | compounding periods a year | at least 1 |
  | `years` | `number` | years | time to payment | more than 0 |

- **Result:** `number`. The yearly yield as a decimal, compounded `frequency` times a year.
- **Errors:** An input is outside its range, or the result is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.zeroCouponYield(82.03482998751552, 100, 2, 5));
```

```text
0.04
```

- **Method:** `y = f ((F / P)^(1 / (f t)) - 1)`, computed with `ln` and `exp_m1`.

### `npvDated`

- **In plain words:** Tells you what money paid at given times is worth now, when the times are in years.
- **Call:** `m.f64.npvDated(rate: number, amounts: ArrayLike<number>, times: ArrayLike<number>)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | yearly rate | finite, more than -1 |
  | `amounts` | `ArrayLike<number>` | currency | the amounts | at least 1, all finite |
  | `times` | `ArrayLike<number>` | years | years from today, one for each amount | finite, at least 0; same length as `amounts` |

- **Result:** `number`. The present value, in the currency of the amounts.
- **Errors:** A rate, an amount or a time is outside its range, `times` has another length than `amounts`, or the sum is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.npvDated(0.1, [-100, 110], [0, 1]));
```

```text
0
```

- **Method:** `sum of P_i (1 + rate)^(-t_i)`; the draft of `npv_dated` of an earlier task and the `present_value_at_times` of the task text are this one function.

### `irrDated`

- **In plain words:** Tells you the yearly rate of return of money paid at given times in years.
- **Call:** `m.f64.irrDated(amounts: ArrayLike<number>, times: ArrayLike<number>)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `amounts` | `ArrayLike<number>` | currency | the amounts | one amount above 0 and one below 0 |
  | `times` | `ArrayLike<number>` | years | years from today, one for each amount | finite, at least 0; same length as `amounts` |

- **Result:** `number`. The yearly rate as a decimal.
- **Errors:** The amounts have one sign, a slice is wrong, or the sum has no change of sign (`no rate found`; also when all the times are equal). It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.irrDated([-100, 110], [0, 1]));
```

```text
0.10000000000000009
```

- **Method:** The root of `sum of P_i x^(-t_i)` in `x = 1 + rate`, scanned in `u = ln(1 + rate)` and refined to 1e-14 relative in `1 + rate`.

### `xnpv`

- **In plain words:** Tells you what money paid on given days is worth on the first day (the spreadsheet function XNPV).
- **Call:** `m.f64.xnpv(rate: number, amounts: ArrayLike<number>, days: ArrayLike<number | Date>)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal (0.05 = 5 %) | yearly rate | finite, more than -1 |
  | `amounts` | `ArrayLike<number>` | currency | the amounts | at least 1, all finite |
  | `days` | `ArrayLike<number | Date>` | day number or `Date` | the day of each amount; a `Date` is cut to its day | none before the first; same length as `amounts` |

- **Result:** `number`. The present value on the first day.
- **Errors:** An input is outside its range, a slice has the wrong length, a day is before the first day, or the sum is not finite. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.xnpv(0.1, [-100, 110], [0, 365]));
```

```text
0
```

- **Method:** `sum of P_i / (1 + rate)^((d_i - d_1) / 365)` (Microsoft support page of XNPV, via the task text).

### `xnpvWith`

- **In plain words:** Tells you the same as `xnpv`, with a year of another length.
- **Call:** `m.f64.xnpvWith(rate: number, amounts: ArrayLike<number>, days: ArrayLike<number | Date>, yearDays: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal | yearly rate | finite, more than -1 |
  | `amounts` | `ArrayLike<number>` | currency | the amounts | at least 1, all finite |
  | `days` | `ArrayLike<number | Date>` | day number or `Date` | the day of each amount | none before the first |
  | `yearDays` | `number` | days | the length of a year | finite, more than 0 |

- **Result:** `number`. The present value on the first day.
- **Errors:** As `xnpv`; also a `year_days` that is not more than 0. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.xnpvWith(0.1, [-100, 110], [0, 360], 360));
```

```text
0
```

- **Method:** `sum of P_i / (1 + rate)^((d_i - d_1) / year_days)`.

### `xirr`

- **In plain words:** Tells you the yearly rate of return of money paid on given days (the spreadsheet function XIRR).
- **Call:** `m.f64.xirr(amounts: ArrayLike<number>, days: ArrayLike<number | Date>, guess?: number)` returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `amounts` | `ArrayLike<number>` | currency | the amounts | one amount above 0 and one below 0 |
  | `days` | `ArrayLike<number | Date>` | day number or `Date` | the day of each amount | none before the first |
  | `guess` | `number` | decimal | start of the search; the default is 0.1 | more than -1 |

- **Result:** `number`. The yearly rate as a decimal.
- **Errors:** The amounts have one sign, an input is wrong, or the sum has no change of sign (`no rate found`). It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.xirr([-100, 110], [0, 365]));
```

```text
0.1
```

- **Method:** The root of `xnpv`, with a solver of the crate; the page of Microsoft prints 0.373362535 for this example.

### `xirrAll`

- **In plain words:** Tells you every yearly rate of return in a range, when there may be more than one.
- **Call:** `m.f64.xirrAll(amounts: ArrayLike<number>, days: ArrayLike<number | Date>, low: number, high: number, maxRoots?: number)` returns `Float64Array`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `amounts` | `ArrayLike<number>` | currency | the amounts | one amount above 0 and one below 0 |
  | `days` | `ArrayLike<number | Date>` | day number or `Date` | the day of each amount | none before the first |
  | `low` | `number` | decimal | lowest rate to look at | at least -0.999999 and below `high` |
  | `high` | `number` | decimal | highest rate to look at | at most 1e6 |
  | `maxRoots` | `number` | count | room for the roots | optional |

- **Result:** `Float64Array`. Every rate found, in rising order.
- **Errors:** An input is wrong, or `out` is too short (`LengthMismatch`). It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.xirrAll([-100, 110], [0, 365], -0.5, 1));
```

```text
Float64Array(1) [ 0.10000000000000009 ]
```

- **Method:** Scan and refine as `xirr`.

### `xnpvU`

- **In plain words:** Tells you `xnpv` with the uncertainty that comes from an uncertain rate and uncertain amounts.
- **Call:** `m.f64.xnpvU(rate: number, rateStdDev: number, amounts: ArrayLike<number>, amountStdDevs: ArrayLike<number>, days: ArrayLike<number | Date>)` returns `{ value: number; stdDev: number }`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `number` | decimal | yearly rate | finite, more than -1 |
  | `rateStdDev` | `number` | decimal | standard deviation of the rate | finite, at least 0 |
  | `amounts` | `ArrayLike<number>` | currency | the amounts | at least 1, all finite |
  | `amountStdDevs` | `ArrayLike<number>` | currency | standard deviation of each amount | finite, at least 0; same length as `amounts` |
  | `days` | `ArrayLike<number | Date>` | day number or `Date` | the day of each amount | none before the first |

- **Result:** `{ value, stdDev }`. The present value and its standard deviation.
- **Errors:** As `xnpv`; also a bad standard deviation or a wrong `grad` length. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.xnpvU(0.1, 0.01, [-100, 110], [1, 1], [0, 365]));
```

```text
{ value: 0, stdDev: 1.6287702606517196 }
```

- **Method:** `dXNPV/drate = sum of -P_i t_i (1 + rate)^(-t_i - 1)`. This is the first-order form of `xnpv` and has no further uncertain form.

### `xirrU`

- **In plain words:** Tells you `xirr` with the uncertainty that comes from uncertain amounts.
- **Call:** `m.f64.xirrU(amounts: ArrayLike<number>, amountStdDevs: ArrayLike<number>, days: ArrayLike<number | Date>, guess?: number)` returns `{ value: number; stdDev: number }`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `amounts` | `ArrayLike<number>` | currency | the amounts | one amount above 0 and one below 0 |
  | `amountStdDevs` | `ArrayLike<number>` | currency | standard deviation of each amount | finite, at least 0 |
  | `days` | `ArrayLike<number | Date>` | day number or `Date` | the day of each amount | none before the first |
  | `guess` | `number` | decimal | start of the search; the default is 0.1 | more than -1 |

- **Result:** `{ value, stdDev }`. The rate and its standard deviation.
- **Errors:** As `xirr`; also a zero slope at the root, a bad standard deviation or a wrong `grad` length. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
console.log(m.f64.xirrU([-100, 110], [1, 1], [0, 365]));
```

```text
{ value: 0.1, stdDev: 0.014866068747318507 }
```

- **Method:** The first-order form of `xirr`.

### `lpSolve`

- **In plain words:** Finds the best value of a linear goal, such as a profit, when the rows limit what you can do. It gives the answer in exact fractions, with the shadow price of each row.
- **Call:** `m.f64.lpSolve(sense: "max" | "min", c: ArrayLike<number>, a: ArrayLike<number>, relations: ReadonlyArray<"<=" | ">=" | "=">, b: ArrayLike<number>)` returns `LpResult`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sense` | `string` | none | `"max"` or `"min"` | one of these two |
  | `c` | `ArrayLike<number>` | none | the goal, one value for each variable (all `x >= 0`) | 1 to 64 variables, finite |
  | `a` | `ArrayLike<number>` | none | the rows, row by row, `m * n` values | m from 1 to 64, finite |
  | `relations` | `string[]` | none | `"<="`, `">="` or `"="` for each row | `m` entries |
  | `b` | `ArrayLike<number>` | none | the right-hand sides | `m` entries, finite |

- **Result:** `LpResult` with `status` (`"optimal"`, `"infeasible"` or `"unbounded"`), `objective`, `x`, `slack`, `dual`, `reducedCost`, `pivots` and `alternativeOptima`. The work is exact: each number is taken as its exact binary fraction. `m.f64.lpSolveExact` takes and gives exact fractions (`"p/q"`, `[p, q]` or whole numbers).
- **Errors:** `n` or `m` is outside 1 to 64, a length does not fit, or an `i128` operation overflows. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
const r = m.f64.lpSolve("max", [3, 2], [1, 1, 1, 3], ["<=", "<="], [4, 6]);
console.log(r.status, r.objective, r.x, r.dual);
```

```text
optimal 12 [ 4, 0 ] [ 3, 0 ]
```

- **Method:** Two-phase simplex written from general knowledge (no source code read), see `spec/simplex.md`.

### `lpSolveSteps`

- **In plain words:** Solves the same problem as `lp_solve` and shows you every table of the work, so you can print each step as in a textbook.
- **Call:** `m.f64.lpSolveSteps(sense, c, a, relations, b, onTableau: (tableau: LpTableau) => void)` returns `{ status; pivots: number; alternativeOptima: boolean }`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sense, c, a, relations, b` | as `lpSolveExact` | none | the same problem as `lpSolve`; each value is a whole number, a text `"p/q"` or a `[p, q]` pair | parts of at most 2^53 |
  | `onTableau` | `function` | none | called with each tableau (`phase`, `entering`, `leaving`, `rows`, `cols`, `cells`) | must be a function |

- **Result:** `{ status, pivots, alternativeOptima }`. Your function receives each tableau before each pivot and once at the end. At the end `entering` and `leaving` are `null`.
- **Errors:** The same cases as `lp_solve`. It throws a `FiniteMathError`. Read `error.code` and `error.input` to see the cause. Correct the input that `error.input` names.
- **Example:**

```js
import { load } from "@ricemath/finite-math";

const m = await load();
let tables = 0;
const r = m.f64.lpSolveSteps("max", [3, 2], [1, 1, 1, 3], ["<=", "<="], [4, 6], () => { tables += 1; });
console.log(r.status, r.pivots, tables);
```

```text
optimal 1 2
```

- **Method:** As `lp_solve`.

## Errors

A module error is a `FiniteMathError`. It has these fields:

| Field | Type | Meaning |
|---|---|---|
| `status` | `number` | The status number (see the list below). |
| `code` | `string` | The status name, for example `invalid_input`. |
| `input` | `string` | The name of the input that caused the error, or an empty string. |
| `reason` | `string` | A short text that says what is wrong. |
| `expected` | `number` | An expected count, when the error has one. |
| `found` | `number` | The count that the call had, when the error has one. |

The message starts with `code (status N)`.

The `STATUS` export lists the status values: `OK` 0, `INVALID_INPUT` 1, `LENGTH_MISMATCH` 2, `SINGULAR` 3, `NO_VALUE` 4, `NO_SOLUTION` 5, `NULL_POINTER` 6, `PANIC` 7, `UNKNOWN_ERROR` 8 and `BAD_CALL` 100.

- `invalid_input`: an input is outside its limits. Correct the input that `input` names.
- `singular`: the matrix cannot be reversed. Use a different matrix.
- `no_value`: the result is not a finite number. Use smaller inputs.
- `no_solution`: the search found no answer. Use different inputs.
- `bad_call`: the call itself is wrong, for example an unknown name for `call`.

A Rust panic traps the instance. JavaScript then receives a `WebAssembly.RuntimeError`.

## Number types

Plain functions take JavaScript `number` values. The `f64` object uses 64-bit floats.
The `f32` object uses single-precision arithmetic. The ending `F32` selects that same
single-precision operation from either object; real inputs are rounded with `Math.fround`
and results are single-precision values carried by JavaScript numbers.

The ending `Ratio` accepts a `bigint` or `{ num, den }` with `bigint` parts for each
real input, in any mixture. The ending `I64` accepts only `bigint` real inputs.
Parts must fit a signed 64-bit integer, and a denominator must be nonzero.
Integer selectors such as `life` and `periodsPerYear` still take ordinary numbers.
These forms return rounded `number` results: the current index has no exact-result
scalar form. Integral fractions that cannot be represented exactly as a JavaScript
number, including `2n ** 53n + 1n`, throw `FiniteMathError` before the calculation.
A non-integral fraction is reduced, then rounded to a double before the calculation.

```js
import { load } from "@ricemath/finite-math";
const m = await load();
console.log(m.f64.simpleInterest(100, 0.05, 2));
console.log(m.f64.simpleInterestF32(100, 0.05, 2));
console.log(m.f64.simpleInterestI64(100n, 1n, 2n));
console.log(m.f64.simpleInterestRatio(100n, { num: 1n, den: 20n }, 2n));
```

```text
10
10
200
10
```

The table below lists only unavailable forms and their technical reasons. A `-` in
the shared number-form index does not define a form for this package. Existing plain
functions and the `f32` namespace keep their signatures.

An integer argument must be a whole number from 0 to 4294967295. A rate is a fraction, so 5 percent is `0.05`. Results are binary floats. They are not rounded to a currency unit. Round them yourself for display.

An array buffer has at most 16777216 values. A schedule has at most 100000 periods. One instance is for one thread.

The type declarations are in `finite-math.d.ts`. A `Period` has `number`, `payment`, `interest`, `principal` and `balance`. The type `When` is `"end"`, `"begin"`, `0` or `1`.

<!-- number forms exclusions begin -->
| Core function | Form | Reason |
| --- | --- | --- |
| simple_interest_batch | F32 | The binding has no per-lane output-error buffer for batch calls. |
| simple_interest_batch | Ratio | The binding has no per-lane output-error buffer for batch calls. |
| simple_interest_batch | I64 | The binding has no per-lane output-error buffer for batch calls. |
| straight_line_batch | F32 | The binding has no per-lane output-error buffer for batch calls. |
| straight_line_batch | Ratio | The binding has no per-lane output-error buffer for batch calls. |
| straight_line_batch | I64 | The binding has no per-lane output-error buffer for batch calls. |
| bond_price | Ratio | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| bond_price | I64 | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| bond_yield | Ratio | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| bond_yield | I64 | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| bond_duration | Ratio | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| bond_duration | I64 | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| npv | Ratio | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| npv | I64 | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| irr | Ratio | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| irr | I64 | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| mirr | Ratio | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| mirr | I64 | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| npv_dated | Ratio | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| npv_dated | I64 | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| xnpv_dates | F32 | Date inputs use xnpvF32 with UTC conversion; there is no separate date-array entry. |
| irr_dated | Ratio | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| irr_dated | I64 | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| is_row_stochastic | Ratio | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| is_row_stochastic | I64 | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| extra_payment_effect | Ratio | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
| extra_payment_effect | I64 | The present ABI carries arrays or records in floating-point buffers; it has no exact-part input buffer for this shape. |
<!-- number forms exclusions end -->

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/validation-report.json) has an entry for each function that has reference rows. The 42 functions of release 0.1 are in `f64` and `f32`; the bond, day count, dated cash flow and simplex functions are in `f64`.
The 42 functions of release 0.1 have 3118 `f64` rows (348 error cases) and 3094 `f32` rows (395 error cases).
The reference is mpmath at 80 digits.
The largest error is 7.2 for `f64` and 11.66 for `f32`, both in `distribution_after`.
The unit is `eps * scale`, where `scale` is the condition scale of the case.

The WebAssembly module gives the same results as the Rust build, bit for bit.

## Measured inputs

Each function of the module also takes measured inputs. A measured input is an object `{ value, stdDev }`; it can stand in any real-number position, mixed with plain numbers. Calls that use only plain numbers do not change: same signature, same result type, same error messages, same result bits.

```js
import { load } from "@ricemath/finite-math";

const { f64 } = await load();
// Plain call, as before: a number.
console.log(f64.simpleInterest(1000, 0.05, 2));
// The same name with measured inputs: an object with value, stdDev and gradient.
const r = f64.simpleInterest({ value: 1000, stdDev: 10 }, { value: 0.05, stdDev: 0.01 }, { value: 2, stdDev: 0.1 });
console.log(r.value, r.stdDev.toFixed(6), r.gradient.join(" "));
// Correlated inputs: the first two inputs have correlation 0.5.
const u = [10, 0.01, 0.1];
const rho = [[1, 0.5, 0], [0.5, 1, 0], [0, 0, 1]];
let variance = 0;
for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) variance += r.gradient[i] * r.gradient[j] * u[i] * u[j] * rho[i][j];
console.log(Math.sqrt(variance).toFixed(6));
```

```text
100
100 20.639767 0.1 2000 50
21.118712
```

A plain number is exact. Measured inputs are independent: the result `stdDev` is the square root of the sum of (gradient[i] * stdDev[i])^2, with no cross terms. For inputs that are correlated, use `gradient` with your own correlation matrix: the variance is the sum over all pairs of `g[i] g[j] u[i] u[j] r[i][j]`, as in the last lines of the example. `gradient` holds one partial derivative per real input, in call order, also for an exact input.

The result has `near_limit` (the name of an input whose two-standard-deviation interval leaves its range or reaches a corner of the formula, else `null`) and `warnings`; each warning is also written with `console.warn`. An output with no usable deviation raises `FiniteMathError`. A negative, infinite or NaN `stdDev` raises an error that names `std_dev`. An object that holds correlations (an Uncertain object of another RiceMath package) is rejected, because one record would lose them. TypeScript declarations give the plain signature first, then the overload for measured inputs.

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md).

- The WebAssembly module and JavaScript wrapper are maintained in the repository, with a guide in `docs/wasm.md`.
- **JavaScript 0.1.1 (2026-12-11):** The package `@ricemath/finite-math` is on npm. It runs the library as a WebAssembly module and gives the same results as the Rust build, bit for bit.

## Help

To report a fault or ask a question, open an issue at https://github.com/ricemath/ricemath-finite-math/issues

## Technical notes

For how the module and the wrapper are made, its layers and its build checks, see the [WebAssembly guide](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
