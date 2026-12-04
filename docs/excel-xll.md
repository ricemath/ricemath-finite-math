# Excel XLL

## Status

This native add-in supports **64-bit Excel for Windows only**. It is not signed
and is not published. It uses the f64 C library; results are binary floating-point
values, without rounding to a currency unit.

## Which route

Use the Office.js add-in where available on Excel for the web, Mac and Windows.
The XLL runs in Windows desktop Excel without a web server and is the faster route
for large sheets. Both routes use the same names, `FINITEMATH.<ID>`: load only one
of them in an Excel session.

## Functions

Arguments below are in worksheet order. Supply every argument, including `when`.
Rates are decimal fractions: `0.05` means 5 percent. Money inputs in one call use
one currency unit. Time-value cash flows use opposite signs for money received
and paid; interest, annuity and amortization amounts use the textbook convention.

`when` is an integer enum: **0 = end of period**, **1 = beginning of period**.
Other values are invalid. Period counts, indices, dimensions, exponents and step
counts must be integers where described as counts. Time-value `nper` may be
fractional; loan `nper` is a positive integer. Loan `k` counts completed payments
from 0 through `nper`; `per` and depreciation `period` start at 1.

Ranges contain numeric cells in row order. Matrix dimensions are explicit;
the number of cells must match them. Vectors may be rows or columns. The XLL
allocates C output and work storage internally: do not pass those C arguments
in a worksheet formula. Arrays return worksheet arrays (spill results in Excel
versions with dynamic arrays). `SCHEDULE` returns five columns: period number,
payment, interest, principal paid, balance; all but the first are money.

In the table, `r` is a rate per period, `g` is growth per period, `N` is periods,
`M` is money, `V` is a money range, and `W` is the `when` enum above. Matrix
inputs `A`, `B` have entry units; transition inputs `P`, `Q`, `R` and `start`
are dimensionless probabilities. Counts and dimensions are dimensionless.
The C function column names the f64 function behind each exported UDF.

| Excel name | Arguments with units | C function |
|---|---|---|
| `FINITEMATH.FV` | rate (r), nper (N), pmt (M/period), pv (M), when (W) | `rm_finite_fv` |
| `FINITEMATH.PV` | rate (r), nper (N), pmt (M/period), fv (M), when (W) | `rm_finite_pv` |
| `FINITEMATH.PMT` | rate (r), nper (N), pv (M), fv (M), when (W) | `rm_finite_pmt` |
| `FINITEMATH.NPER` | rate (r), pmt (M/period), pv (M), fv (M), when (W) | `rm_finite_nper` |
| `FINITEMATH.RATE` | nper (N), pmt (M/period), pv (M), fv (M), when (W) | `rm_finite_rate` |
| `FINITEMATH.IPMT` | rate (r), per (index), nper (N), pv (M), fv (M), when (W) | `rm_finite_ipmt` |
| `FINITEMATH.PPMT` | rate (r), per (index), nper (N), pv (M), fv (M), when (W) | `rm_finite_ppmt` |
| `FINITEMATH.NPV` | rate (r), values (V, first at time 0) | `rm_finite_npv` |
| `FINITEMATH.IRR` | values (V, one per period) | `rm_finite_irr` |
| `FINITEMATH.MIRR` | values (V), finance_rate (r), reinvest_rate (r) | `rm_finite_mirr` |
| `FINITEMATH.SIMPLE_INTEREST` | principal (M), rate (r), time (periods) | `rm_finite_simple_interest` |
| `FINITEMATH.COMPOUND_AMOUNT` | principal (M), annual_rate (fraction/year), periods_per_year (count/year), years | `rm_finite_compound_amount` |
| `FINITEMATH.CONTINUOUS_AMOUNT` | principal (M), annual_rate (fraction/year), years | `rm_finite_continuous_amount` |
| `FINITEMATH.EFFECTIVE_RATE` | nominal_rate (fraction/year), periods_per_year (count/year) | `rm_finite_effective_rate` |
| `FINITEMATH.NOMINAL_RATE` | effective_rate (fraction/year), periods_per_year (count/year) | `rm_finite_nominal_rate` |
| `FINITEMATH.TIME_TO_MULTIPLE` | rate (r), multiple (ratio) | `rm_finite_time_to_multiple` |
| `FINITEMATH.ANNUITY_PV` | rate (r), nper (N), payment (M/period), when (W) | `rm_finite_annuity_pv` |
| `FINITEMATH.ANNUITY_FV` | rate (r), nper (N), payment (M/period), when (W) | `rm_finite_annuity_fv` |
| `FINITEMATH.GROWING_ANNUITY_PV` | rate (r), growth (g), nper (N), payment (first M/period) | `rm_finite_growing_annuity_pv` |
| `FINITEMATH.PERPETUITY` | rate (r), payment (M/period), when (W) | `rm_finite_perpetuity` |
| `FINITEMATH.GROWING_PERPETUITY` | rate (r), growth (g), payment (first M/period) | `rm_finite_growing_perpetuity` |
| `FINITEMATH.SINKING_FUND_PAYMENT` | rate (r), nper (N), future_value (M), when (W) | `rm_finite_sinking_fund_payment` |
| `FINITEMATH.SCHEDULE` | rate (r), nper (count), principal (M) | `rm_finite_schedule` |
| `FINITEMATH.BALANCE_AFTER` | rate (r), nper (count), principal (M), k (count) | `rm_finite_balance_after` |
| `FINITEMATH.TOTAL_INTEREST` | rate (r), nper (count), principal (M) | `rm_finite_total_interest` |
| `FINITEMATH.TOTAL_PAID` | rate (r), nper (count), principal (M) | `rm_finite_total_paid` |
| `FINITEMATH.STRAIGHT_LINE` | cost (M), salvage (M), life (period count) | `rm_finite_straight_line` |
| `FINITEMATH.DECLINING_BALANCE` | cost (M), salvage (M), life (period count), period (index) | `rm_finite_declining_balance` |
| `FINITEMATH.DOUBLE_DECLINING_BALANCE` | cost (M), salvage (M), life (period count), period (index) | `rm_finite_double_declining_balance` |
| `FINITEMATH.SUM_OF_YEARS_DIGITS` | cost (M), salvage (M), life (period count), period (index) | `rm_finite_sum_of_years_digits` |
| `FINITEMATH.ADD` | rows (count), cols (count), A (rows x cols), B (rows x cols) | `rm_finite_add` |
| `FINITEMATH.MULTIPLY` | m (count), k (count), p (count), A (m x k), B (k x p) | `rm_finite_multiply` |
| `FINITEMATH.POWER` | n (count), A (n x n), e (nonnegative exponent count) | `rm_finite_power` |
| `FINITEMATH.DETERMINANT` | n (count), A (n x n) | `rm_finite_determinant` |
| `FINITEMATH.SOLVE` | n (count), A (n x n), b (n, right-hand-side units) | `rm_finite_solve` |
| `FINITEMATH.INVERSE` | n (count), A (n x n) | `rm_finite_inverse` |
| `FINITEMATH.IS_ROW_STOCHASTIC` | n (count), P (n x n), tol (probability tolerance) | `rm_finite_is_row_stochastic` |
| `FINITEMATH.DISTRIBUTION_AFTER` | n (count), P (n x n), start (n), steps (count) | `rm_finite_distribution_after` |
| `FINITEMATH.STATIONARY_DISTRIBUTION` | n (count), P (n x n) | `rm_finite_stationary_distribution` |
| `FINITEMATH.FUNDAMENTAL_MATRIX` | t (transient count), Q (t x t) | `rm_finite_fundamental_matrix` |
| `FINITEMATH.EXPECTED_STEPS` | t (transient count), Q (t x t) | `rm_finite_expected_steps` |
| `FINITEMATH.ABSORPTION_PROBABILITIES` | t (transient count), a (absorbing count), Q (t x t), R (t x a) | `rm_finite_absorption_probabilities` |

`IS_ROW_STOCHASTIC` returns numeric **1 = true**, **0 = false**, not an error
for a false result. Other matrix results retain the corresponding C function's
units: solve returns units of b divided by A; inverse returns reciprocal units;
determinant returns entry units raised to n. See [C library](c-api.md) for the
core input and result rules.

## Errors

`#NUM!` means invalid numeric input or no finite value (C `InvalidInput` or
`NoValue`). Examples include an invalid timing enum, a fractional loan count,
a non-finite input or overflow. `#VALUE!` covers length mismatch, singular
systems, no solution and other failures. Non-numeric range cells and failed
range coercion also give `#VALUE!`. The UDF returns an Excel error value,
not error text. Excel itself handles conversion of scalar worksheet arguments.

## Build

From the repository root, run the declared gate:

```sh
bash tools/gate.sh
```

The XLL steps require mingw-w64 (`x86_64-w64-mingw32-gcc`), the installed Rust
`x86_64-pc-windows-gnu` target and Wine for the harness. The gate skips unavailable
tools explicitly; a skipped harness does not prove Excel compatibility.
The build uses `cargo build --offline --locked -j 2 --release` for the C library
with that target, then links `excel-xll/src/xll.c` as a shared library with the
static C library and its Rust native link libraries. Output:
`target/xll/ricemath_finitemath.xll`. The gate also builds
`target/xll/harness.exe`. Builds use `nice -n 10` and two Cargo jobs.
Success ends with `GATE GREEN`.

## Install and unblock (owner steps)

The XLL is **never code-signed** (owner decision D55). There is no signing step
or certificate placeholder in the build. Windows SmartScreen or Excel may warn
about an unsigned add-in.

1. Obtain the built XLL from a source you trust. Copy it to a trusted folder
   that you control and will keep at the same path.
2. Before adding a downloaded file, right-click `ricemath_finitemath.xll`, select
   **Properties**, tick **Unblock**, and select **Apply**, then **OK**. Unblock
   appears only when Windows has marked the file as downloaded.
3. In 64-bit Excel for Windows, open **File > Options > Add-ins**. Choose
   **Excel Add-ins** in the Manage list, select **Go**, then **Browse**.
4. Select the copied XLL, confirm, and tick its add-in entry. Load only this
   route or the Office.js route, because their function names overlap.

These are owner actions. If organizational policy blocks unsigned add-ins,
ask the policy administrator; Unblock does not override that policy.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own interface declarations for
the public Excel C API reference interface. No Microsoft SDK file is in the
tree or fetched by the build. The declarations are project text under the
repository's `MIT OR Apache-2.0` licence; they are not a redistributed SDK header.
They declare only the interface used by this XLL, not a complete SDK.

Compile-time size checks pin the Windows x64 layout: eight-byte pointers,
32-byte `XLOPER12`, and `xltype` at byte offset 24. The value union occupies
24 bytes. The harness supplies the host callback, checks registrations and calls
the exported functions. A Wine pass does not replace the owner's Excel install
check.

## Lint and tests

The gate cross-compiles C11 with GCC using these flags (plus the C and XLL
include directories):

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion
-Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference
-Wdouble-promotion -Wvla -fanalyzer
```

It runs `clang-tidy` with `excel-xll/.clang-tidy`, the Windows GNU target and
MinGW system headers. It runs `cppcheck --platform=win64` with warning, style,
performance and portability checks, inline suppressions and an error exit code.
Both check the XLL and harness; `docs.c` is included in the harness translation
unit, like `replay.c`, so no gate change or separate link command is needed.
An exception must use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

The gate generates reference results through the existing Rust example, then
runs the harness from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_finitemath.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The prefix is `target/xll/wine`; the DLL overrides disable `mscoree` and `mshtml`.
The harness checks all 42 registrations, exported UDF results against the f64
fixture replay, error cases and array handling. `excel-xll/tests/docs.c` checks every
registered Excel id has exactly one function-table row and compares the four
example lines below with exported UDF results. It fails on a missing document,
missing or duplicate marker, missing table entry, or changed example output,
and prints the first differing example line. To run only the document and
registration checks, replace the last two harness arguments with `--docs-only`.

## Example

The harness calls functions from the interest, annuity and depreciation modules,
then an annuity with an invalid rate. Numeric results use 12 significant digits
(`%.12g`); trailing zeroes are omitted. Enter the expressions with a leading `=`
in Excel (use your locale's argument separator).

<!-- expected output of the XLL harness example -->
```text
FINITEMATH.SIMPLE_INTEREST(1000,0.05,2) = 100
FINITEMATH.ANNUITY_PV(0.01,12,100,0) = 1125.50774735
FINITEMATH.STRAIGHT_LINE(1200,200,5) = 200
FINITEMATH.ANNUITY_PV(-1,12,100,0) = #NUM!
```
