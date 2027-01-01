# FINITEMATH, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with the questions that people ask about loans, savings, interest and the value of equipment. It also helps with chances that change over time, such as the share of customers that move between shops. You use it when you write a program and you want correct answers without writing the formulas yourself. Students, teachers, and people who write business or finance software use it. For example, you give the library a loan of 10 000, a yearly rate of 6 % and 60 monthly payments. It tells you the amount of each payment and how much interest you pay in total. The library gives the same answer on every computer.

This page is for Excel. You type a formula such as `=FINITEMATH.PMT(0.005, 12, 1000, 0, 0)` in a cell. Two add-ins give these formulas: the Office add-in (this page) and the XLL ([the XLL page](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel-xll.md)).

## Install

Which one to choose:

- **Office add-in** (an add-in that Excel loads from a web page): use it in Excel for the web, for Mac or for Windows. It is the main route and it is on this page.
- **XLL** (a native add-in file for Windows): use it in 64-bit desktop Excel for Windows, without a web server. It is faster on large sheets. Read [the XLL page](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel-xll.md) to build and load it.

Load only one of them in one Excel session. Both give the same `FINITEMATH.<NAME>` formulas.

Neither add-in is in a store or a package registry. Build it from a checkout.

Do the sideload steps by hand on your computer. First build the add-in. This needs `node` and `tsc`:

```sh
node excel/tools/addin.mjs build target/excel/dist
```

That checks `functions.json` and the manifest, compiles `excel/src` into the output directory, and copies
the page, the metadata, the manifest and the JavaScript wrapper. When the wasm module has already been
built, the build also copies `ricemath_finite_math_wasm.wasm` next to `register.js`.

To sideload, then:

1. Builds with the command above.
2. Serves `target/excel/dist` over HTTPS on `localhost:3000`, so the page is `https://localhost:3000/excel/src/functions.html`.
3. In Excel, chooses Insert > Add-ins > Upload My Add-in and selects the manifest from that output.

The URLs in `excel/manifest.xml` are placeholders (`https://localhost:3000/...`). They are not a deployed host.

The online `office-addin-manifest validate` command is a check that you can run.

There is no import line in Excel. After the add-in loads, type `=FINITEMATH.` in a cell and Excel lists the names.

## Quick start

`excel/examples/example.ts` loads the wasm module named by its first argument, calls `setEngine`, and prints
a table as an Excel user sees it. Five formulas, from different modules of the library, show values at 12
significant digits. Two further formulas show error cells: `#NUM!` with its hover message, and `#VALUE!`.

After the wasm build, from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_finite_math_wasm.wasm
```

```ts
// Excel rows for docs/excel.md: formula, tab, 12 significant digits or an error cell.
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/finite-math.js";
import { setEngine } from "../src/engine.ts";
import {
  annuity_pv,
  bond_yield,
  compound_amount,
  days_between,
  determinant,
  fv,
  pmt,
  solve,
  straight_line,
  zero_coupon_price,
} from "../src/functions.ts";

const modulePath = process.argv[2];
if (modulePath === undefined) throw new Error("usage: example.ts <wasm module>");
setEngine(await load(readFileSync(modulePath)));

function cell(error: unknown): string | undefined {
  if (!(error instanceof Error) || !("code" in error)) return undefined;
  if (error.code !== "#NUM!" && error.code !== "#VALUE!") return undefined;
  return error.message;
}

function show(formula: string, run: () => unknown): void {
  let shown: string;
  try {
    const value = run();
    if (typeof value !== "number") throw new Error(`${formula} did not return a number`);
    shown = value.toPrecision(12);
  } catch (error: unknown) {
    const message = cell(error);
    if (message === undefined) throw error;
    shown = message;
  }
  console.log(`${formula}\t${shown}`);
}

show("=FINITEMATH.PMT(0.005,12,1000,0,0)", (): number => pmt(0.005, 12, 1000, 0, 0));
show("=FINITEMATH.COMPOUND_AMOUNT(1000,0.06,12,2)", (): number =>
  compound_amount(1000, 0.06, 12, 2),
);
show("=FINITEMATH.ANNUITY_PV(0.05,10,100,0)", (): number => annuity_pv(0.05, 10, 100, 0));
show("=FINITEMATH.STRAIGHT_LINE(1000,100,3)", (): number => straight_line(1000, 100, 3));
show("=FINITEMATH.DETERMINANT(2,{4,1;2,3})", (): number =>
  determinant(2, [
    [4, 1],
    [2, 3],
  ]),
);
show("=FINITEMATH.BOND_YIELD(98,100,0.05,2,10,100,1)", (): number =>
  bond_yield(98, 100, 0.05, 2, 10, 100, 1),
);
show("=FINITEMATH.ZERO_COUPON_PRICE(1000,0.04,2,5)", (): number =>
  zero_coupon_price(1000, 0.04, 2, 5),
);
show("=FINITEMATH.DAYS_BETWEEN(2024,2,28,2024,3,1)", (): number =>
  days_between(2024, 2, 28, 2024, 3, 1),
);
show("=FINITEMATH.FV(-1,2,3,4,0)", (): number => fv(-1, 2, 3, 4, 0));
show("=FINITEMATH.SOLVE(2,{1,1;1,1},{1;2})", (): number[][] =>
  solve(
    2,
    [
      [1, 1],
      [1, 1],
    ],
    [[1], [2]],
  ),
);
```

<!-- expected output of excel/examples/example.ts -->
```text
=FINITEMATH.PMT(0.005,12,1000,0,0)	-86.0664297071
=FINITEMATH.COMPOUND_AMOUNT(1000,0.06,12,2)	1127.15977621
=FINITEMATH.ANNUITY_PV(0.05,10,100,0)	772.173492918
=FINITEMATH.STRAIGHT_LINE(1000,100,3)	300.000000000
=FINITEMATH.DETERMINANT(2,{4,1;2,3})	10.0000000000
=FINITEMATH.BOND_YIELD(98,100,0.05,2,10,100,1)	0.0546251338758
=FINITEMATH.ZERO_COUPON_PRICE(1000,0.04,2,5)	820.348299875
=FINITEMATH.DAYS_BETWEEN(2024,2,28,2024,3,1)	2.00000000000
=FINITEMATH.FV(-1,2,3,4,0)	#NUM!: invalid_input (status 1): rate: must be finite and greater than -1
=FINITEMATH.SOLVE(2,{1,1;1,1},{1;2})	#VALUE!: singular (status 3)
```

## Functions

Every id below is a custom function. The Excel name is the id. Arguments are double-precision numbers, or a
range of doubles read row by row. `when` is `0` (period end) or `1` (period start). A rate is a decimal
fraction. Time-value functions (`NPER`, `RATE`, `FV`, `PV`, `PMT`, `IPMT`, `PPMT`) take received cash as
positive and paid cash as negative. Annuity, interest and amortization functions take a positive amount for
a loan principal or a deposit, which is the textbook convention of the Rust functions.

There is no single-precision custom function. Each id calls the `f64` object of the wasm module. The Rust
function is the public function of the same name in `ricemath_finite_math`.

`SCHEDULE` spills one row per period: period number, payment, interest, principal, balance. Other matrix
results spill as one column, row by row. `IS_ROW_STOCHASTIC` returns `TRUE` or `FALSE`.

Each section below gives one function.

| Excel name | Arguments |
|---|---|
| [`FINITEMATH.ABSORPTION_PROBABILITIES`](#absorption_probabilities) | t, a, q, r |
| [`FINITEMATH.ADD`](#add) | rows, cols, a, b |
| [`FINITEMATH.ANNUITY_FV`](#annuity_fv) | rate, nper, payment, when |
| [`FINITEMATH.ANNUITY_PV`](#annuity_pv) | rate, nper, payment, when |
| [`FINITEMATH.BALANCE_AFTER`](#balance_after) | rate, nper, principal, k |
| [`FINITEMATH.BOND_DURATION`](#bond_duration) | face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate |
| [`FINITEMATH.BOND_PRICE`](#bond_price) | face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate |
| [`FINITEMATH.BOND_YIELD`](#bond_yield) | dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction |
| [`FINITEMATH.COMPOUND_AMOUNT`](#compound_amount) | principal, annual_rate, periods_per_year, years |
| [`FINITEMATH.CONTINUOUS_AMOUNT`](#continuous_amount) | principal, annual_rate, years |
| [`FINITEMATH.DAYS_BETWEEN`](#days_between) | year1, month1, day1, year2, month2, day2 |
| [`FINITEMATH.DAY_COUNT_FACTOR`](#day_count_factor) | year1, month1, day1, year2, month2, day2, convention |
| [`FINITEMATH.DAY_COUNT_FACTOR_ICMA`](#day_count_factor_icma) | year1, month1, day1, year2, month2, day2, next_year, next_month, next_day, frequency |
| [`FINITEMATH.DECLINING_BALANCE`](#declining_balance) | cost, salvage, life, period |
| [`FINITEMATH.DETERMINANT`](#determinant) | n, a |
| [`FINITEMATH.DISTRIBUTION_AFTER`](#distribution_after) | n, p, start, steps |
| [`FINITEMATH.DOUBLE_DECLINING_BALANCE`](#double_declining_balance) | cost, salvage, life, period |
| [`FINITEMATH.EFFECTIVE_RATE`](#effective_rate) | nominal_rate, periods_per_year |
| [`FINITEMATH.EXPECTED_STEPS`](#expected_steps) | t, q |
| [`FINITEMATH.FUNDAMENTAL_MATRIX`](#fundamental_matrix) | t, q |
| [`FINITEMATH.FV`](#fv) | rate, nper, pmt, pv, when |
| [`FINITEMATH.GROWING_ANNUITY_PV`](#growing_annuity_pv) | rate, growth, nper, payment |
| [`FINITEMATH.GROWING_PERPETUITY`](#growing_perpetuity) | rate, growth, payment |
| [`FINITEMATH.INVERSE`](#inverse) | n, a |
| [`FINITEMATH.IPMT`](#ipmt) | rate, per, nper, pv, fv, when |
| [`FINITEMATH.IRR`](#irr) | values |
| [`FINITEMATH.IS_LEAP_YEAR`](#is_leap_year) | year |
| [`FINITEMATH.IS_ROW_STOCHASTIC`](#is_row_stochastic) | n, p, tol |
| [`FINITEMATH.MIRR`](#mirr) | values, finance_rate, reinvest_rate |
| [`FINITEMATH.MULTIPLY`](#multiply) | m, k, p, a, b |
| [`FINITEMATH.NOMINAL_RATE`](#nominal_rate) | effective_rate, periods_per_year |
| [`FINITEMATH.NPER`](#nper) | rate, pmt, pv, fv, when |
| [`FINITEMATH.NPV`](#npv) | rate, values |
| [`FINITEMATH.PERPETUITY`](#perpetuity) | rate, payment, when |
| [`FINITEMATH.PMT`](#pmt) | rate, nper, pv, fv, when |
| [`FINITEMATH.POWER`](#power) | n, a, e |
| [`FINITEMATH.PPMT`](#ppmt) | rate, per, nper, pv, fv, when |
| [`FINITEMATH.PV`](#pv) | rate, nper, pmt, fv, when |
| [`FINITEMATH.RATE`](#rate) | nper, pmt, pv, fv, when |
| [`FINITEMATH.SCHEDULE`](#schedule) | rate, nper, principal |
| [`FINITEMATH.SIMPLE_INTEREST`](#simple_interest) | principal, rate, time |
| [`FINITEMATH.SINKING_FUND_PAYMENT`](#sinking_fund_payment) | rate, nper, future_value, when |
| [`FINITEMATH.SOLVE`](#solve) | n, a, b |
| [`FINITEMATH.STATIONARY_DISTRIBUTION`](#stationary_distribution) | n, p |
| [`FINITEMATH.STRAIGHT_LINE`](#straight_line) | cost, salvage, life |
| [`FINITEMATH.SUM_OF_YEARS_DIGITS`](#sum_of_years_digits) | cost, salvage, life, period |
| [`FINITEMATH.TIME_TO_MULTIPLE`](#time_to_multiple) | rate, multiple |
| [`FINITEMATH.TOTAL_INTEREST`](#total_interest) | rate, nper, principal |
| [`FINITEMATH.TOTAL_PAID`](#total_paid) | rate, nper, principal |
| [`FINITEMATH.ZERO_COUPON_PRICE`](#zero_coupon_price) | face, yield_rate, frequency, years |
| [`FINITEMATH.ZERO_COUPON_YIELD`](#zero_coupon_yield) | price, face, frequency, years |

### `SCHEDULE`

- **In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
- **Call:** type `=FINITEMATH.SCHEDULE(rate, nper, principal)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | finite; greater than -1 |
| `nper` | number or cell | periods | number of payments | integer 1 through 4294967295 |
| `principal` | number or cell | money | loan amount | finite; either sign |

- **Result:** 3 row(s) by 5 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.SCHEDULE(0.01,3,1000)
1.00000000000	340.022111481	10.0000000000	330.022111481	669.977888519
2.00000000000	340.022111481	6.69977888519	333.322332596	336.655555922
3.00000000000	340.022111481	3.36655555922	336.655555922	0.00000000000
```

- **Method:** Computes the level payment, then steps through the periods one by one.

### `BALANCE_AFTER`

- **In plain words:** Tells you how much you still owe on a loan after some payments.
- **Call:** type `=FINITEMATH.BALANCE_AFTER(rate, nper, principal, k)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `nper` | number or cell | none | number of payments | integer 1 through 4294967295 |
| `principal` | number or cell | money | loan amount | finite; either sign |
| `k` | number or cell | periods | the number of payments made | integer 0 through `nper` |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.BALANCE_AFTER(0.01,12,1000,6)
514.921064580
```

- **Method:** Uses a closed form for the balance of a level-payment loan.

### `TOTAL_INTEREST`

- **In plain words:** Tells you how much interest you pay over the whole life of a loan.
- **Call:** type `=FINITEMATH.TOTAL_INTEREST(rate, nper, principal)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `nper` | number or cell | none | number of payments | integer 1 through 4294967295 |
| `principal` | number or cell | money | loan amount | finite; either sign |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.TOTAL_INTEREST(0.005,12,1000)
32.7971564850
```

- **Method:** Multiplies the level payment by `nper` and subtracts the principal.

### `TOTAL_PAID`

- **In plain words:** Tells you the total of all payments of a loan.
- **Call:** type `=FINITEMATH.TOTAL_PAID(rate, nper, principal)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `nper` | number or cell | none | number of payments | integer 1 through 4294967295 |
| `principal` | number or cell | money | loan amount | finite; either sign |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.TOTAL_PAID(0.005,12,1000)
1032.79715648
```

- **Method:** Multiplies the level payment by `nper`.

### `ANNUITY_PV`

- **In plain words:** Tells you what a series of equal payments is worth today.
- **Call:** type `=FINITEMATH.ANNUITY_PV(rate, nper, payment, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `nper` | number or cell | periods | number of payments | finite; at least 0 |
| `payment` | number or cell | money | amount of each payment | finite; either sign |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.ANNUITY_PV(0.05,10,100,0)
772.173492918
```

- **Method:** Sums the discounted payments with a closed form.

### `ANNUITY_FV`

- **In plain words:** Tells you how much a series of equal payments grows to by the end.
- **Call:** type `=FINITEMATH.ANNUITY_FV(rate, nper, payment, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `nper` | number or cell | periods | number of payments | finite; at least 0 |
| `payment` | number or cell | money | amount of each payment | finite; either sign |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.ANNUITY_FV(0.05,10,100,0)
1257.78925355
```

- **Method:** Sums the grown payments with a closed form.

### `GROWING_ANNUITY_PV`

- **In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.
- **Call:** type `=FINITEMATH.GROWING_ANNUITY_PV(rate, growth, nper, payment)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | each greater than -1 |
| `growth` | number or cell | fraction per period | decimal growth of the payment per period | each greater than -1 |
| `nper` | number or cell | periods | number of payments | finite; at least 0 |
| `payment` | number or cell | money | the first payment | finite; either sign |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.GROWING_ANNUITY_PV(0.08,0.03,10,100)
755.013369115
```

- **Method:** Sums the discounted growing payments with a closed form.

### `PERPETUITY`

- **In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
- **Call:** type `=FINITEMATH.PERPETUITY(rate, payment, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1; a finite value needs `rate` greater than 0 |
| `payment` | number or cell | money | amount of each payment | finite; either sign |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.PERPETUITY(0.05,100,0)
2000.00000000
```

- **Method:** Divides the payment by the rate.

### `GROWING_PERPETUITY`

- **In plain words:** Tells you what a never-ending payment that grows each period is worth today.
- **Call:** type `=FINITEMATH.GROWING_PERPETUITY(rate, growth, payment)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1; and greater than `growth` for a finite value |
| `growth` | number or cell | fraction per period | decimal growth per period | greater than -1 |
| `payment` | number or cell | money | the first payment | finite |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.GROWING_PERPETUITY(0.08,0.03,100)
2000.00000000
```

- **Method:** Divides the first payment by the rate minus the growth.

### `SINKING_FUND_PAYMENT`

- **In plain words:** Tells you how much to save in each period to reach a target amount.
- **Call:** type `=FINITEMATH.SINKING_FUND_PAYMENT(rate, nper, future_value, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `nper` | number or cell | periods | number of payments | finite; greater than 0 |
| `future_value` | number or cell | money | the target amount | finite; either sign |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.SINKING_FUND_PAYMENT(0.04,10,10000,0)
832.909443301
```

- **Method:** Divides the target by the growth factor of an annuity.

### `NPV`

- **In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
- **Call:** type `=FINITEMATH.NPV(rate, values)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per step | greater than -1 |
| `values` | range of cells | money | the amounts | row by row; first amount at time 0 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.NPV(0.1,{-1000;300;400;500})
-21.0368144252
```

- **Method:** Divides each amount by the growth factor of its time step and adds them.

### `IRR`

- **In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.
- **Call:** type `=FINITEMATH.IRR(values)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | range of cells | money | the amounts | row by row; both signs required |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.IRR({-1000;300;400;500})
0.0889633946933
```

- **Method:** Searches for the rate where the net present value is 0.

### `MIRR`

- **In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
- **Call:** type `=FINITEMATH.MIRR(values, finance_rate, reinvest_rate)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | range of cells | money | the amounts | both signs |
| `finance_rate` | number or cell | fraction per period | decimal rate that you pay on money you borrow | each greater than -1 |
| `reinvest_rate` | number or cell | fraction per period | decimal rate that you earn on gains | each greater than -1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.MIRR({-1000;300;400;500},0.05,0.06)
0.0803908050696
```

- **Method:** Compares the grown receipts with the discounted payments and takes a root.

### `STRAIGHT_LINE`

- **In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.
- **Call:** type `=FINITEMATH.STRAIGHT_LINE(cost, salvage, life)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | number or cell | money | price of the asset | finite; greater than 0 |
| `salvage` | number or cell | money | value at the end of life | finite; 0 through `cost` |
| `life` | number or cell | periods | number of periods | integer 1 through 4294967295 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.STRAIGHT_LINE(1000,100,3)
300.000000000
```

- **Method:** Subtracts the salvage from the cost and divides by the life.

### `DECLINING_BALANCE`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
- **Call:** type `=FINITEMATH.DECLINING_BALANCE(cost, salvage, life, period)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | number or cell | money | price of the asset | finite; greater than 0 |
| `salvage` | number or cell | money | value at the end of life | finite; 0 through `cost` |
| `life` | number or cell | none | number of periods | integer 1 through 4294967295 |
| `period` | number or cell | none | the period you ask about | integer 1 through `life` |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.DECLINING_BALANCE(1000,100,5,1)
369.042655520
```

- **Method:** Uses the fixed rate that takes the cost down to the salvage.

### `DOUBLE_DECLINING_BALANCE`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
- **Call:** type `=FINITEMATH.DOUBLE_DECLINING_BALANCE(cost, salvage, life, period)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | number or cell | money | price of the asset | finite; greater than 0 |
| `salvage` | number or cell | money | value at the end of life | finite; 0 through `cost` |
| `life` | number or cell | none | number of periods | integer 1 through 4294967295 |
| `period` | number or cell | none | the period you ask about | integer 1 through `life` |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.DOUBLE_DECLINING_BALANCE(1000,100,5,1)
400.000000000
```

- **Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

### `SUM_OF_YEARS_DIGITS`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.
- **Call:** type `=FINITEMATH.SUM_OF_YEARS_DIGITS(cost, salvage, life, period)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | number or cell | money | price of the asset | finite; greater than 0 |
| `salvage` | number or cell | money | value at the end of life | finite; 0 through `cost` |
| `life` | number or cell | none | number of periods | integer 1 through 4294967295 |
| `period` | number or cell | none | the period you ask about | integer 1 through `life` |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.SUM_OF_YEARS_DIGITS(1000,100,5,1)
300.000000000
```

- **Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

### `SIMPLE_INTEREST`

- **In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
- **Call:** type `=FINITEMATH.SIMPLE_INTEREST(principal, rate, time)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | number or cell | money | starting amount | finite; either sign |
| `rate` | number or cell | fraction per period | decimal rate per time unit | any finite fraction per time unit |
| `time` | number or cell | time | number of time units | finite; at least 0 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite or `time` is below 0. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.SIMPLE_INTEREST(1000,0.05,3)
150.000000000
```

- **Method:** Multiplies principal, rate and time.

### `COMPOUND_AMOUNT`

- **In plain words:** Tells you how much money you have after interest is added to the amount again and again.
- **Call:** type `=FINITEMATH.COMPOUND_AMOUNT(principal, annual_rate, periods_per_year, years)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | number or cell | money | starting amount | finite; either sign |
| `annual_rate` | number or cell | fraction per year | decimal yearly rate | nominal fraction per year; `annual_rate / periods_per_year` greater than -1 |
| `periods_per_year` | number or cell | none | how many times a year interest is added | integer 1 through 4294967295 |
| `years` | number or cell | none | time in years | at least 0 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.COMPOUND_AMOUNT(1000,0.06,12,2)
1127.15977621
```

- **Method:** Raises the growth factor of one period to the number of periods.

### `CONTINUOUS_AMOUNT`

- **In plain words:** Tells you how much money you have when interest is added at every moment.
- **Call:** type `=FINITEMATH.CONTINUOUS_AMOUNT(principal, annual_rate, years)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | number or cell | money | starting amount | finite; either sign |
| `annual_rate` | number or cell | fraction per year | decimal yearly rate | any finite fraction per year |
| `years` | number or cell | none | time in years | at least 0 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite or `years` is below 0. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.CONTINUOUS_AMOUNT(1000,0.06,2)
1127.49685158
```

- **Method:** Multiplies the principal by the exponential of rate times years.

### `EFFECTIVE_RATE`

- **In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.
- **Call:** type `=FINITEMATH.EFFECTIVE_RATE(nominal_rate, periods_per_year)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal_rate` | number or cell | fraction per year | the quoted decimal yearly rate | fraction per year; `nominal_rate / periods_per_year` greater than -1 |
| `periods_per_year` | number or cell | none | how many times a year interest is added | integer 1 through 4294967295 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.EFFECTIVE_RATE(0.06,12)
0.0616778118645
```

- **Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### `NOMINAL_RATE`

- **In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
- **Call:** type `=FINITEMATH.NOMINAL_RATE(effective_rate, periods_per_year)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effective_rate` | number or cell | fraction per year | the real decimal yearly rate | greater than -1 |
| `periods_per_year` | number or cell | none | how many times a year interest is added | integer 1 through 4294967295 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.NOMINAL_RATE(0.0617,12)
0.0600210034177
```

- **Method:** Takes the root of the growth factor and scales the result.

### `TIME_TO_MULTIPLE`

- **In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.
- **Call:** type `=FINITEMATH.TIME_TO_MULTIPLE(rate, multiple)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per time unit | greater than -1; rate 0 has no finite value |
| `multiple` | number or cell | ratio | the growth factor you want (2 means double) | finite and greater than 0; 2 is a doubling |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.TIME_TO_MULTIPLE(0.07,2)
10.2447683511
```

- **Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

### `DETERMINANT`

- **In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
- **Call:** type `=FINITEMATH.DETERMINANT(n, a)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number or cell | none | the size | integer 1 through 4294967295 |
| `a` | range of cells | none | the matrix | row by row |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.DETERMINANT(2,{4,1;2,3})
10.0000000000
```

- **Method:** Eliminates row by row with pivots and multiplies the pivots.

### `SOLVE`

- **In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
- **Call:** type `=FINITEMATH.SOLVE(n, a, b)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number or cell | none | the number of unknowns | integer 1 through 4294967295 |
| `a` | range of cells | none | the coefficient matrix | row by row |
| `b` | range of cells | none | the right-hand side | row by row |

- **Result:** 2 row(s) by 1 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer). The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input. A singular matrix shows `#VALUE!` with the hover text `singular (status 3)`. Change the matrix.
- **Example:**

```text
=FINITEMATH.SOLVE(2,{2,1;1,3},{3;5})
0.800000000000
1.40000000000
```

- **Method:** Eliminates with pivots, then solves backwards.

### `INVERSE`

- **In plain words:** Finds the table that undoes another table.
- **Call:** type `=FINITEMATH.INVERSE(n, a)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number or cell | none | the size | integer 1 through 4294967295 |
| `a` | range of cells | none | the matrix | row by row |

- **Result:** 4 row(s) by 1 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input. A singular matrix shows `#VALUE!` with the hover text `singular (status 3)`. Change the matrix.
- **Example:**

```text
=FINITEMATH.INVERSE(2,{4,1;2,3})
0.300000000000
-0.100000000000
-0.200000000000
0.400000000000
```

- **Method:** Eliminates with pivots on the matrix next to the identity matrix.

### `FUNDAMENTAL_MATRIX`

- **In plain words:** Tells you how often the chain visits each transient state before it stops.
- **Call:** type `=FINITEMATH.FUNDAMENTAL_MATRIX(t, q)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number or cell | none | the number of transient states | integer 1 through 4294967295 |
| `q` | range of cells | probability | the transient matrix | row by row |

- **Result:** 4 row(s) by 1 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input. A singular matrix shows `#VALUE!` with the hover text `singular (status 3)`. Change the matrix.
- **Example:**

```text
=FINITEMATH.FUNDAMENTAL_MATRIX(2,{0.5,0.2;0.1,0.4})
2.14285714286
0.714285714286
0.357142857143
1.78571428571
```

- **Method:** Inverts the identity matrix minus `q`.

### `EXPECTED_STEPS`

- **In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.
- **Call:** type `=FINITEMATH.EXPECTED_STEPS(t, q)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number or cell | none | the number of transient states | integer 1 through 4294967295 |
| `q` | range of cells | probability | the transient matrix | row by row |

- **Result:** 2 row(s) by 1 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input. A singular matrix shows `#VALUE!` with the hover text `singular (status 3)`. Change the matrix.
- **Example:**

```text
=FINITEMATH.EXPECTED_STEPS(2,{0.5,0.2;0.1,0.4})
2.85714285714
2.14285714286
```

- **Method:** Sums each row of the fundamental matrix.

### `ABSORPTION_PROBABILITIES`

- **In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.
- **Call:** type `=FINITEMATH.ABSORPTION_PROBABILITIES(t, a, q, r)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number or cell | none | the number of transient states | integers 1 through 4294967295 |
| `a` | number or cell | none | the number of absorbing states | integers 1 through 4294967295 |
| `q` | range of cells | probability | the transient matrix | range of `t*t` finite probabilities |
| `r` | range of cells | probability | the exit matrix | range of `t*a` finite probabilities |

- **Result:** 4 row(s) by 1 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input. A singular matrix shows `#VALUE!` with the hover text `singular (status 3)`. Change the matrix.
- **Example:**

```text
=FINITEMATH.ABSORPTION_PROBABILITIES(2,2,{0.5,0.2;0.1,0.4},{0.2,0.1;0.3,0.2})
0.642857142857
0.357142857143
0.607142857143
0.392857142857
```

- **Method:** Multiplies the fundamental matrix by `r`.

### `IS_ROW_STOCHASTIC`

- **In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
- **Call:** type `=FINITEMATH.IS_ROW_STOCHASTIC(n, p, tol)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number or cell | none | the number of states | integer 1 through 4294967295 |
| `p` | range of cells | probability | the matrix | row by row |
| `tol` | number or cell | probability | the allowed error of a row sum | at least 0 |

- **Result:** `TRUE` or `FALSE`.
- **Errors:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.IS_ROW_STOCHASTIC(2,{0.9,0.1;0.5,0.5},0.000001)
TRUE
```

- **Method:** Checks each entry and compares each row sum with 1.

### `DISTRIBUTION_AFTER`

- **In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
- **Call:** type `=FINITEMATH.DISTRIBUTION_AFTER(n, p, start, steps)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number or cell | none | the number of states | integer 1 through 4294967295 |
| `p` | range of cells | none | the transition matrix | range of `n*n` finite entries |
| `start` | range of cells | none | the chances at the start | range of `n` finite entries |
| `steps` | number or cell | none | the number of steps | integer 0 through 4294967295 |

- **Result:** 2 row(s) by 1 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.DISTRIBUTION_AFTER(2,{0.9,0.1;0.5,0.5},{1;0},3)
0.844000000000
0.156000000000
```

- **Method:** Multiplies the start vector by the matrix power.

### `STATIONARY_DISTRIBUTION`

- **In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.
- **Call:** type `=FINITEMATH.STATIONARY_DISTRIBUTION(n, p)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number or cell | none | the number of states | integer 1 through 4294967295 |
| `p` | range of cells | none | the transition matrix | row by row |

- **Result:** 2 row(s) by 1 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input. A singular matrix shows `#VALUE!` with the hover text `singular (status 3)`. Change the matrix.
- **Example:**

```text
=FINITEMATH.STATIONARY_DISTRIBUTION(2,{0.9,0.1;0.5,0.5})
0.833333333333
0.166666666667
```

- **Method:** Solves the balance equations together with the rule that the chances sum to 1.

### `ADD`

- **In plain words:** Adds two tables of numbers, cell by cell.
- **Call:** type `=FINITEMATH.ADD(rows, cols, a, b)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rows` | number or cell | none | integers 1 through 4294967295 | integers 1 through 4294967295 |
| `cols` | number or cell | none | integers 1 through 4294967295 | integers 1 through 4294967295 |
| `a` | number or cell | none | ranges of `rows*cols` finite entries, row by row | row by row |
| `b` | number or cell | none | ranges of `rows*cols` finite entries, row by row | row by row |

- **Result:** 4 row(s) by 1 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.ADD(2,2,{1,2;3,4},{5,6;7,8})
6.00000000000
8.00000000000
10.0000000000
12.0000000000
```

- **Method:** Adds each pair of cells.

### `MULTIPLY`

- **In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
- **Call:** type `=FINITEMATH.MULTIPLY(m, k, p, a, b)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number or cell | none | integers 1 through 4294967295 | integers 1 through 4294967295 |
| `k` | number or cell | none | integers 1 through 4294967295 | integers 1 through 4294967295 |
| `p` | number or cell | none | integers 1 through 4294967295 | integers 1 through 4294967295 |
| `a` | range of cells | none | range of `m*k` finite entries | range of `m*k` finite entries |
| `b` | range of cells | none | range of `k*p` finite entries | range of `k*p` finite entries |

- **Result:** 4 row(s) by 1 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.MULTIPLY(2,2,2,{1,2;3,4},{5,6;7,8})
19.0000000000
22.0000000000
43.0000000000
50.0000000000
```

- **Method:** Takes the sum of products of each row of `a` with each column of `b`.

### `POWER`

- **In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.
- **Call:** type `=FINITEMATH.POWER(n, a, e)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number or cell | none | the size of the square matrix | integer 1 through 4294967295 |
| `a` | range of cells | none | the matrix | row by row |
| `e` | number or cell | none | the power | integer 0 through 4294967295 |

- **Result:** 4 row(s) by 1 column(s) of numbers. Excel spills them into the cells below and to the right.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.POWER(2,{1,1;1,0},5)
8.00000000000
5.00000000000
5.00000000000
3.00000000000
```

- **Method:** Multiplies by repeated squaring.

### `NPER`

- **In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
- **Call:** type `=FINITEMATH.NPER(rate, pmt, pv, fv, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `pmt` | number or cell | money | payment in each period | finite; received positive; paid negative |
| `pv` | number or cell | money | amount at the start | finite; received positive; paid negative |
| `fv` | number or cell | money | amount at the end | finite; received positive; paid negative |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.NPER(0.005,-100,1000,0,0)
10.2842842058
```

- **Method:** Solves the time value of money equation for the number of periods with a logarithm.

### `RATE`

- **In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
- **Call:** type `=FINITEMATH.RATE(nper, pmt, pv, fv, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nper` | number or cell | periods | number of periods | finite; greater than 0 |
| `pmt` | number or cell | money | payment in each period | finite; received positive; paid negative |
| `pv` | number or cell | money | amount at the start | finite; received positive; paid negative |
| `fv` | number or cell | money | amount at the end | finite; received positive; paid negative |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.RATE(12,-90,1000,0,0)
0.0120434567814
```

- **Method:** Searches for the root of the time value of money equation on a grid, then refines it.

### `FV`

- **In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
- **Call:** type `=FINITEMATH.FV(rate, nper, pmt, pv, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `nper` | number or cell | periods | number of periods | finite; at least 0 |
| `pmt` | number or cell | money | payment in each period, in your currency | finite; received positive; paid negative |
| `pv` | number or cell | money | amount at the start, in your currency | finite; received positive; paid negative |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.FV(0.005,12,-100,0,0)
1233.55623729
```

- **Method:** Closed form of compound growth, with a stable form when the rate is near 0.

### `PV`

- **In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
- **Call:** type `=FINITEMATH.PV(rate, nper, pmt, fv, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `nper` | number or cell | periods | number of periods | finite; at least 0 |
| `pmt` | number or cell | money | payment in each period | finite; received positive; paid negative |
| `fv` | number or cell | money | amount at the end | finite; received positive; paid negative |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.PV(0.005,12,-100,0,0)
1161.89320668
```

- **Method:** Closed form of discounting, with a stable form when the rate is near 0.

### `PMT`

- **In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
- **Call:** type `=FINITEMATH.PMT(rate, nper, pv, fv, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `nper` | number or cell | periods | number of periods | finite; greater than 0 |
| `pv` | number or cell | money | amount at the start | finite; received positive; paid negative |
| `fv` | number or cell | money | amount at the end | finite; received positive; paid negative |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.PMT(0.005,12,1000,0,0)
-86.0664297071
```

- **Method:** Solves the time value of money equation for the payment.

### `IPMT`

- **In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
- **Call:** type `=FINITEMATH.IPMT(rate, per, nper, pv, fv, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `per` | number or cell | none | the payment number | integer 1 through `min(nper, 4294967295)` |
| `nper` | number or cell | periods | number of periods | finite; greater than 0 |
| `pv` | number or cell | money | loan amount | finite; received positive; paid negative |
| `fv` | number or cell | money | amount left at the end | finite; received positive; paid negative |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.IPMT(0.005,1,12,1000,0,0)
-5.00000000000
```

- **Method:** Takes the balance before the payment and multiplies it by the rate.

### `PPMT`

- **In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
- **Call:** type `=FINITEMATH.PPMT(rate, per, nper, pv, fv, when)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number or cell | fraction per period | decimal rate per period | greater than -1 |
| `per` | number or cell | none | the payment number | integer 1 through `min(nper, 4294967295)` |
| `nper` | number or cell | periods | number of periods | finite; greater than 0 |
| `pv` | number or cell | money | loan amount | finite; received positive; paid negative |
| `fv` | number or cell | money | amount left at the end | finite; received positive; paid negative |
| `when` | number or cell | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** One number, in the unit of the meaning above.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Example:**

```text
=FINITEMATH.PPMT(0.005,1,12,1000,0,0)
-81.0664297071
```

- **Method:** Takes the whole payment and subtracts the interest part.

### `BOND_PRICE`

- **In plain words:** Gives the price of a bond for a yield: the price with accrued interest, the accrued interest, and the price without it.
- **Call:** type `=FINITEMATH.BOND_PRICE(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `face` | number or cell | money | face value | greater than 0 |
| `coupon_rate` | number or cell | fraction per year | yearly coupon rate | at least 0 |
| `frequency` | number or cell | coupons per year | coupon count a year | integer, at least 1 |
| `periods` | number or cell | coupons | coupons left | integer, at least 1 |
| `redemption` | number or cell | money | paid with the last coupon | at least 0 |
| `next_coupon_fraction` | number or cell | part of a period | time to the next coupon | above 0, at most 1 |
| `yield_rate` | number or cell | fraction per year | yearly yield, compounded `frequency` times a year | finite; above -`frequency` |

- **Result:** 1 row by 3 columns of numbers: dirty price, accrued interest, clean price, in money units. Excel spills them to the right.
- **Errors:** A bond field is outside its limit, or the yield is not finite or is `-frequency` or less. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Method:** Sums the discounted coupons and the redemption in a closed form, so the cost does not grow with the number of coupons.

### `BOND_YIELD`

- **In plain words:** Gives the yearly yield that makes a bond cost a given price with accrued interest.
- **Call:** type `=FINITEMATH.BOND_YIELD(dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dirty_price` | number or cell | money | price with accrued interest | greater than 0 |
| `face` | number or cell | money | face value | greater than 0 |
| `coupon_rate` | number or cell | fraction per year | yearly coupon rate | at least 0 |
| `frequency` | number or cell | coupons per year | coupon count a year | integer, at least 1 |
| `periods` | number or cell | coupons | coupons left | integer, at least 1 |
| `redemption` | number or cell | money | paid with the last coupon | at least 0 |
| `next_coupon_fraction` | number or cell | part of a period | time to the next coupon | above 0, at most 1 |

- **Result:** One number: the yearly yield as a fraction.
- **Errors:** A bond field is outside its limit, or the price is 0 or less. No yield gives the price: the cell shows `#VALUE!`. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Method:** Brackets the root, then takes Newton steps and bisects when a step leaves the bracket.

### `BOND_DURATION`

- **In plain words:** Tells how much a bond price reacts to the yield: durations, convexity and the price change for one basis point.
- **Call:** type `=FINITEMATH.BOND_DURATION(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `face` | number or cell | money | face value | greater than 0 |
| `coupon_rate` | number or cell | fraction per year | yearly coupon rate | at least 0 |
| `frequency` | number or cell | coupons per year | coupon count a year | integer, at least 1 |
| `periods` | number or cell | coupons | coupons left | integer, at least 1 |
| `redemption` | number or cell | money | paid with the last coupon | at least 0 |
| `next_coupon_fraction` | number or cell | part of a period | time to the next coupon | above 0, at most 1 |
| `yield_rate` | number or cell | fraction per year | yearly yield, compounded `frequency` times a year | finite; above -`frequency` |

- **Result:** 1 row by 4 columns of numbers: Macaulay duration (years), modified duration (years), convexity, price change for a rise of 1 basis point (money, first order).
- **Errors:** A bond field is outside its limit, or the yield is not finite or is `-frequency` or less. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Method:** Uses the first and second moments of the discount times, in a closed form.

### `ZERO_COUPON_PRICE`

- **In plain words:** Gives the price of a bond that pays only its face value at the end.
- **Call:** type `=FINITEMATH.ZERO_COUPON_PRICE(face, yield_rate, frequency, years)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `face` | number or cell | money | face value | greater than 0 |
| `yield_rate` | number or cell | fraction per year | yearly yield, compounded `frequency` times a year | finite; above -`frequency` |
| `frequency` | number or cell | periods per year | compounding count a year | integer, at least 1 |
| `years` | number or cell | years | time to maturity | at least 0 |

- **Result:** One number: the price, in money units.
- **Errors:** An input is outside its limit. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Method:** Computes `face * (1 + yield_rate / frequency) ^ (-frequency * years)`.

### `ZERO_COUPON_YIELD`

- **In plain words:** Gives the yearly yield of a bond that pays only its face value at the end.
- **Call:** type `=FINITEMATH.ZERO_COUPON_YIELD(price, face, frequency, years)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `price` | number or cell | money | price | greater than 0 |
| `face` | number or cell | money | face value | greater than 0 |
| `frequency` | number or cell | periods per year | compounding count a year | integer, at least 1 |
| `years` | number or cell | years | time to maturity | greater than 0 |

- **Result:** One number: the yearly yield as a fraction.
- **Errors:** An input is outside its limit. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Method:** Computes `frequency * ((face / price) ^ (1 / (frequency * years)) - 1)`.

### `DAYS_BETWEEN`

- **In plain words:** Counts the whole days from one date to another.
- **Call:** type `=FINITEMATH.DAYS_BETWEEN(year1, month1, day1, year2, month2, day2)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year1`, `month1`, `day1` | number or cell | date parts | start date | integers; year 1 through 9999; a real calendar day |
| `year2`, `month2`, `day2` | number or cell | date parts | end date | integers; year 1 through 9999; a real calendar day |

- **Result:** One number: the days. It is negative when the end date is earlier.
- **Errors:** A date is not a real calendar day or its year is outside 1 through 9999. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Method:** Counts days from a fixed day number of the Gregorian calendar.

### `DAY_COUNT_FACTOR`

- **In plain words:** Gives the part of a year between two dates by a day count rule.
- **Call:** type `=FINITEMATH.DAY_COUNT_FACTOR(year1, month1, day1, year2, month2, day2, convention)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year1`, `month1`, `day1` | number or cell | date parts | start date | integers; year 1 through 9999; a real calendar day |
| `year2`, `month2`, `day2` | number or cell | date parts | end date | integers; year 1 through 9999; a real calendar day |
| `convention` | number or cell | selector | 0 for 30/360, 1 for 30E/360, 2 for Actual/360, 3 for Actual/365, 4 for Actual/364, 5 for Actual/Actual ISDA | integer 0 through 5 |

- **Result:** 1 row by 3 columns of numbers: numerator, denominator, and the factor in years. Use `DAY_COUNT_FACTOR_ICMA` for Actual/Actual ICMA.
- **Errors:** A date is not a real calendar day, the end is before the start, or `convention` is not 0 through 5. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Method:** Computes an exact whole-number fraction, then divides once.

### `DAY_COUNT_FACTOR_ICMA`

- **In plain words:** Gives the part of a coupon period between two dates by the Actual/Actual ICMA rule.
- **Call:** type `=FINITEMATH.DAY_COUNT_FACTOR_ICMA(year1, month1, day1, year2, month2, day2, next_year, next_month, next_day, frequency)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year1`, `month1`, `day1` | number or cell | date parts | start date | integers; year 1 through 9999; a real calendar day |
| `year2`, `month2`, `day2` | number or cell | date parts | end date | integers; year 1 through 9999; a real calendar day |
| `next_year`, `next_month`, `next_day` | number or cell | date parts | next coupon date | integers; a real calendar day after the start |
| `frequency` | number or cell | coupons per year | coupon count a year | integer, at least 1 |

- **Result:** 1 row by 3 columns of numbers: numerator, denominator, and the factor in years.
- **Errors:** A date is not a real calendar day, the end is before the start, or `frequency` is 0. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Method:** Divides the days of the period by `frequency` times the days to the next coupon.

### `IS_LEAP_YEAR`

- **In plain words:** Tells whether a year has 366 days.
- **Call:** type `=FINITEMATH.IS_LEAP_YEAR(year)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | number or cell | year | the year | integer |

- **Result:** `TRUE` for a leap year, `FALSE` otherwise.
- **Errors:** The year is not an integer. The cell shows `#NUM!` when an input is outside its limits or when the result has no value. Hover over the cell to read the cause, then correct that input.
- **Method:** Applies the Gregorian rule: divisible by 4, except centuries that are not divisible by 400.

## Linear programming

`=FINITEMATH.LP_SOLVE(sense, c, a, relations, b)` finds the best value of a linear goal. `sense` is the text max or min, `c` has the n coefficients, `a` has the m*n entries row by row, `relations` has m texts `<=`, `=` or `>=`, `b` has the m limits. The result is an array. The first row is the status and the pivot count. If the status is optimal, the next rows are the objective, then x1 to xn, then dual1 to dualm; each row has a label, the float and the exact fraction as text such as 3/2. A bad input gives `#NUM!` or `#VALUE!`. The step form is not in the add-in because a cell cannot take a callback. The four whole-task functions `loanSummary`, `loanCompare`, `extraPaymentEffect` and `savingsGoal` are not in the add-in: they give a record of several results, and the single functions that they join are in this language.

`=FINITEMATH.LP_SOLVE_EXACT(sense, c, a, relations, b)` solves the same problem with exact fractions. Each value in `c`, `a` and `b` is a whole number or a fraction text such as 3/4. The array has the same rows as `LP_SOLVE`, but each row has a label, the numerator and the denominator as two numbers. A part of a fraction has at most 2^53 in size. A bad input gives `#NUM!` or `#VALUE!`.

## Loan and savings helpers

These functions use annual rates in **percent**, such as `6` for six percent.
They return rectangular label/value spill ranges. A flag is `1` for true or `0` for false.
Blank cells pad shorter rows. Amounts use the currency units of the inputs without currency rounding.

| Worksheet function | Arguments | Spill rows in order |
| --- | --- | --- |
| `FINITEMATH.LOAN_SUMMARY` | principal, rate_percent_per_year, payments_per_year, payments, year, month, day | payment, totalPaid, totalInterest, firstInterest, firstPrincipal, lastPayment |
| `FINITEMATH.LOAN_COMPARE` | a, b | paymentA, paymentB, totalCostA, totalCostB, paymentDifference, costDifference, cheaper |
| `FINITEMATH.EXTRA_PAYMENT_EFFECT` | principal, rate_percent_per_year, payments_per_year, payments, extra_payment | payment, paymentsBefore, paymentsAfter, paymentsSaved, interestBefore, interestAfter, interestSaved, lastPaymentAmount |
| `FINITEMATH.SAVINGS_GOAL` | target, start_balance, rate_percent_per_year, deposits_per_year, deposits, when | deposit, totalDeposits, valueOfStart, interestEarned, reachedWithoutDeposits |

`LOAN_SUMMARY` takes the first payment date as separate year, month and day integers.
Its lastPayment row contains the label followed by year, month and day; other rows have two blank trailing cells.
Each loan in `LOAN_COMPARE` is a five-cell row or column: principal, annual percent rate,
payments per year, payment count, fees. Differences are second minus first; cheaper is
`first`, `second` or `equal`. Payment and deposit frequencies are 1, 2, 3, 4, 6, 12, 26 or 52.
Counts are positive integers. `SAVINGS_GOAL` uses timing 0 for period end or 1 for period start.
Domain errors become Excel cell errors through the same engine as the other functions.

For example, `=FINITEMATH.LOAN_SUMMARY(1000,6,12,12,2027,1,31)` spills six rows and four columns.
`=FINITEMATH.SAVINGS_GOAL(10000,0,0,12,40,0)` spills five label/value rows.

## Simplex tableau trace

`=FINITEMATH.LP_SOLVE_STEPS(sense,c,a,relations,b)` accepts the same exact inputs as
`LP_SOLVE_EXACT`: integers or fraction text for coefficients, `max` or `min` for sense,
and `<=`, `=` or `>=` for relations. It collects the wasm tableau callback into a spill range.
The first row is `status`, the status text, `pivots`, the pivot count, `alternativeOptima`,
a 1 or 0 flag, and two blanks. Each subsequent row describes one tableau cell in eight columns:
step (starting at 1), phase, entering, leaving, row, column, numerator, denominator.
Entering, leaving, row and column use zero-based indexes; absent pivots are blank.
Infeasible and unbounded problems retain their status and trace. Invalid inputs use Excel cell errors.

The C helpers `finite_error_kind`, `finite_error_kind_name` and `finite_status_name` have no
worksheet entry points: wasm consumes C status codes and throws exceptions, and the Excel engine
translates those into cell errors with messages. See [language coverage](language-coverage.md).

## Errors

`call` in `excel/src/engine.ts` catches `FiniteMathError`. Status `invalid_input` (1) and `no_value` (4)
become the Excel cell `#NUM!`. Every other module status becomes `#VALUE!`: `length_mismatch` (2),
`singular` (3), `no_solution` (5), `null_pointer` (6), `panic` (7), `unknown_error` (8) and `bad_call` (100).
An exception that is not a `FiniteMathError` is not turned into an Excel error.

The hover message is the module message: `code (status N)`, then the input name and the reason when the
module recorded them. An invalid rate hovers as
`invalid_input (status 1): rate: must be finite and greater than -1`. A singular matrix hovers as
`singular (status 3)`. Length numbers stay on the module error object; the hover text for a length mismatch
names the input and does not repeat those counts.

`excel/src/register.ts` builds `CustomFunctions.Error` with that hover message. `#NUM!` uses
`ErrorCode.invalidNumber` and `#VALUE!` uses `ErrorCode.invalidValue`. The same file maps `#N/A` to
`ErrorCode.notAvailable`, and the engine never returns `#N/A`.

Counted arguments (`nper`, `when`, dimensions, period indexes and the other integers) are checked in the
add-in before the wasm call. A value that is not an integer in range is `invalid_input`, so the cell is
`#NUM!` and the hover names that argument.

## Uncertain inputs

Use a `_U` function when an input is a measured number with a standard deviation. Existing formulas do not change: `FINITEMATH.PMT` and every other plain function keep their name, arguments and results.

The same name cannot work for both, because a cell holds one number. A `_U` function returns a row of three cells, so you add `_U` to the name and enter it as a dynamic array formula (it fills three cells to the right).

The arguments are the inputs of the plain function in the same order. Then come one standard deviation for each measured input, in the same order. The integer inputs (`when`, `per`, `periods_per_year`, `life`, `period`, `k`, and `nper` where the plain function needs a whole number) are exact and have no standard deviation. An empty standard deviation cell counts as 0, which means an exact input.

| Plain call | Uncertain call |
|---|---|
| `=FINITEMATH.PMT(0.01, 12, 1000, 0, 0)` gives `-88.8487886783417` | `=FINITEMATH.PMT_U(0.01, 12, 1000, 0, 0, 0.001, 0, 0, 0)` gives `-88.8487886783417`, `0.5613707139824428` and an empty note |

The row is: value, std_dev, note.

- The value has the same bits as the plain call.
- The std_dev has the unit of its input. For a temperature it is a difference.
- All inputs exact (every std_dev 0 or empty) gives std_dev 0.
- The note is empty. It holds the text `near_limit: <input>` when the nominal value plus or minus 2 standard deviations of that input leaves its range. The result is still complete. A nominal value outside the range is an error, as in the plain call.
- A std_dev that is negative, infinite or not a number gives the error cell `#NUM!` or `#VALUE!` and the hover text names `std_dev`.
- A call that has no usable std_dev (for example a jump across a change of formula) gives the same error cell, with the reason in the hover text. Every `_U` function has one output, so none of them returns `#N/A` in the first two cells.

These functions have a `_U` form: `FV_U`, `PV_U`, `PMT_U`, `NPER_U`, `RATE_U`, `IPMT_U`, `PPMT_U`, `SIMPLE_INTEREST_U`, `COMPOUND_AMOUNT_U`, `CONTINUOUS_AMOUNT_U`, `EFFECTIVE_RATE_U`, `NOMINAL_RATE_U`, `TIME_TO_MULTIPLE_U`, `ANNUITY_PV_U`, `ANNUITY_FV_U`, `GROWING_ANNUITY_PV_U`, `PERPETUITY_U`, `GROWING_PERPETUITY_U`, `SINKING_FUND_PAYMENT_U`, `BALANCE_AFTER_U`, `TOTAL_INTEREST_U`, `TOTAL_PAID_U`, `STRAIGHT_LINE_U`, `DECLINING_BALANCE_U`, `DOUBLE_DECLINING_BALANCE_U`, `SUM_OF_YEARS_DIGITS_U`.

Not in the `_U` set: `SCHEDULE`, `NPV`, `IRR`, `MIRR` and the matrix functions take ranges (marked out of scope in [the scope table](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/uncertainty-scope.md)). No function that is in scope is missing from Excel.

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Number types

The add-in uses double precision only. There is no single-precision formula. Excel passes numbers as doubles, and a range is read row by row. `IS_ROW_STOCHASTIC` returns `TRUE` or `FALSE`. The library does not round money to cents.

## Accuracy

The build replays 3,129 double-precision test results through the same code that the add-in uses. Each result has the same bits as the Rust library. The largest difference is 0. The Rust library is compared with a calculation at 80 digits. Its error limits are in [the validation report](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/validation-report.json). For the XLL, see [the XLL page](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel-xll.md).

## Release notes

Newest first. Only the changes that you can see from Excel are here. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md).

- The Excel binding is maintained in the repository. It has the same 42 functions as the Rust crate. Build it from a checkout.
- **Rust 0.1.1 and 0.1.0 (2026-12-08):** the Rust crate that this binding calls was released. All 42 functions were in 0.1.0.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-finite-math/issues).

## Bonds and day counts

`BOND_PRICE`, `BOND_YIELD`, `BOND_DURATION`, `ZERO_COUPON_PRICE`, `ZERO_COUPON_YIELD`, `DAYS_BETWEEN`, `DAY_COUNT_FACTOR`, `DAY_COUNT_FACTOR_ICMA` and `IS_LEAP_YEAR` are in the Office add-in. A date is three numbers (year, month, day), not an Excel date serial. A result of several values spills as one row. Actual/Actual ICMA has its own function, because it needs the next coupon date and the coupon count. The XLL does not have these functions yet. See [the function list](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/functions.md#bonds-and-day-counts).

## Dated cash flows

The names do not copy the Excel functions XNPV and XIRR: Excel has its own. These cells take the date serial numbers of the worksheet (a time of day is cut off, only the days after the first count, in a 365-day year). This is mathematics, not advice. Each plain function has help text that says it also has an uncertainty form (`NPV_ON_DATES_U`, `IRR_ON_DATES_U`: one row with the value and its standard deviation).

| Function | Inputs | Result |
|---|---|---|
| `NPV_AT_TIMES` | `rate, amounts, times` (years) | present value |
| `IRR_AT_TIMES` | `amounts, times` (years) | rate nearest to 0 |
| `NPV_ON_DATES` | `rate, amounts, dates` | present value at the first date |
| `NPV_ON_DATES_YEAR` | `rate, amounts, dates, year_days` | present value, own year length |
| `IRR_ON_DATES` | `amounts, dates, guess` | rate nearest to the guess |
| `IRR_ON_DATES_ALL` | `amounts, dates, low, high, max_roots` | one row of all rates |
| `NPV_ON_DATES_U` | `rate, rate_std_dev, amounts, amount_std_devs, dates` | row: value, standard deviation |
| `IRR_ON_DATES_U` | `amounts, amount_std_devs, dates, guess` | row: rate, standard deviation |

Errors: a date before the first date, a rate of -1 or less, or amounts of one sign shows `#NUM!`; a rate that is not found shows `#VALUE!`. Hover over the cell to read the cause. The add-in `excel-xll` does not have them: Excel has `XNPV` and `XIRR`.

`NPV_AT_TIMES`, `IRR_AT_TIMES`, `NPV_ON_DATES`, `NPV_ON_DATES_YEAR`, `IRR_ON_DATES`, `IRR_ON_DATES_ALL`, `NPV_ON_DATES_U` and `IRR_ON_DATES_U` are each a function of the add-in.

```text
=FINITEMATH.NPV_ON_DATES(0.09,{-10000;2750;4250;3250;2750},{0;60;303;411;456})
```

<!-- expected output of the dated example -->

```text
=FINITEMATH.NPV_ON_DATES(0.09,{-10000;2750;4250;3250;2750},{0;60;303;411;456})	2086.64760203
=FINITEMATH.IRR_ON_DATES({-10000;2750;4250;3250;2750},{0;60;303;411;456},0.1)	0.373362533519
```

## Technical notes

The Excel add-in is built from this repository. Do not publish it from this
repository. The XLL chain follows; this page does not cover `excel-xll/`.

### How it works

The manifest requests one shared runtime (`SharedRuntime`, lifetime long). The page
`excel/src/functions.html` loads Office.js and the module `register.js`.

On `Office.onReady`, `excel/src/register.ts` fetches `ricemath_finite_math_wasm.wasm` from the same
directory as that script, instantiates it with `load` from `wasm/js/finite-math.js` (the module has no host
imports) and calls `setEngine`. It then associates every id with its function. One page holds one engine.

`excel/generated/functions.json` is generated from the `@customfunction` JSDoc in `excel/src/functions.ts`.
Check it with `node excel/tools/addin.mjs functions-json --check`. Do not edit the generated file by hand.

The values are the Rust crate, through the wasm module's C ABI, in double precision only. The core crate
allocates nothing; the module allocates its argument and result lists. Transcendental functions go through
`libm`, so the bits match the other bindings of this crate.

### Lint and tests

The local check `node excel/tools/addin.mjs check-manifest` runs in the gate. The online
`office-addin-manifest validate` command is not run by the gate.

Install the host tools once. The gate never runs `npm install`:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

From the repository root, `tools/gate.sh` then runs these Excel steps. A missing tool, or a missing
`wasm32-unknown-unknown` target, prints `SKIPPED` for that step. The tests do not start Excel.

- `node excel/tools/addin.mjs functions-json --check`
- `tsc -p excel/tsconfig.json --noEmit`, and `tsc --strict` on `excel/tests/*.test.ts` (`--erasableSyntaxOnly`)
- `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests`
- `prettier --config excel/package.json --check excel`
- `node excel/tools/addin.mjs check-manifest`
- `node --experimental-strip-types --test excel/tests/*.test.ts`, with `RICEMATH_FINITE_MATH_WASM` set to the built module
- `node excel/tools/addin.mjs build target/excel/dist`

An eslint exception has a rule and a reason, and no other form:

```ts
// eslint-disable-next-line <rule> -- <reason>
```

`excel/tests/docs.test.ts` runs the example below and compares its stdout with the marked block. A changed
output line fails and names that line. The `ts` block equals `excel/examples/example.ts`. The page names
every id in `excel/generated/functions.json`. This page does not change the gate: the Excel test step
already runs every `excel/tests/*.test.ts`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
