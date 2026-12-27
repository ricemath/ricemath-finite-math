# Excel XLL

## In plain words

An XLL is a native add-in file for Excel on Windows. After you load it, you type formulas such as
`=FINITEMATH.PMT(0.005, 12, 1000, 0, 0)` in a cell. The formulas give the same results as the Office add-in.

- Choose the XLL if you use 64-bit desktop Excel for Windows and you want speed on large sheets.
- Choose the Office add-in if you use Excel for the web or for Mac, or if you do not want a native file.
- Load only one of them in one Excel session.

The main page for Excel has every function, with its inputs, result, errors and example:
[docs/excel.md](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md).
This page keeps the install steps and the technical text of the XLL. To install it, read
"Install and unblock" below. You build the XLL from a checkout. It is in no store and in no package registry.

## Install

This add-in is for 64-bit Excel for Windows only. It is not signed and not published. Results use the f64 C library's binary floating-point values without currency rounding.

### Build

Build the XLL from a checkout. You need mingw-w64 (`x86_64-w64-mingw32-gcc`) and Rust's `x86_64-pc-windows-gnu` target. The output is `target/xll/ricemath_finitemath.xll`.

### Install and unblock

The XLL is not signed and is **never code-signed**. No signing step or certificate placeholder exists in the build. Windows SmartScreen or Excel may warn about an unsigned add-in.

1. Obtain the XLL from a trusted source. Copy it to a trusted folder you control;
   keep that path stable.
2. Right-click the downloaded XLL, select **Properties**, tick **Unblock**,
   then **Apply** and **OK**. Unblock appears only for files marked downloaded.
3. Open **File > Options > Add-ins**, choose **Excel Add-ins**, then **Go > Browse**.
4. Select the XLL and tick its entry. Load only one FINITEMATH route.

Do these steps by hand on your computer. If policy blocks unsigned add-ins, ask the policy administrator. Unblock does not override organizational policy.

## Which route

Use Office.js where available: Excel for the web, Mac and Windows. The XLL runs in Windows desktop Excel without a web server and is faster on large sheets. Both use `FINITEMATH.<ID>` names. Load only one route per Excel session.

## Functions

Supply every argument in worksheet order. Rates are decimal fractions (`0.05` means 5 percent). Use one currency unit per call. Time-value cash flows use opposite signs for receipts and payments; interest, annuity and amortization amounts
use the textbook convention. `when`: **0 = end**, **1 = beginning** of period. Other values are invalid. Counts, dimensions, indices and exponents must be integers. Time-value `nper` may be fractional; loan `nper` is positive and integral.
Loan `k` counts completed payments, 0 through `nper`; `per` and depreciation `period` start at 1.

Numeric ranges use row order and must match explicit dimensions. Vectors may be rows or columns. The XLL allocates C output and work storage internally. Arrays spill in Excel versions with dynamic arrays. `SCHEDULE` columns are period
number, payment, interest, principal paid and balance; the last four are money. Below, r = rate/period, g = growth/period, N = periods, M = money, V = money range, W = timing enum. A and B have entry units; P, Q, R and start are
dimensionless probabilities. Counts and dimensions are dimensionless. C names identify the f64 function behind each UDF.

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
| `FINITEMATH.BOND_PRICE` | face (M), coupon_rate (r), frequency (count), periods (count), redemption (M), next_coupon_fraction (fraction), yield_rate (r) | `rm_finite_bond_price` |
| `FINITEMATH.BOND_YIELD` | dirty_price (M), face (M), coupon_rate (r), frequency (count), periods (count), redemption (M), next_coupon_fraction (fraction) | `rm_finite_bond_yield` |
| `FINITEMATH.BOND_DURATION` | face (M), coupon_rate (r), frequency (count), periods (count), redemption (M), next_coupon_fraction (fraction), yield_rate (r) | `rm_finite_bond_duration` |
| `FINITEMATH.ZERO_COUPON_PRICE` | face (M), yield_rate (r), frequency (count), years (years) | `rm_finite_zero_coupon_price` |
| `FINITEMATH.ZERO_COUPON_YIELD` | price (M), face (M), frequency (count), years (years) | `rm_finite_zero_coupon_yield` |
| `FINITEMATH.DAY_COUNT_FACTOR` | start year, month, day; end year, month, day; convention (0 to 6); next year, month, day; frequency (count) | `rm_finite_day_count_factor` |
| `FINITEMATH.DAYS_BETWEEN` | start year, month, day; end year, month, day | `rm_finite_days_between` |
| `FINITEMATH.IS_LEAP_YEAR` | year | `rm_finite_is_leap_year` |
| `FINITEMATH.LP_SOLVE` | sense (0 maximize, 1 minimize), n (count), m (count), c (n cells), a (n*m cells, row by row), relations (m cells: -1, 0, 1), b (m cells) | `rm_finite_lp_solve` |
| `FINITEMATH.LP_SOLVE_EXACT` | sense, n, m, c_num, c_den, a_num, a_den, relations, b_num, b_den (whole numbers) | `rm_finite_lp_solve_exact` |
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

`IS_ROW_STOCHASTIC` returns numeric **1 = true**, **0 = false**. Solve returns units of b/A; inverse returns reciprocal units; determinant returns entry units raised to n. See [C library](c-api.md) for core input and result rules.

## Uncertain inputs

Existing formulas do not change. A second set of functions, with `_U` at the end of the name, takes measured numbers. The same name cannot work for both, because a cell holds one number.

Arguments: the inputs of the plain function in the same order, then one standard deviation for each measured input in the same order. Integer inputs such as `when`, `per`, `periods_per_year`, `life`, `period` and `k` are exact and have no standard deviation. An empty standard deviation cell counts as 0. The result is one row of three cells: value, std_dev, note. The value has the same bits as the plain function. The note is empty, or it holds `near_limit: <input>` when the nominal value plus or minus 2 standard deviations of that input leaves its range.

| Plain call | Uncertain call |
|---|---|
| `=FINITEMATH.PMT(0.01, 12, 1000, 0, 0)` | `=FINITEMATH.PMT_U(0.01, 12, 1000, 0, 0, 0.001, 0, 0, 0)` |

A refused call (a negative, infinite or not-a-number standard deviation, or a nominal value outside its range) returns `#NUM!`, as the plain function does. An XLL function returns an error value without text, so the reason is not shown in the cell; the Office add-in shows it in the hover text. The `_U` functions are `FINITEMATH.<ID>_U` for each of: FV, PV, PMT, NPER, RATE, IPMT, PPMT, SIMPLE_INTEREST, COMPOUND_AMOUNT, CONTINUOUS_AMOUNT, EFFECTIVE_RATE, NOMINAL_RATE, TIME_TO_MULTIPLE, ANNUITY_PV, ANNUITY_FV, GROWING_ANNUITY_PV, PERPETUITY, GROWING_PERPETUITY, SINKING_FUND_PAYMENT, BALANCE_AFTER, TOTAL_INTEREST, TOTAL_PAID, STRAIGHT_LINE, DECLINING_BALANCE, DOUBLE_DECLINING_BALANCE and SUM_OF_YEARS_DIGITS. The Office add-in page, [docs/excel.md](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md), has the full rules.

## Errors

`#NUM!`: invalid numeric input or no finite value (C `InvalidInput`, `NoValue`), including bad timing, fractional loan counts, non-finite inputs and overflow. `#VALUE!`: length mismatch, singular systems, no solution, non-numeric range
cells, failed range coercion and other failures. UDFs return Excel error values, not text. Excel converts scalar worksheet arguments.

## Functions that are not in the XLL

- `LP_SOLVE` gives one column: status (0 optimal, 1 infeasible, 2 unbounded), objective, x (n cells), slack (m), dual (m), reduced cost (n). When the status is not 0, it gives the status only. `LP_SOLVE_EXACT` gives the same parts as rows of two columns, numerator and denominator (the first row is the status and 0). Its numerators and denominators must be whole numbers with an absolute value of at most 2^53; n and m are 1 to 64. Invalid input gives `#NUM!`, a range of the wrong size gives `#VALUE!`.
- `lp_solve_steps` takes a callback. A worksheet function cannot give a callback, so it is not in the XLL.
- `BOND_PRICE` gives one row of 3 values (dirty price, accrued interest, clean price). `BOND_DURATION` gives one row of 4 values (Macaulay duration, modified duration, convexity, price change for 1 basis point). `DAY_COUNT_FACTOR` gives the factor only; the exact fraction is in the C function.

## The declarations

`excel-xll/src/xll_abi.h` holds this project's own text for the public Excel C API reference interface, licensed `MIT OR Apache-2.0`. No Microsoft SDK file is in the tree or fetched. The declarations cover only this XLL's interface.
Compile-time size checks pin Windows x64 layout: eight-byte pointers, 32-byte `XLOPER12`, a 24-byte value union and `xltype` at byte offset 24. The harness supplies the host callback and checks registrations and exported functions. Wine
does not replace a check in your own Excel install.

## Cash flows on dates

The dated cash flow functions (`xnpv`, `xnpv_with`, `xirr`, `xirr_all`, `npv_dated`, `irr_dated`, `xnpv_u`, `xirr_u`) are not in the add-in. Excel has `XNPV` and `XIRR` itself, and the add-in does not copy them. `xnpv_dates` is only in Rust.

## Example

Interest, annuity and depreciation results, followed by an invalid annuity rate. Numbers use 12 significant digits (`%.12g`), omitting trailing zeroes. In Excel, start formulas with `=` and use your locale's argument separator.

<!-- expected output of the XLL harness example -->
```text
FINITEMATH.SIMPLE_INTEREST(1000,0.05,2) = 100
FINITEMATH.ANNUITY_PV(0.01,12,100,0) = 1125.50774735
FINITEMATH.STRAIGHT_LINE(1200,200,5) = 200
FINITEMATH.ANNUITY_PV(-1,12,100,0) = #NUM!
```

The whole-task functions `loan_summary`, `loan_compare`, `extra_payment_effect`, `savings_goal` are not in this package. It gives a record of several results; the single functions that it joins are in this language.

## Technical notes

### How it is built

Run `nice -n 10 bash tools/gate.sh` from the repository root. XLL steps require mingw-w64 (`x86_64-w64-mingw32-gcc`), Rust's `x86_64-pc-windows-gnu` target and Wine. Missing tools are explicitly skipped; a skip does not prove compatibility.
The gate uses `cargo build --offline --locked -j 2 --release` with that target for the C library, then links `excel-xll/src/xll.c` and the static C library with Rust's native link libraries. Outputs: `target/xll/ricemath_finitemath.xll` and
`target/xll/harness.exe`. Success ends with `GATE GREEN`.

### Lint and tests

GCC uses C11, C/XLL include directories and these flags:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion
-Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference
-Wdouble-promotion -Wvla -fanalyzer
```

The gate runs `clang-tidy` with `excel-xll/.clang-tidy`, Windows GNU target and MinGW system headers; `cppcheck --platform=win64` checks warning, style, performance and portability with inline suppressions and an error exit code. Both check
XLL and harness. The harness includes `docs.c`; no gate edit is needed. Exceptions: `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

After the existing Rust example generates reference results, the gate runs:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_finitemath.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The prefix is `target/xll/wine`; overrides disable `mscoree` and `mshtml`. The harness checks all 42 registrations, f64 fixtures, errors and arrays. `excel-xll/tests/docs.c` requires one table row per registered id, required installation
guidance and one example marker. It compares all four example lines through exported UDFs and prints the first differing line. Missing docs or changed examples fail. Replace the last two arguments with `--docs-only` for registration and
document checks alone.
