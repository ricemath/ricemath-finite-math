# C library

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with the questions that people ask about loans, savings, interest and the value of equipment. It also helps with chances that change over time, such as the share of customers that move between shops. You use it when you write a program and you want correct answers without writing the formulas yourself. Students, teachers, and people who write business or finance software use it. For example, you give the library a loan of 10 000, a yearly rate of 6 % and 60 monthly payments. It tells you the amount of each payment and how much interest you pay in total. The library gives the same answer on every computer.

This page is for C. The C library is a thin layer over the Rust code: it has no formula of its own, and each result has the same bits as the Rust result for the same inputs and precision. The header `ricemath_finite_math.h` also works in C++ (C++11 and later), because it wraps its declarations in `extern "C"`.

## Install

Use a prebuilt archive from the release page, or build the C library from a checkout. You need a Rust toolchain with Cargo and a C99 compiler such as `gcc` or `clang`. It is built and tested on Linux with `gcc`.

Build from the repository root:

```sh
cargo build --release -p ricemath-finite-math-capi
```

Include `ricemath_finite_math.h` in your C99 program (from the folder `capi/include`). On Linux, link `prog.c` with the static library (the default output program is `a.out`):

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm
./a.out
```

Or link with the shared library and set its search path when you run the program. The library names itself by its SONAME (`libricemath_finite_math_capi.so`) on Linux and its install name `@rpath/libricemath_finite_math_capi.dylib` on macOS, so a program finds it in a folder on its search path, not only in the build folder:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_finite_math_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

The include line:

```c
#include "ricemath_finite_math.h"
```

## Prebuilt archives

Download C archives from [GitHub Releases](https://github.com/ricemath/ricemath-finite-math/releases).
The workflow builds archives for `v*` and `c-v*` tags.
A manual workflow run makes test artifacts only.

Each archive has the name `ricemath-finite-math-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-finite-math-capi-<version>-<target>.zip`.
Choose the target for your system:

| System | Target |
|---|---|
| Linux, x86-64 | `x86_64-unknown-linux-gnu` |
| Linux, Arm64 | `aarch64-unknown-linux-gnu` |
| macOS, Intel | `x86_64-apple-darwin` |
| macOS, Apple silicon | `aarch64-apple-darwin` |
| Windows, x86-64, MSVC | `x86_64-pc-windows-msvc` |
| Windows, Arm64, MSVC | `aarch64-pc-windows-msvc` |

Linux x86-64 and Windows x86-64 also have archives for a fixed processor level.
Use the normal archive unless you know that every processor that runs your program has the level.

| Archive | Name ends with | Processor | Use |
|---|---|---|---|
| Normal (recommended) | `<target>` | any processor of the target | the default choice |
| x86-64-v3 | `<target>-x86-64-v3` | AVX2 class (Haswell, 2013, or newer) | only if all your processors have the level |
| x86-64-v4 | `<target>-x86-64-v4` | AVX-512 class | only if all your processors have the level |

The level archives are for `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`.
Their name is `ricemath-finite-math-capi-<version>-<target>-<level>`.
They are built with fused multiply-add off, so every result has the same bits as the normal archive.
The release text lists a level archive that was built and not run because the build runner lacks the level.

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
The end of its output lists the levels that the processor supports, for example `x86-64-v3 (supported, searched)`.
A program stops (illegal instruction) on a processor below the level of its archive.


The archive contains one folder with the same name as the archive, without its extension.
The folder has the C99 header in `include/ricemath_finite_math.h`.
It has the shared and static libraries in `lib/`.
Windows has the DLL and its `.dll.lib` import library.
It also has the static `.lib` library when the build produces it.
Each folder contains `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.

Download `SHA256SUMS.txt` and all ten archives from the same release.
Put these files in one folder.
Run this command in that folder:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must report `OK`.
Extract the archive for your target after the check passes.
Use its `include/` and `lib/` folders when you compile and link your program.
Linux archives use GNU libc from Ubuntu 24.04.
Windows libraries use the MSVC toolchain.

## Quick start

A complete program that gets a result: the monthly payment of a loan of 200 000 at 5 % a year over 360 months.

```c
#include "ricemath_finite_math.h"
#include <stdio.h>

int main(void)
{
    double payment = 0;
    int32_t status = rm_finite_pmt(0.05 / 12, 360, 200000, 0, RM_FINITE_WHEN_END, &payment, NULL);
    if (status != RM_FINITE_OK) {
        return 1;
    }
    printf("pmt: %.15g\n", payment);
    return 0;
}
```

```text
pmt: -1073.64324602428
```

A positive loan amount gives a negative payment. Money that you pay and money that you receive have opposite signs.

A complete program that shows an error: a rate of -1 is outside the limits of `fv`.

```c
#include "ricemath_finite_math.h"
#include <stdio.h>

int main(void)
{
    double amount = 0;
    rm_finite_error_detail detail;
    int32_t status = rm_finite_fv(-1, 12, -100, -100, RM_FINITE_WHEN_END, &amount, &detail);
    if (status != RM_FINITE_OK) {
        printf("error: code %d kind %s field %s\n", (int)status,
               rm_finite_error_kind_name(rm_finite_error_kind(status)), detail.field);
        return 0;
    }
    printf("fv: %.15g\n", amount);
    return 0;
}
```

```text
error: code 257 kind invalid_input field rate
```

A longer program, [capi/examples/example.c](https://github.com/ricemath/ricemath-finite-math/blob/main/capi/examples/example.c), shows a loan payment, a single-precision future value, a rate of return, each period of a loan, a stationary distribution and an error code. Compile and run it with the static or the shared library. Its output is this block:

<!-- expected output of capi/examples/example.c -->
```text
pmt: -1073.64324602428
fv_f32: 15692.9
irr: 0.280948421159961
period 1: 340.022111481469 10 330.022111481469 669.977888518531
period 2: 340.022111481469 6.69977888518531 333.322332596284 336.655555922247
period 3: 340.022111481469 3.36655555922247 336.655555922247 0
stationary_distribution: 0.833333333333333 0.166666666666667
fv error: code 257 kind invalid_input position 0
fv detail: rate: must be finite and greater than -1
```

## Bonds and day counts

Each function returns a status code like the others. `rm_finite_bond_price` writes 3 values (dirty price, accrued interest, clean price) to `out`. `rm_finite_bond_duration` writes 4 values (Macaulay duration, modified duration, convexity, price change for one basis point). `rm_finite_day_count_factor` writes the factor to `out` and the exact fraction (numerator, denominator) to `fraction`; `convention` is 0 for 30/360 bond basis, 1 for 30E/360, 2 for Actual/360, 3 for Actual/365 fixed, 4 for Actual/364, 5 for Actual/Actual ISDA and 6 for Actual/Actual ICMA (the only one that reads the next coupon date and `frequency`). Compile and run [capi/examples/bonds.c](https://github.com/ricemath/ricemath-finite-math/blob/main/capi/examples/bonds.c) and compares its output with this block:

<!-- expected output of capi/examples/bonds.c -->
```text
bond_price: 104.491293 0.000000 104.491293 (status 0)
bond_duration: 4.498904 4.410690
day_count_factor: 60/360 = 0.166667
bond_price error: kind invalid_input, frequency: must be at least 1
```

## Functions

The name is `rm_finite_<function>` for f64 and ends in `_f32` for f32.
Arguments follow the order of the Rust function, with slices represented by pointers
and dimensions or a count. A scalar result becomes an `out` pointer. Array
functions keep their output and work arguments in the order shown below; in
particular, `determinant` takes `work` before `out`.
All 42 functions below return an `int32_t` status, not the mathematical result.
Both precisions append `rm_finite_error_detail *detail` after the listed arguments.
The table describes both precisions: `T` means `double` for the listed name,
`float` for its `_f32` form. `period` means `rm_finite_period` or
`rm_finite_period_f32`, respectively. Include the header for the exact prototypes.

| Rust module | C function (append `_f32` for f32) | Arguments in C order |
|---|---|---|
| `tvm` | [`rm_finite_fv`](#fv) | `T rate, T nper, T pmt, T pv, int32_t when, T *out` |
| `tvm` | [`rm_finite_pv`](#pv) | `T rate, T nper, T pmt, T fv, int32_t when, T *out` |
| `tvm` | [`rm_finite_pmt`](#pmt) | `T rate, T nper, T pv, T fv, int32_t when, T *out` |
| `periods_rate` | [`rm_finite_nper`](#nper) | `T rate, T pmt, T pv, T fv, int32_t when, T *out` |
| `periods_rate` | [`rm_finite_rate`](#rate) | `T nper, T pmt, T pv, T fv, int32_t when, T *out` |
| `payment_parts` | [`rm_finite_ipmt`](#ipmt) | `T rate, uint32_t per, T nper, T pv, T fv, int32_t when, T *out` |
| `payment_parts` | [`rm_finite_ppmt`](#ppmt) | `T rate, uint32_t per, T nper, T pv, T fv, int32_t when, T *out` |
| `cash_flows` | [`rm_finite_npv`](#npv) | `T rate, const T *values, size_t count, T *out` |
| `cash_flows` | [`rm_finite_irr`](#irr) | `const T *values, size_t count, T *out` |
| `cash_flows` | [`rm_finite_mirr`](#mirr) | `const T *values, size_t count, T finance_rate, T reinvest_rate, T *out` |
| `interest` | [`rm_finite_simple_interest`](#simpleinterest) | `T principal, T rate, T time, T *out` |
| `interest` | [`rm_finite_compound_amount`](#compoundamount) | `T principal, T annual_rate, uint32_t periods_per_year, T years, T *out` |
| `interest` | [`rm_finite_continuous_amount`](#continuousamount) | `T principal, T annual_rate, T years, T *out` |
| `interest` | [`rm_finite_effective_rate`](#effectiverate) | `T nominal_rate, uint32_t periods_per_year, T *out` |
| `interest` | [`rm_finite_nominal_rate`](#nominalrate) | `T effective_rate, uint32_t periods_per_year, T *out` |
| `interest` | [`rm_finite_time_to_multiple`](#timetomultiple) | `T rate, T multiple, T *out` |
| `annuity` | [`rm_finite_annuity_pv`](#annuitypv) | `T rate, T nper, T payment, int32_t when, T *out` |
| `annuity` | [`rm_finite_annuity_fv`](#annuityfv) | `T rate, T nper, T payment, int32_t when, T *out` |
| `annuity` | [`rm_finite_growing_annuity_pv`](#growingannuitypv) | `T rate, T growth, T nper, T payment, T *out` |
| `annuity` | [`rm_finite_perpetuity`](#perpetuity) | `T rate, T payment, int32_t when, T *out` |
| `annuity` | [`rm_finite_growing_perpetuity`](#growingperpetuity) | `T rate, T growth, T payment, T *out` |
| `annuity` | [`rm_finite_sinking_fund_payment`](#sinkingfundpayment) | `T rate, T nper, T future_value, int32_t when, T *out` |
| `amortization` | [`rm_finite_schedule`](#schedule) | `T rate, uint32_t nper, T principal, period *out` |
| `amortization` | [`rm_finite_balance_after`](#balanceafter) | `T rate, uint32_t nper, T principal, uint32_t k, T *out` |
| `amortization` | [`rm_finite_total_interest`](#totalinterest) | `T rate, uint32_t nper, T principal, T *out` |
| `amortization` | [`rm_finite_total_paid`](#totalpaid) | `T rate, uint32_t nper, T principal, T *out` |
| `depreciation` | [`rm_finite_straight_line`](#straightline) | `T cost, T salvage, uint32_t life, T *out` |
| `depreciation` | [`rm_finite_declining_balance`](#decliningbalance) | `T cost, T salvage, uint32_t life, uint32_t period, T *out` |
| `depreciation` | [`rm_finite_double_declining_balance`](#doubledecliningbalance) | `T cost, T salvage, uint32_t life, uint32_t period, T *out` |
| `depreciation` | [`rm_finite_sum_of_years_digits`](#sumofyearsdigits) | `T cost, T salvage, uint32_t life, uint32_t period, T *out` |
| `matrix` | [`rm_finite_add`](#add) | `size_t rows, size_t cols, const T *a, const T *b, T *out` |
| `matrix` | [`rm_finite_multiply`](#multiply) | `size_t m, size_t k, size_t p, const T *a, const T *b, T *out` |
| `matrix` | [`rm_finite_power`](#power) | `size_t n, const T *a, uint32_t e, T *out, T *work` |
| `linsys` | [`rm_finite_determinant`](#determinant) | `size_t n, const T *a, T *work, T *out` |
| `linsys` | [`rm_finite_solve`](#solve) | `size_t n, const T *a, const T *b, T *x, T *work` |
| `linsys` | [`rm_finite_inverse`](#inverse) | `size_t n, const T *a, T *out, T *work` |
| `markov` | [`rm_finite_is_row_stochastic`](#isrowstochastic) | `size_t n, const T *p, T tol, int32_t *out` |
| `markov` | [`rm_finite_distribution_after`](#distributionafter) | `size_t n, const T *p, const T *start, uint32_t steps, T *out, T *work` |
| `markov` | [`rm_finite_stationary_distribution`](#stationarydistribution) | `size_t n, const T *p, T *out, T *work` |
| `absorbing` | [`rm_finite_fundamental_matrix`](#fundamentalmatrix) | `size_t t, const T *q, T *out, T *work` |
| `absorbing` | [`rm_finite_expected_steps`](#expectedsteps) | `size_t t, const T *q, T *out, T *work` |
| `absorbing` | [`rm_finite_absorption_probabilities`](#absorptionprobabilities) | `size_t t, size_t a, const T *q, const T *r, T *out, T *work` |

The sections after `absorptionProbabilities` hold the functions for bonds, day counts, dated cash flows and linear programming (`lp_solve`, `lp_solve_steps`). Their sections give the C call; the header has the same prototypes.

Not in this language: `xnpv_dates`, `lp_solve_f64`, `loan_summary`, `loan_compare`, `extra_payment_effect`, `savings_goal`.

`size_t` is used for array dimensions and counts. `uint32_t` is used for integer
periods, lifetimes, exponents and step counts. Time-value `nper` is a `T`, while
loan `nper` is a `uint32_t`. `is_row_stochastic` writes an `int32_t`: 1 for true,
0 for false. A false result is still a successful call.

Payment timing uses these `int32_t` codes. Any other code is invalid input.

| Code | Constant | Meaning |
|---:|---|---|
| 0 | `RM_FINITE_WHEN_END` | Payment at the end of each period |
| 1 | `RM_FINITE_WHEN_BEGIN` | Payment at the start of each period |

Time-value cash flows follow the Rust sign rule: money paid and money received
have opposite signs. For example, a positive loan principal gives a negative
payment. Annuities use positive amounts. Inputs obey the rules of each function:
float inputs must be finite, and rates must be in the function's domain.

Each function below has a section with the same parts. Use the `rm_finite_` name for double precision (`double`, 64 bits) and the `_f32` name for single precision (`float`, 32 bits). All sections hold the 42 functions of the library.

### `fv`

- **In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
- **Call:** `int32_t rm_finite_fv(double rate, double nper, double pmt, double pv, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `double` | periods | number of periods | finite, 0 or more |
  | `pmt` | `double` | currency | payment in each period, in your currency | finite |
  | `pv` | `double` | currency | amount at the start, in your currency | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The future value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_fv_f32(float rate, float nper, float pmt, float pv, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_fv(0.01, 12, -100, 0, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
1268.2503013197
```

- **Method:** Closed form of compound growth, with a stable form when the rate is near 0.

### `pv`

- **In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
- **Call:** `int32_t rm_finite_pv(double rate, double nper, double pmt, double fv, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `double` | periods | number of periods | finite, 0 or more |
  | `pmt` | `double` | currency | payment in each period | finite |
  | `fv` | `double` | currency | amount at the end | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The present value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_pv_f32(float rate, float nper, float pmt, float fv, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_pv(0.01, 12, -100, 0, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
1125.50774734846
```

- **Method:** Closed form of discounting, with a stable form when the rate is near 0.

### `pmt`

- **In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
- **Call:** `int32_t rm_finite_pmt(double rate, double nper, double pv, double fv, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `double` | periods | number of periods | finite, greater than 0 |
  | `pv` | `double` | currency | amount at the start | finite |
  | `fv` | `double` | currency | amount at the end | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The payment in each period, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_pmt_f32(float rate, float nper, float pv, float fv, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_pmt(0.05 / 12, 360, 200000, 0, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
-1073.64324602428
```

- **Method:** Solves the time value of money equation for the payment.

### `nper`

- **In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
- **Call:** `int32_t rm_finite_nper(double rate, double pmt, double pv, double fv, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `pmt` | `double` | currency | payment in each period | finite |
  | `pv` | `double` | currency | amount at the start | finite |
  | `fv` | `double` | currency | amount at the end | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The number of periods. It can have a fraction.
- **Errors:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_nper_f32(float rate, float pmt, float pv, float fv, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_nper(0.01, -100, 1000, 0, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
10.5886444594232
```

- **Method:** Solves the time value of money equation for the number of periods with a logarithm.

### `rate`

- **In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
- **Call:** `int32_t rm_finite_rate(double nper, double pmt, double pv, double fv, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nper` | `double` | periods | number of periods | finite, greater than 0 |
  | `pmt` | `double` | currency | payment in each period | finite |
  | `pv` | `double` | currency | amount at the start | finite |
  | `fv` | `double` | currency | amount at the end | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The rate for one period, as a decimal.
- **Errors:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_rate_f32(float nper, float pmt, float pv, float fv, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_rate(60, -200, 10000, 0, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0.00618341316125396
```

- **Method:** Searches for the root of the time value of money equation on a grid, then refines it.

### `ipmt`

- **In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
- **Call:** `int32_t rm_finite_ipmt(double rate, uint32_t per, double nper, double pv, double fv, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `per` | `uint32_t` | payment number | the payment number | a whole number from 1 to `nper` |
  | `nper` | `double` | periods | number of periods | finite, greater than 0 |
  | `pv` | `double` | currency | loan amount | finite |
  | `fv` | `double` | currency | amount left at the end | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The interest part of payment number `per`.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_ipmt_f32(float rate, uint32_t per, float nper, float pv, float fv, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_ipmt(0.01, 1, 12, 1000, 0, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
-10
```

- **Method:** Takes the balance before the payment and multiplies it by the rate.

### `ppmt`

- **In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
- **Call:** `int32_t rm_finite_ppmt(double rate, uint32_t per, double nper, double pv, double fv, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `per` | `uint32_t` | payment number | the payment number | a whole number from 1 to `nper` |
  | `nper` | `double` | periods | number of periods | finite, greater than 0 |
  | `pv` | `double` | currency | loan amount | finite |
  | `fv` | `double` | currency | amount left at the end | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The principal part of payment number `per`.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_ppmt_f32(float rate, uint32_t per, float nper, float pv, float fv, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_ppmt(0.01, 1, 12, 1000, 0, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
-78.8487886783417
```

- **Method:** Takes the whole payment and subtracts the interest part.

### `npv`

- **In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
- **Call:** `int32_t rm_finite_npv(double rate, const double *values, size_t count, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per step | finite, greater than -1 |
  | `values` | `const double *` | currency | the amounts | at least one, all finite; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in `values` | at least 1 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The net present value, in your currency.
- **Errors:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_npv_f32(float rate, const float *values, size_t count, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double values[] = {-100, 60, 60};
double out = 0;
int32_t status = rm_finite_npv(0.1, values, 3, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
4.13223140495868
```

- **Method:** Divides each amount by the growth factor of its time step and adds them.

### `irr`

- **In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.
- **Call:** `int32_t rm_finite_irr(const double *values, size_t count, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `const double *` | currency | the amounts | at least two, all finite, with both a negative and a positive amount; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in `values` | at least 2 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The internal rate of return per time step, as a decimal.
- **Errors:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_irr_f32(const float *values, size_t count, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double values[] = {-100, 39, 59, 55, 20};
double out = 0;
int32_t status = rm_finite_irr(values, 5, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0.280948421159961
```

- **Method:** Searches for the rate where the net present value is 0.

### `mirr`

- **In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
- **Call:** `int32_t rm_finite_mirr(const double *values, size_t count, double finance_rate, double reinvest_rate, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `const double *` | currency | the amounts | at least two, all finite, with both signs; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in `values` | at least 2 |
  | `finance_rate` | `double` | decimal (0.05 = 5 %) | decimal rate that you pay on money you borrow | finite, greater than -1 |
  | `reinvest_rate` | `double` | decimal (0.05 = 5 %) | decimal rate that you earn on gains | finite, greater than -1 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The modified internal rate of return per time step.
- **Errors:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_mirr_f32(const float *values, size_t count, float finance_rate, float reinvest_rate, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double values[] = {-100, 39, 59, 55, 20};
double out = 0;
int32_t status = rm_finite_mirr(values, 5, 0.1, 0.12, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0.204376737674552
```

- **Method:** Compares the grown receipts with the discounted payments and takes a root.

### `simpleInterest`

- **In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
- **Call:** `int32_t rm_finite_simple_interest(double principal, double rate, double time, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `principal` | `double` | currency | starting amount | finite |
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per time unit | finite |
  | `time` | `double` | same unit as the rate | number of time units | finite, 0 or more |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The interest earned, in your currency.
- **Errors:** An input is not finite or `time` is below 0. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_simple_interest_f32(float principal, float rate, float time, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_simple_interest(1000, 0.05, 2, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
100
```

- **Method:** Multiplies principal, rate and time.

### `compoundAmount`

- **In plain words:** Tells you how much money you have after interest is added to the amount again and again.
- **Call:** `int32_t rm_finite_compound_amount(double principal, double annual_rate, uint32_t periods_per_year, double years, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `principal` | `double` | currency | starting amount | finite |
  | `annual_rate` | `double` | decimal (0.05 = 5 %) | decimal yearly rate | finite |
  | `periods_per_year` | `uint32_t` | periods per year | how many times a year interest is added | a whole number, 1 or more |
  | `years` | `double` | years | time in years | finite, 0 or more |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The total amount, in your currency.
- **Errors:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_compound_amount_f32(float principal, float annual_rate, uint32_t periods_per_year, float years, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_compound_amount(1000, 0.05, 12, 2, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
1104.94133555833
```

- **Method:** Raises the growth factor of one period to the number of periods.

### `continuousAmount`

- **In plain words:** Tells you how much money you have when interest is added at every moment.
- **Call:** `int32_t rm_finite_continuous_amount(double principal, double annual_rate, double years, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `principal` | `double` | currency | starting amount | finite |
  | `annual_rate` | `double` | decimal (0.05 = 5 %) | decimal yearly rate | finite |
  | `years` | `double` | years | time in years | finite, 0 or more |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The total amount, in your currency.
- **Errors:** An input is not finite or `years` is below 0. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_continuous_amount_f32(float principal, float annual_rate, float years, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_continuous_amount(1000, 0.05, 2, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
1105.17091807565
```

- **Method:** Multiplies the principal by the exponential of rate times years.

### `effectiveRate`

- **In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.
- **Call:** `int32_t rm_finite_effective_rate(double nominal_rate, uint32_t periods_per_year, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nominal_rate` | `double` | decimal (0.05 = 5 %) | the quoted decimal yearly rate | finite |
  | `periods_per_year` | `uint32_t` | periods per year | how many times a year interest is added | a whole number, 1 or more |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The effective yearly rate, as a decimal.
- **Errors:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_effective_rate_f32(float nominal_rate, uint32_t periods_per_year, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_effective_rate(0.05, 12, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0.0511618978817332
```

- **Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### `nominalRate`

- **In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
- **Call:** `int32_t rm_finite_nominal_rate(double effective_rate, uint32_t periods_per_year, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effective_rate` | `double` | decimal (0.05 = 5 %) | the real decimal yearly rate | finite, greater than -1 |
  | `periods_per_year` | `uint32_t` | periods per year | how many times a year interest is added | a whole number, 1 or more |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The quoted yearly rate, as a decimal.
- **Errors:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_nominal_rate_f32(float effective_rate, uint32_t periods_per_year, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_nominal_rate(0.05, 12, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0.0488894854037796
```

- **Method:** Takes the root of the growth factor and scales the result.

### `timeToMultiple`

- **In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.
- **Call:** `int32_t rm_finite_time_to_multiple(double rate, double multiple, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per time unit | finite, greater than -1 |
  | `multiple` | `double` | ratio | the growth factor you want (2 means double) | finite, greater than 0 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The time, in the time unit of the rate.
- **Errors:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_time_to_multiple_f32(float rate, float multiple, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_time_to_multiple(0.07, 2, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
10.2447683510587
```

- **Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

### `annuityPv`

- **In plain words:** Tells you what a series of equal payments is worth today.
- **Call:** `int32_t rm_finite_annuity_pv(double rate, double nper, double payment, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `double` | periods | number of payments | finite, 0 or more |
  | `payment` | `double` | currency | amount of each payment | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The present value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_annuity_pv_f32(float rate, float nper, float payment, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_annuity_pv(0.05, 10, 100, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
772.173492918481
```

- **Method:** Sums the discounted payments with a closed form.

### `annuityFv`

- **In plain words:** Tells you how much a series of equal payments grows to by the end.
- **Call:** `int32_t rm_finite_annuity_fv(double rate, double nper, double payment, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `double` | periods | number of payments | finite, 0 or more |
  | `payment` | `double` | currency | amount of each payment | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The future value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_annuity_fv_f32(float rate, float nper, float payment, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_annuity_fv(0.05, 10, 100, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
1257.78925355488
```

- **Method:** Sums the grown payments with a closed form.

### `growingAnnuityPv`

- **In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.
- **Call:** `int32_t rm_finite_growing_annuity_pv(double rate, double growth, double nper, double payment, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `growth` | `double` | decimal (0.05 = 5 %) | decimal growth of the payment per period | finite, greater than -1 |
  | `nper` | `double` | periods | number of payments | finite, 0 or more |
  | `payment` | `double` | currency | the first payment | finite |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The present value, in your currency.
- **Errors:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_growing_annuity_pv_f32(float rate, float growth, float nper, float payment, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_growing_annuity_pv(0.08, 0.03, 10, 100, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
755.013369114912
```

- **Method:** Sums the discounted growing payments with a closed form.

### `perpetuity`

- **In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
- **Call:** `int32_t rm_finite_perpetuity(double rate, double payment, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than 0 |
  | `payment` | `double` | currency | amount of each payment | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The present value, in your currency.
- **Errors:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_perpetuity_f32(float rate, float payment, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_perpetuity(0.05, 100, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
2000
```

- **Method:** Divides the payment by the rate.

### `growingPerpetuity`

- **In plain words:** Tells you what a never-ending payment that grows each period is worth today.
- **Call:** `int32_t rm_finite_growing_perpetuity(double rate, double growth, double payment, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `growth` | `double` | decimal (0.05 = 5 %) | decimal growth per period | finite, greater than -1; less than `rate` |
  | `payment` | `double` | currency | the first payment | finite |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The present value, in your currency.
- **Errors:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_growing_perpetuity_f32(float rate, float growth, float payment, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_growing_perpetuity(0.08, 0.03, 100, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
2000
```

- **Method:** Divides the first payment by the rate minus the growth.

### `sinkingFundPayment`

- **In plain words:** Tells you how much to save in each period to reach a target amount.
- **Call:** `int32_t rm_finite_sinking_fund_payment(double rate, double nper, double future_value, int32_t when, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `double` | periods | number of payments | finite, greater than 0 |
  | `future_value` | `double` | currency | the target amount | finite |
  | `when` | `int32_t` | none | when each payment is made | `RM_FINITE_WHEN_END` (0) or `RM_FINITE_WHEN_BEGIN` (1) |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The payment in each period, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_sinking_fund_payment_f32(float rate, float nper, float future_value, int32_t when, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_sinking_fund_payment(0.05, 10, 10000, RM_FINITE_WHEN_END, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
795.045749654567
```

- **Method:** Divides the target by the growth factor of an annuity.

### `schedule`

- **In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
- **Call:** `int32_t rm_finite_schedule(double rate, uint32_t nper, double principal, rm_finite_period *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `uint32_t` | periods | number of payments | a whole number, 1 or more |
  | `principal` | `double` | currency | loan amount | finite |
  | `out` | `rm_finite_period *` | see Result | where the function writes the result | not null; room for `nper` records; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `rm_finite_period` array `out` with `nper` records, in period order. Each record has `number` (`uint32_t`, starts at 1) and `payment`, `interest`, `principal` and `balance` (`double`, in your currency). The last payment closes the balance to 0.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_schedule_f32(float rate, uint32_t nper, float principal, rm_finite_period_f32 *out, rm_finite_error_detail *detail)`. It takes `float` values and writes `rm_finite_period_f32` records.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
rm_finite_period out[3];
int32_t status = rm_finite_schedule(0.01, 3, 1000, out, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 3; ++i) {
    printf("%u %.15g %.15g %.15g %.15g\n", (unsigned)out[i].number, out[i].payment,
           out[i].interest, out[i].principal, out[i].balance);
}
```

```text
1 340.022111481469 10 330.022111481469 669.977888518531
2 340.022111481469 6.69977888518531 333.322332596284 336.655555922247
3 340.022111481469 3.36655555922247 336.655555922247 0
```

- **Method:** Computes the level payment, then steps through the periods one by one.

### `balanceAfter`

- **In plain words:** Tells you how much you still owe on a loan after some payments.
- **Call:** `int32_t rm_finite_balance_after(double rate, uint32_t nper, double principal, uint32_t k, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `uint32_t` | periods | number of payments | a whole number, 1 or more |
  | `principal` | `double` | currency | loan amount | finite |
  | `k` | `uint32_t` | payments made | the number of payments made | a whole number from 0 to `nper` |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The balance, in your currency. It is 0 when `k` equals `nper`.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_balance_after_f32(float rate, uint32_t nper, float principal, uint32_t k, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_balance_after(0.01, 12, 1000, 6, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
514.9210645802
```

- **Method:** Uses a closed form for the balance of a level-payment loan.

### `totalInterest`

- **In plain words:** Tells you how much interest you pay over the whole life of a loan.
- **Call:** `int32_t rm_finite_total_interest(double rate, uint32_t nper, double principal, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `uint32_t` | periods | number of payments | a whole number, 1 or more |
  | `principal` | `double` | currency | loan amount | finite |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The total interest, in your currency.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_total_interest_f32(float rate, uint32_t nper, float principal, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_total_interest(0.01, 12, 1000, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
66.1854641401005
```

- **Method:** Multiplies the level payment by `nper` and subtracts the principal.

### `totalPaid`

- **In plain words:** Tells you the total of all payments of a loan.
- **Call:** `int32_t rm_finite_total_paid(double rate, uint32_t nper, double principal, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
  | `nper` | `uint32_t` | periods | number of payments | a whole number, 1 or more |
  | `principal` | `double` | currency | loan amount | finite |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The sum of all payments, in your currency.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_total_paid_f32(float rate, uint32_t nper, float principal, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_total_paid(0.01, 12, 1000, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
1066.1854641401
```

- **Method:** Multiplies the level payment by `nper`.

### `straightLine`

- **In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.
- **Call:** `int32_t rm_finite_straight_line(double cost, double salvage, uint32_t life, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cost` | `double` | currency | price of the asset | finite, greater than 0 |
  | `salvage` | `double` | currency | value at the end of life | finite, from 0 to `cost` |
  | `life` | `uint32_t` | periods | number of periods | a whole number, 1 or more |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The depreciation of one period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_straight_line_f32(float cost, float salvage, uint32_t life, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_straight_line(10000, 1000, 5, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
1800
```

- **Method:** Subtracts the salvage from the cost and divides by the life.

### `decliningBalance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
- **Call:** `int32_t rm_finite_declining_balance(double cost, double salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cost` | `double` | currency | price of the asset | finite, greater than 0 |
  | `salvage` | `double` | currency | value at the end of life | finite, from 0 to `cost` |
  | `life` | `uint32_t` | periods | number of periods | a whole number, 1 or more |
  | `period` | `uint32_t` | period number | the period you ask about | a whole number from 1 to `life` |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_declining_balance_f32(float cost, float salvage, uint32_t life, uint32_t period, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_declining_balance(10000, 1000, 5, 1, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
3690.42655519807
```

- **Method:** Uses the fixed rate that takes the cost down to the salvage.

### `doubleDecliningBalance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
- **Call:** `int32_t rm_finite_double_declining_balance(double cost, double salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cost` | `double` | currency | price of the asset | finite, greater than 0 |
  | `salvage` | `double` | currency | value at the end of life | finite, from 0 to `cost` |
  | `life` | `uint32_t` | periods | number of periods | a whole number, 1 or more |
  | `period` | `uint32_t` | period number | the period you ask about | a whole number from 1 to `life` |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_double_declining_balance_f32(float cost, float salvage, uint32_t life, uint32_t period, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_double_declining_balance(10000, 1000, 5, 1, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
4000
```

- **Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

### `sumOfYearsDigits`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.
- **Call:** `int32_t rm_finite_sum_of_years_digits(double cost, double salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cost` | `double` | currency | price of the asset | finite, greater than 0 |
  | `salvage` | `double` | currency | value at the end of life | finite, from 0 to `cost` |
  | `life` | `uint32_t` | periods | number of periods | a whole number, 1 or more |
  | `period` | `uint32_t` | period number | the period you ask about | a whole number from 1 to `life` |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_sum_of_years_digits_f32(float cost, float salvage, uint32_t life, uint32_t period, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int32_t status = rm_finite_sum_of_years_digits(10000, 1000, 5, 1, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
3000
```

- **Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

### `add`

- **In plain words:** Adds two tables of numbers, cell by cell.
- **Call:** `int32_t rm_finite_add(size_t rows, size_t cols, const double *a, const double *b, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rows` | `size_t` | none (count) | number of rows | none |
  | `cols` | `size_t` | none (count) | number of columns | none |
  | `a` | `const double *` | none | the first table, in row order | not null; the caller owns it |
  | `b` | `const double *` | none | the second table, in row order | not null; the caller owns it |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for `rows * cols` values; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with `rows * cols` values. The sum is returned.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_add_f32(size_t rows, size_t cols, const float *a, const float *b, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double a[] = {1, 2, 3, 4};
const double b[] = {5, 6, 7, 8};
double out[4] = {0};
int32_t status = rm_finite_add(2, 2, a, b, out, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 4; ++i) printf(i ? " %.15g" : "%.15g", out[i]);
printf("\n");
```

```text
6 8 10 12
```

- **Method:** Adds each pair of cells.

### `multiply`

- **In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
- **Call:** `int32_t rm_finite_multiply(size_t m, size_t k, size_t p, const double *a, const double *b, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `size_t` | none (count) | rows of `a` | none |
  | `k` | `size_t` | payments made | columns of `a`, rows of `b` | none |
  | `p` | `size_t` | none (count) | columns of `b` | none |
  | `a` | `const double *` | none | the first table, in row order | not null; the caller owns it |
  | `b` | `const double *` | none | the second table, in row order | not null; the caller owns it |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for `m * p` values; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with `m * p` values. The product is returned.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_multiply_f32(size_t m, size_t k, size_t p, const float *a, const float *b, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double a[] = {1, 2, 3, 4};
const double b[] = {5, 6, 7, 8};
double out[4] = {0};
int32_t status = rm_finite_multiply(2, 2, 2, a, b, out, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 4; ++i) printf(i ? " %.15g" : "%.15g", out[i]);
printf("\n");
```

```text
19 22 43 50
```

- **Method:** Takes the sum of products of each row of `a` with each column of `b`.

### `power`

- **In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.
- **Call:** `int32_t rm_finite_power(size_t n, const double *a, uint32_t e, double *out, double *work, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | none (count) | the size of the square matrix | 1 or more |
  | `a` | `const double *` | none | the matrix | `n * n` finite numbers; not null; the caller owns it |
  | `e` | `uint32_t` | none (exponent) | the power | a whole number, 0 or more |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for `n * n` values; the caller owns it |
  | `work` | `double *` | none | scratch memory for the function | not null; room for 2 * n * n values; the caller owns it; the content is not defined after the call |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with `n * n` values. The matrix to the power `e` is returned.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_power_f32(size_t n, const float *a, uint32_t e, float *out, float *work, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double a[] = {1, 1, 1, 0};
double out[4] = {0};
double work[8] = {0};
int32_t status = rm_finite_power(2, a, 5, out, work, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 4; ++i) printf(i ? " %.15g" : "%.15g", out[i]);
printf("\n");
```

```text
8 5 5 3
```

- **Method:** Multiplies by repeated squaring.

### `determinant`

- **In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
- **Call:** `int32_t rm_finite_determinant(size_t n, const double *a, double *work, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | none (count) | the size | 1 or more |
  | `a` | `const double *` | none | the matrix | `n * n` finite numbers; not null; the caller owns it |
  | `work` | `double *` | none | scratch memory for the function | not null; room for n * n values; the caller owns it; the content is not defined after the call |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The determinant.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_determinant_f32(size_t n, const float *a, float *work, float *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double a[] = {4, 3, 6, 3};
double out = 0;
double work[4] = {0};
int32_t status = rm_finite_determinant(2, a, work, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
-6
```

- **Method:** Eliminates row by row with pivots and multiplies the pivots.

### `solve`

- **In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
- **Call:** `int32_t rm_finite_solve(size_t n, const double *a, const double *b, double *x, double *work, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | none (count) | the number of unknowns | 1 or more |
  | `a` | `const double *` | none | the coefficient matrix | `n * n` finite numbers; not null; the caller owns it |
  | `b` | `const double *` | none | the right-hand side | `n` finite numbers; not null; the caller owns it |
  | `x` | `double *` | see Result | where the function writes the solution | not null; room for `n` values; the caller owns it |
  | `work` | `double *` | none | scratch memory for the function | not null; room for n * n values; the caller owns it; the content is not defined after the call |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with `n` values. The unknowns are written to `x`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer). The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_solve_f32(size_t n, const float *a, const float *b, float *x, float *work, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double a[] = {2, 1, 1, 3};
const double b[] = {3, 5};
double out[2] = {0};
double work[4] = {0};
int32_t status = rm_finite_solve(2, a, b, out, work, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 2; ++i) printf(i ? " %.15g" : "%.15g", out[i]);
printf("\n");
```

```text
0.8 1.4
```

- **Method:** Eliminates with pivots, then solves backwards.

### `inverse`

- **In plain words:** Finds the table that undoes another table.
- **Call:** `int32_t rm_finite_inverse(size_t n, const double *a, double *out, double *work, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | none (count) | the size | 1 or more |
  | `a` | `const double *` | none | the matrix | `n * n` finite numbers; not null; the caller owns it |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for `n * n` values; the caller owns it |
  | `work` | `double *` | none | scratch memory for the function | not null; room for n * n values; the caller owns it; the content is not defined after the call |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with `n * n` values. The inverse is returned.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_inverse_f32(size_t n, const float *a, float *out, float *work, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double a[] = {4, 7, 2, 6};
double out[4] = {0};
double work[4] = {0};
int32_t status = rm_finite_inverse(2, a, out, work, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 4; ++i) printf(i ? " %.15g" : "%.15g", out[i]);
printf("\n");
```

```text
0.6 -0.7 -0.2 0.4
```

- **Method:** Eliminates with pivots on the matrix next to the identity matrix.

### `isRowStochastic`

- **In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
- **Call:** `int32_t rm_finite_is_row_stochastic(size_t n, const double *p, double tol, int32_t *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | none (count) | the number of states | 1 or more |
  | `p` | `const double *` | none | the matrix | `n * n` finite numbers; not null; the caller owns it |
  | `tol` | `double` | same as the matrix entries | the allowed error of a row sum | finite, 0 or more |
  | `out` | `int32_t *` | see Result | where the function writes the result | not null; room for `1 (int32_t)` values; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `int32_t`, written to `*out`: 1 when the table is valid, 0 when it is not. A result of 0 is a successful call.
- **Errors:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_is_row_stochastic_f32(size_t n, const float *p, float tol, int32_t *out, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double p[] = {0.9, 0.1, 0.5, 0.5};
int32_t out = 0;
int32_t status = rm_finite_is_row_stochastic(2, p, 1e-9, &out, NULL);
if (status != RM_FINITE_OK) return 1;
printf("%d\n", (int)out);
```

```text
1
```

- **Method:** Checks each entry and compares each row sum with 1.

### `distributionAfter`

- **In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
- **Call:** `int32_t rm_finite_distribution_after(size_t n, const double *p, const double *start, uint32_t steps, double *out, double *work, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | none (count) | the number of states | 1 or more |
  | `p` | `const double *` | none | the transition matrix | `n * n` finite numbers; not null; the caller owns it |
  | `start` | `const double *` | none | the chances at the start | `n` finite numbers; not null; the caller owns it |
  | `steps` | `uint32_t` | steps | the number of steps | a whole number, 0 or more |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for `n` values; the caller owns it |
  | `work` | `double *` | none | scratch memory for the function | not null; room for n values; the caller owns it; the content is not defined after the call |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with `n` values. The chances after `steps` are returned.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_distribution_after_f32(size_t n, const float *p, const float *start, uint32_t steps, float *out, float *work, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double p[] = {0.9, 0.1, 0.5, 0.5};
const double start[] = {1, 0};
double out[2] = {0};
double work[2] = {0};
int32_t status = rm_finite_distribution_after(2, p, start, 3, out, work, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 2; ++i) printf(i ? " %.15g" : "%.15g", out[i]);
printf("\n");
```

```text
0.844 0.156
```

- **Method:** Multiplies the start vector by the matrix power.

### `stationaryDistribution`

- **In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.
- **Call:** `int32_t rm_finite_stationary_distribution(size_t n, const double *p, double *out, double *work, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | none (count) | the number of states | 1 or more |
  | `p` | `const double *` | none | the transition matrix | `n * n` finite numbers; not null; the caller owns it |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for `n` values; the caller owns it |
  | `work` | `double *` | none | scratch memory for the function | not null; room for 2 * n * n + n values; the caller owns it; the content is not defined after the call |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with `n` values. The long-term chances are returned.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_stationary_distribution_f32(size_t n, const float *p, float *out, float *work, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double p[] = {0.9, 0.1, 0.5, 0.5};
double out[2] = {0};
double work[10] = {0};
int32_t status = rm_finite_stationary_distribution(2, p, out, work, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 2; ++i) printf(i ? " %.15g" : "%.15g", out[i]);
printf("\n");
```

```text
0.833333333333333 0.166666666666667
```

- **Method:** Solves the balance equations together with the rule that the chances sum to 1.

### `fundamentalMatrix`

- **In plain words:** Tells you how often the chain visits each transient state before it stops.
- **Call:** `int32_t rm_finite_fundamental_matrix(size_t t, const double *q, double *out, double *work, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `size_t` | none (count) | the number of transient states | 1 or more |
  | `q` | `const double *` | none | the transient matrix | `t * t` finite numbers; not null; the caller owns it |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for `t * t` values; the caller owns it |
  | `work` | `double *` | none | scratch memory for the function | not null; room for 2 * t * t values; the caller owns it; the content is not defined after the call |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with `t * t` values. The fundamental matrix is returned.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_fundamental_matrix_f32(size_t t, const float *q, float *out, float *work, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double q[] = {0.5, 0.25, 0.25, 0.5};
double out[4] = {0};
double work[8] = {0};
int32_t status = rm_finite_fundamental_matrix(2, q, out, work, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 4; ++i) printf(i ? " %.15g" : "%.15g", out[i]);
printf("\n");
```

```text
2.66666666666667 1.33333333333333 1.33333333333333 2.66666666666667
```

- **Method:** Inverts the identity matrix minus `q`.

### `expectedSteps`

- **In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.
- **Call:** `int32_t rm_finite_expected_steps(size_t t, const double *q, double *out, double *work, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `size_t` | none (count) | the number of transient states | 1 or more |
  | `q` | `const double *` | none | the transient matrix | `t * t` finite numbers; not null; the caller owns it |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for `t` values; the caller owns it |
  | `work` | `double *` | none | scratch memory for the function | not null; room for 2 * t * t + t values; the caller owns it; the content is not defined after the call |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with `t` values. The expected number of steps for each start state is returned.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_expected_steps_f32(size_t t, const float *q, float *out, float *work, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double q[] = {0.5, 0.25, 0.25, 0.5};
double out[2] = {0};
double work[10] = {0};
int32_t status = rm_finite_expected_steps(2, q, out, work, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 2; ++i) printf(i ? " %.15g" : "%.15g", out[i]);
printf("\n");
```

```text
4 4
```

- **Method:** Sums each row of the fundamental matrix.

### `absorptionProbabilities`

- **In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.
- **Call:** `int32_t rm_finite_absorption_probabilities(size_t t, size_t a, const double *q, const double *r, double *out, double *work, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `size_t` | none (count) | the number of transient states | 1 or more |
  | `a` | `size_t` | none (count) | the number of absorbing states | 1 or more |
  | `q` | `const double *` | none | the transient matrix | `t * t` finite numbers; not null; the caller owns it |
  | `r` | `const double *` | none | the exit matrix | `t * a` finite numbers; not null; the caller owns it |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for `t * a` values; the caller owns it |
  | `work` | `double *` | none | scratch memory for the function | not null; room for 3 * t * t values; the caller owns it; the content is not defined after the call |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with `t * a` values. The chances are returned.
- **Errors:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `int32_t rm_finite_absorption_probabilities_f32(size_t t, size_t a, const float *q, const float *r, float *out, float *work, rm_finite_error_detail *detail)`. It takes `float` where the first form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double q[] = {0.5, 0.25, 0.25, 0.5};
const double r[] = {0.25, 0.25};
double out[2] = {0};
double work[12] = {0};
int32_t status = rm_finite_absorption_probabilities(2, 1, q, r, out, work, NULL);
if (status != RM_FINITE_OK) return 1;
for (int i = 0; i < 2; ++i) printf(i ? " %.15g" : "%.15g", out[i]);
printf("\n");
```

```text
1 1
```

- **Method:** Multiplies the fundamental matrix by `r`.

### `is_leap_year`

- **In plain words:** Tells you whether a year has 366 days.
- **Call:** `int32_t rm_finite_is_leap_year(int32_t year, int32_t *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `year` | `int32_t` | year | the year to test | a whole number |
  | `out` | `int32_t *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `int32_t`, written to `*out`: 1 for a leap year, else 0.
- **Errors:** It never fails. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
int32_t a = 0, b = 0;
if (rm_finite_is_leap_year(2000, &a, NULL) != RM_FINITE_OK) return 1;
if (rm_finite_is_leap_year(1900, &b, NULL) != RM_FINITE_OK) return 1;
printf("%d %d\n", (int)a, (int)b);
```

```text
1 0
```

- **Method:** The rule of the Gregorian calendar with integer remainders.

### `days_between`

- **In plain words:** Tells you how many days there are from one date to another.
- **Call:** `int32_t rm_finite_days_between(int32_t start_year, uint32_t start_month, uint32_t start_day, int32_t end_year, uint32_t end_month, uint32_t end_day, int64_t *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `start_year` | `int32_t` | year | year of the start date | 1 to 9999 |
  | `start_month` | `uint32_t` | month | month of the start date | 1 to 12 |
  | `start_day` | `uint32_t` | day | day of the start date | a day that exists |
  | `end_year` | `int32_t` | year | year of the end date | 1 to 9999 |
  | `end_month` | `uint32_t` | month | month of the end date | 1 to 12 |
  | `end_day` | `uint32_t` | day | day of the end date | a day that exists |
  | `out` | `int64_t *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `int64_t`, written to `*out`. The whole number of days from the start date to the end date. It is negative when the end date comes first.
- **Errors:** A date does not exist (month 13, 30 February, year 0 or over 9999). The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
int64_t out = 0;
if (rm_finite_days_between(2024, 2, 28, 2024, 3, 1, &out, NULL) != RM_FINITE_OK) return 1;
printf("%lld\n", (long long)out);
```

```text
2
```

- **Method:** The difference of two day numbers, counted from 1 January of year 1.

### `day_count_factor`

- **In plain words:** Tells you what part of a year lies between two dates, by the rule that a bond or loan contract names.
- **Call:** `int32_t rm_finite_day_count_factor(int32_t start_year, uint32_t start_month, uint32_t start_day, int32_t end_year, uint32_t end_month, uint32_t end_day, int32_t convention, int32_t next_year, uint32_t next_month, uint32_t next_day, uint32_t frequency, double *out, int64_t *fraction, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `start_year` | `int32_t` | year | year of the start date | 1 to 9999 |
  | `start_month` | `uint32_t` | month | month of the start date | 1 to 12 |
  | `start_day` | `uint32_t` | day | day of the start date | a day that exists |
  | `end_year` | `int32_t` | year | year of the end date | 1 to 9999 |
  | `end_month` | `uint32_t` | month | month of the end date | 1 to 12 |
  | `end_day` | `uint32_t` | day | day of the end date | a day that exists |
  | `convention` | `int32_t` | none | 0 for 30/360 bond basis, 1 for 30E/360, 2 for Actual/360, 3 for Actual/365 fixed, 4 for Actual/364, 5 for Actual/Actual ISDA, 6 for Actual/Actual ICMA | 0 to 6 |
  | `next_year, next_month, next_day` | `int32_t`, `uint32_t`, `uint32_t` | date | next coupon date; read only for convention 6 | after the start date and not before the end date |
  | `frequency` | `uint32_t` | none (count a year) | coupons a year; read only for convention 6 | at least 1 for convention 6 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `fraction` | `int64_t *` | none | where the function writes the exact numerator and denominator | not null; room for 2 values; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`: the factor, in years. `fraction[0]` and `fraction[1]` hold the numerator and the denominator.
- **Errors:** A date does not exist, `end` is before `start`, or the ICMA data do not fit. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_day_count_factor_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
int64_t fraction[2] = {0};
if (rm_finite_day_count_factor(2024, 1, 1, 2024, 7, 1, 2, 0, 0, 0, 0, &out, fraction, NULL) != RM_FINITE_OK) return 1;
printf("%lld/%lld = %.15g\n", (long long)fraction[0], (long long)fraction[1], out);
```

```text
182/360 = 0.505555555555556
```

- **Method:** The rules of the article "Day count convention" of Wikipedia, as written in the task that added them.

### `bond_price`

- **In plain words:** Tells you what a bond is worth at a yield: the dirty price, the accrued interest and the clean price.
- **Call:** `int32_t rm_finite_bond_price(double face, double coupon_rate, uint32_t frequency, uint32_t periods, double redemption, double next_coupon_fraction, double yield_rate, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `face` | `double` | currency | face value (redemption base) | more than 0 |
  | `coupon_rate` | `double` | decimal | yearly coupon rate | at least 0 |
  | `frequency` | `uint32_t` | none (count a year) | coupons a year | at least 1 |
  | `periods` | `uint32_t` | none (count) | coupons left | at least 1 |
  | `redemption` | `double` | currency | redemption payment | at least 0 |
  | `next_coupon_fraction` | `double` | none | part of the first period that is left | more than 0, at most 1 |
  | `yield_rate` | `double` | decimal (0.06 = 6 %) | yearly yield, compounded `frequency` times a year | finite, more than `-frequency` |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 3 values; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with 3 values: the dirty price, the accrued interest and the clean price, in the currency of `face`.
- **Errors:** An input is outside its range, or the result is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_bond_price_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out[3] = {0};
if (rm_finite_bond_price(100, 0.05, 2, 10, 100, 1, 0.06, out, NULL) != RM_FINITE_OK) return 1;
printf("%.15g %.15g %.15g\n", out[0], out[1], out[2]);
```

```text
95.7348985816121 0 95.7348985816121
```

- **Method:** `P = sum of (F c / f) v^(w+i) for i = 0 to n-1, plus R v^(w+n-1)`, with `v = 1 / (1 + y / f)`.

### `bond_yield`

- **In plain words:** Tells you the yield that a given dirty price means.
- **Call:** `int32_t rm_finite_bond_yield(double dirty_price, double face, double coupon_rate, uint32_t frequency, uint32_t periods, double redemption, double next_coupon_fraction, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dirty_price` | `double` | currency | the dirty price of the bond | more than 0 |
  | `face` | `double` | currency | face value (redemption base) | more than 0 |
  | `coupon_rate` | `double` | decimal | yearly coupon rate | at least 0 |
  | `frequency` | `uint32_t` | none (count a year) | coupons a year | at least 1 |
  | `periods` | `uint32_t` | none (count) | coupons left | at least 1 |
  | `redemption` | `double` | currency | redemption payment | at least 0 |
  | `next_coupon_fraction` | `double` | none | part of the first period that is left | more than 0, at most 1 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The yearly yield as a decimal, compounded `frequency` times a year.
- **Errors:** An input is outside its range, or no yield gives the price. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_bond_yield_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
if (rm_finite_bond_yield(95.73489858161209, 100, 0.05, 2, 10, 100, 1, &out, NULL) != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0.06
```

- **Method:** Newton steps in `ln(1 + y / f)` inside a bracket, with bisection when a step leaves it.

### `bond_duration`

- **In plain words:** Tells you how much the price of a bond moves when the yield moves.
- **Call:** `int32_t rm_finite_bond_duration(double face, double coupon_rate, uint32_t frequency, uint32_t periods, double redemption, double next_coupon_fraction, double yield_rate, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `face` | `double` | currency | face value (redemption base) | more than 0 |
  | `coupon_rate` | `double` | decimal | yearly coupon rate | at least 0 |
  | `frequency` | `uint32_t` | none (count a year) | coupons a year | at least 1 |
  | `periods` | `uint32_t` | none (count) | coupons left | at least 1 |
  | `redemption` | `double` | currency | redemption payment | at least 0 |
  | `next_coupon_fraction` | `double` | none | part of the first period that is left | more than 0, at most 1 |
  | `yield_rate` | `double` | decimal (0.05 = 5 %) | yearly yield | finite, more than `-frequency` |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 4 values; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with 4 values: Macaulay duration and modified duration (years), convexity (years squared) and the price change for 1 basis point (currency).
- **Errors:** An input is outside its range, or the price or a result is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_bond_duration_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out[4] = {0};
if (rm_finite_bond_duration(100, 0.05, 2, 10, 100, 1, 0.05, out, NULL) != RM_FINITE_OK) return 1;
printf("%.15g %.15g %.15g %.15g\n", out[0], out[1], out[2], out[3]);
```

```text
4.4854327646226 4.37603196548547 22.6123221851306 -0.0437603196548547
```

- **Method:** Closed forms of the sums of `t v^t` and `t^2 v^t`, with series near a yield of 0.

### `zero_coupon_price`

- **In plain words:** Tells you what a bond without coupons is worth now.
- **Call:** `int32_t rm_finite_zero_coupon_price(double face, double yield_rate, uint32_t frequency, double years, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `face` | `double` | currency | the payment at the end | more than 0 |
  | `yield_rate` | `double` | decimal | yearly yield, compounded `frequency` times a year | more than `-frequency` |
  | `frequency` | `uint32_t` | none (count a year) | compounding periods a year | at least 1 |
  | `years` | `double` | years | time to payment | at least 0 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The price, in the currency of `face`.
- **Errors:** An input is outside its range, or the result is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_zero_coupon_price_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
if (rm_finite_zero_coupon_price(100, 0.04, 2, 5, &out, NULL) != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
82.0348299875155
```

- **Method:** `P = F (1 + y / f)^(-f t)`, computed with `ln_1p` and `exp`.

### `zero_coupon_yield`

- **In plain words:** Tells you the yield of a bond without coupons, from its price.
- **Call:** `int32_t rm_finite_zero_coupon_yield(double price, double face, uint32_t frequency, double years, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `price` | `double` | currency | the price now | more than 0 |
  | `face` | `double` | currency | the payment at the end | more than 0 |
  | `frequency` | `uint32_t` | none (count a year) | compounding periods a year | at least 1 |
  | `years` | `double` | years | time to payment | more than 0 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The yearly yield as a decimal, compounded `frequency` times a year.
- **Errors:** An input is outside its range, or the result is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_zero_coupon_yield_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
double out = 0;
if (rm_finite_zero_coupon_yield(82.03482998751552, 100, 2, 5, &out, NULL) != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0.04
```

- **Method:** `y = f ((F / P)^(1 / (f t)) - 1)`, computed with `ln` and `exp_m1`.

### `npv_dated`

- **In plain words:** Tells you what money paid at given times is worth now, when the times are in years.
- **Call:** `int32_t rm_finite_npv_dated(double rate, const double *amounts, const double *times, size_t count, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | yearly rate | finite, more than -1 |
  | `amounts` | `const double *` | currency | the amounts | at least 1, all finite; not null; the caller owns it |
  | `times` | `const double *` | years | years from today, one for each amount | finite, at least 0; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in `amounts` and in `times` | at least 1 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The present value, in the currency of the amounts.
- **Errors:** A rate, an amount or a time is outside its range, `times` has another length than `amounts`, or the sum is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_npv_dated_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double amounts[] = {-100, 110};
const double times[] = {0, 1};
double out = 0;
if (rm_finite_npv_dated(0.1, amounts, times, 2, &out, NULL) != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0
```

- **Method:** `sum of P_i (1 + rate)^(-t_i)`; the draft of `npv_dated` of an earlier task and the `present_value_at_times` of the task text are this one function.

### `irr_dated`

- **In plain words:** Tells you the yearly rate of return of money paid at given times in years.
- **Call:** `int32_t rm_finite_irr_dated(const double *amounts, const double *times, size_t count, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `amounts` | `const double *` | currency | the amounts | one amount above 0 and one below 0; not null; the caller owns it |
  | `times` | `const double *` | years | years from today, one for each amount | finite, at least 0; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in `amounts` and in `times` | at least 2 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The yearly rate as a decimal.
- **Errors:** The amounts have one sign, a slice is wrong, or the sum has no change of sign (`no rate found`; also when all the times are equal). The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_irr_dated_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double amounts[] = {-100, 110};
const double times[] = {0, 1};
double out = 0;
if (rm_finite_irr_dated(amounts, times, 2, &out, NULL) != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0.1
```

- **Method:** The root of `sum of P_i x^(-t_i)` in `x = 1 + rate`, scanned in `u = ln(1 + rate)` and refined to 1e-14 relative in `1 + rate`.

### `xnpv`

- **In plain words:** Tells you what money paid on given days is worth on the first day (the spreadsheet function XNPV).
- **Call:** `int32_t rm_finite_xnpv(double rate, const double *amounts, const int64_t *day_numbers, size_t count, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal (0.05 = 5 %) | yearly rate | finite, more than -1 |
  | `amounts` | `const double *` | currency | the amounts | not null; the caller owns it |
  | `day_numbers` | `const int64_t *` | day number | the day of each amount; only the differences to the first day count | none before the first; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in each array | at least 1 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The present value on the first day.
- **Errors:** An input is outside its range, a slice has the wrong length, a day is before the first day, or the sum is not finite. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_xnpv_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double amounts[] = {-100, 110};
const int64_t days[] = {0, 365};
double out = 0;
if (rm_finite_xnpv(0.1, amounts, days, 2, &out, NULL) != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0
```

- **Method:** `sum of P_i / (1 + rate)^((d_i - d_1) / 365)` (Microsoft support page of XNPV, via the task text).

### `xnpv_with`

- **In plain words:** Tells you the same as `xnpv`, with a year of another length.
- **Call:** `int32_t rm_finite_xnpv_with(double rate, const double *amounts, const int64_t *day_numbers, size_t count, double year_days, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal | yearly rate | finite, more than -1 |
  | `amounts` | `const double *` | currency | the amounts | not null; the caller owns it |
  | `day_numbers` | `const int64_t *` | day number | the day of each amount; only the differences to the first day count | none before the first; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in each array | at least 1 |
  | `year_days` | `double` | days | the length of a year | finite, more than 0 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The present value on the first day.
- **Errors:** As `xnpv`; also a `year_days` that is not more than 0. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_xnpv_with_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double amounts[] = {-100, 110};
const int64_t days[] = {0, 360};
double out = 0;
if (rm_finite_xnpv_with(0.1, amounts, days, 2, 360, &out, NULL) != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0
```

- **Method:** `sum of P_i / (1 + rate)^((d_i - d_1) / year_days)`.

### `xirr`

- **In plain words:** Tells you the yearly rate of return of money paid on given days (the spreadsheet function XIRR).
- **Call:** `int32_t rm_finite_xirr(const double *amounts, const int64_t *day_numbers, size_t count, double guess, double *out, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `amounts` | `const double *` | currency | the amounts | not null; the caller owns it |
  | `day_numbers` | `const int64_t *` | day number | the day of each amount; only the differences to the first day count | none before the first; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in each array | at least 2 |
  | `guess` | `double` | decimal | start of the search (0.1 is usual) | more than -1 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for 1 value; the caller owns it |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out`. The yearly rate as a decimal.
- **Errors:** The amounts have one sign, an input is wrong, or the sum has no change of sign (`no rate found`). The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_xirr_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double amounts[] = {-100, 110};
const int64_t days[] = {0, 365};
double out = 0;
if (rm_finite_xirr(amounts, days, 2, 0.1, &out, NULL) != RM_FINITE_OK) return 1;
printf("%.15g\n", out);
```

```text
0.1
```

- **Method:** The root of `xnpv`, with a solver of the crate; the page of Microsoft prints 0.373362535 for this example.

### `xirr_all`

- **In plain words:** Tells you every yearly rate of return in a range, when there may be more than one.
- **Call:** `int32_t rm_finite_xirr_all(const double *amounts, const int64_t *day_numbers, size_t count, double low, double high, double *out, size_t out_len, size_t *found, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `amounts` | `const double *` | currency | the amounts | not null; the caller owns it |
  | `day_numbers` | `const int64_t *` | day number | the day of each amount; only the differences to the first day count | none before the first; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in each array | at least 2 |
  | `low` | `double` | decimal | lowest rate to look at | at least -0.999999 and below `high` |
  | `high` | `double` | decimal | highest rate to look at | at most 1e6 |
  | `out` | `double *` | see Result | where the function writes the result | not null; room for `out_len` values; the caller owns it |
  | `out_len` | `size_t` | none (count) | room in `out` | at least the number of roots |
  | `found` | `size_t *` | none (count) | where the function writes the number of roots | not null; room for 1 value |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double` array `out` with the rates in rising order. `*found` is the number of roots.
- **Errors:** An input is wrong, or `out` is too short (`LengthMismatch`). The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_xirr_all_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double amounts[] = {-100, 110};
const int64_t days[] = {0, 365};
double out[8] = {0};
size_t found = 0;
if (rm_finite_xirr_all(amounts, days, 2, -0.5, 1, out, 8, &found, NULL) != RM_FINITE_OK) return 1;
printf("%zu %.15g\n", found, out[0]);
```

```text
1 0.1
```

- **Method:** Scan and refine as `xirr`.

### `xnpv_u`

- **In plain words:** Tells you `xnpv` with the uncertainty that comes from an uncertain rate and uncertain amounts.
- **Call:** `int32_t rm_finite_xnpv_u(double rate, double rate_std_dev, const double *amounts, const double *amount_std_devs, const int64_t *day_numbers, size_t count, double *out_value, double *out_std_dev, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `double` | decimal | yearly rate | finite, more than -1 |
  | `rate_std_dev` | `double` | decimal | standard deviation of the rate | finite, at least 0 |
  | `amounts` | `const double *` | currency | the amounts | not null; the caller owns it |
  | `amount_std_devs` | `const double *` | currency | standard deviation of each amount | finite, at least 0; not null; the caller owns it |
  | `day_numbers` | `const int64_t *` | day number | the day of each amount; only the differences to the first day count | none before the first; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in each array | at least 1 |
  | `out_value` | `double *` | see Result | where the function writes the value | not null |
  | `out_std_dev` | `double *` | see Result | where the function writes the standard deviation | not null |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out_value` (the present value) and `*out_std_dev` (its standard deviation).
- **Errors:** As `xnpv`; also a bad standard deviation or a wrong `grad` length. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_xnpv_u_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double amounts[] = {-100, 110};
const double sd[] = {1, 1};
const int64_t days[] = {0, 365};
double v = 0, s = 0;
if (rm_finite_xnpv_u(0.1, 0.01, amounts, sd, days, 2, &v, &s, NULL) != RM_FINITE_OK) return 1;
printf("%.15g %.15g\n", v, s);
```

```text
0 1.62877026065172
```

- **Method:** `dXNPV/drate = sum of -P_i t_i (1 + rate)^(-t_i - 1)`. This is the first-order form of `xnpv` and has no further uncertain form.

### `xirr_u`

- **In plain words:** Tells you `xirr` with the uncertainty that comes from uncertain amounts.
- **Call:** `int32_t rm_finite_xirr_u(const double *amounts, const double *amount_std_devs, const int64_t *day_numbers, size_t count, double guess, double *out_value, double *out_std_dev, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `amounts` | `const double *` | currency | the amounts | not null; the caller owns it |
  | `amount_std_devs` | `const double *` | currency | standard deviation of each amount | finite, at least 0; not null; the caller owns it |
  | `day_numbers` | `const int64_t *` | day number | the day of each amount; only the differences to the first day count | none before the first; not null; the caller owns it |
  | `count` | `size_t` | none (count) | number of values in each array | at least 2 |
  | `guess` | `double` | decimal | start of the search (0.1 is usual) | more than -1 |
  | `out_value` | `double *` | see Result | where the function writes the rate | not null |
  | `out_std_dev` | `double *` | see Result | where the function writes the standard deviation | not null |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `double`, written to `*out_value` (the rate) and `*out_std_dev` (its standard deviation).
- **Errors:** As `xirr`; also a zero slope at the root, a bad standard deviation or a wrong `grad` length. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Single precision:** `rm_finite_xirr_u_f32` takes `float` where this form takes `double`, and it writes `float` results.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double amounts[] = {-100, 110};
const double sd[] = {1, 1};
const int64_t days[] = {0, 365};
double v = 0, s = 0;
if (rm_finite_xirr_u(amounts, sd, days, 2, 0.1, &v, &s, NULL) != RM_FINITE_OK) return 1;
printf("%.15g %.15g\n", v, s);
```

```text
0.1 0.0148660687473185
```

- **Method:** The first-order form of `xirr`.

### `lp_solve`

- **In plain words:** Finds the best value of a linear goal, such as a profit, when the rows limit what you can do. It gives the answer in exact fractions, with the shadow price of each row.
- **What it does:** Finds the best value of a linear goal (for example a profit) when rows limit the choice. All variables are 0 or more. It also gives the shadow price of each row.
- **Signature:** `int32_t rm_finite_lp_solve(int32_t sense, size_t n, size_t m, const double *c, const double *a, const int32_t *relations, const double *b, int32_t *status, double *x, double *objective, double *slack, double *dual, double *reduced_cost, rm_finite_error_detail *detail)`
- **Inputs:** `sense` is 0 for maximize and 1 for minimize. `n` and `m` are 1 to 64. `c` has `n` values. `a` has `m * n` values, one flat row-major array. `relations` has `m` codes: -1 for <=, 0 for =, 1 for >=. `b` has `m` values. No pointer is null.
- **Result:** `status` is 0 (optimal), 1 (infeasible) or 2 (unbounded). Only when `status` is 0, the function writes `x` and `reduced_cost` (`n` values each), `slack` and `dual` (`m` values each) and `objective` (one value). The solve is exact; each double is the nearest one to the exact value.
- **Errors:** A bad `sense`, `n`, `m` or relation code, a null pointer, a number that is not finite, or an overflow of the exact numbers. The function returns a code that is not 0 and writes no result.
- **Exact form:** `rm_finite_lp_solve_exact` takes each fraction as an `int64_t` numerator array and an `int64_t` denominator array (`c_num`, `c_den`, ...) and writes the results into the arrays of one `rm_finite_lp_exact_out` struct. A result that does not fit in 64 bits is an error.
- **Step form:** `rm_finite_lp_solve_steps` calls your function for each tableau (phase, rows, cols, numerators, denominators, entering and leaving index, -1 for none). If your function returns a value that is not 0, the solve stops with an error code. The callback is C and must not unwind; a panic in the library is caught and returned as a code.
- **Float form:** the Rust function exists for `f64` only, so there is no `_f32` export.
- **Example:** The block is the body of `main`, after `#include "ricemath_finite_math.h"` and `#include <stdio.h>`.

```c
const double c[] = {3, 5};
const double a[] = {1, 0, 0, 2, 3, 2};
const double b[] = {4, 12, 18};
const int32_t rel[] = {-1, -1, -1};
int32_t st = -1;
double x[2], obj, sl[3], du[3], rc[2];
int32_t status = rm_finite_lp_solve(0, 2, 3, c, a, rel, b, &st, x, &obj, sl, du, rc, NULL);
if (status != RM_FINITE_OK || st != 0) return 1;
printf("%.15g %.15g %.15g %.15g\n", obj, x[0], x[1], du[1]);
```

```text
36 2 6 1.5
```

- **Method:** Two-phase simplex method with Bland's rule in exact fractions.

### `lp_solve_steps`

- **In plain words:** Solves the same problem as `lp_solve` and shows you every table of the work, so you can print each step as in a textbook.
- **Call:** `int32_t rm_finite_lp_solve_steps(int32_t sense, size_t n, size_t m, const int64_t *c_num, const int64_t *c_den, const int64_t *a_num, const int64_t *a_den, const int32_t *relations, const int64_t *b_num, const int64_t *b_den, rm_finite_lp_step_fn callback, void *user, int32_t *status, rm_finite_error_detail *detail)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sense` | `int32_t` | none | 0 for maximize, 1 for minimize | 0 or 1 |
  | `n, m` | `size_t` | none (count) | number of variables and of rows | 1 to 64 |
  | `c_num, c_den` | `const int64_t *` | none | the goal as fractions, `n` values each | denominators not 0 |
  | `a_num, a_den` | `const int64_t *` | none | the rows as fractions, `m * n` values each, row by row | denominators not 0 |
  | `relations` | `const int32_t *` | none | -1 for <=, 0 for =, 1 for >= for each row | `m` codes |
  | `b_num, b_den` | `const int64_t *` | none | the right-hand sides as fractions, `m` values each | denominators not 0 |
  | `callback` | `rm_finite_lp_step_fn` | none | called for each tableau; return 0 to go on, another value to stop | not null |
  | `user` | `void *` | none | passed to the callback | may be null |
  | `status` | `int32_t *` | none | 0 optimal, 1 infeasible, 2 unbounded | not null |
  | `detail` | `rm_finite_error_detail *` | none | where the function writes the error detail | may be null; then no detail is written |

- **Result:** `status` tells how the solve ended. Your callback gets each tableau before each pivot and once at the end (`entering` and `leaving` are -1 at the end).
- **Errors:** The same cases as `lp_solve`. The function returns a status code that is not 0. It does not write a valid result. Read `detail->field` and `detail->reason` to see the cause, and correct the input that `field` names. A null pointer for a required argument gives `RM_FINITE_NULL_POINTER`.
- **Example:** The block is a whole program.

```c
#include "ricemath_finite_math.h"
#include <stdio.h>

static int32_t show(void *user, int32_t phase, size_t rows, size_t cols, const int64_t *num, const int64_t *den, int64_t entering, int64_t leaving)
{
    (void)phase; (void)num; (void)den; (void)entering; (void)leaving;
    *(int *)user += 1;
    printf("tableau %zu x %zu\n", rows, cols);
    return 0;
}

int main(void)
{
    const int64_t c[] = {3, 2}, one[] = {1, 1};
    const int64_t a[] = {1, 1, 1, 3}, ad[] = {1, 1, 1, 1};
    const int32_t rel[] = {-1, -1};
    const int64_t b[] = {4, 6}, bd[] = {1, 1};
    int count = 0;
    int32_t st = -1;
    int32_t status = rm_finite_lp_solve_steps(0, 2, 2, c, one, a, ad, rel, b, bd, show, &count, &st, NULL);
    if (status != RM_FINITE_OK) return 1;
    printf("status %d, tableaux %d\n", (int)st, count);
    return 0;
}
```

```text
tableau 2 x 4
tableau 2 x 4
status 0, tableaux 2
```

- **Method:** As `lp_solve`.

## Errors

### Status codes

| Code | Constant | `rm_finite_status_name` | Meaning |
|---:|---|---|---|
| 0 | `RM_FINITE_OK` | `ok` | Success |
| 1 | `RM_FINITE_INVALID_INPUT` | `invalid_input` | An input is outside its domain |
| 2 | `RM_FINITE_LENGTH_MISMATCH` | `length_mismatch` | Wrong array length (not given by this version) |
| 3 | `RM_FINITE_SINGULAR` | `singular` | Singular matrix |
| 4 | `RM_FINITE_NO_VALUE` | `no_value` | No finite value |
| 5 | `RM_FINITE_NO_SOLUTION` | `no_solution` | No solution found |
| 6 | `RM_FINITE_NULL_POINTER` | `null_pointer` | A required pointer is null |
| 7 | `RM_FINITE_PANIC` | `panic` | The Rust call panicked |
| 8 | `RM_FINITE_UNKNOWN_ERROR` | `unknown_error` | An unrecognized Rust error |

Status 0 writes the result. Any other status leaves a scalar output unchanged;
output and work arrays have unspecified contents after failure. A schedule
writes `nper` records in period order. Each record has `number` (starting at 1),
`payment`, `interest`, `principal` and `balance`. Its last payment closes the
balance exactly. The f64 record has `double` fields; the f32 record has `float`
fields, with `number` a `uint32_t` in both.

A null required pointer is rejected with kind 6 and its argument position, including for a zero-length array.
A non-null pointer must be aligned and valid for the stated number of elements
in one allocation, with writable output and work storage. Initialize numeric
output and work arrays before the call (zero initialization is sufficient).
An output or work array must not overlap another array or scalar output of the
call. Input arrays may share read-only storage. These storage requirements are
the caller's responsibility; a non-null pointer does not prove valid storage.

### Error codes

Each computing function returns an `int32_t` that carries the error kind and
argument position. Details are written to caller storage in the same call;
the library stores no error.

- 0 is ok. Any other code is `kind + 256 * (position + 1)`.
- `kind` is the status number of the table above (1 to 8).
- `position` is the 0-based place of the argument among all C arguments of the
  function, output pointers included. When no argument applies, the position
  part is 0 and the code is the kind alone (singular, no value, no solution,
  panic, unknown error).
- A null pointer gives `6 + 256 * (position + 1)`; the null checks keep their order.
- There is no alias: the name that the core error (or the null or boundary check)
  gives is looked up in the argument list of the function. A name with no match
  gives position part 0.

Examples: `rm_finite_fv(-1, ...)` returns 257 (kind 1, `rate` is argument 0);
`rm_finite_fv` with `when` 9 returns 1281; with a null `out` it returns 1542;
`rm_finite_npv` with a null `values` returns 518; `rm_finite_solve` with a
singular matrix returns 3.

| Functions | Argument list (position 0, 1, 2, ...) |
|---|---|
| `rm_finite_fv`, `_pv`, `_pmt`, `_nper`, `_rate`, `_annuity_pv`, `_annuity_fv`, `_perpetuity`, `_sinking_fund_payment` | The named arguments in header order, then `when`, then `out` |
| `rm_finite_ipmt`, `rm_finite_ppmt` | `rate`, `per`, `nper`, `pv`, `fv`, `when`, `out` |
| Scalar functions without `when` (interest, depreciation, amortization scalars, growing annuity and perpetuity) | The named arguments in header order, then `out` |
| `rm_finite_npv` | `rate`, `values`, `count`, `out` |
| `rm_finite_irr` | `values`, `count`, `out` |
| `rm_finite_mirr` | `values`, `count`, `finance_rate`, `reinvest_rate`, `out` |
| Matrix, linear, Markov and absorbing functions | The header arguments before `detail`, for example `rm_finite_add`: `rows`, `cols`, `a`, `b`, `out` |
| `rm_finite_schedule` | `rate`, `nper`, `principal`, `out` |

Each argument list above is followed by `detail`, which is optional and never
contributes a null-pointer error.

To decode a code on any thread, call `int32_t rm_finite_error_kind(int32_t code)`
(`code & 255`), `const char *rm_finite_error_kind_name(int32_t code)` (the static
name of the kind, the same texts as `rm_finite_status_name`, else `unknown`) and
compute the position as `(code >> 8) - 1` when `code >= 256`. A code can pass
from one thread to another, so .NET async code and Java virtual threads cannot
read the wrong error.

The reason text is in the detail struct; the code alone carries kind and position.
The detail struct also has fields for `expected` and `found` counts.
The C boundary makes every array length itself, so a length mismatch does not
occur.

`const char *rm_finite_status_name(int32_t status)` returns the name in the status
table, or `unknown` for an unrecognized code. `const char *rm_finite_version(void)`
returns the Rust crate's version. Both return static nul-terminated strings;
do not free them.

The boundary catches unwinding Rust panics and returns status 7; no Rust unwind
crosses into C. An aborting panic or invalid pointer access cannot be recovered
by this mechanism. Output and work arrays remain unspecified after a panic.
The library has no state, so no mutable library state is shared between
threads. Callers must synchronize their own arrays if shared between threads.

### Error details

All 84 fallible functions take `rm_finite_error_detail *detail` last. Null is
allowed and never causes a null-pointer error. The four functions without this
argument are `rm_finite_error_kind`, `rm_finite_error_kind_name`,
`rm_finite_status_name` and `rm_finite_version`.

```c
typedef struct rm_finite_error_detail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} rm_finite_error_detail;
```

The size is 208 bytes. Offsets in bytes are:

| Member | Offset |
|---|---:|
| `code` | 0 |
| `set` | 4 |
| `expected` | 8 |
| `found` | 16 |
| `index` | 24 |
| `expected_value` | 32 |
| `found_value` | 40 |
| `field` | 48 |
| `reason` | 80 |

`code` is the full return code. A numeric detail is valid only when its bit in
`set` is set; otherwise its value is zero. The bits are:

| Constant | Bit value | Valid member |
|---|---:|---|
| `RM_FINITE_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_FINITE_DETAIL_FOUND` | 2 | `found` |
| `RM_FINITE_DETAIL_INDEX` | 4 | `index` |
| `RM_FINITE_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_FINITE_DETAIL_FOUND_VALUE` | 16 | `found_value` |

`field` and `reason` are nul-terminated UTF-8 strings. Text that exceeds a field
is truncated at a character boundary, leaving room for the terminator. The code
identifies the C argument position; `field` gives the name from the core error,
the argument name for a null pointer, or `when` for an invalid timing code.
A core name absent from the C argument list has no position part in the code.

| Error | Details supplied beyond `code` |
|---|---|
| `InvalidInput` | `field` and `reason` |
| `NoValue`, `NoSolution` | `reason` |
| `Singular` | None |
| `LengthMismatch` | `field`, `expected` and `found`, with their bits set |
| Null pointer | Argument name in `field`; `reason` is `the pointer is null` |
| Panic | `reason` is `the library had an internal error` |

`LengthMismatch` does not occur through C: the C layer makes each array length
from the dimensions (or count). Index and value bits are reserved for future
errors and are currently unset.

For every outcome with non-null `detail`, the library writes the whole struct
once and never reads its previous contents. Success writes all zero bytes,
clearing any previous failure. The caller need not initialize the struct.
Supply aligned, writable storage for one struct, with no overlap with another
argument. Use one struct per call in progress, including concurrent calls;
the library stores no error state and does not check overlap.

## Numbers with an uncertainty

`ricemath_finite_math_uncertain.h` includes the plain header, which is unchanged. It defines
`rm_measured` (`double value, std_dev`), `rm_measured_out` (adds `int32_t note`) and the `f32`
forms `rm_measured_f32` and `rm_measured_out_f32`. Each type has its own guard
(`RM_MEASURED_DEFINED`, `RM_MEASURED_OUT_DEFINED`, `RM_MEASURED_F32_DEFINED`,
`RM_MEASURED_OUT_F32_DEFINED`), so another ricemath header can define the same type.
Sizes are 16, 24, 8 and 12 bytes.

You must inspect `note` after each call with a measured output. 0 means nothing to report.
Else `note = kind + 256 * (input position + 1)`; kind 1 is `near_limit`, kind 2 is
`unavailable` (value and `std_dev` are NaN). A kind alone is a seam with no named input.
A call with a note returns status 0. `rm_finite_math_note_text(note)` returns a static text.
A negative, infinite or NaN `std_dev` gives status 16 (`RM_FINITE_INVALID_STD_DEV`) with the
input position, and no result memory changes.

### Side-by-side calls

Each in-scope function has two measured calls next to its plain call: `rm_finite_math_<name>_u`
(double) and `rm_finite_math_<name>_f32_u` (float). The arguments keep the order of the plain call.
Each real input becomes an `rm_measured` (value and `std_dev`, in the units of that input), and the
integer and `when` inputs do not change. The result is one `rm_measured_out`, and `detail` stays last.

| Plain call | Measured call |
|---|---|
| `rm_finite_simple_interest(principal, rate, time, &out, &detail)` | `rm_finite_math_simple_interest_u(principal, rate, time, &out, &detail)` |
| `rm_finite_fv(rate, nper, pmt, pv, when, &out, &detail)` | `rm_finite_math_fv_u(rate, nper, pmt, pv, when, &out, &detail)` |
| `rm_finite_ipmt(rate, per, nper, pv, fv, when, &out, &detail)` | `rm_finite_math_ipmt_u(rate, per, nper, pv, fv, when, &out, &detail)` |

The value has the bits of the plain call. The `std_dev` has the unit of the output. An exact input
has `std_dev` 0; when all inputs are exact, the output `std_dev` is 0 and `note` is 0.

### Example

This program calls the plain and the measured form, reads `note` after each measured call, and shows
an exact input, a near limit and an invalid `std_dev`.

```c
#include "ricemath_finite_math_uncertain.h"
#include <stdio.h>

int main(void)
{
    double plain = 0;
    rm_measured principal = { 1000.0, 0.0 };
    rm_measured rate = { 0.05, 0.01 };
    rm_measured years = { 2.0, 0.0 };
    rm_measured_out out;
    rm_finite_error_detail detail;
    int32_t status = rm_finite_simple_interest(1000.0, 0.05, 2.0, &plain, NULL);
    if (status != RM_FINITE_OK) {
        return 1;
    }
    status = rm_finite_math_simple_interest_u(principal, rate, years, &out, &detail);
    if (status != RM_FINITE_OK) {
        printf("error: code %d field %s\n", (int)status, detail.field);
        return 0;
    }
    printf("plain: %.15g\n", plain);
    printf("measured: %.15g +/- %.15g (units: the principal)\n", out.value, out.std_dev);
    printf("note: %s\n", rm_finite_math_note_text(out.note));

    years.value = 0.1;
    years.std_dev = 0.1;
    status = rm_finite_math_simple_interest_u(principal, rate, years, &out, &detail);
    if (status == RM_FINITE_OK && out.note != 0) {
        printf("note: %s at input %d\n", rm_finite_math_note_text(out.note), (int)(out.note >> 8) - 1);
    }
    rate.std_dev = -1.0;
    status = rm_finite_math_simple_interest_u(principal, rate, years, &out, &detail);
    printf("bad std_dev: code %d field %s\n", (int)status, detail.field);
    return 0;
}
```

```text
plain: 100
measured: 100 +/- 20 (units: the principal)
note: no note
note: near_limit at input 2
bad std_dev: code 528 field rate
```

### Warnings and unavailable outputs

A near-limit input gives status 0, the full result and `note` kind 1 with the position of the input.
An output that has no finite standard deviation returns `RM_FINITE_NO_VALUE` and changes no result
memory. All in-scope functions have one output, so a note of kind 2 (unavailable) is for outputs of
other functions. Any other nonzero status leaves `out` unchanged; a bad `std_dev` names `std_dev`.

### Lower-level form: correlated propagation (`_propagate`)

Each in-scope function has `rm_finite_<name>_propagate` and `rm_finite_<name>_propagate_f32`
in the optional header. The arguments are `value`, `std_dev` (the real inputs of the plain
call, in its order, one element per real input), an optional row-major `corr` (`NULL` is the
identity), the integer and `when` inputs of the plain call in their order, then the required
`out_value`, `out_std_dev`, `out_note`, the optional `out_grad` (the full gradient, also for an
exact input) and the optional `detail` last. `out_value` has the bits of the plain call.
`std_dev` is `sqrt(sum g[i] g[j] std_dev[i] std_dev[j] corr[i][j])`; all-exact inputs give 0.
A near-limit input gives status 0 and `out_note` kind 1. A result with no finite standard
deviation returns `RM_FINITE_NO_VALUE` and changes no result memory. A null required pointer
gives kind 6 with the position of the argument.

## Number types

The plain functions use `double`. Names ending in `_f32` take and return
`float` through caller-owned outputs. The existing float calculations keep their
native precision and behavior. For example:

```c
float small;
rm_finite_simple_interest_f32(100.0f, 0.5f, 2.0f, &small, NULL);
/* small = 100.0f */

double value;
rm_ratio principal = {100, 1}, rate = {1, 2}, time = {2, 1};
rm_finite_simple_interest_ratio(principal, rate, time, &value, NULL);
/* value = 100.0 */
rm_finite_simple_interest_i64(100, 1, 2, &value, NULL);
/* value = 200.0 */
```

`rm_ratio` stores a signed 64-bit numerator and denominator. Its denominator
must be nonzero; negative denominators are accepted. Each available ratio form
in the current index has a rounded `double` result. Fractions are rounded once
on input. An integral input must fit exactly in `double`, including a ratio
that reduces to an integer. Thus `9007199254740993` (2^53 + 1) returns an invalid
input error rather than silently changing to a different integer.

The `_i64` form takes `int64_t` for each real parameter and returns the same
result type as `_ratio`. It is needed because C converts an `int64_t` to
`double` without a message, even above 2^53. An `int32_t` converts to `_i64`
without loss. Counts and timing codes keep their existing types. The usual
status, argument position, optional error detail and unchanged scalar output
on failure rules apply. A float result above its finite range returns an error.

The index does not offer exact-result formulas for these C functions yet.
Exact-result forms, when indexed, require `rm_ratio` outputs and checked
64-bit numerator and denominator storage; they must never be substituted with
rounded outputs.

The following indexed forms are excluded from the present C binding:

`bond_duration`, `bond_price`, `bond_yield`, `extra_payment_effect`, `irr`, `irr_dated`, `is_row_stochastic`, `loan_compare`, `loan_summary`, `mirr`, `npv`, `npv_dated`, `savings_goal`, `simple_interest_batch`, `straight_line_batch`, `xnpv_dates`: the present C binding has no matching scalar result or caller work storage.

The complete form-by-form list, including forms disabled in the shared index,
is in [the C number-form table](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-number-forms.tsv).


### Pointer, size and timing types

`size_t` is used for array dimensions and counts. `uint32_t` is used for integer
periods, lifetimes, exponents and step counts. Time-value `nper` is a `T`, while
loan `nper` is a `uint32_t`. `is_row_stochastic` writes an `int32_t`: 1 for true,
0 for false. A false result is still a successful call.

Payment timing uses these `int32_t` codes. Any other code is invalid input.

| Code | Constant | Meaning |
|---:|---|---|
| 0 | `RM_FINITE_WHEN_END` | Payment at the end of each period |
| 1 | `RM_FINITE_WHEN_BEGIN` | Payment at the start of each period |

Time-value cash flows follow the sign rule: money paid and money received
have opposite signs. For example, a positive loan principal gives a negative
payment. Annuities use positive amounts. Inputs obey the rules of each function:
float inputs must be finite, and rates must be in the function's domain.

### Array lengths

Lengths below count elements, not bytes, and apply to both precisions. Matrices
use row order. The dimensions give the lengths, so `RM_FINITE_LENGTH_MISMATCH`
is not given by this version. There is no separate array-length argument for
matrix functions: the caller must provide the required storage. Dimension
arithmetic overflow or an excessive byte length gives invalid input.
The 12 matrix and Markov functions, three cash-flow functions and schedule need:

| C function | Input lengths | Output lengths | Work length |
|---|---|---|---|
| `rm_finite_npv` | `values`: `count` (at least 1) | `out`: 1 | None |
| `rm_finite_irr` | `values`: `count` (at least 2) | `out`: 1 | None |
| `rm_finite_mirr` | `values`: `count` (at least 2) | `out`: 1 | None |
| `rm_finite_add` | `a`, `b`: `rows * cols` | `out`: `rows * cols` | None |
| `rm_finite_multiply` | `a`: `m * k`; `b`: `k * p` | `out`: `m * p` | None |
| `rm_finite_power` | `a`: `n * n` | `out`: `n * n` | `2 * n * n` |
| `rm_finite_determinant` | `a`: `n * n` | `out`: 1 | `n * n` |
| `rm_finite_solve` | `a`: `n * n`; `b`: `n` | `x`: `n` | `n * n` |
| `rm_finite_inverse` | `a`: `n * n` | `out`: `n * n` | `n * n` |
| `rm_finite_is_row_stochastic` | `p`: `n * n` | `out`: 1 (`int32_t`) | None |
| `rm_finite_distribution_after` | `p`: `n * n`; `start`: `n` | `out`: `n` | `n` |
| `rm_finite_stationary_distribution` | `p`: `n * n` | `out`: `n` | `2 * n * n + n` |
| `rm_finite_fundamental_matrix` | `q`: `t * t` | `out`: `t * t` | `2 * t * t` |
| `rm_finite_expected_steps` | `q`: `t * t` | `out`: `t` | `2 * t * t + t` |
| `rm_finite_absorption_probabilities` | `q`: `t * t`; `r`: `t * a` | `out`: `t * a` | `3 * t * t` |
| `rm_finite_schedule` | No arrays | `out`: `nper` period records | None |

For absorbing chains, `t` is the number of transient states and `a` is the number
of absorbing states; `q` and `r` are the blocks of the canonical transition matrix.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/validation-report.json) has an entry for each function that has reference rows. The 42 functions of release 0.1 are in double and single precision; the bond, day count, dated cash flow and simplex functions are in double precision.
The 42 functions of release 0.1 have 3118 double-precision rows (348 error cases) and 3094 single-precision rows (395 error cases).
The reference is mpmath at 80 digits.
The largest error is 7.2 for double precision and 11.66 for single precision, both in `distribution_after`.
The unit is `eps * scale`, where `scale` is the condition scale of the case.

Each result of the C library has the same bits as the Rust result for the same inputs and precision.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md).

- The C library and its header are maintained in the repository, with this page. Build the library from a checkout.

## Help

To report a fault or ask a question, open an issue at https://github.com/ricemath/ricemath-finite-math/issues

`loan_compare_u`: not exported; the measured loan record form is available in Rust.
A C form requires a separate binding task.

## Technical notes

The C library uses `std` for the panic boundary. A `no_std` build of the C library for microcontrollers is not made yet.
The boundary catches unwinding Rust panics and returns status 7. An aborting panic or an invalid pointer cannot be recovered by this mechanism.
The library has no state, so no mutable library state is shared between threads. The gate checks that the header is valid C++11, runs `capi/tests/smoke.c` with the address and undefined-behaviour sanitizers, and runs the examples of this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
