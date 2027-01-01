# ricemath.finitemath, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with the questions that people ask about loans, savings, interest and the value of equipment. It also helps with chances that change over time, such as the share of customers that move between shops. You use it when you write a program and you want correct answers without writing the formulas yourself. Students, teachers, and people who write business or finance software use it. For example, you give the library a loan of 10 000, a yearly rate of 6 % and 60 monthly payments. It tells you the amount of each payment and how much interest you pay in total. The library gives the same answer on every computer.

This page is for MATLAB and Octave. Every function is in the package `ricemath.finitemath`. Each call goes to the C library through one MEX file (a compiled function that MATLAB and Octave can call).

## Install

Build the binding from this repository. Octave 8 or newer works on Linux and on other Unix systems. MATLAB needs your own licence. Use the commands below from the repository root.

There is no import line. After the paths are set, you call a function with its full name, for example `ricemath.finitemath.pmt(...)`. The Octave package `ricemath-finitemath` loads the same names with `pkg('load', 'ricemath-finitemath')`.

### Octave

Run these commands from the repository root. You need Cargo, Octave 8 or newer, Python 3 (for the function list), and
`mkoctfile` installed:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-finite-math-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_finitemath_mex.mex
```

In Octave, from the same root:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'), fullfile(root, 'matlab', 'pkg'));
eval(fileread('matlab/examples/example.m'));
archive = build_pkg(fullfile(tempdir(), 'ricemath-package'), ...
                    fullfile(root, 'target', 'matlab', 'ricemath_finitemath_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-finitemath');
```

`build_pkg(out_dir, mex_file)` returns the absolute archive path. Its output directory must resolve outside this checkout,
including through symbolic links. Temporary staging is removed on exit. The archive includes support sources, the generated
namespace, prebuilt MEX, DESCRIPTION, INDEX from `gen_mex.py --list`, and both licences. Installation needs no compilation;
rebuild for a different platform or Octave MEX ABI. Remove it with `pkg unload ricemath-finitemath` then `pkg uninstall
-local ricemath-finitemath`.

### MATLAB

First build the C static library with the Cargo command above. In MATLAB, from the repository root, on a Unix host:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_finite_math_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_finitemath_mex');
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
```

Create `target/matlab` first. Adapt the static-library name and system linker flags for the target platform. Run MATLAB `checkcode` separately if you want a style check. The Octave `pkg`
builder is for Octave; MATLAB uses the source paths above.

### What differs between MATLAB and Octave

- Octave installs from a package archive (`pkg install`). MATLAB uses `addpath` and the `mex` command.
- The MEX file must be built again for each platform and each Octave version.
- The error identifiers, the error struct and the results are the same in both. Octave is checked on every build. MATLAB is checked by hand, because it needs a licence.

## Quick start

Call a function and print the result. Set the paths first, as shown above.

```matlab
% EXAMPLE Typical calls through the MATLAB/Octave C binding.
% Copyright (c) 2026 Kevin J. Rice
fprintf('Loan payment: %.12g\n', ricemath.finitemath.pmt(0.005, 12, 1000, 0, 0));
fprintf('Compound amount: %.12g\n', ricemath.finitemath.compound_amount(1000, 0.06, 12, 2));
fprintf('Annuity present value: %.12g\n', ricemath.finitemath.annuity_pv(0.05, 10, 100, 0));
fprintf('Straight-line depreciation: %.12g\n', ricemath.finitemath.straight_line(1000, 100, 3));
fprintf('Determinant: %.12g\n', ricemath.finitemath.determinant(2, [4, 1, 2, 3]));
[result, err] = ricemath.finitemath.fv(-1, 2, 3, 4, 0);
fprintf('Invalid rate: %s (status %.12g, field %s, empty result %.12g)\n', ...
        err.kind_name, err.status, err.field, isempty(result));
```

<!-- expected output of matlab/examples/example.m -->
```text
Loan payment: -86.0664297071
Compound amount: 1127.15977621
Annuity present value: 772.173492918
Straight-line depreciation: 300
Determinant: 10
Invalid rate: invalid_input (status 257, field rate, empty result 1)
```

Catch an error with `try` and `catch`:

```matlab
try
    ricemath.finitemath.fv(-1, 2, 3, 4, 0);
catch err
    disp(err.identifier)
end
```

Printed result:

```text
ricemath:finitemath:invalid_input
```

## Functions

All arguments are required. `when` is numeric `0` (end) or `1` (beginning); rates are fractions per period. TVM receipts are
positive and payments negative; annuities use positive amounts. See [the C API](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) for input domains. Each computing C
export has an `_f32` twin: any `single` input selects it and a `single` result; otherwise inputs and results are `double`.
`version()` returns text and has no f32 twin.

Dimensions and counts must be finite integers in range. Scalars support singleton expansion of full real numeric arrays;
sparse, complex and nonnumeric inputs are rejected. Vector functions require full real row or column vectors and scalar
dimensions. Matrices use **row order**: pass `reshape(A.', [], 1)` and reshape flat column output with `reshape(result, cols,
rows).'`.

Each section below gives one function. The names are in the list that follows.

| Function | MATLAB and Octave call | Result |
|---|---|---|
| [`absorption_probabilities`](#absorption_probabilities) | `ricemath.finitemath.absorption_probabilities(t, a, q, r)` | t*a probabilities |
| [`add`](#add) | `ricemath.finitemath.add(rows, cols, a, b)` | rows*cols values |
| [`annuity_fv`](#annuity_fv) | `ricemath.finitemath.annuity_fv(rate, nper, payment, when)` | numeric scalar / expanded array |
| [`annuity_pv`](#annuity_pv) | `ricemath.finitemath.annuity_pv(rate, nper, payment, when)` | numeric scalar / expanded array |
| [`balance_after`](#balance_after) | `ricemath.finitemath.balance_after(rate, nper, principal, k)` | numeric scalar / expanded array |
| [`compound_amount`](#compound_amount) | `ricemath.finitemath.compound_amount(principal, annual_rate, periods_per_year, years)` | numeric scalar / expanded array |
| [`continuous_amount`](#continuous_amount) | `ricemath.finitemath.continuous_amount(principal, annual_rate, years)` | numeric scalar / expanded array |
| [`declining_balance`](#declining_balance) | `ricemath.finitemath.declining_balance(cost, salvage, life, period)` | numeric scalar / expanded array |
| [`determinant`](#determinant) | `ricemath.finitemath.determinant(n, a)` | numeric scalar |
| [`distribution_after`](#distribution_after) | `ricemath.finitemath.distribution_after(n, p, start, steps)` | n probabilities |
| [`double_declining_balance`](#double_declining_balance) | `ricemath.finitemath.double_declining_balance(cost, salvage, life, period)` | numeric scalar / expanded array |
| [`effective_rate`](#effective_rate) | `ricemath.finitemath.effective_rate(nominal_rate, periods_per_year)` | numeric scalar / expanded array |
| [`expected_steps`](#expected_steps) | `ricemath.finitemath.expected_steps(t, q)` | t values |
| [`fundamental_matrix`](#fundamental_matrix) | `ricemath.finitemath.fundamental_matrix(t, q)` | t*t values |
| [`fv`](#fv) | `ricemath.finitemath.fv(rate, nper, pmt, pv, when)` | numeric scalar / expanded array |
| [`growing_annuity_pv`](#growing_annuity_pv) | `ricemath.finitemath.growing_annuity_pv(rate, growth, nper, payment)` | numeric scalar / expanded array |
| [`growing_perpetuity`](#growing_perpetuity) | `ricemath.finitemath.growing_perpetuity(rate, growth, payment)` | numeric scalar / expanded array |
| [`inverse`](#inverse) | `ricemath.finitemath.inverse(n, a)` | n*n values |
| [`ipmt`](#ipmt) | `ricemath.finitemath.ipmt(rate, per, nper, pv, fv, when)` | numeric scalar / expanded array |
| [`irr`](#irr) | `ricemath.finitemath.irr(values)` | numeric scalar |
| [`is_row_stochastic`](#is_row_stochastic) | `ricemath.finitemath.is_row_stochastic(n, p, tol)` | numeric scalar 0 or 1 |
| [`mirr`](#mirr) | `ricemath.finitemath.mirr(values, finance_rate, reinvest_rate)` | numeric scalar |
| [`multiply`](#multiply) | `ricemath.finitemath.multiply(m, k, p, a, b)` | m*p values |
| [`nominal_rate`](#nominal_rate) | `ricemath.finitemath.nominal_rate(effective_rate, periods_per_year)` | numeric scalar / expanded array |
| [`nper`](#nper) | `ricemath.finitemath.nper(rate, pmt, pv, fv, when)` | numeric scalar / expanded array |
| [`npv`](#npv) | `ricemath.finitemath.npv(rate, values)` | numeric scalar |
| [`perpetuity`](#perpetuity) | `ricemath.finitemath.perpetuity(rate, payment, when)` | numeric scalar / expanded array |
| [`pmt`](#pmt) | `ricemath.finitemath.pmt(rate, nper, pv, fv, when)` | numeric scalar / expanded array |
| [`power`](#power) | `ricemath.finitemath.power(n, a, e)` | n*n values |
| [`ppmt`](#ppmt) | `ricemath.finitemath.ppmt(rate, per, nper, pv, fv, when)` | numeric scalar / expanded array |
| [`pv`](#pv) | `ricemath.finitemath.pv(rate, nper, pmt, fv, when)` | numeric scalar / expanded array |
| [`rate`](#rate) | `ricemath.finitemath.rate(nper, pmt, pv, fv, when)` | numeric scalar / expanded array |
| [`schedule`](#schedule) | `ricemath.finitemath.schedule(rate, nper, principal)` | 5*nper values: number, payment, interest, principal, balance per period |
| [`simple_interest`](#simple_interest) | `ricemath.finitemath.simple_interest(principal, rate, time)` | numeric scalar / expanded array |
| [`sinking_fund_payment`](#sinking_fund_payment) | `ricemath.finitemath.sinking_fund_payment(rate, nper, future_value, when)` | numeric scalar / expanded array |
| [`solve`](#solve) | `ricemath.finitemath.solve(n, a, b)` | n values |
| [`stationary_distribution`](#stationary_distribution) | `ricemath.finitemath.stationary_distribution(n, p)` | n probabilities |
| [`straight_line`](#straight_line) | `ricemath.finitemath.straight_line(cost, salvage, life)` | numeric scalar / expanded array |
| [`sum_of_years_digits`](#sum_of_years_digits) | `ricemath.finitemath.sum_of_years_digits(cost, salvage, life, period)` | numeric scalar / expanded array |
| [`time_to_multiple`](#time_to_multiple) | `ricemath.finitemath.time_to_multiple(rate, multiple)` | numeric scalar / expanded array |
| [`total_interest`](#total_interest) | `ricemath.finitemath.total_interest(rate, nper, principal)` | numeric scalar / expanded array |
| [`total_paid`](#total_paid) | `ricemath.finitemath.total_paid(rate, nper, principal)` | numeric scalar / expanded array |
| `version` | `ricemath.finitemath.version()` | version text |

The wrapper allocates output/work buffers and checks lengths. `npv` needs at least one cash flow; `irr` and `mirr` need two.
Square matrices have `n*n` entries; `solve` and `distribution_after` vectors have `n`. Absorbing chains take `t*t` entries in
`q`, `t*a` in `r`. Schedule records have five entries per period, starting at period 1 and ending with exactly zero balance.

### `schedule`

- **In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
- **Call:** `value = ricemath.finitemath.schedule(rate, nper, principal)` or `[value, err] = ricemath.finitemath.schedule(rate, nper, principal)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | finite; greater than -1 |
| `nper` | real scalar or array, double or single | periods | number of payments | integer 1 through 4294967295 |
| `principal` | real scalar or array, double or single | money | loan amount | finite; either sign |

- **Result:** Column vector of 5*nper values: number, payment, interest, principal, balance per period, in row order, class `double` or `single`.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.schedule(0.01, 3, 1000);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
1 340.022111481 10 330.022111481 669.977888519 2 340.022111481 6.69977888519 333.322332596 336.655555922 3 340.022111481 3.36655555922 336.655555922 0
```

- **Method:** Computes the level payment, then steps through the periods one by one.

### `balance_after`

- **In plain words:** Tells you how much you still owe on a loan after some payments.
- **Call:** `value = ricemath.finitemath.balance_after(rate, nper, principal, k)` or `[value, err] = ricemath.finitemath.balance_after(rate, nper, principal, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `nper` | real scalar or array, double or single | none | number of payments | integer 1 through 4294967295 |
| `principal` | real scalar or array, double or single | money | loan amount | finite; either sign |
| `k` | real scalar or array, double or single | periods | the number of payments made | integer 0 through `nper` |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.balance_after(0.01, 12, 1000, 6);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
514.92106458
```

- **Method:** Uses a closed form for the balance of a level-payment loan.

### `total_interest`

- **In plain words:** Tells you how much interest you pay over the whole life of a loan.
- **Call:** `value = ricemath.finitemath.total_interest(rate, nper, principal)` or `[value, err] = ricemath.finitemath.total_interest(rate, nper, principal)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `nper` | real scalar or array, double or single | none | number of payments | integer 1 through 4294967295 |
| `principal` | real scalar or array, double or single | money | loan amount | finite; either sign |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.total_interest(0.005, 12, 1000);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
32.797156485
```

- **Method:** Multiplies the level payment by `nper` and subtracts the principal.

### `total_paid`

- **In plain words:** Tells you the total of all payments of a loan.
- **Call:** `value = ricemath.finitemath.total_paid(rate, nper, principal)` or `[value, err] = ricemath.finitemath.total_paid(rate, nper, principal)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `nper` | real scalar or array, double or single | none | number of payments | integer 1 through 4294967295 |
| `principal` | real scalar or array, double or single | money | loan amount | finite; either sign |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.total_paid(0.005, 12, 1000);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
1032.79715648
```

- **Method:** Multiplies the level payment by `nper`.

### `annuity_pv`

- **In plain words:** Tells you what a series of equal payments is worth today.
- **Call:** `value = ricemath.finitemath.annuity_pv(rate, nper, payment, when)` or `[value, err] = ricemath.finitemath.annuity_pv(rate, nper, payment, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `nper` | real scalar or array, double or single | periods | number of payments | finite; at least 0 |
| `payment` | real scalar or array, double or single | money | amount of each payment | finite; either sign |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.annuity_pv(0.05, 10, 100, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
772.173492918
```

- **Method:** Sums the discounted payments with a closed form.

### `annuity_fv`

- **In plain words:** Tells you how much a series of equal payments grows to by the end.
- **Call:** `value = ricemath.finitemath.annuity_fv(rate, nper, payment, when)` or `[value, err] = ricemath.finitemath.annuity_fv(rate, nper, payment, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `nper` | real scalar or array, double or single | periods | number of payments | finite; at least 0 |
| `payment` | real scalar or array, double or single | money | amount of each payment | finite; either sign |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.annuity_fv(0.05, 10, 100, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
1257.78925355
```

- **Method:** Sums the grown payments with a closed form.

### `growing_annuity_pv`

- **In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.
- **Call:** `value = ricemath.finitemath.growing_annuity_pv(rate, growth, nper, payment)` or `[value, err] = ricemath.finitemath.growing_annuity_pv(rate, growth, nper, payment)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | each greater than -1 |
| `growth` | real scalar or array, double or single | fraction per period | decimal growth of the payment per period | each greater than -1 |
| `nper` | real scalar or array, double or single | periods | number of payments | finite; at least 0 |
| `payment` | real scalar or array, double or single | money | the first payment | finite; either sign |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.growing_annuity_pv(0.08, 0.03, 10, 100);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
755.013369115
```

- **Method:** Sums the discounted growing payments with a closed form.

### `perpetuity`

- **In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
- **Call:** `value = ricemath.finitemath.perpetuity(rate, payment, when)` or `[value, err] = ricemath.finitemath.perpetuity(rate, payment, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1; a finite value needs `rate` greater than 0 |
| `payment` | real scalar or array, double or single | money | amount of each payment | finite; either sign |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.perpetuity(0.05, 100, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
2000
```

- **Method:** Divides the payment by the rate.

### `growing_perpetuity`

- **In plain words:** Tells you what a never-ending payment that grows each period is worth today.
- **Call:** `value = ricemath.finitemath.growing_perpetuity(rate, growth, payment)` or `[value, err] = ricemath.finitemath.growing_perpetuity(rate, growth, payment)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1; and greater than `growth` for a finite value |
| `growth` | real scalar or array, double or single | fraction per period | decimal growth per period | greater than -1 |
| `payment` | real scalar or array, double or single | money | the first payment | finite |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.growing_perpetuity(0.08, 0.03, 100);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
2000
```

- **Method:** Divides the first payment by the rate minus the growth.

### `sinking_fund_payment`

- **In plain words:** Tells you how much to save in each period to reach a target amount.
- **Call:** `value = ricemath.finitemath.sinking_fund_payment(rate, nper, future_value, when)` or `[value, err] = ricemath.finitemath.sinking_fund_payment(rate, nper, future_value, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `nper` | real scalar or array, double or single | periods | number of payments | finite; greater than 0 |
| `future_value` | real scalar or array, double or single | money | the target amount | finite; either sign |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.sinking_fund_payment(0.04, 10, 10000, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
832.909443301
```

- **Method:** Divides the target by the growth factor of an annuity.

### `npv`

- **In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
- **Call:** `value = ricemath.finitemath.npv(rate, values)` or `[value, err] = ricemath.finitemath.npv(rate, values)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per step | greater than -1 |
| `values` | real vector (row order) | money | the amounts | row by row; first amount at time 0 |

- **Result:** Numeric scalar of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.npv(0.1, [-1000, 300, 400, 500]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
-21.0368144252
```

- **Method:** Divides each amount by the growth factor of its time step and adds them.

### `irr`

- **In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.
- **Call:** `value = ricemath.finitemath.irr(values)` or `[value, err] = ricemath.finitemath.irr(values)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | real vector (row order) | money | the amounts | row by row; both signs required |

- **Result:** Numeric scalar of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.irr([-1000, 300, 400, 500]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
0.0889633946933
```

- **Method:** Searches for the rate where the net present value is 0.

### `mirr`

- **In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
- **Call:** `value = ricemath.finitemath.mirr(values, finance_rate, reinvest_rate)` or `[value, err] = ricemath.finitemath.mirr(values, finance_rate, reinvest_rate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | real vector (row order) | money | the amounts | both signs |
| `finance_rate` | real scalar or array, double or single | fraction per period | decimal rate that you pay on money you borrow | each greater than -1 |
| `reinvest_rate` | real scalar or array, double or single | fraction per period | decimal rate that you earn on gains | each greater than -1 |

- **Result:** Numeric scalar of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.mirr([-1000, 300, 400, 500], 0.05, 0.06);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
0.0803908050696
```

- **Method:** Compares the grown receipts with the discounted payments and takes a root.

### `straight_line`

- **In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.
- **Call:** `value = ricemath.finitemath.straight_line(cost, salvage, life)` or `[value, err] = ricemath.finitemath.straight_line(cost, salvage, life)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | real scalar or array, double or single | money | price of the asset | finite; greater than 0 |
| `salvage` | real scalar or array, double or single | money | value at the end of life | finite; 0 through `cost` |
| `life` | real scalar or array, double or single | periods | number of periods | integer 1 through 4294967295 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.straight_line(1000, 100, 3);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
300
```

- **Method:** Subtracts the salvage from the cost and divides by the life.

### `declining_balance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
- **Call:** `value = ricemath.finitemath.declining_balance(cost, salvage, life, period)` or `[value, err] = ricemath.finitemath.declining_balance(cost, salvage, life, period)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | real scalar or array, double or single | money | price of the asset | finite; greater than 0 |
| `salvage` | real scalar or array, double or single | money | value at the end of life | finite; 0 through `cost` |
| `life` | real scalar or array, double or single | none | number of periods | integer 1 through 4294967295 |
| `period` | real scalar or array, double or single | none | the period you ask about | integer 1 through `life` |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.declining_balance(1000, 100, 5, 1);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
369.04265552
```

- **Method:** Uses the fixed rate that takes the cost down to the salvage.

### `double_declining_balance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
- **Call:** `value = ricemath.finitemath.double_declining_balance(cost, salvage, life, period)` or `[value, err] = ricemath.finitemath.double_declining_balance(cost, salvage, life, period)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | real scalar or array, double or single | money | price of the asset | finite; greater than 0 |
| `salvage` | real scalar or array, double or single | money | value at the end of life | finite; 0 through `cost` |
| `life` | real scalar or array, double or single | none | number of periods | integer 1 through 4294967295 |
| `period` | real scalar or array, double or single | none | the period you ask about | integer 1 through `life` |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.double_declining_balance(1000, 100, 5, 1);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
400
```

- **Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

### `sum_of_years_digits`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.
- **Call:** `value = ricemath.finitemath.sum_of_years_digits(cost, salvage, life, period)` or `[value, err] = ricemath.finitemath.sum_of_years_digits(cost, salvage, life, period)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | real scalar or array, double or single | money | price of the asset | finite; greater than 0 |
| `salvage` | real scalar or array, double or single | money | value at the end of life | finite; 0 through `cost` |
| `life` | real scalar or array, double or single | none | number of periods | integer 1 through 4294967295 |
| `period` | real scalar or array, double or single | none | the period you ask about | integer 1 through `life` |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.sum_of_years_digits(1000, 100, 5, 1);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
300
```

- **Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

### `simple_interest`

- **In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
- **Call:** `value = ricemath.finitemath.simple_interest(principal, rate, time)` or `[value, err] = ricemath.finitemath.simple_interest(principal, rate, time)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | real scalar or array, double or single | money | starting amount | finite; either sign |
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per time unit | any finite fraction per time unit |
| `time` | real scalar or array, double or single | time | number of time units | finite; at least 0 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite or `time` is below 0. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.simple_interest(1000, 0.05, 3);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
150
```

- **Method:** Multiplies principal, rate and time.

### `compound_amount`

- **In plain words:** Tells you how much money you have after interest is added to the amount again and again.
- **Call:** `value = ricemath.finitemath.compound_amount(principal, annual_rate, periods_per_year, years)` or `[value, err] = ricemath.finitemath.compound_amount(principal, annual_rate, periods_per_year, years)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | real scalar or array, double or single | money | starting amount | finite; either sign |
| `annual_rate` | real scalar or array, double or single | fraction per year | decimal yearly rate | nominal fraction per year; `annual_rate / periods_per_year` greater than -1 |
| `periods_per_year` | real scalar or array, double or single | none | how many times a year interest is added | integer 1 through 4294967295 |
| `years` | real scalar or array, double or single | none | time in years | at least 0 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.compound_amount(1000, 0.06, 12, 2);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
1127.15977621
```

- **Method:** Raises the growth factor of one period to the number of periods.

### `continuous_amount`

- **In plain words:** Tells you how much money you have when interest is added at every moment.
- **Call:** `value = ricemath.finitemath.continuous_amount(principal, annual_rate, years)` or `[value, err] = ricemath.finitemath.continuous_amount(principal, annual_rate, years)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | real scalar or array, double or single | money | starting amount | finite; either sign |
| `annual_rate` | real scalar or array, double or single | fraction per year | decimal yearly rate | any finite fraction per year |
| `years` | real scalar or array, double or single | none | time in years | at least 0 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite or `years` is below 0. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.continuous_amount(1000, 0.06, 2);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
1127.49685158
```

- **Method:** Multiplies the principal by the exponential of rate times years.

### `effective_rate`

- **In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.
- **Call:** `value = ricemath.finitemath.effective_rate(nominal_rate, periods_per_year)` or `[value, err] = ricemath.finitemath.effective_rate(nominal_rate, periods_per_year)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal_rate` | real scalar or array, double or single | fraction per year | the quoted decimal yearly rate | fraction per year; `nominal_rate / periods_per_year` greater than -1 |
| `periods_per_year` | real scalar or array, double or single | none | how many times a year interest is added | integer 1 through 4294967295 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.effective_rate(0.06, 12);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
0.0616778118645
```

- **Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### `nominal_rate`

- **In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
- **Call:** `value = ricemath.finitemath.nominal_rate(effective_rate, periods_per_year)` or `[value, err] = ricemath.finitemath.nominal_rate(effective_rate, periods_per_year)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effective_rate` | real scalar or array, double or single | fraction per year | the real decimal yearly rate | greater than -1 |
| `periods_per_year` | real scalar or array, double or single | none | how many times a year interest is added | integer 1 through 4294967295 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.nominal_rate(0.0617, 12);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
0.0600210034177
```

- **Method:** Takes the root of the growth factor and scales the result.

### `time_to_multiple`

- **In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.
- **Call:** `value = ricemath.finitemath.time_to_multiple(rate, multiple)` or `[value, err] = ricemath.finitemath.time_to_multiple(rate, multiple)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per time unit | greater than -1; rate 0 has no finite value |
| `multiple` | real scalar or array, double or single | ratio | the growth factor you want (2 means double) | finite and greater than 0; 2 is a doubling |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.time_to_multiple(0.07, 2);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
10.2447683511
```

- **Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

### `determinant`

- **In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
- **Call:** `value = ricemath.finitemath.determinant(n, a)` or `[value, err] = ricemath.finitemath.determinant(n, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real scalar or array, double or single | none | the size | integer 1 through 4294967295 |
| `a` | real vector (row order) | none | the matrix | row by row |

- **Result:** Numeric scalar of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.determinant(2, [4, 1, 2, 3]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
10
```

- **Method:** Eliminates row by row with pivots and multiplies the pivots.

### `solve`

- **In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
- **Call:** `value = ricemath.finitemath.solve(n, a, b)` or `[value, err] = ricemath.finitemath.solve(n, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real scalar or array, double or single | none | the number of unknowns | integer 1 through 4294967295 |
| `a` | real vector (row order) | none | the coefficient matrix | row by row |
| `b` | real vector (row order) | none | the right-hand side | row by row |

- **Result:** Column vector of n values, in row order, class `double` or `single`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer). With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.solve(2, [2, 1, 1, 3], [3, 5]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
0.8 1.4
```

- **Method:** Eliminates with pivots, then solves backwards.

### `inverse`

- **In plain words:** Finds the table that undoes another table.
- **Call:** `value = ricemath.finitemath.inverse(n, a)` or `[value, err] = ricemath.finitemath.inverse(n, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real scalar or array, double or single | none | the size | integer 1 through 4294967295 |
| `a` | real vector (row order) | none | the matrix | row by row |

- **Result:** Column vector of n*n values, in row order, class `double` or `single`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.inverse(2, [4, 1, 2, 3]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
0.3 -0.1 -0.2 0.4
```

- **Method:** Eliminates with pivots on the matrix next to the identity matrix.

### `fundamental_matrix`

- **In plain words:** Tells you how often the chain visits each transient state before it stops.
- **Call:** `value = ricemath.finitemath.fundamental_matrix(t, q)` or `[value, err] = ricemath.finitemath.fundamental_matrix(t, q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | real scalar or array, double or single | none | the number of transient states | integer 1 through 4294967295 |
| `q` | real vector (row order) | probability | the transient matrix | row by row |

- **Result:** Column vector of t*t values, in row order, class `double` or `single`.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.fundamental_matrix(2, [0.5, 0.2, 0.1, 0.4]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
2.14285714286 0.714285714286 0.357142857143 1.78571428571
```

- **Method:** Inverts the identity matrix minus `q`.

### `expected_steps`

- **In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.
- **Call:** `value = ricemath.finitemath.expected_steps(t, q)` or `[value, err] = ricemath.finitemath.expected_steps(t, q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | real scalar or array, double or single | none | the number of transient states | integer 1 through 4294967295 |
| `q` | real vector (row order) | probability | the transient matrix | row by row |

- **Result:** Column vector of t values, in row order, class `double` or `single`.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.expected_steps(2, [0.5, 0.2, 0.1, 0.4]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
2.85714285714 2.14285714286
```

- **Method:** Sums each row of the fundamental matrix.

### `absorption_probabilities`

- **In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.
- **Call:** `value = ricemath.finitemath.absorption_probabilities(t, a, q, r)` or `[value, err] = ricemath.finitemath.absorption_probabilities(t, a, q, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | real scalar or array, double or single | none | the number of transient states | integers 1 through 4294967295 |
| `a` | real scalar or array, double or single | none | the number of absorbing states | integers 1 through 4294967295 |
| `q` | real vector (row order) | probability | the transient matrix | range of `t*t` finite probabilities |
| `r` | real vector (row order) | probability | the exit matrix | range of `t*a` finite probabilities |

- **Result:** Column vector of t*a probabilities, in row order, class `double` or `single`.
- **Errors:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.absorption_probabilities(2, 2, [0.5, 0.2, 0.1, 0.4], [0.2, 0.1, 0.3, 0.2]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
0.642857142857 0.357142857143 0.607142857143 0.392857142857
```

- **Method:** Multiplies the fundamental matrix by `r`.

### `is_row_stochastic`

- **In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
- **Call:** `value = ricemath.finitemath.is_row_stochastic(n, p, tol)` or `[value, err] = ricemath.finitemath.is_row_stochastic(n, p, tol)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real scalar or array, double or single | none | the number of states | integer 1 through 4294967295 |
| `p` | real vector (row order) | probability | the matrix | row by row |
| `tol` | real scalar or array, double or single | probability | the allowed error of a row sum | at least 0 |

- **Result:** Numeric `0` or `1`, no unit. `1` means that the matrix is valid.
- **Errors:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.is_row_stochastic(2, [0.9, 0.1, 0.5, 0.5], 0.000001);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
1
```

- **Method:** Checks each entry and compares each row sum with 1.

### `distribution_after`

- **In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
- **Call:** `value = ricemath.finitemath.distribution_after(n, p, start, steps)` or `[value, err] = ricemath.finitemath.distribution_after(n, p, start, steps)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real scalar or array, double or single | none | the number of states | integer 1 through 4294967295 |
| `p` | real vector (row order) | none | the transition matrix | range of `n*n` finite entries |
| `start` | real vector (row order) | none | the chances at the start | range of `n` finite entries |
| `steps` | real scalar or array, double or single | none | the number of steps | integer 0 through 4294967295 |

- **Result:** Column vector of n probabilities, in row order, class `double` or `single`.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.distribution_after(2, [0.9, 0.1, 0.5, 0.5], [1, 0], 3);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
0.844 0.156
```

- **Method:** Multiplies the start vector by the matrix power.

### `stationary_distribution`

- **In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.
- **Call:** `value = ricemath.finitemath.stationary_distribution(n, p)` or `[value, err] = ricemath.finitemath.stationary_distribution(n, p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real scalar or array, double or single | none | the number of states | integer 1 through 4294967295 |
| `p` | real vector (row order) | none | the transition matrix | row by row |

- **Result:** Column vector of n probabilities, in row order, class `double` or `single`.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.stationary_distribution(2, [0.9, 0.1, 0.5, 0.5]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
0.833333333333 0.166666666667
```

- **Method:** Solves the balance equations together with the rule that the chances sum to 1.

### `add`

- **In plain words:** Adds two tables of numbers, cell by cell.
- **Call:** `value = ricemath.finitemath.add(rows, cols, a, b)` or `[value, err] = ricemath.finitemath.add(rows, cols, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rows` | real scalar or array, double or single | none | integers 1 through 4294967295 | integers 1 through 4294967295 |
| `cols` | real scalar or array, double or single | none | integers 1 through 4294967295 | integers 1 through 4294967295 |
| `a` | real scalar or array, double or single | none | ranges of `rows*cols` finite entries, row by row | row by row |
| `b` | real scalar or array, double or single | none | ranges of `rows*cols` finite entries, row by row | row by row |

- **Result:** Column vector of rows*cols values, in row order, class `double` or `single`.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.add(2, 2, [1, 2, 3, 4], [5, 6, 7, 8]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
6 8 10 12
```

- **Method:** Adds each pair of cells.

### `multiply`

- **In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
- **Call:** `value = ricemath.finitemath.multiply(m, k, p, a, b)` or `[value, err] = ricemath.finitemath.multiply(m, k, p, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | real scalar or array, double or single | none | integers 1 through 4294967295 | integers 1 through 4294967295 |
| `k` | real scalar or array, double or single | none | integers 1 through 4294967295 | integers 1 through 4294967295 |
| `p` | real scalar or array, double or single | none | integers 1 through 4294967295 | integers 1 through 4294967295 |
| `a` | real vector (row order) | none | range of `m*k` finite entries | range of `m*k` finite entries |
| `b` | real vector (row order) | none | range of `k*p` finite entries | range of `k*p` finite entries |

- **Result:** Column vector of m*p values, in row order, class `double` or `single`.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.multiply(2, 2, 2, [1, 2, 3, 4], [5, 6, 7, 8]);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
19 22 43 50
```

- **Method:** Takes the sum of products of each row of `a` with each column of `b`.

### `power`

- **In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.
- **Call:** `value = ricemath.finitemath.power(n, a, e)` or `[value, err] = ricemath.finitemath.power(n, a, e)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real scalar or array, double or single | none | the size of the square matrix | integer 1 through 4294967295 |
| `a` | real vector (row order) | none | the matrix | row by row |
| `e` | real scalar or array, double or single | none | the power | integer 0 through 4294967295 |

- **Result:** Column vector of n*n values, in row order, class `double` or `single`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.power(2, [1, 1, 1, 0], 5);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
8 5 5 3
```

- **Method:** Multiplies by repeated squaring.

### `nper`

- **In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
- **Call:** `value = ricemath.finitemath.nper(rate, pmt, pv, fv, when)` or `[value, err] = ricemath.finitemath.nper(rate, pmt, pv, fv, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `pmt` | real scalar or array, double or single | money | payment in each period | finite; received positive; paid negative |
| `pv` | real scalar or array, double or single | money | amount at the start | finite; received positive; paid negative |
| `fv` | real scalar or array, double or single | money | amount at the end | finite; received positive; paid negative |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.nper(0.005, -100, 1000, 0, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
10.2842842058
```

- **Method:** Solves the time value of money equation for the number of periods with a logarithm.

### `rate`

- **In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
- **Call:** `value = ricemath.finitemath.rate(nper, pmt, pv, fv, when)` or `[value, err] = ricemath.finitemath.rate(nper, pmt, pv, fv, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nper` | real scalar or array, double or single | periods | number of periods | finite; greater than 0 |
| `pmt` | real scalar or array, double or single | money | payment in each period | finite; received positive; paid negative |
| `pv` | real scalar or array, double or single | money | amount at the start | finite; received positive; paid negative |
| `fv` | real scalar or array, double or single | money | amount at the end | finite; received positive; paid negative |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.rate(12, -90, 1000, 0, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
0.0120434567814
```

- **Method:** Searches for the root of the time value of money equation on a grid, then refines it.

### `fv`

- **In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
- **Call:** `value = ricemath.finitemath.fv(rate, nper, pmt, pv, when)` or `[value, err] = ricemath.finitemath.fv(rate, nper, pmt, pv, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `nper` | real scalar or array, double or single | periods | number of periods | finite; at least 0 |
| `pmt` | real scalar or array, double or single | money | payment in each period, in your currency | finite; received positive; paid negative |
| `pv` | real scalar or array, double or single | money | amount at the start, in your currency | finite; received positive; paid negative |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.fv(0.005, 12, -100, 0, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
1233.55623729
```

- **Method:** Closed form of compound growth, with a stable form when the rate is near 0.

### `pv`

- **In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
- **Call:** `value = ricemath.finitemath.pv(rate, nper, pmt, fv, when)` or `[value, err] = ricemath.finitemath.pv(rate, nper, pmt, fv, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `nper` | real scalar or array, double or single | periods | number of periods | finite; at least 0 |
| `pmt` | real scalar or array, double or single | money | payment in each period | finite; received positive; paid negative |
| `fv` | real scalar or array, double or single | money | amount at the end | finite; received positive; paid negative |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.pv(0.005, 12, -100, 0, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
1161.89320668
```

- **Method:** Closed form of discounting, with a stable form when the rate is near 0.

### `pmt`

- **In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
- **Call:** `value = ricemath.finitemath.pmt(rate, nper, pv, fv, when)` or `[value, err] = ricemath.finitemath.pmt(rate, nper, pv, fv, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `nper` | real scalar or array, double or single | periods | number of periods | finite; greater than 0 |
| `pv` | real scalar or array, double or single | money | amount at the start | finite; received positive; paid negative |
| `fv` | real scalar or array, double or single | money | amount at the end | finite; received positive; paid negative |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.pmt(0.005, 12, 1000, 0, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
-86.0664297071
```

- **Method:** Solves the time value of money equation for the payment.

### `ipmt`

- **In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
- **Call:** `value = ricemath.finitemath.ipmt(rate, per, nper, pv, fv, when)` or `[value, err] = ricemath.finitemath.ipmt(rate, per, nper, pv, fv, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `per` | real scalar or array, double or single | none | the payment number | integer 1 through `min(nper, 4294967295)` |
| `nper` | real scalar or array, double or single | periods | number of periods | finite; greater than 0 |
| `pv` | real scalar or array, double or single | money | loan amount | finite; received positive; paid negative |
| `fv` | real scalar or array, double or single | money | amount left at the end | finite; received positive; paid negative |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.ipmt(0.005, 1, 12, 1000, 0, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
-5
```

- **Method:** Takes the balance before the payment and multiplies it by the rate.

### `ppmt`

- **In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
- **Call:** `value = ricemath.finitemath.ppmt(rate, per, nper, pv, fv, when)` or `[value, err] = ricemath.finitemath.ppmt(rate, per, nper, pv, fv, when)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | real scalar or array, double or single | fraction per period | decimal rate per period | greater than -1 |
| `per` | real scalar or array, double or single | none | the payment number | integer 1 through `min(nper, 4294967295)` |
| `nper` | real scalar or array, double or single | periods | number of periods | finite; greater than 0 |
| `pv` | real scalar or array, double or single | money | loan amount | finite; received positive; paid negative |
| `fv` | real scalar or array, double or single | money | amount left at the end | finite; received positive; paid negative |
| `when` | real scalar or array, double or single | none | `When::End` or `When::Begin` | 0 or 1 |

- **Result:** Numeric scalar / expanded array of class `double`, or `single` when an input is `single`. Unit: see the meaning in plain words.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. With one output, MATLAB and Octave throw `ricemath:finitemath:invalid_input` (or the kind that fits, such as `ricemath:finitemath:singular`). Catch it with `try` and `catch err`. With two outputs, `value` is empty and `err` is a struct. Correct the input that `err.field` names.
- **Example:**

```matlab
r = ricemath.finitemath.ppmt(0.005, 1, 12, 1000, 0, 0);
disp(strtrim(sprintf('%.12g ', r)))
```

Printed result:

```text
-81.0664297071
```

- **Method:** Takes the whole payment and subtracts the interest part.

## Measured inputs

Plain calls do not change. A call with plain numbers has the same signature, return type, result bits and error messages as before. This section shows how to give a number a standard deviation.

A measured input is a scalar struct with the fields `value` and `std_dev`. You can use it in place of a plain number in any real input position, and you can mix both in one call. A struct array is rejected. The integer inputs (`periods_per_year`, `per`, `life`, `period`, `when`) stay plain numbers. The functions `simple_interest`, `compound_amount`, `continuous_amount`, `effective_rate`, `nominal_rate`, `time_to_multiple`, `fv`, `pv`, `pmt`, `nper`, `rate`, `ipmt`, `ppmt`, `annuity_pv`, `annuity_fv`, `growing_annuity_pv`, `perpetuity`, `growing_perpetuity`, `sinking_fund_payment`, `straight_line`, `declining_balance`, `double_declining_balance`, `sum_of_years_digits`, `balance_after`, `total_interest` and `total_paid` accept it.

```matlab
plain = ricemath.finitemath.simple_interest(1000, 0.05, 2);
rate = struct('value', 0.05, 'std_dev', 0.01);
measured = ricemath.finitemath.simple_interest(1000, rate, 2);
printf('plain: %.2f\n', plain);
printf('measured: %.2f +/- %.2f\n', measured.value, measured.std_dev);
printf('gradient: %s\n', mat2str(measured.gradient, 6));
```

Output:

```text
plain: 100.00
measured: 100.00 +/- 20.00
gradient: [0.1 2000 50]
```

The plain call returns a number. The measured call returns a struct with `value` (the same bits as the plain result), `std_dev`, `gradient` and `unavailable` (empty text when the output is usable). The gradient holds the partial derivative of the result for each real input, in input order, also for an exact input. The plain numbers are exact. The measured inputs are independent of each other, so the standard deviation is `sqrt(sum((g .* u) .^ 2))`, with `g` the gradient and `u` the vector of deviations.

Use the gradient when inputs are correlated. For a correlation matrix `r`, the variance is the sum over all pairs of `g(i) * g(j) * u(i) * u(j) * r(i, j)`:

```matlab
result = ricemath.finitemath.simple_interest(struct('value', 1000, 'std_dev', 10), ...
                                             0.05, struct('value', 2, 'std_dev', 0.1));
g = result.gradient;
u = [10 0 0.1];
r = [1 0 0.5; 0 1 0; 0.5 0 1];
variance = (g .* u) * r * (g .* u)';
printf('correlated std_dev: %.4f\n', sqrt(variance));
```

Output: `correlated std_dev: 5.5678`.

Errors: a negative, infinite or NaN `std_dev` raises an error that names `std_dev`. A value outside the range of the function or a core error raises the same error as a plain call. A call with no usable output raises an error with the reason `unavailable`. When a value is within two standard deviations of the edge of its range or near a corner, the call issues `warning` with the identifier `ricemath:finitemath:near_limit`, names the affected input and still returns the full result.

A RiceMath Uncertain handle stored in a plain `double` cannot be recognized: MATLAB turns the handle into a number, and the correlations that the handle carries are lost before the call starts. Pass a struct with `value` and `std_dev` and use the returned gradient instead.

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Errors

Computing functions accept `value = ricemath.finitemath.fv(...)` or `[value, err] = ricemath.finitemath.fv(...)`; success
gives `err = []`. On C/gateway failure, two outputs give an empty value and error struct; one output throws
`ricemath:finitemath:<kind>`. Kinds: `invalid_input`, `length_mismatch`, `singular`, `no_value`, `no_solution`,
`null_pointer`, `panic`, `unknown_error`. Support-layer validation (such as incompatible shapes or sparse input) throws
`ricemath:finitemath:invalid_input` even with two outputs. `version()` accepts only one output.

Error fields: `status` (full C code), `kind_name`, `field`, `reason`, `message`. Optional `expected`, `found`, `index` are
uint64; `expected_value`, `found_value` are double. They appear only when marked present in the C detail. Status encodes kind
and argument position (see the C API); `field` identifies the core input. Errors use no stored state.

## Number types

Every computing function has a `single` form. Give any input of class `single` and the call returns a `single`. Otherwise the inputs and the result are `double`. `version()` returns text. Scalars may be arrays of one shape (singleton expansion). Sparse, complex and non-numeric inputs are rejected with `ricemath:finitemath:invalid_input`. The library does not round money to cents.

## Accuracy

The build compares 6,234 test results (3,129 in `double`, 3,105 in `single`) between this binding and the Rust library. Each result has the same bits, and each error has the same status code and message. The largest difference is 0. The Rust library is compared with a calculation at 80 digits. Its error limits are in [the validation report](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/validation-report.json).

## Release notes

Newest first. Only the changes that you can see from MATLAB and Octave are here. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md).

- The MATLAB and Octave binding is maintained in the repository. It has the same 42 functions as the Rust crate. Build it from a checkout.
- **Rust 0.1.1 and 0.1.0 (2026-12-08):** the Rust crate that this binding calls was released. All 42 functions were in 0.1.0.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-finite-math/issues).

## Cash flows on dates

These functions take amounts and day numbers as real vectors of the same length. A day number must be a whole number. A wrong input gives the error kind `invalid_input`, in the same way as the other functions. The result is a column vector of double.

- `ricemath.finitemath.xnpv(rate, amounts, day_numbers)` returns the net present value.
- `ricemath.finitemath.xnpv_with(rate, amounts, day_numbers, year_days)` is the same with the number of days in a year.
- `ricemath.finitemath.npv_dated(rate, amounts, times)` takes times in years.
- `ricemath.finitemath.xirr(amounts, day_numbers, guess)` returns the internal rate of return.
- `ricemath.finitemath.irr_dated(amounts, times)` takes times in years.
- `ricemath.finitemath.xirr_all(amounts, day_numbers, low, high)` returns every root between the limits (at most 32).
- `ricemath.finitemath.xnpv_u(rate, rate_std_dev, amounts, amount_std_devs, day_numbers)` and `ricemath.finitemath.xirr_u(amounts, amount_std_devs, day_numbers, guess)` return value and standard deviation.


## Linear programming

- `ricemath.finitemath.lp_solve(sense, n, m, c, a, relations, b)` returns the column vector status, objective, x (n values), slack (m), dual (m), reduced cost (n). When the status is 1 (no solution) or 2 (no bound), it returns the status only.
- `ricemath.finitemath.lp_solve_exact(sense, n, m, c_num, c_den, a_num, a_den, relations, b_num, b_den)` takes fractions and returns the status, then the numerators, then the denominators of objective, x, slack, dual and reduced cost. The numbers must be below 2^53.
- `lp_solve_steps` is not in this package. It takes a callback for each tableau, and the MEX gateway has no callback. Use the C library, Python or Rust.


## Bonds and day counts

These functions return a column vector, like the matrix functions. A wrong input gives the error kind `invalid_input`, in the same way as the other functions.

- `ricemath.finitemath.bond_price(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate)` returns 3 values: dirty price, accrued interest, clean price.
- `ricemath.finitemath.bond_yield(dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction)` returns the yield.
- `ricemath.finitemath.bond_duration(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate)` returns 4 values: Macaulay duration, modified duration, convexity, price change for 1 basis point.
- `ricemath.finitemath.zero_coupon_price(face, yield_rate, frequency, years)` and `ricemath.finitemath.zero_coupon_yield(price, face, frequency, years)` return one value.
- `ricemath.finitemath.day_count_factor(start_year, start_month, start_day, end_year, end_month, end_day, convention, next_year, next_month, next_day, frequency)` returns 3 values: the factor, and the numerator and denominator of the exact fraction. The conventions are in the function list.
- `ricemath.finitemath.days_between(start_year, start_month, start_day, end_year, end_month, end_day)` returns the number of days.
- `ricemath.finitemath.is_leap_year(year)` returns 1 for a leap year, else 0.


The whole-task functions `loan_summary`, `loan_compare`, `extra_payment_effect`, `savings_goal` are not in this package. It gives a record of several results; the single functions that it joins are in this language.

## Technical notes

The `ricemath.finitemath` functions call the C library through one MEX gateway. The binding and Octave package are not
published. The gate builds and tests with Octave; MATLAB compilation and `checkcode` are owner steps (D54), requiring an
owner-provided MATLAB licence. No MATLAB licence is needed for the Octave route.

### Bits

The gateway calls Rust C exports, whose transcendental functions use `libm`. The gate compares all 6,234 fixture rows (3,129
double, 3,105 single) against native Rust result bits, full status codes, messages and optional details. Single results are
widened exactly. Core tests separately check independent oracle values. Results are binary floats with no currency rounding.

### Lint and tests

Run `tools/gate.sh` from the repository root. It checks `python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style
matlab/`, `mh_lint matlab/`, `mh_metric --ci matlab/`, and lints the C gateway with GCC warnings and analyzer, clang-tidy and
cppcheck when available. Never hand edit `matlab/generated/`.

`matlab/tests/run_tests.m` discovers every `test_*.m` and runs its `%!test` blocks. The gate supplies native replay results
through `RICEMATH_FINITE_MATH_RESULTS`. `test_docs.m` checks the script, output and function inventory; output mismatches
name the line. `test_pkg.m` builds, installs, loads, calls and uninstalls the archive in a child Octave process with a
temporary prefix, package list and isolated XDG directories. `onCleanup` removes temporary folders on failure too. These
tests run in under one minute.

Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

Test: `matlab/tests/test_dated.m` replays `tests/fixtures/dated.tsv`. `xnpv_dates` is only in Rust.
Test: `matlab/tests/test_dated.m` solves the textbook program and checks invalid inputs.
Test: `matlab/tests/test_bonds.m` replays `tests/fixtures/bonds.tsv` and `tests/fixtures/daycount.tsv`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## C status helpers

- `ricemath.finitemath.error_kind(code)` extracts the low-byte error kind from a full C status code.
- `ricemath.finitemath.status_name(code)` returns the C status name, or `unknown` for an unrecognized code.
  Pass an extracted kind to name an encoded error status.

Each helper accepts one real scalar integer in the signed 32-bit range (including `single` inputs).
`error_kind` returns a double scalar and `status_name` returns text. The optional second output is empty.
Arrays, nonintegers and out-of-range codes raise `ricemath:finitemath:invalid_input`.
