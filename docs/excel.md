# Excel add-in

Office.js custom functions in `excel/`. The namespace is `FINITEMATH`. A formula is `=FINITEMATH.PMT(...)`.
The add-in calls the WebAssembly module in double precision only. It does not round a result to a currency unit.

## Status

Nothing is published. The package is private, and it is not on AppSource or npm. Do not publish it from this
repository. The XLL chain follows; this page does not cover `excel-xll/`.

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

| Excel name | Arguments (units and ranges) | Rust function |
|---|---|---|
| `SCHEDULE` | `rate` (fraction per period, finite, greater than -1); `nper` (payment count, integer 1 through 4294967295); `principal` (money, finite, either sign) | `schedule` |
| `BALANCE_AFTER` | `rate` (fraction per period, greater than -1); `nper` (integer 1 through 4294967295); `principal` (money, finite, either sign); `k` (completed payments, integer 0 through `nper`) | `balance_after` |
| `TOTAL_INTEREST` | `rate` (fraction per period, greater than -1); `nper` (integer 1 through 4294967295); `principal` (money, finite, either sign) | `total_interest` |
| `TOTAL_PAID` | `rate` (fraction per period, greater than -1); `nper` (integer 1 through 4294967295); `principal` (money, finite, either sign) | `total_paid` |
| `ANNUITY_PV` | `rate` (fraction per period, greater than -1); `nper` (periods, finite, at least 0); `payment` (money per period, finite, either sign); `when` (0 or 1) | `annuity_pv` |
| `ANNUITY_FV` | `rate` (fraction per period, greater than -1); `nper` (periods, finite, at least 0); `payment` (money per period, finite, either sign); `when` (0 or 1) | `annuity_fv` |
| `GROWING_ANNUITY_PV` | `rate` and `growth` (fractions per period, each greater than -1); `nper` (periods, finite, at least 0); `payment` (first period-end money, finite, either sign) | `growing_annuity_pv` |
| `PERPETUITY` | `rate` (fraction per period, greater than -1; a finite value needs `rate` greater than 0); `payment` (money per period, finite, either sign); `when` (0 or 1) | `perpetuity` |
| `GROWING_PERPETUITY` | `rate` (fraction per period, greater than -1, and greater than `growth` for a finite value); `growth` (fraction per period, greater than -1); `payment` (first period-end money, finite) | `growing_perpetuity` |
| `SINKING_FUND_PAYMENT` | `rate` (fraction per period, greater than -1); `nper` (periods, finite, greater than 0); `future_value` (target money, finite, either sign); `when` (0 or 1) | `sinking_fund_payment` |
| `NPV` | `rate` (fraction per period, greater than -1); `values` (range of at least one finite money amount, row by row, first amount at time 0) | `npv` |
| `IRR` | `values` (range of at least two finite money amounts, row by row; both signs required) | `irr` |
| `MIRR` | `values` (range of at least two finite money amounts, both signs); `finance_rate` and `reinvest_rate` (fractions per interval, each greater than -1) | `mirr` |
| `STRAIGHT_LINE` | `cost` (money, finite, greater than 0); `salvage` (money, finite, 0 through `cost`); `life` (periods, integer 1 through 4294967295) | `straight_line` |
| `DECLINING_BALANCE` | `cost` (money, finite, greater than 0); `salvage` (money, finite, 0 through `cost`); `life` (integer 1 through 4294967295); `period` (integer 1 through `life`) | `declining_balance` |
| `DOUBLE_DECLINING_BALANCE` | `cost` (money, finite, greater than 0); `salvage` (money, finite, 0 through `cost`); `life` (integer 1 through 4294967295); `period` (integer 1 through `life`) | `double_declining_balance` |
| `SUM_OF_YEARS_DIGITS` | `cost` (money, finite, greater than 0); `salvage` (money, finite, 0 through `cost`); `life` (integer 1 through 4294967295); `period` (integer 1 through `life`) | `sum_of_years_digits` |
| `SIMPLE_INTEREST` | `principal` (money, finite, either sign); `rate` (any finite fraction per time unit); `time` (same time unit, finite, at least 0) | `simple_interest` |
| `COMPOUND_AMOUNT` | `principal` (money, finite, either sign); `annual_rate` (nominal fraction per year; `annual_rate / periods_per_year` greater than -1); `periods_per_year` (integer 1 through 4294967295); `years` (finite, at least 0) | `compound_amount` |
| `CONTINUOUS_AMOUNT` | `principal` (money, finite, either sign); `annual_rate` (any finite fraction per year); `years` (finite, at least 0) | `continuous_amount` |
| `EFFECTIVE_RATE` | `nominal_rate` (fraction per year; `nominal_rate / periods_per_year` greater than -1); `periods_per_year` (integer 1 through 4294967295) | `effective_rate` |
| `NOMINAL_RATE` | `effective_rate` (fraction per year, greater than -1); `periods_per_year` (integer 1 through 4294967295) | `nominal_rate` |
| `TIME_TO_MULTIPLE` | `rate` (fraction per period, greater than -1; rate 0 has no finite value); `multiple` (ratio, finite and greater than 0; 2 is a doubling) | `time_to_multiple` |
| `DETERMINANT` | `n` (integer 1 through 4294967295); `a` (range of `n*n` finite entries, row by row) | `determinant` |
| `SOLVE` | `n` (integer 1 through 4294967295); `a` (range of `n*n` finite entries, row by row); `b` (range of `n` finite entries, row by row) | `solve` |
| `INVERSE` | `n` (integer 1 through 4294967295); `a` (range of `n*n` finite entries, row by row) | `inverse` |
| `FUNDAMENTAL_MATRIX` | `t` (integer 1 through 4294967295); `q` (range of `t*t` finite probabilities, row by row) | `fundamental_matrix` |
| `EXPECTED_STEPS` | `t` (integer 1 through 4294967295); `q` (range of `t*t` finite probabilities, row by row) | `expected_steps` |
| `ABSORPTION_PROBABILITIES` | `t` and `a` (integers 1 through 4294967295); `q` (range of `t*t` finite probabilities); `r` (range of `t*a` finite probabilities) | `absorption_probabilities` |
| `IS_ROW_STOCHASTIC` | `n` (integer 1 through 4294967295); `p` (range of `n*n` finite probabilities, row by row); `tol` (finite absolute tolerance, at least 0) | `is_row_stochastic` |
| `DISTRIBUTION_AFTER` | `n` (integer 1 through 4294967295); `p` (range of `n*n` finite entries); `start` (range of `n` finite entries); `steps` (integer 0 through 4294967295) | `distribution_after` |
| `STATIONARY_DISTRIBUTION` | `n` (integer 1 through 4294967295); `p` (range of `n*n` finite entries, row by row) | `stationary_distribution` |
| `ADD` | `rows` and `cols` (integers 1 through 4294967295); `a` and `b` (ranges of `rows*cols` finite entries, row by row) | `add` |
| `MULTIPLY` | `m`, `k` and `p` (integers 1 through 4294967295); `a` (range of `m*k` finite entries); `b` (range of `k*p` finite entries) | `multiply` |
| `POWER` | `n` (integer 1 through 4294967295); `a` (range of `n*n` finite entries, row by row); `e` (dimensionless exponent, integer 0 through 4294967295) | `power` |
| `NPER` | `rate` (fraction per period, greater than -1); `pmt`, `pv` and `fv` (money, finite, received positive, paid negative); `when` (0 or 1) | `nper` |
| `RATE` | `nper` (periods, finite, greater than 0); `pmt`, `pv` and `fv` (money, finite, received positive, paid negative); `when` (0 or 1) | `rate` |
| `FV` | `rate` (fraction per period, greater than -1); `nper` (periods, finite, at least 0); `pmt` and `pv` (money, finite, received positive, paid negative); `when` (0 or 1) | `fv` |
| `PV` | `rate` (fraction per period, greater than -1); `nper` (periods, finite, at least 0); `pmt` and `fv` (money, finite, received positive, paid negative); `when` (0 or 1) | `pv` |
| `PMT` | `rate` (fraction per period, greater than -1); `nper` (periods, finite, greater than 0); `pv` and `fv` (money, finite, received positive, paid negative); `when` (0 or 1) | `pmt` |
| `IPMT` | `rate` (fraction per period, greater than -1); `per` (integer 1 through `min(nper, 4294967295)`); `nper` (periods, finite, greater than 0); `pv` and `fv` (money, finite, received positive, paid negative); `when` (0 or 1) | `ipmt` |
| `PPMT` | `rate` (fraction per period, greater than -1); `per` (integer 1 through `min(nper, 4294967295)`); `nper` (periods, finite, greater than 0); `pv` and `fv` (money, finite, received positive, paid negative); `when` (0 or 1) | `ppmt` |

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

## How it works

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

## Build and sideload

Sideload steps are owner steps. The gate does not run them.

The gate does run the same build when `node` and `tsc` are present:

```sh
node excel/tools/addin.mjs build target/excel/dist
```

That checks `functions.json` and the manifest, compiles `excel/src` into the output directory, and copies
the page, the metadata, the manifest and the JavaScript wrapper. When the wasm module has already been
built, the build also copies `ricemath_finite_math_wasm.wasm` next to `register.js`.

To sideload, an owner then:

1. Builds with the command above.
2. Serves `target/excel/dist` over HTTPS on `localhost:3000`, so the page is `https://localhost:3000/excel/src/functions.html`.
3. In Excel, chooses Insert > Add-ins > Upload My Add-in and selects the manifest from that output.

The URLs in `excel/manifest.xml` are placeholders (`https://localhost:3000/...`). They are not a deployed host.

The online `office-addin-manifest validate` command is an owner check. The gate does not run it. The gate
runs the local check `node excel/tools/addin.mjs check-manifest`.

## Lint and tests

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

## Example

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
  compound_amount,
  determinant,
  fv,
  pmt,
  solve,
  straight_line,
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
=FINITEMATH.FV(-1,2,3,4,0)	#NUM!: invalid_input (status 1): rate: must be finite and greater than -1
=FINITEMATH.SOLVE(2,{1,1;1,1},{1;2})	#VALUE!: singular (status 3)
```
