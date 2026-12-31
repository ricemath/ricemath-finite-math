# WebAssembly module

The unpublished `wasm/` workspace member provides a plain C ABI without wasm-bindgen or host imports.
One instance is for one thread. A Rust panic traps the instance and JavaScript receives a
`WebAssembly.RuntimeError`. The module allocates its argument and result lists; the core allocates nothing.

## Status

| Part | Work | Status |
|---|---|---|
| 1 | Crate, numbered calls, 29 scalar functions | done |
| 2 | 13 array functions | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate types check and fixture replay with equal bits | done |
| 5 | Extended documentation and example | done |

## Install from npm

```sh
npm install @ricemath/finite-math
```

Use Node 22 or later. The package is an ES module. The npm page is https://www.npmjs.com/package/@ricemath/finite-math.
The source repository is https://github.com/ricemath/ricemath-finite-math.

## Build

Run these commands from the repository root. Installing the target is an owner step;
the gate checks for it but does not install it.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-finite-math-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_finite_math_wasm.wasm`.
The build needs no wasm-bindgen, wasm-pack, or npm.

## Module ABI

All exports start with `rm_finite_wasm_`. Call `args(count)` and write `count` little-endian f64 values
at its returned byte offset in exported `memory`; this address lasts until the next `args` call.
Call `call(function, when)` for f64 or `call_f32(function, when)` to round float inputs and compute in f32.
Read f64 results with `result_ptr()` and `result_len()`; they last until the next computation call.
Recreate JavaScript memory views after any export that may grow memory. A widened f32 result is exact.
`function_count()` returns 42; `function_name(id)` returns a nul-terminated name or zero for an unknown ID.
The order is `FUNCTION_NAMES` in `wasm/src/lib.rs`, matching `FUNCTIONS` in `tests/fixtures.rs`.
All 42 function numbers work. Fixed arities and argument order match the fixture replay closures. npv takes rate then values; irr takes all values; mirr takes finance rate,
reinvestment rate, then values. Integer arguments must be whole f64 values in 0..=4294967295, even in f32 mode.
Timing is 0 (end) or 1 (begin) where used, and ignored otherwise. Malformed calls return 100 (`bad_call`).
Core statuses 0–8 retain the C ABI meanings; `status_name(code)` and `version()` return static C strings.
`error_ptr()` addresses the last call record: 128 bytes, expected u64 at 0, found u64 at 8, status i32 at 16,
name[28] at 20, reason[80] at 48. Strings are nul-terminated. Errors clear results; success zeroes the record.

Matrices and blocks are flattened in row order. Dimensions, exponents, step counts and schedule indices
use the integer rule above. Array buffer lengths use checked arithmetic; overflow or a length above
16777216 values returns `bad_call`. Incorrect value counts within this limit reach the core length checks.
For `schedule`, `k` selects a payment from 1 through `nper`; `k > nper` returns `bad_call`
when `nper` is nonzero. Zero periods reach the core check and return `InvalidInput:nper`.
With `k = 0`, all payments are returned, and `nper` above 100000 returns `bad_call`.
In the table, `...` denotes flattened values, and each result entry is an f64 (also in f32 mode).

| Number | Function | Arguments in order | Results in order |
|---|---|---|---|
| 0 | fv | rate, nper, pmt, pv | value |
| 1 | pv | rate, nper, pmt, fv | value |
| 2 | pmt | rate, nper, pv, fv | value |
| 3 | nper | rate, pmt, pv, fv | value |
| 4 | rate | nper, pmt, pv, fv | value |
| 5 | ipmt | rate, per, nper, pv, fv | value |
| 6 | ppmt | rate, per, nper, pv, fv | value |
| 7 | npv | rate, values... | value |
| 8 | irr | values... | value |
| 9 | mirr | finance_rate, reinvest_rate, values... | value |
| 10 | simple_interest | principal, rate, time | value |
| 11 | compound_amount | principal, annual_rate, periods_per_year, years | value |
| 12 | continuous_amount | principal, rate, time | value |
| 13 | effective_rate | nominal_rate, periods_per_year | value |
| 14 | nominal_rate | effective_rate, periods_per_year | value |
| 15 | time_to_multiple | rate, multiple | value |
| 16 | annuity_pv | rate, nper, payment | value |
| 17 | annuity_fv | rate, nper, payment | value |
| 18 | growing_annuity_pv | rate, growth, nper, payment | value |
| 19 | perpetuity | rate, payment | value |
| 20 | growing_perpetuity | rate, growth, payment | value |
| 21 | sinking_fund_payment | rate, nper, target | value |
| 22 | schedule | rate, nper, principal, k | payment, interest, principal, balance; repeated nper times if k = 0 |
| 23 | balance_after | rate, nper, principal, k | value |
| 24 | total_interest | rate, nper, principal | value |
| 25 | total_paid | rate, nper, principal | value |
| 26 | straight_line | cost, salvage, life | value |
| 27 | declining_balance | cost, salvage, life, period | value |
| 28 | double_declining_balance | cost, salvage, life, period | value |
| 29 | sum_of_years_digits | cost, salvage, life, period | value |
| 30 | add | rows, cols, a... (rows*cols), b... (rows*cols) | rows*cols sums |
| 31 | multiply | m, k, p, a... (m*k), b... (k*p) | m*p product entries |
| 32 | power | n, e, a... (n*n) | n*n entries of a^e |
| 33 | determinant | n, a... (n*n) | determinant |
| 34 | solve | n, a... (n*n), b... (n) | n solution entries |
| 35 | inverse | n, a... (n*n) | n*n inverse entries |
| 36 | is_row_stochastic | n, tol, p... (n*n) | 1.0 if true, 0.0 if false |
| 37 | distribution_after | n, steps, p... (n*n), start... (n) | n distribution entries |
| 38 | stationary_distribution | n, p... (n*n) | n stationary distribution entries |
| 39 | fundamental_matrix | t, q... (t*t) | t*t fundamental matrix entries |
| 40 | expected_steps | t, q... (t*t) | t expected step counts |
| 41 | absorption_probabilities | t, a, q... (t*t), r... (t*a) | t*a absorption probabilities |

## JavaScript wrapper

`wasm/js/finite-math.js` is an ES module for Node 22 and browsers, with hand-written
TypeScript declarations in `finite-math.d.ts`. Its exports are `STATUS` (frozen status
constants), `FiniteMathError`, and the asynchronous `load(source)` function. The package
is private and has no dependencies. The caller supplies the WASM bytes; no file or
network access occurs in the wrapper.

`load` accepts an `ArrayBuffer`, a numeric typed array, or a compiled `WebAssembly.Module`,
instantiates it with `{}`, and returns exactly `version`, `exports`, `functionNames`,
`f64`, and `f32`. `exports` is the instance's raw exports. `functionNames` is a frozen
array read from the module; `call` resolves these module names (snake_case) at runtime.
Each precision object has the following 43 members. Arrays and matrices use flattened
row order; numeric arrays and typed arrays are accepted for array parameters.

| Member | Arguments | Result |
|---|---|---|
| `call` | `name, args, when?` | `Float64Array` |
| `fv` | `rate, nper, pmt, pv, when?` | `number` |
| `pv` | `rate, nper, pmt, fv, when?` | `number` |
| `pmt` | `rate, nper, pv, fv, when?` | `number` |
| `nper` | `rate, pmt, pv, fv, when?` | `number` |
| `rate` | `nper, pmt, pv, fv, when?` | `number` |
| `ipmt` | `rate, per, nper, pv, fv, when?` | `number` |
| `ppmt` | `rate, per, nper, pv, fv, when?` | `number` |
| `npv` | `rate, values` | `number` |
| `irr` | `values` | `number` |
| `mirr` | `values, financeRate, reinvestRate` | `number` |
| `simpleInterest` | `principal, rate, time` | `number` |
| `compoundAmount` | `principal, annualRate, periodsPerYear, years` | `number` |
| `continuousAmount` | `principal, annualRate, years` | `number` |
| `effectiveRate` | `nominalRate, periodsPerYear` | `number` |
| `nominalRate` | `effectiveRate, periodsPerYear` | `number` |
| `timeToMultiple` | `rate, multiple` | `number` |
| `annuityPv` | `rate, nper, payment, when?` | `number` |
| `annuityFv` | `rate, nper, payment, when?` | `number` |
| `growingAnnuityPv` | `rate, growth, nper, payment` | `number` |
| `perpetuity` | `rate, payment, when?` | `number` |
| `growingPerpetuity` | `rate, growth, payment` | `number` |
| `sinkingFundPayment` | `rate, nper, futureValue, when?` | `number` |
| `balanceAfter` | `rate, nper, principal, k` | `number` |
| `totalInterest` | `rate, nper, principal` | `number` |
| `totalPaid` | `rate, nper, principal` | `number` |
| `straightLine` | `cost, salvage, life` | `number` |
| `decliningBalance` | `cost, salvage, life, period` | `number` |
| `doubleDecliningBalance` | `cost, salvage, life, period` | `number` |
| `sumOfYearsDigits` | `cost, salvage, life, period` | `number` |
| `determinant` | `n, a` | `number` |
| `add` | `rows, cols, a, b` | `Float64Array` |
| `multiply` | `m, k, p, a, b` | `Float64Array` |
| `power` | `n, a, e` | `Float64Array` |
| `solve` | `n, a, b` | `Float64Array` |
| `inverse` | `n, a` | `Float64Array` |
| `distributionAfter` | `n, p, start, steps` | `Float64Array` |
| `stationaryDistribution` | `n, p` | `Float64Array` |
| `fundamentalMatrix` | `t, q` | `Float64Array` |
| `expectedSteps` | `t, q` | `Float64Array` |
| `absorptionProbabilities` | `t, a, q, r` | `Float64Array` |
| `isRowStochastic` | `n, p, tol` | `boolean` |
| `schedule` | `rate, nper, principal` | `Period[]` |

`when` accepts `"end"` (the default), `"begin"`, `0`, or `1`. An unknown module name
or timing value throws `FiniteMathError` with status `STATUS.BAD_CALL` (100) before
any computation call. Named members translate camelCase names to the module names.
Every calculation runs in the module. `f32` rounds each float argument to f32 and
returns f32 values widened exactly to JavaScript numbers; integer arguments retain
the ABI integer rule. Both objects return independent `Float64Array` copies for
array results, including `call`. `schedule` requests all payments (`k = 0`) and returns
period objects with `number` starting at 1, `payment`, `interest`, `principal`, and `balance`.

`FiniteMathError` extends `Error`, with `name = "FiniteMathError"`, numeric `status`,
module status text `code`, input name `input`, `reason`, and numeric `expected` and
`found` lengths. Its message starts with `code (status N)` and appends nonempty input
and reason texts separated by `: `. Module errors read the ABI error record;
WebAssembly traps propagate as `WebAssembly.RuntimeError`.

## Use from Node

With Node 22, save an ES module at the repository root that reads the build output
and supplies the bytes to `load`:

```js
import { readFileSync } from "node:fs";
import { load } from "./wasm/js/finite-math.js";

const m = await load(readFileSync(
  "target/wasm32-unknown-unknown/release/ricemath_finite_math_wasm.wasm",
));
console.log(m.f64.pmt(0.05 / 12, 360, 200000, 0).toPrecision(15));
```

A positive loan principal gives a negative payment: paid and received cash flows
have opposite signs. Supply `"begin"` as the last argument for payments at the start
of each period; the default is `"end"`.

## Bonds and day counts

The wrapper has all eight functions of [the note](expansion/bonds-and-day-counts.md) on `f64` and `f32`: `bondPrice(bond, yield)`, `bondYield(dirtyPrice, bond)`, `bondDuration(bond, yield)`, `zeroCouponPrice(face, yield, frequency, years)`, `zeroCouponYield(price, face, frequency, years)`, `daysBetween(start, end)`, `dayCountFactor(start, end, convention, icma)` and `isLeapYear(year)`. This is mathematics, not advice.

- A bond is an object with `face`, `couponRate`, `frequency`, `periods`, `redemption` and `nextCouponFraction`. A date is `[year, month, day]`.
- `bondPrice` returns `{ dirty, accrued, clean }`. `bondDuration` returns `{ macaulay, modified, convexity, priceChange1bp }`. `dayCountFactor` returns `{ numerator, denominator, factor }`. The convention is one of `"30/360"`, `"30E/360"`, `"Actual/360"`, `"Actual/365"`, `"Actual/364"`, `"Actual/Actual ISDA"` and `"Actual/Actual ICMA"`; only the last reads `icma` (`{ nextCoupon, frequency }`).
- Rates are decimals. Durations are in years.
- An input out of range throws a `FiniteMathError` with status `invalid_input`. An exception never crosses the module call.
- `wasm/tests/bonds.mjs` replays the reference files `bonds.tsv` and `daycount.tsv` of `tests/` with the bounds of the Rust test and tests one invalid input.

## Linear programming

`lpSolve(sense, c, a, relations, b)` finds the best value of a linear goal. `sense` is `"max"` or `"min"`, `c` has n coefficients, `a` has m*n entries row by row, `relations` has m texts `"<="`, `">="` or `"="`, `b` has m limits; n and m are 1 to 64. Each number is taken as its exact binary fraction and the solve is exact; the result is in floats: `status`, `objective`, `pivots`, `alternativeOptima`, `x`, `slack`, `dual` and `reducedCost`. A bad size gives a `FiniteMathError`; a number such as 0.1 can overflow the exact fraction (`no_value`). Tests: `wasm/tests/lp.mjs`.

`lpSolveExact(sense, c, a, relations, b)` solves the same problem with exact fractions. Each value is a whole number, a text such as `"3/4"` or a pair `[3, 4]`; each part has at most 2^53 in size, because the call interface takes `f64` only. The result has `status`, `pivots`, `alternativeOptima` and, when the status is `"optimal"`, `objective`, `x`, `slack`, `dual` and `reducedCost`; each value is an object `{ num, den }` in lowest terms. A bad input gives a `FiniteMathError`.

`lpSolveSteps(sense, c, a, relations, b, onTableau)` solves the same problem and calls `onTableau` for each table of the work, before each pivot and once at the end. The module records the tables, then the wrapper calls your function. The argument has `phase`, `entering` and `leaving` (`null` when none), `rows`, `cols` and `cells`: `rows + 1` rows of `cols + 1` fractions `{ num, den }`; the last row is the cost row and the last column is the right side. The result has `status`, `pivots` and `alternativeOptima`. Tests: `wasm/tests/lp_exact.mjs`.

## Dated cash flows

Present value and rate of return for cash flows on dates. This is mathematics, not advice. The plain call is `m.f64.xnpv(rate, amounts, days)`: `days` are whole day numbers or `Date` objects (the UTC calendar day), only the days after the first count, in a 365-day year. The result is a number in the unit of the amounts. The module has its own entry points `rm_finite_wasm_call_dated` and `rm_finite_wasm_call_dated_f32`; the function numbers of the 42 other functions do not change.

- `npvDated(rate, amounts, times)`, `xnpv`, `xnpvWith(rate, amounts, days, yearDays)`: present value.
- `irrDated(amounts, times)`, `xirr(amounts, days, guess = 0.1)`, `xirrAll(amounts, days, low, high, maxRoots = 64)`: the rate where the present value is 0; `xirrAll` gives a `Float64Array`.
- `xnpvU` and `xirrU`: `{ value, stdDev }` for independent inputs.

Errors: a `FiniteMathError`. A day before the first day has the input `day_numbers`; a day that is not whole has the status `BAD_CALL`. No error crosses the module boundary as a trap. `xnpv_dates` of Rust has no own function: `xnpv` takes `Date` objects.

```js
const amounts = [-10000, 2750, 4250, 3250, 2750];
const days = [0, 60, 303, 411, 456];
console.log("dated xnpv " + m.f64.xnpv(0.09, amounts, days).toFixed(6));
console.log("dated xirr " + m.f64.xirr(amounts, days, 0.1).toFixed(6));
```

<!-- expected output of the dated example -->

```text
dated xnpv 2086.647602
dated xirr 0.373363
```

## Measured inputs

Every scalar function also accepts measured inputs through the same name. Use `{ value, stdDev }` in any real-number position, mixed with plain numbers. The module has two more calls, `rm_finite_wasm_call_u` and `rm_finite_wasm_call_f32_u`: the arguments are the plain arguments, then one standard deviation for each real input (zero for an exact input). The results are the value, the standard deviation, the index of the input named by a near-limit warning (-1 for none) and the gradient. Errors use the same record as the plain call. Plain calls do not change.

```js
console.log(m.f64.simpleInterest(1000, 0.05, 2));
const r = m.f64.simpleInterest({ value: 1000, stdDev: 10 }, { value: 0.05, stdDev: 0.01 }, { value: 2, stdDev: 0.1 });
```

The first call gives the number 100. The second gives `value` 100, `stdDev` 20.639767 and `gradient` [0.1, 2000, 50]. The inputs are independent: no cross terms enter `stdDev`. For correlated inputs, calculate the variance from `gradient` as the sum over all pairs of `g[i] g[j] u[i] u[j] r[i][j]`. The generator `tools/wasm/gen_dts.py` writes the TypeScript overloads after each plain signature. The test `wasm/tests/measured.mjs` replays `tests/data/uncertain_reference.tsv`.

## Rules

- One instance is for one thread. The module has no imports.
- The `f32` object rounds each float argument to f32 and returns f32 values widened
  exactly to JavaScript numbers.
- An integer argument must be a whole number from 0 to 4294967295, in both precisions.
  Individual functions also check their own input domains.
- The module limits an array buffer to 16777216 values and a whole schedule to
  `nper` 100000. Calls above these limits return `bad_call`.
- A Rust panic is a trap that JavaScript receives as `WebAssembly.RuntimeError`.
- Results are binary floats with no rounding to a currency unit. The caller chooses
  how to format or round them for display.
- The JavaScript package name and install command are documented in `wasm/js/README.md`.
- A browser example page is not made yet.

## Example

[wasm/js/example.mjs](../wasm/js/example.mjs) prints a monthly loan payment, an f32
future value, an internal rate of return, all three payments of a loan, a stationary
distribution, and the status, code, input and reason of an invalid-rate error.
Its display precision formats module results without rounding them to currency units.
The gate copies the release module to `target/wasm/` and runs:

```sh
node wasm/js/example.mjs target/wasm/ricemath_finite_math_wasm.wasm
```

After a manual build, use the release output path from the Build section as the
argument instead. The gate compares the example output with this block:

<!-- expected output of wasm/js/example.mjs -->
```text
pmt: -1073.64324602428
fv_f32: 15692.9
irr: 0.2809484211599611
period: 1.000000 340.022111 10.000000 330.022111 669.977889
period: 2.000000 340.022111 6.699779 333.322333 336.655556
period: 3.000000 340.022111 3.366556 336.655556 0.000000
stationary_distribution: 0.8333333333333334 0.16666666666666663
fv error: 1 invalid_input rate: must be finite and greater than -1
```

## Tests and proof of equal bits

The WebAssembly step in `tools/gate.sh` builds the release module without network access,
checks the declarations, emits native fixture results, and replays those results under Node.
It prints a `SKIPPED` reason when Node or `wasm32-unknown-unknown` is unavailable.
The following gate step runs `wasm/js/example.mjs` and compares its output with the
Example block above; it uses the same prerequisites and reports its own `SKIPPED` reason.

- `wasm/examples/fixture_results.rs` embeds both generated fixtures, checks each core error
  tag or route O tolerance, and emits native f64 and widened f32 result bits. A malformed
  ABI call fails this check. Every failed row is printed to stderr and causes exit status 1.
- `wasm/tests/check-types.mjs` compares JavaScript exports with value declarations, compares
  both precision objects and the root object with their declared members, and checks the
  private ES module package metadata. It printed
  `types check: 3 exports, 7 declarations, 91 members match`.
- `wasm/tests/replay.mjs` rejects host imports and checks each native status, input name,
  result count and result bit pattern. It checks row counts and coverage of all 42 functions,
  then exercises named members, error handling, and the crate version. It printed
  `wasm replay: 6212 fixture rows with equal bits (f64 3118, f32 3094), 19 wrapper checks`.

The native output has nine tab-separated columns: `R`, precision (`f64` or `f32`),
function, case, timing (`0` or `1`), arguments, status, results, and input name.
Arguments and results are comma-separated 16-digit hexadecimal f64 bit patterns;
errors use `-` for results and errors without an input name use `-` for the name.
Status is zero on success or the C API error status. The final line is `END 6212`.

The deliberate missing-`inverse` declaration and wasm-only swapped-`nper` argument probes
both exited 1 and named the affected member or function; the original sources were restored.
The replay explicitly requires `schedule` case 41 in both precisions to report
`InvalidInput:nper`. The dispatcher lets zero periods reach the core validation before
rejecting an out-of-range payment index.
