# @ricemath/finite-math

This package calculates time value of money and finite mathematics: loan payments, annuities, rates of return, depreciation, matrices and Markov chains. Every number comes from the packaged `finite-math.wasm` file. The JavaScript wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/finite-math
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, FiniteMathError } from "@ricemath/finite-math";

const m = await load();
console.log(`pmt: ${m.f64.pmt(0.05 / 12, 360, 200000, 0).toPrecision(15)}`);
console.log(`irr: ${m.f64.irr([-100, 39, 59, 55, 20])}`);
try {
  m.f64.fv(-1, 12, -100, -100);
} catch (error) {
  if (error instanceof FiniteMathError) console.log(`error: ${error.code} ${error.input}`);
}
// Expected output:
// pmt: -1073.64324602428
// irr: 0.2809484211599611
// error: invalid_input rate
```

A positive loan principal gives a negative payment. Paid and received cash flows have opposite signs.

## Example (browser)

Call `load()` with no argument. It fetches `finite-math.wasm` from the folder of `finite-math.js`.

A bundler can move the .wasm file. Then fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`:

```js
import { load } from "@ricemath/finite-math";

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
const compiled = await WebAssembly.compile(bytes);
const m2 = await load(compiled);
```

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`. The `f64` and `f32` objects have the same functions. Pass `"begin"` as the last argument of a function with `when` for payments at the start of each period. The default is `"end"`.

| Function or group | What it does |
|---|---|
| `call` | Calls a module function by its snake_case name and returns a `Float64Array`. |
| `fv`, `pv`, `pmt`, `nper`, `rate` | Time value of money: future value, present value, payment, number of periods, rate. |
| `ipmt`, `ppmt` | Interest part and principal part of one payment. |
| `npv`, `irr`, `mirr` | Net present value and internal rates of return of a cash flow list. |
| `simpleInterest`, `compoundAmount`, `continuousAmount` | Interest and amount for a principal. |
| `effectiveRate`, `nominalRate`, `timeToMultiple` | Rate conversion and time to grow by a multiple. |
| `annuityPv`, `annuityFv`, `growingAnnuityPv`, `perpetuity`, `growingPerpetuity` | Annuities and perpetuities. |
| `sinkingFundPayment` | Payment into a sinking fund. |
| `balanceAfter`, `totalInterest`, `totalPaid`, `schedule` | Loan balance, totals and the full payment schedule. |
| `straightLine`, `decliningBalance`, `doubleDecliningBalance`, `sumOfYearsDigits` | Depreciation. |
| `determinant`, `add`, `multiply`, `power`, `solve`, `inverse` | Matrices in flattened row order. |
| `distributionAfter`, `stationaryDistribution`, `fundamentalMatrix`, `expectedSteps`, `absorptionProbabilities`, `isRowStochastic` | Markov chains. |

## Errors

A module error is a `FiniteMathError`. It has `status`, `code`, `input`, `reason`, `expected` and `found`. The message starts with `code (status N)`.

The `STATUS` export lists the status values: `OK` 0, `INVALID_INPUT` 1, `LENGTH_MISMATCH` 2, `SINGULAR` 3, `NO_VALUE` 4, `NO_SOLUTION` 5, `NULL_POINTER` 6, `PANIC` 7, `UNKNOWN_ERROR` 8 and `BAD_CALL` 100.

A Rust panic traps the instance. JavaScript then receives a `WebAssembly.RuntimeError`.

## Numbers and accuracy

All numbers are JavaScript numbers. The `f64` object uses 64-bit floats. The `f32` object rounds each argument to 32 bits and returns 32-bit values as exact JavaScript numbers.

An integer argument must be a whole number from 0 to 4294967295. A rate is a fraction, so 5 percent is `0.05`. Results are binary floats. They are not rounded to a currency unit. Round them yourself for display.

An array buffer has at most 16777216 values. A schedule has at most 100000 periods. One instance is for one thread.

## Documentation

See the full guide at https://github.com/ricemath/ricemath-finite-math/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.
