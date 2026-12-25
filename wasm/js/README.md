# @ricemath/finite-math

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#vb)

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with the questions that people ask about loans, savings, interest and the value of equipment. It also helps with chances that change over time, such as the share of customers that move between shops. You use it when you write a program and you want correct answers without writing the formulas yourself. Students, teachers, and people who write business or finance software use it. For example, you give the library a loan of 10 000, a yearly rate of 6 % and 60 monthly payments. It tells you the amount of each payment and how much interest you pay in total. The library gives the same answer on every computer.

This package is the JavaScript and TypeScript form of the library. It has type declarations. Every number comes from the packaged `finite-math.wasm` file (a WebAssembly module made from the Rust code). The JavaScript wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/finite-math
```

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

All numbers are JavaScript numbers. The `f64` object uses 64-bit floats. The `f32` object rounds each argument to 32 bits and returns 32-bit values as exact JavaScript numbers.

An integer argument must be a whole number from 0 to 4294967295. A rate is a fraction, so 5 percent is `0.05`. Results are binary floats. They are not rounded to a currency unit. Round them yourself for display.

An array buffer has at most 16777216 values. A schedule has at most 100000 periods. One instance is for one thread.

The type declarations are in `finite-math.d.ts`. A `Period` has `number`, `payment`, `interest`, `principal` and `balance`. The type `When` is `"end"`, `"begin"`, `0` or `1`.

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

- **Unreleased:** The WebAssembly module and the JavaScript wrapper are in the repository, with a guide in `docs/wasm.md`.
- **JavaScript 0.1.1 (2026-12-11):** The package `@ricemath/finite-math` is on npm. It runs the library as a WebAssembly module and gives the same results as the Rust build, bit for bit.

## Help

To report a fault or ask a question, open an issue at https://github.com/ricemath/ricemath-finite-math/issues

## Technical notes

For how the module and the wrapper are made, its layers and its build checks, see the [WebAssembly guide](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
