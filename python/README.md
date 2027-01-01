# pyrmathfinitemath

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

`pyrmathfinitemath` is a Python package of ready-made calculations for money and for tables of numbers.
It helps with loans, savings, interest and the value of equipment.
It also helps with chances that change over time, such as the share of customers that move between shops.
You use it when you write a program and you want correct answers without writing the formulas yourself.
Students, teachers, and people who write business or finance software use it.
For example, you give it a loan of 10 000, a yearly rate of 6 % and 60 monthly payments.
It tells you the amount of each payment and how much interest you pay in total.
You do not need to know Rust.
The package uses the standard finite math formulas.
The sign rule and the `when` rule for payments agree with `numpy-financial`.
The sign rule says that money that you receive is positive, and money that you pay is negative.

## Install

```sh
pip install pyrmathfinitemath
```

- The newest release is 0.1.1 (2026-12-11) on PyPI.
- The package needs Python 3.11 or newer.
- Wheels are built for Linux x86_64 and aarch64, with glibc (manylinux) or musl (musllinux).
- Wheels are also built for macOS x86_64 and arm64, and for Windows x86_64.
- A wheel has no runtime dependency.

Then import the package in your program:

```python
import pyrmathfinitemath as fm
```

See also [Install](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/python-install.md),
[Wheels](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/python-wheels.md) and
[Python notes](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/python-notes.md).
For a build from source, see the [Python guide](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/python.md).

Try it in a notebook: [first steps on Google Colab](https://colab.research.google.com/github/ricemath/ricemath-finite-math/blob/main/notebooks/first_steps.ipynb).

### Platforms and packages

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 and later) | wheel (abi3) | on PyPI |
| Other platforms with Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheel built with the `free-threaded` feature | built by the `freethreaded` job, not on PyPI |

## Quick start

This program calculates a monthly loan payment, a net present value and an internal rate of return.

```python
import pyrmathfinitemath as fm

payment = fm.pmt(0.05 / 12, 360, 200000, 0)
print(f"monthly payment: {payment:.2f}")
print(f"net present value: {fm.npv(0.08, [-100, 39, 59, 55, 20]):.2f}")
print(f"internal rate of return: {fm.irr([-100, 39, 59, 55, 20]):.4f}")
```

Output:

```text
monthly payment: -1073.64
net present value: 45.06
internal rate of return: 0.2809
```

A calculation that fails raises an error.
This program gives a rate of -1, which is not allowed, and reads the error.

```python
import pyrmathfinitemath as fm

try:
    fm.pmt(-1, 12, 1000, 0)
except fm.InvalidInputError as error:
    print(error.status, error.status_name, error.name)
    print(error.reason)
```

Output:

```text
1 invalid_input rate
must be finite and greater than -1
```

## Functions

Each function has its own section below. Each name in the table links to its section.
Each function also has an `_f32` form, for example `fv_f32`.

| Group | Functions |
|---|---|
| Time value of money | [`fv`](#fv), [`pv`](#pv), [`pmt`](#pmt), [`nper`](#nper), [`rate`](#rate), [`ipmt`](#ipmt), [`ppmt`](#ppmt) |
| Interest and rates | [`simple_interest`](#simple_interest), [`compound_amount`](#compound_amount), [`continuous_amount`](#continuous_amount), [`effective_rate`](#effective_rate), [`nominal_rate`](#nominal_rate), [`time_to_multiple`](#time_to_multiple) |
| Annuities and perpetuities | [`annuity_pv`](#annuity_pv), [`annuity_fv`](#annuity_fv), [`growing_annuity_pv`](#growing_annuity_pv), [`perpetuity`](#perpetuity), [`growing_perpetuity`](#growing_perpetuity), [`sinking_fund_payment`](#sinking_fund_payment) |
| Depreciation | [`straight_line`](#straight_line), [`declining_balance`](#declining_balance), [`double_declining_balance`](#double_declining_balance), [`sum_of_years_digits`](#sum_of_years_digits) |
| Whole loan and savings tasks | [`loan_summary`](#loan_summary), [`loan_compare`](#loan_compare), [`extra_payment_effect`](#extra_payment_effect), [`savings_goal`](#savings_goal) |
| Loan tables and cash flows | [`balance_after`](#balance_after), [`total_interest`](#total_interest), [`total_paid`](#total_paid), [`schedule`](#schedule), [`npv`](#npv), [`irr`](#irr), [`mirr`](#mirr) |
| Cash flows on dates | [`npv_dated`](#npv_dated), [`irr_dated`](#irr_dated), [`xnpv`](#xnpv), [`xnpv_with`](#xnpv_with), [`xirr`](#xirr), [`xirr_all`](#xirr_all), [`xnpv_u`](#xnpv_u), [`xirr_u`](#xirr_u) |
| Matrices and Markov chains | [`add`](#add), [`multiply`](#multiply), [`power`](#power), [`determinant`](#determinant), [`solve`](#solve), [`inverse`](#inverse), [`is_row_stochastic`](#is_row_stochastic), [`distribution_after`](#distribution_after), [`stationary_distribution`](#stationary_distribution), [`fundamental_matrix`](#fundamental_matrix), [`expected_steps`](#expected_steps), [`absorption_probabilities`](#absorption_probabilities) |
| Linear programming | [`lp_solve`](#lp_solve), [`lp_solve_exact`](#lp_solve_exact), [`lp_solve_steps`](#lp_solve_steps) |

- Set the time of each payment with `When.END` (the default) or `When.BEGIN`.
- Give a matrix as a flat sequence in row order.
- Each example below starts with `import pyrmathfinitemath as fm`. It rounds the printed numbers to 4 places (2 places in the loan table).
- A date can be a `datetime.date`, a `datetime.datetime` (the time of day is cut to its day) or a whole day number. The C library takes day numbers; only the days after the first day count.
- Money that you receive is positive. Money that you pay is negative.

### `fv`

- **In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
- **Call:** `fm.fv(rate: float, nper: float, pmt: float, pv: float, when: int = 0) -> float`. `fv_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `nper` | `float` | periods | number of periods | finite, 0 or more |
| `pmt` | `float` | your currency | payment in each period, in your currency | finite |
| `pv` | `float` | your currency | amount at the start, in your currency | finite |
| `when` | `int` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The future value, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite, `rate` is -1 or less, or `nper` is below 0. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.fv(0.05 / 12, 60, -100, 0), 4))
```

Output:

```text
6800.6083
```

- **Method:** Closed form of compound growth, with a stable form when the rate is near 0.

### `pv`

- **In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
- **Call:** `fm.pv(rate: float, nper: float, pmt: float, fv: float, when: int = 0) -> float`. `pv_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `nper` | `float` | periods | number of periods | finite, 0 or more |
| `pmt` | `float` | your currency | payment in each period | finite |
| `fv` | `float` | your currency | amount at the end | finite |
| `when` | `int` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The present value, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite, `rate` is -1 or less, or `nper` is below 0. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.pv(0.05 / 12, 60, -100, 0), 4))
```

Output:

```text
5299.0706
```

- **Method:** Closed form of discounting, with a stable form when the rate is near 0.

### `pmt`

- **In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
- **Call:** `fm.pmt(rate: float, nper: float, pv: float, fv: float, when: int = 0) -> float`. `pmt_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `nper` | `float` | periods | number of periods | finite, greater than 0 |
| `pv` | `float` | your currency | amount at the start | finite |
| `fv` | `float` | your currency | amount at the end | finite |
| `when` | `int` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The payment in each period, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.pmt(0.05 / 12, 360, 200000, 0), 4))
```

Output:

```text
-1073.6432
```

- **Method:** Solves the time value of money equation for the payment.

### `nper`

- **In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
- **Call:** `fm.nper(rate: float, pmt: float, pv: float, fv: float, when: int = 0) -> float`. `nper_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `pmt` | `float` | your currency | payment in each period | finite |
| `pv` | `float` | your currency | amount at the start | finite |
| `fv` | `float` | your currency | amount at the end | finite |
| `when` | `int` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The number of periods. It can have a fraction.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite or `rate` is -1 or less. | Give inputs in the limits of the table above. |
| `NoValueError` | The formula has no finite result when the payment is 0 at a rate of 0, or when the logarithm has no real answer. | Change the inputs so that the result is a finite number. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.nper(0.05 / 12, -200, 10000, 0), 4))
```

Output:

```text
56.1843
```

- **Method:** Solves the time value of money equation for the number of periods with a logarithm.

### `rate`

- **In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
- **Call:** `fm.rate(nper: float, pmt: float, pv: float, fv: float, when: int = 0) -> float`. `rate_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nper` | `float` | periods | number of periods | finite, greater than 0 |
| `pmt` | `float` | your currency | payment in each period | finite |
| `pv` | `float` | your currency | amount at the start | finite |
| `fv` | `float` | your currency | amount at the end | finite |
| `when` | `int` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The rate for one period, as a decimal.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite or `nper` is 0 or below. | Give inputs in the limits of the table above. |
| `NoSolutionError` | An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root. | Give other inputs or check their signs. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.rate(60, -200, 10000, 0), 4))
```

Output:

```text
0.0062
```

- **Method:** Searches for the root of the time value of money equation on a grid, then refines it.

### `ipmt`

- **In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
- **Call:** `fm.ipmt(rate: float, per: int, nper: float, pv: float, fv: float, when: int = 0) -> float`. `ipmt_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `per` | `int` | periods | the payment number | a whole number from 1 to `nper` |
| `nper` | `float` | periods | number of periods | finite, greater than 0 |
| `pv` | `float` | your currency | loan amount | finite |
| `fv` | `float` | your currency | amount left at the end | finite |
| `when` | `int` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The interest part of payment number `per`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.ipmt(0.05 / 12, 1, 360, 200000, 0), 4))
```

Output:

```text
-833.3333
```

- **Method:** Takes the balance before the payment and multiplies it by the rate.

### `ppmt`

- **In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
- **Call:** `fm.ppmt(rate: float, per: int, nper: float, pv: float, fv: float, when: int = 0) -> float`. `ppmt_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `per` | `int` | periods | the payment number | a whole number from 1 to `nper` |
| `nper` | `float` | periods | number of periods | finite, greater than 0 |
| `pv` | `float` | your currency | loan amount | finite |
| `fv` | `float` | your currency | amount left at the end | finite |
| `when` | `int` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The principal part of payment number `per`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.ppmt(0.05 / 12, 1, 360, 200000, 0), 4))
```

Output:

```text
-240.3099
```

- **Method:** Takes the whole payment and subtracts the interest part.

### `simple_interest`

- **In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
- **Call:** `fm.simple_interest(principal: float, rate: float, time: float) -> float`. `simple_interest_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `float` | your currency | starting amount | finite |
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per time unit | finite |
| `time` | `float` | years | number of time units | finite, 0 or more |

- **Result:** `float` (a Python `float`). The interest earned, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite or `time` is below 0. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.simple_interest(1000, 0.05, 3), 4))
```

Output:

```text
150.0
```

- **Method:** Multiplies principal, rate and time.

### `compound_amount`

- **In plain words:** Tells you how much money you have after interest is added to the amount again and again.
- **Call:** `fm.compound_amount(principal: float, annual_rate: float, periods_per_year: int, years: float) -> float`. `compound_amount_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `float` | your currency | starting amount | finite |
| `annual_rate` | `float` | decimal (0.05 = 5 %) | decimal yearly rate | finite |
| `periods_per_year` | `int` | count | how many times a year interest is added | a whole number, 1 or more |
| `years` | `float` | years | time in years | finite, 0 or more |

- **Result:** `float` (a Python `float`). The total amount, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.compound_amount(1000, 0.05, 12, 3), 4))
```

Output:

```text
1161.4722
```

- **Method:** Raises the growth factor of one period to the number of periods.

### `continuous_amount`

- **In plain words:** Tells you how much money you have when interest is added at every moment.
- **Call:** `fm.continuous_amount(principal: float, annual_rate: float, years: float) -> float`. `continuous_amount_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `float` | your currency | starting amount | finite |
| `annual_rate` | `float` | decimal (0.05 = 5 %) | decimal yearly rate | finite |
| `years` | `float` | years | time in years | finite, 0 or more |

- **Result:** `float` (a Python `float`). The total amount, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite or `years` is below 0. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.continuous_amount(1000, 0.05, 3), 4))
```

Output:

```text
1161.8342
```

- **Method:** Multiplies the principal by the exponential of rate times years.

### `effective_rate`

- **In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.
- **Call:** `fm.effective_rate(nominal_rate: float, periods_per_year: int) -> float`. `effective_rate_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal_rate` | `float` | decimal (0.05 = 5 %) | the quoted decimal yearly rate | finite |
| `periods_per_year` | `int` | count | how many times a year interest is added | a whole number, 1 or more |

- **Result:** `float` (a Python `float`). The effective yearly rate, as a decimal.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.effective_rate(0.12, 12), 4))
```

Output:

```text
0.1268
```

- **Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### `nominal_rate`

- **In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
- **Call:** `fm.nominal_rate(effective_rate: float, periods_per_year: int) -> float`. `nominal_rate_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effective_rate` | `float` | decimal (0.05 = 5 %) | the real decimal yearly rate | finite, greater than -1 |
| `periods_per_year` | `int` | count | how many times a year interest is added | a whole number, 1 or more |

- **Result:** `float` (a Python `float`). The quoted yearly rate, as a decimal.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `effective_rate` is not finite or is -1 or less or `periods_per_year` is 0. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.nominal_rate(0.1268, 12), 4))
```

Output:

```text
0.12
```

- **Method:** Takes the root of the growth factor and scales the result.

### `time_to_multiple`

- **In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.
- **Call:** `fm.time_to_multiple(rate: float, multiple: float) -> float`. `time_to_multiple_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per time unit | finite, greater than -1 |
| `multiple` | `float` | count | the growth factor you want (2 means double) | finite, greater than 0 |

- **Result:** `float` (a Python `float`). The time, in the time unit of the rate.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `rate` is not finite or is -1 or less or `multiple` is not finite or is 0 or below. | Give inputs in the limits of the table above. |
| `NoValueError` | The formula has no finite result when `rate` is 0. | Change the inputs so that the result is a finite number. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.time_to_multiple(0.07, 2), 4))
```

Output:

```text
10.2448
```

- **Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

### `annuity_pv`

- **In plain words:** Tells you what a series of equal payments is worth today.
- **Call:** `fm.annuity_pv(rate: float, nper: float, payment: float, when: When = ...) -> float`. `annuity_pv_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `nper` | `float` | periods | number of payments | finite, 0 or more |
| `payment` | `float` | your currency | amount of each payment | finite |
| `when` | `When` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The present value, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite, `rate` is -1 or less, or `nper` is below 0. | Give inputs in the limits of the table above. |
| `NoValueError` | The formula has no finite result when the result is too large. | Change the inputs so that the result is a finite number. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.annuity_pv(0.05, 10, 1000), 4))
```

Output:

```text
7721.7349
```

- **Method:** Sums the discounted payments with a closed form.

### `annuity_fv`

- **In plain words:** Tells you how much a series of equal payments grows to by the end.
- **Call:** `fm.annuity_fv(rate: float, nper: float, payment: float, when: When = ...) -> float`. `annuity_fv_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `nper` | `float` | periods | number of payments | finite, 0 or more |
| `payment` | `float` | your currency | amount of each payment | finite |
| `when` | `When` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The future value, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite, `rate` is -1 or less, or `nper` is below 0. | Give inputs in the limits of the table above. |
| `NoValueError` | The formula has no finite result when the result is too large. | Change the inputs so that the result is a finite number. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.annuity_fv(0.05, 10, 1000), 4))
```

Output:

```text
12577.8925
```

- **Method:** Sums the grown payments with a closed form.

### `growing_annuity_pv`

- **In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.
- **Call:** `fm.growing_annuity_pv(rate: float, growth: float, nper: float, payment: float) -> float`. `growing_annuity_pv_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `growth` | `float` | decimal (0.05 = 5 %) | decimal growth of the payment per period | finite, greater than -1 |
| `nper` | `float` | periods | number of payments | finite, 0 or more |
| `payment` | `float` | your currency | the first payment | finite |

- **Result:** `float` (a Python `float`). The present value, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. | Give inputs in the limits of the table above. |
| `NoValueError` | The formula has no finite result when the result is not finite. | Change the inputs so that the result is a finite number. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.growing_annuity_pv(0.07, 0.03, 10, 1000), 4))
```

Output:

```text
7920.5265
```

- **Method:** Sums the discounted growing payments with a closed form.

### `perpetuity`

- **In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
- **Call:** `fm.perpetuity(rate: float, payment: float, when: When = ...) -> float`. `perpetuity_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than 0 |
| `payment` | `float` | your currency | amount of each payment | finite |
| `when` | `When` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The present value, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite or `rate` is -1 or less. | Give inputs in the limits of the table above. |
| `NoValueError` | The formula has no finite result when `rate` is 0 or below. | Change the inputs so that the result is a finite number. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.perpetuity(0.05, 100), 4))
```

Output:

```text
2000.0
```

- **Method:** Divides the payment by the rate.

### `growing_perpetuity`

- **In plain words:** Tells you what a never-ending payment that grows each period is worth today.
- **Call:** `fm.growing_perpetuity(rate: float, growth: float, payment: float) -> float`. `growing_perpetuity_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `growth` | `float` | decimal (0.05 = 5 %) | decimal growth per period | finite, greater than -1; less than `rate` |
| `payment` | `float` | your currency | the first payment | finite |

- **Result:** `float` (a Python `float`). The present value, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite or `rate` or `growth` is -1 or less. | Give inputs in the limits of the table above. |
| `NoValueError` | The formula has no finite result when `rate` is not above `growth`. | Change the inputs so that the result is a finite number. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.growing_perpetuity(0.07, 0.03, 100), 4))
```

Output:

```text
2500.0
```

- **Method:** Divides the first payment by the rate minus the growth.

### `sinking_fund_payment`

- **In plain words:** Tells you how much to save in each period to reach a target amount.
- **Call:** `fm.sinking_fund_payment(rate: float, nper: float, future_value: float, when: When = ...) -> float`. `sinking_fund_payment_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `nper` | `float` | periods | number of payments | finite, greater than 0 |
| `future_value` | `float` | your currency | the target amount | finite |
| `when` | `When` | none | When each payment falls: `When.END` or `When.BEGIN` (default `When.END`) | none |

- **Result:** `float` (a Python `float`). The payment in each period, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.sinking_fund_payment(0.05, 10, 10000), 4))
```

Output:

```text
795.0457
```

- **Method:** Divides the target by the growth factor of an annuity.

### `straight_line`

- **In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.
- **Call:** `fm.straight_line(cost: float, salvage: float, life: int) -> float`. `straight_line_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `float` | your currency | price of the asset | finite, greater than 0 |
| `salvage` | `float` | your currency | value at the end of life | finite, from 0 to `cost` |
| `life` | `int` | periods | number of periods | a whole number, 1 or more |

- **Result:** `float` (a Python `float`). The depreciation of one period, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.straight_line(10000, 1000, 5), 4))
```

Output:

```text
1800.0
```

- **Method:** Subtracts the salvage from the cost and divides by the life.

### `declining_balance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
- **Call:** `fm.declining_balance(cost: float, salvage: float, life: int, period: int) -> float`. `declining_balance_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `float` | your currency | price of the asset | finite, greater than 0 |
| `salvage` | `float` | your currency | value at the end of life | finite, from 0 to `cost` |
| `life` | `int` | periods | number of periods | a whole number, 1 or more |
| `period` | `int` | periods | the period you ask about | a whole number from 1 to `life` |

- **Result:** `float` (a Python `float`). The depreciation of that period, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.declining_balance(10000, 1000, 5, 1), 4))
```

Output:

```text
3690.4266
```

- **Method:** Uses the fixed rate that takes the cost down to the salvage.

### `double_declining_balance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
- **Call:** `fm.double_declining_balance(cost: float, salvage: float, life: int, period: int) -> float`. `double_declining_balance_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `float` | your currency | price of the asset | finite, greater than 0 |
| `salvage` | `float` | your currency | value at the end of life | finite, from 0 to `cost` |
| `life` | `int` | periods | number of periods | a whole number, 1 or more |
| `period` | `int` | periods | the period you ask about | a whole number from 1 to `life` |

- **Result:** `float` (a Python `float`). The depreciation of that period, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.double_declining_balance(10000, 1000, 5, 1), 4))
```

Output:

```text
4000.0
```

- **Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

### `sum_of_years_digits`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.
- **Call:** `fm.sum_of_years_digits(cost: float, salvage: float, life: int, period: int) -> float`. `sum_of_years_digits_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `float` | your currency | price of the asset | finite, greater than 0 |
| `salvage` | `float` | your currency | value at the end of life | finite, from 0 to `cost` |
| `life` | `int` | periods | number of periods | a whole number, 1 or more |
| `period` | `int` | periods | the period you ask about | a whole number from 1 to `life` |

- **Result:** `float` (a Python `float`). The depreciation of that period, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.sum_of_years_digits(10000, 1000, 5, 1), 4))
```

Output:

```text
3000.0
```

- **Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

### `balance_after`

- **In plain words:** Tells you how much you still owe on a loan after some payments.
- **Call:** `fm.balance_after(rate: float, nper: int, principal: float, k: int) -> float`. `balance_after_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `nper` | `int` | periods | number of payments | a whole number, 1 or more |
| `principal` | `float` | your currency | loan amount | finite |
| `k` | `int` | periods | the number of payments made | a whole number from 0 to `nper` |

- **Result:** `float` (a Python `float`). The balance, in your currency. It is 0 when `k` equals `nper`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.balance_after(0.05 / 12, 360, 200000, 12), 4))
```

Output:

```text
197049.2693
```

- **Method:** Uses a closed form for the balance of a level-payment loan.

### `total_interest`

- **In plain words:** Tells you how much interest you pay over the whole life of a loan.
- **Call:** `fm.total_interest(rate: float, nper: int, principal: float) -> float`. `total_interest_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `nper` | `int` | periods | number of payments | a whole number, 1 or more |
| `principal` | `float` | your currency | loan amount | finite |

- **Result:** `float` (a Python `float`). The total interest, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.total_interest(0.05 / 12, 360, 200000), 4))
```

Output:

```text
186511.5686
```

- **Method:** Multiplies the level payment by `nper` and subtracts the principal.

### `total_paid`

- **In plain words:** Tells you the total of all payments of a loan.
- **Call:** `fm.total_paid(rate: float, nper: int, principal: float) -> float`. `total_paid_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `nper` | `int` | periods | number of payments | a whole number, 1 or more |
| `principal` | `float` | your currency | loan amount | finite |

- **Result:** `float` (a Python `float`). The sum of all payments, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.total_paid(0.05 / 12, 360, 200000), 4))
```

Output:

```text
386511.5686
```

- **Method:** Multiplies the level payment by `nper`.

### `schedule`

- **In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
- **Call:** `fm.schedule(rate: float, nper: int, principal: float) -> list[Period]`. `schedule_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per period | finite, greater than -1 |
| `nper` | `int` | periods | number of payments | a whole number, 1 or more |
| `principal` | `float` | your currency | loan amount | finite |

- **Result:** `list[Period]`. It has one `Period` for each payment. A `Period` is a frozen dataclass. Its fields are `number` (the payment number, from 1), `payment`, `interest`, `principal` and `balance` (what you still owe after the payment), all in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

for p in fm.schedule(0.01, 3, 1000):
    print(
        p.number,
        round(p.payment, 2),
        round(p.interest, 2),
        round(p.principal, 2),
        round(p.balance, 2),
    )
```

Output:

```text
1 340.02 10.0 330.02 669.98
2 340.02 6.7 333.32 336.66
3 340.02 3.37 336.66 0.0
```

- **Method:** Computes the level payment, then steps through the periods one by one.

### `npv`

- **In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
- **Call:** `fm.npv(rate: float, values: Sequence[float]) -> float`. `npv_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal (0.05 = 5 %) | decimal rate per step | finite, greater than -1 |
| `values` | `Sequence[float]` | none | the amounts | at least one, all finite |

- **Result:** `float` (a Python `float`). The net present value, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.npv(0.08, [-100, 39, 59, 55, 20]), 4))
```

Output:

```text
45.0555
```

- **Method:** Divides each amount by the growth factor of its time step and adds them.

### `irr`

- **In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.
- **Call:** `fm.irr(values: Sequence[float]) -> float`. `irr_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `Sequence[float]` | none | the amounts | at least two, all finite, with both a negative and a positive amount |

- **Result:** `float` (a Python `float`). The internal rate of return per time step, as a decimal.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | Fewer than two amounts or an amount is not finite. | Give inputs in the limits of the table above. |
| `NoSolutionError` | Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root. | Give other inputs or check their signs. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.irr([-100, 39, 59, 55, 20]), 4))
```

Output:

```text
0.2809
```

- **Method:** Searches for the rate where the net present value is 0.

### `mirr`

- **In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
- **Call:** `fm.mirr(values: Sequence[float], finance_rate: float, reinvest_rate: float) -> float`. `mirr_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `Sequence[float]` | none | the amounts | at least two, all finite, with both signs |
| `finance_rate` | `float` | decimal (0.05 = 5 %) | decimal rate that you pay on money you borrow | finite, greater than -1 |
| `reinvest_rate` | `float` | decimal (0.05 = 5 %) | decimal rate that you earn on gains | finite, greater than -1 |

- **Result:** `float` (a Python `float`). The modified internal rate of return per time step.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. | Give inputs in the limits of the table above. |
| `NoSolutionError` | Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign. | Give other inputs or check their signs. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.mirr([-100, 39, 59, 55, 20], 0.1, 0.12), 4))
```

Output:

```text
0.2044
```

- **Method:** Compares the grown receipts with the discounted payments and takes a root.

### `npv_dated`

- **In plain words:** Tells you what cash flows are worth today when each time is given in years.
- **Call:** `fm.npv_dated(rate: float, amounts: Sequence[float], times: Sequence[float]) -> float`. `npv_dated_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal per year | rate per year | finite, greater than -1 |
| `amounts` | `Sequence[float]` | none | the amounts | at least one, all finite |
| `times` | `Sequence[float]` | years | the time of each amount | same length as `amounts` |

- **Result:** `float`. The present value, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError`, `LengthMismatchError` | `rate` is not finite or is -1 or less, an input is not finite. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.npv_dated(0.09, [-100, 110], [0.0, 1.0]), 4))
```

Output:

```text
0.9174
```

- **Method:** Divides each amount by the growth factor for its time in years and adds them.

### `irr_dated`

- **In plain words:** Tells you the yearly rate at which cash flows with times in years have the value 0.
- **Call:** `fm.irr_dated(amounts: Sequence[float], times: Sequence[float]) -> float`. `irr_dated_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `amounts` | `Sequence[float]` | none | the amounts | one positive and one negative at least |
| `times` | `Sequence[float]` | years | the time of each amount | same length as `amounts` |

- **Result:** `float`. The rate per year, as a decimal (the root nearest to 0).
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError`, `NoSolutionError` | An amount or time is not finite, or the amounts do not have both signs (`NoSolutionError`). | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.irr_dated([-100, 110], [0.0, 1.0]), 4))
```

Output:

```text
0.1
```

- **Method:** Searches for the rate at which the present value is 0.

### `xnpv`

- **In plain words:** Tells you what cash flows on dates are worth on the first date (the XNPV of a spreadsheet; a year has 365 days).
- **Call:** `fm.xnpv(rate: float, amounts: Sequence[float], dates: Sequence[int | date]) -> float`. `xnpv_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal per year | rate per year | finite, greater than -1 |
| `amounts` | `Sequence[float]` | none | the amounts | at least one, all finite |
| `dates` | `Sequence[int | date]` | day | the day of each amount | none before the first; a `date`, a `datetime` (the time of day is cut) or a whole day number |

- **Result:** `float`. The present value at the first date, in your currency.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError`, `LengthMismatchError` | `rate` is not valid, a day is before the first day (name `day_numbers`), or the lists differ in length. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.xnpv(0.09, [-10000, 2750, 4250, 3250, 2750], [0, 60, 303, 411, 456]), 6))
```

Output:

```text
2086.647602
```

- **Method:** Divides each amount by (1 + rate) to the power of its days after the first day over 365, and adds them.

### `xnpv_with`

- **In plain words:** Tells you what cash flows on dates are worth on the first date, with a year of your own length in days.
- **Call:** `fm.xnpv_with(rate: float, amounts: Sequence[float], dates: Sequence[int | date], year_days: float) -> float`. `xnpv_with_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal per year | rate per year | finite, greater than -1 |
| `amounts` | `Sequence[float]` | none | the amounts | at least one, all finite |
| `dates` | `Sequence[int | date]` | day | the day of each amount | none before the first |
| `year_days` | `float` | days | the days in a year | finite, above 0 |

- **Result:** `float`. The present value at the first date.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError`, `LengthMismatchError` | `rate` or `year_days` is not valid, or a day is before the first day. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.xnpv_with(0.1, [-100, 110], [0, 360], 360.0), 6))
```

Output:

```text
0.0
```

- **Method:** Same as `xnpv` with `year_days` in place of 365.

### `xirr`

- **In plain words:** Tells you the yearly return of cash flows on dates (the XIRR of a spreadsheet), the rate nearest to `guess`.
- **Call:** `fm.xirr(amounts: Sequence[float], dates: Sequence[int | date], guess: float = 0.1) -> float`. `xirr_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `amounts` | `Sequence[float]` | none | the amounts | one positive and one negative at least |
| `dates` | `Sequence[int | date]` | day | the day of each amount | none before the first; a `date`, a `datetime` (the time of day is cut) or a whole day number |
| `guess` | `float` | decimal per year | the start of the search; 0.1 is usual | finite |

- **Result:** `float`. The rate per year, as a decimal.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError`, `NoSolutionError` | A day is before the first day, or the amounts do not have both signs, or no rate is found (`NoSolutionError`). | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.xirr([-10000, 2750, 4250, 3250, 2750], [0, 60, 303, 411, 456]), 6))
```

Output:

```text
0.373363
```

- **Method:** Scans out from the guess for a change of sign and refines it with a bracketing solver.

### `xirr_all`

- **In plain words:** Tells you every yearly rate between two limits at which cash flows on dates have the value 0. A double root can be missed.
- **Call:** `fm.xirr_all(amounts: Sequence[float], dates: Sequence[int | date], low: float, high: float) -> list[float]`. `xirr_all_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `amounts` | `Sequence[float]` | none | the amounts | one positive and one negative at least |
| `dates` | `Sequence[int | date]` | day | the day of each amount | none before the first |
| `low` | `float` | decimal per year | the lowest rate | at least -0.999999 |
| `high` | `float` | decimal per year | the highest rate | above `low`, at most 1e6 |

- **Result:** `list[float]`. The rates found, from low to high, at most 64; the list is empty when there is none.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError`, `LengthMismatchError` | The limits are not valid or a day is before the first day. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

print([round(r, 6) for r in fm.xirr_all([-1000, 2300, -1320], [0, 365, 730], -0.5, 5.0)])
```

Output:

```text
[0.1, 0.2]
```

- **Method:** Cuts the span in 2000 equal steps and refines each step with a change of sign.

### `xnpv_u`

- **In plain words:** Tells you the present value of cash flows on dates and its standard deviation. The inputs are independent.
- **Call:** `fm.xnpv_u(rate: float, rate_std_dev: float, amounts: Sequence[float], amount_std_devs: Sequence[float], dates: Sequence[int | date]) -> tuple[float, float]`. `xnpv_u_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `float` | decimal per year | rate per year | finite, greater than -1 |
| `rate_std_dev` | `float` | decimal per year | standard deviation of the rate | finite, 0 or more |
| `amounts` | `Sequence[float]` | none | the amounts | at least one, all finite |
| `amount_std_devs` | `Sequence[float]` | none | standard deviation of each amount | same length as `amounts`, 0 or more |
| `dates` | `Sequence[int | date]` | day | the day of each amount | none before the first |

- **Result:** `tuple[float, float]`. The present value and its standard deviation.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError`, `LengthMismatchError` | An input is not valid or the lists differ in length. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

value, std_dev = fm.xnpv_u(0.1, 0.01, [-100, 110], [0, 0], [0, 365])
print(round(value, 6), round(std_dev, 6))
```

Output:

```text
0.0 0.909091
```

- **Method:** First-order propagation: the root of the sum of squares of each input's standard deviation times the slope of the value to that input.

### `xirr_u`

- **In plain words:** Tells you the yearly return of cash flows on dates and its standard deviation. The inputs are independent.
- **Call:** `fm.xirr_u(amounts: Sequence[float], amount_std_devs: Sequence[float], dates: Sequence[int | date], guess: float = 0.1) -> tuple[float, float]`. `xirr_u_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `amounts` | `Sequence[float]` | none | the amounts | one positive and one negative at least |
| `amount_std_devs` | `Sequence[float]` | none | standard deviation of each amount | same length as `amounts`, 0 or more |
| `dates` | `Sequence[int | date]` | day | the day of each amount | none before the first |
| `guess` | `float` | decimal per year | the start of the search | finite |

- **Result:** `tuple[float, float]`. The rate and its standard deviation.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError`, `LengthMismatchError`, `NoSolutionError` | An input is not valid, or no rate is found (`NoSolutionError`). | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

value, std_dev = fm.xirr_u([-100, 110], [1, 1], [0, 365])
print(round(value, 6), round(std_dev, 6))
```

Output:

```text
0.1 0.014866
```

- **Method:** First-order propagation through the root: the slope of the rate to each amount is minus the slope of the value to that amount over the slope of the value to the rate.

### `add`

- **In plain words:** Adds two tables of numbers, cell by cell.
- **Call:** `fm.add(rows: int, cols: int, a: Sequence[float], b: Sequence[float]) -> list[float]`. `add_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rows` | `int` | none | the size of both matrices | 1 or more |
| `cols` | `int` | none | the size of both matrices | 1 or more |
| `a` | `Sequence[float]` | none | the matrices | `rows * cols` finite numbers each |
| `b` | `Sequence[float]` | none | the matrices | `rows * cols` finite numbers each |

- **Result:** `list[float]`. A new list of `float` numbers with the sum. A matrix is a flat list in row order.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | A size is 0 or too large or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |

- **Example:**

```python
import pyrmathfinitemath as fm

print([round(v, 4) for v in fm.add(2, 2, [1, 2, 3, 4], [5, 6, 7, 8])])
```

Output:

```text
[6.0, 8.0, 10.0, 12.0]
```

- **Method:** Adds each pair of cells.

### `multiply`

- **In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
- **Call:** `fm.multiply(m: int, k: int, p: int, a: Sequence[float], b: Sequence[float]) -> list[float]`. `multiply_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `int` | none | `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns | each 1 or more |
| `k` | `int` | periods | `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns | each 1 or more |
| `p` | `int` | none | `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns | each 1 or more |
| `a` | `Sequence[float]` | none | the matrices, finite | none |
| `b` | `Sequence[float]` | none | the matrices, finite | none |

- **Result:** `list[float]`. A new list of `float` numbers with the product. A matrix is a flat list in row order.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | A size is 0 or too large or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |

- **Example:**

```python
import pyrmathfinitemath as fm

print([round(v, 4) for v in fm.multiply(2, 2, 2, [1, 2, 3, 4], [5, 6, 7, 8])])
```

Output:

```text
[19.0, 22.0, 43.0, 50.0]
```

- **Method:** Takes the sum of products of each row of `a` with each column of `b`.

### `power`

- **In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.
- **Call:** `fm.power(n: int, a: Sequence[float], e: int) -> list[float]`. `power_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the size of the square matrix | 1 or more |
| `a` | `Sequence[float]` | none | the matrix | `n * n` finite numbers |
| `e` | `int` | count | the power | a whole number, 0 or more |

- **Result:** `list[float]`. A new list of `float` numbers with the matrix to the power `e`. A matrix is a flat list in row order.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `n` is 0 or too large or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |

- **Example:**

```python
import pyrmathfinitemath as fm

print([round(v, 4) for v in fm.power(2, [1, 1, 1, 0], 10)])
```

Output:

```text
[89.0, 55.0, 55.0, 34.0]
```

- **Method:** Multiplies by repeated squaring.

### `determinant`

- **In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
- **Call:** `fm.determinant(n: int, a: Sequence[float]) -> float`. `determinant_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the size | 1 or more |
| `a` | `Sequence[float]` | none | the matrix | `n * n` finite numbers |

- **Result:** `float` (a Python `float`). The determinant.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `n` is 0 or too large or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |
| `NoValueError` | The formula has no finite result when the arithmetic overflows. | Change the inputs so that the result is a finite number. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.determinant(2, [1, 2, 3, 4]), 4))
```

Output:

```text
-2.0
```

- **Method:** Eliminates row by row with pivots and multiplies the pivots.

### `solve`

- **In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
- **Call:** `fm.solve(n: int, a: Sequence[float], b: Sequence[float]) -> list[float]`. `solve_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the number of unknowns | 1 or more |
| `a` | `Sequence[float]` | none | the coefficient matrix | `n * n` finite numbers |
| `b` | `Sequence[float]` | none | the right-hand side | `n` finite numbers |

- **Result:** `list[float]`. A new list of `float` numbers with the unknowns. A matrix is a flat list in row order.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `n` is 0 or too large or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |
| `SingularError` | The matrix is singular. It has no single answer. | Check the matrix. Change a row or a column that depends on the others. |

- **Example:**

```python
import pyrmathfinitemath as fm

print([round(v, 4) for v in fm.solve(2, [2, 1, 1, 3], [3, 5])])
```

Output:

```text
[0.8, 1.4]
```

- **Method:** Eliminates with pivots, then solves backwards.

### `inverse`

- **In plain words:** Finds the table that undoes another table.
- **Call:** `fm.inverse(n: int, a: Sequence[float]) -> list[float]`. `inverse_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the size | 1 or more |
| `a` | `Sequence[float]` | none | the matrix | `n * n` finite numbers |

- **Result:** `list[float]`. A new list of `float` numbers with the inverse. A matrix is a flat list in row order.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `n` is 0 or too large or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |
| `SingularError` | The matrix is singular. It has no single answer. | Check the matrix. Change a row or a column that depends on the others. |

- **Example:**

```python
import pyrmathfinitemath as fm

print([round(v, 4) for v in fm.inverse(2, [4, 7, 2, 6])])
```

Output:

```text
[0.6, -0.7, -0.2, 0.4]
```

- **Method:** Eliminates with pivots on the matrix next to the identity matrix.

### `is_row_stochastic`

- **In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
- **Call:** `fm.is_row_stochastic(n: int, p: Sequence[float], tol: float) -> bool`. `is_row_stochastic_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the number of states | 1 or more |
| `p` | `Sequence[float]` | none | the matrix | `n * n` finite numbers |
| `tol` | `float` | none | the allowed error of a row sum | finite, 0 or more |

- **Result:** `bool`. `True` when each row of `p` is a valid set of chances, within `tol`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `n` is 0, a number is not finite, or `tol` is below 0 or not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(fm.is_row_stochastic(2, [0.9, 0.1, 0.5, 0.5], 1e-9))
```

Output:

```text
True
```

- **Method:** Checks each entry and compares each row sum with 1.

### `distribution_after`

- **In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
- **Call:** `fm.distribution_after(n: int, p: Sequence[float], start: Sequence[float], steps: int) -> list[float]`. `distribution_after_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the number of states | 1 or more |
| `p` | `Sequence[float]` | none | the transition matrix | `n * n` finite numbers |
| `start` | `Sequence[float]` | none | the chances at the start | `n` finite numbers |
| `steps` | `int` | periods | the number of steps | a whole number, 0 or more |

- **Result:** `list[float]`. A new list of `float` numbers with the chances after `steps`. A matrix is a flat list in row order.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `n` is 0 or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |
| `NoValueError` | The formula has no finite result when the arithmetic overflows. | Change the inputs so that the result is a finite number. |

- **Example:**

```python
import pyrmathfinitemath as fm

print([round(v, 4) for v in fm.distribution_after(2, [0.9, 0.1, 0.5, 0.5], [1, 0], 10)])
```

Output:

```text
[0.8334, 0.1666]
```

- **Method:** Multiplies the start vector by the matrix power.

### `stationary_distribution`

- **In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.
- **Call:** `fm.stationary_distribution(n: int, p: Sequence[float]) -> list[float]`. `stationary_distribution_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the number of states | 1 or more |
| `p` | `Sequence[float]` | none | the transition matrix | `n * n` finite numbers |

- **Result:** `list[float]`. A new list of `float` numbers with the long-term chances. A matrix is a flat list in row order.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `n` is 0 or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |
| `SingularError` | The matrix is singular. It has no single answer. | Check the matrix. Change a row or a column that depends on the others. |

- **Example:**

```python
import pyrmathfinitemath as fm

print([round(v, 4) for v in fm.stationary_distribution(2, [0.9, 0.1, 0.5, 0.5])])
```

Output:

```text
[0.8333, 0.1667]
```

- **Method:** Solves the balance equations together with the rule that the chances sum to 1.

### `fundamental_matrix`

- **In plain words:** Tells you how often the chain visits each transient state before it stops.
- **Call:** `fm.fundamental_matrix(t: int, q: Sequence[float]) -> list[float]`. `fundamental_matrix_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `int` | none | the number of transient states | 1 or more |
| `q` | `Sequence[float]` | none | the transient matrix | `t * t` finite numbers |

- **Result:** `list[float]`. A new list of `float` numbers with the fundamental matrix. A matrix is a flat list in row order.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `t` is 0 or too large or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |
| `SingularError` | The matrix is singular. It has no single answer. | Check the matrix. Change a row or a column that depends on the others. |

- **Example:**

```python
import pyrmathfinitemath as fm

print([round(v, 4) for v in fm.fundamental_matrix(2, [0.5, 0.25, 0.25, 0.5])])
```

Output:

```text
[2.6667, 1.3333, 1.3333, 2.6667]
```

- **Method:** Inverts the identity matrix minus `q`.

### `expected_steps`

- **In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.
- **Call:** `fm.expected_steps(t: int, q: Sequence[float]) -> list[float]`. `expected_steps_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `int` | none | the number of transient states | 1 or more |
| `q` | `Sequence[float]` | none | the transient matrix | `t * t` finite numbers |

- **Result:** `list[float]`. A new list of `float` numbers with the expected number of steps for each start state. A matrix is a flat list in row order.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `t` is 0 or too large or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |
| `SingularError` | The matrix is singular. It has no single answer. | Check the matrix. Change a row or a column that depends on the others. |

- **Example:**

```python
import pyrmathfinitemath as fm

print([round(v, 4) for v in fm.expected_steps(2, [0.5, 0.25, 0.25, 0.5])])
```

Output:

```text
[4.0, 4.0]
```

- **Method:** Sums each row of the fundamental matrix.

### `absorption_probabilities`

- **In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.
- **Call:** `fm.absorption_probabilities(t: int, a: int, q: Sequence[float], r: Sequence[float]) -> list[float]`. `absorption_probabilities_f32` takes the same arguments and gives the same result type. It rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `int` | none | the number of transient states | 1 or more |
| `a` | `int` | none | the number of absorbing states | 1 or more |
| `q` | `Sequence[float]` | none | the transient matrix | `t * t` finite numbers |
| `r` | `Sequence[float]` | none | the exit matrix | `t * a` finite numbers |

- **Result:** `list[float]`. A new list of `float` numbers with the chances. A matrix is a flat list in row order.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | `t` or `a` is 0 or too large or a number is not finite. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. `expected` and `found` give the two lengths. | Give a list with the length that the table says. |
| `SingularError` | The matrix is singular. It has no single answer. | Check the matrix. Change a row or a column that depends on the others. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(
    [round(v, 4) for v in fm.absorption_probabilities(2, 1, [0.5, 0.25, 0.25, 0.5], [0.25, 0.25])]
)
```

Output:

```text
[1.0, 1.0]
```

- **Method:** Multiplies the fundamental matrix by `r`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### Buffer functions

The compiled module also has functions that write into a buffer that you own: `simple_interest_batch`, `straight_line_batch`, `multiply_into`, `power_into`, `distribution_after_into`, their `_f32` forms, and `batch_kernel`. See the [Python guide](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/python.md) for them.

### Bonds and day counts

These functions are mathematics, not advice. Related: [bond_price](#bond_price), [bond_yield](#bond_yield), [bond_duration](#bond_duration), [zero_coupon_price](#zero_coupon_price), [zero_coupon_yield](#zero_coupon_yield), [day_count_factor](#day_count_factor), [days_between](#days_between), [is_leap_year](#is_leap_year).

### `bond_price`

- **In plain words:** Tells you the price of a bond from its yield: the dirty price, the accrued interest and the clean price.
- **Call:** `fm.bond_price(face: float, coupon_rate: float, frequency: int, periods: int, redemption: float, next_coupon_fraction: float, yield_rate: float) -> BondPrice`. `bond_price_f32` takes the same arguments; it rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `face` | `float` | your currency | face value | finite |
| `coupon_rate` | `float` | decimal a year | coupon rate a year | 0 or more |
| `frequency` | `int` | coupons a year | coupons a year | 1 or more |
| `periods` | `int` | coupons | coupons left | 1 or more |
| `redemption` | `float` | your currency | redemption value | 0 or more |
| `next_coupon_fraction` | `float` | part of a period | part of a period to the next coupon | above 0, at most 1 |
| `yield_rate` | `float` | decimal a year | yield a year, compounded `frequency` times a year | greater than -frequency |

- **Result:** A `BondPrice` named tuple: `dirty`, `accrued`, `clean`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is outside the limits of the table above, or a date does not exist. | Give inputs in the limits. |

- **Example:**

```python
import pyrmathfinitemath as fm

p = fm.bond_price(100.0, 0.05, 2, 10, 100.0, 1.0, 0.04)
print(round(p.dirty, 6), round(p.accrued, 6), round(p.clean, 6))
```

Output:

```text
104.491293 0.0 104.491293
```

- **Method:** Present value of each coupon and of the redemption, summed in closed form.

### `bond_yield`

- **In plain words:** Finds the yearly yield that gives a dirty price.
- **Call:** `fm.bond_yield(dirty_price: float, face: float, coupon_rate: float, frequency: int, periods: int, redemption: float, next_coupon_fraction: float) -> float`. `bond_yield_f32` takes the same arguments; it rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dirty_price` | `float` | your currency | dirty price | above 0 |
| `face` | `float` | your currency | face value | finite |
| `coupon_rate` | `float` | decimal a year | coupon rate a year | 0 or more |
| `frequency` | `int` | coupons a year | coupons a year | 1 or more |
| `periods` | `int` | coupons | coupons left | 1 or more |
| `redemption` | `float` | your currency | redemption value | 0 or more |
| `next_coupon_fraction` | `float` | part of a period | part of a period to the next coupon | above 0, at most 1 |

- **Result:** The yield a year, compounded `frequency` times a year, as a `float`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is outside the limits of the table above, or a date does not exist. | Give inputs in the limits. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.bond_yield(104.491293, 100.0, 0.05, 2, 10, 100.0, 1.0), 4))
```

Output:

```text
0.04
```

- **Method:** A bracketed search with Newton steps on the price.

### `bond_duration`

- **In plain words:** Gives the duration, the convexity and the price change for one basis point of a bond.
- **Call:** `fm.bond_duration(face: float, coupon_rate: float, frequency: int, periods: int, redemption: float, next_coupon_fraction: float, yield_rate: float) -> BondDuration`. `bond_duration_f32` takes the same arguments; it rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `face` | `float` | your currency | face value | finite |
| `coupon_rate` | `float` | decimal a year | coupon rate a year | 0 or more |
| `frequency` | `int` | coupons a year | coupons a year | 1 or more |
| `periods` | `int` | coupons | coupons left | 1 or more |
| `redemption` | `float` | your currency | redemption value | 0 or more |
| `next_coupon_fraction` | `float` | part of a period | part of a period to the next coupon | above 0, at most 1 |
| `yield_rate` | `float` | decimal a year | yield a year | greater than -frequency |

- **Result:** A `BondDuration` named tuple: `macaulay` (years), `modified`, `convexity` and `price_change_1bp` (first order, for a rise of the yield by one basis point).
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is outside the limits of the table above, or a date does not exist. | Give inputs in the limits. |

- **Example:**

```python
import pyrmathfinitemath as fm

d = fm.bond_duration(100.0, 0.05, 2, 10, 100.0, 1.0, 0.04)
print(round(d.macaulay, 6), round(d.modified, 6))
```

Output:

```text
4.498904 4.41069
```

- **Method:** Closed forms for the first and second moments of the discount times.

### `zero_coupon_price`

- **In plain words:** Tells you the price of a bond that pays only its face value at the end.
- **Call:** `fm.zero_coupon_price(face: float, yield_rate: float, frequency: int, years: float) -> float`. `zero_coupon_price_f32` takes the same arguments; it rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `face` | `float` | your currency | face value | finite, above 0 |
| `yield_rate` | `float` | decimal a year | yield a year, compounded `frequency` times a year | greater than -frequency |
| `frequency` | `int` | periods a year | compounding periods a year | 1 or more |
| `years` | `float` | years | years to maturity | 0 or more |

- **Result:** The price, as a `float`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is outside the limits of the table above, or a date does not exist. | Give inputs in the limits. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.zero_coupon_price(1000.0, 0.04, 2, 5.0), 4))
```

Output:

```text
820.3483
```

- **Method:** Discounts the face value by `(1 + y / frequency)` to the power `frequency * years`.

### `zero_coupon_yield`

- **In plain words:** Finds the yearly yield of a bond that pays only its face value at the end.
- **Call:** `fm.zero_coupon_yield(price: float, face: float, frequency: int, years: float) -> float`. `zero_coupon_yield_f32` takes the same arguments; it rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `price` | `float` | your currency | price | above 0 |
| `face` | `float` | your currency | face value | above 0 |
| `frequency` | `int` | periods a year | compounding periods a year | 1 or more |
| `years` | `float` | years | years to maturity | above 0 |

- **Result:** The yield a year, as a `float`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is outside the limits of the table above, or a date does not exist. | Give inputs in the limits. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(round(fm.zero_coupon_yield(820.348301, 1000.0, 2, 5.0), 4))
```

Output:

```text
0.04
```

- **Method:** The inverse of the price formula, in closed form.

### `day_count_factor`

- **In plain words:** Gives the part of a year between two dates by a day count convention.
- **Call:** `fm.day_count_factor(start: tuple[int, int, int], end: tuple[int, int, int], convention: int, next_coupon: tuple[int, int, int] | None = None, frequency: int = 0) -> DayCountFactor`. `day_count_factor_f32` takes the same arguments; it rounds the inputs to `f32` first.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `start` | `tuple` | (year, month, day) | start date | a real date, year 1 to 9999 |
| `end` | `tuple` | (year, month, day) | end date | a real date, year 1 to 9999 |
| `convention` | `int` | none | `Convention` code: 0 30/360 bond basis, 1 30E/360, 2 Actual/360, 3 Actual/365 fixed, 4 Actual/364, 5 Actual/Actual ISDA, 6 Actual/Actual ICMA | 0 to 6 |
| `next_coupon` | `tuple` | (year, month, day) | next coupon date; read only by convention 6 | a real date |
| `frequency` | `int` | coupons a year | coupons a year; read only by convention 6 | 1 or more for convention 6 |

- **Result:** A `DayCountFactor` named tuple: `numerator`, `denominator` (the exact fraction) and `factor`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is outside the limits of the table above, or a date does not exist. | Give inputs in the limits. |

- **Example:**

```python
import pyrmathfinitemath as fm

f = fm.day_count_factor((2024, 1, 31), (2024, 3, 31), fm.Convention.THIRTY_360_BOND_BASIS)
print(f.numerator, f.denominator, round(f.factor, 6))
```

Output:

```text
60 360 0.166667
```

- **Method:** Whole-number day counts and one exact fraction, then one division.

### `days_between`

- **In plain words:** Tells you how many days there are from one date to another.
- **Call:** `fm.days_between(start: tuple[int, int, int], end: tuple[int, int, int]) -> int`. There is no `f32` form.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `start` | `tuple` | (year, month, day) | start date | a real date, year 1 to 9999 |
| `end` | `tuple` | (year, month, day) | end date | a real date, year 1 to 9999 |

- **Result:** The number of days, an `int`; negative when `end` is earlier.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is outside the limits of the table above, or a date does not exist. | Give inputs in the limits. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(fm.days_between((2024, 2, 28), (2024, 3, 1)))
```

Output:

```text
2
```

- **Method:** Counts days from the calendar with integer arithmetic.

### `is_leap_year`

- **In plain words:** Tells you whether a year has 366 days.
- **Call:** `fm.is_leap_year(year: int) -> bool`. There is no `f32` form.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | `int` | year | calendar year | any whole number |

- **Result:** `True` or `False`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | An input is outside the limits of the table above, or a date does not exist. | Give inputs in the limits. |

- **Example:**

```python
import pyrmathfinitemath as fm

print(fm.is_leap_year(2000), fm.is_leap_year(1900))
```

Output:

```text
True False
```

- **Method:** The rule of the Gregorian calendar.

### `lp_solve`

- **In plain words:** Solves a linear program with `float` numbers.
- **Call:** `fm.lp_solve(sense: int, cost: Sequence[float], a: Sequence[float], relations: Sequence[int], b: Sequence[float]) -> LpResult`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sense` | `int` | none | `MAXIMIZE` (0) or `MINIMIZE` (1) | 0 or 1 |
| `cost` | `Sequence` | none | the cost of each variable | `n` numbers |
| `a` | `Sequence` | none | the constraint matrix, flat, row order | `m * n` numbers |
| `relations` | `Sequence[int]` | none | `LE` (-1), `EQ` (0) or `GE` (1) for each row | `m` codes |
| `b` | `Sequence` | none | the right side of each row | `m` numbers |

- **Result:** `LpResult` with `status` (`optimal`, `infeasible` or `unbounded`), `x`, `objective`, `slack`, `dual` and `reduced_cost`. The lists are empty when the status is not `optimal`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | A size is 0, a code is wrong, or a number is not valid. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. | Give a list with the length that the table says. |

- **Example:**

```python
import pyrmathfinitemath as fm

a = [1, 1, 1, 3]
rel = [fm.LE, fm.LE]
r = fm.lp_solve(fm.MAXIMIZE, [3, 2], a, rel, [4, 6])
print(r.status, r.x, r.objective)
```

Output:

```text
optimal [4.0, 0.0] 12.0
```

- **Method:** The simplex method.

### `lp_solve_exact`

- **In plain words:** Solves a linear program in exact fractions.
- **Call:** `fm.lp_solve_exact(sense: int, cost: Sequence, a: Sequence, relations: Sequence[int], b: Sequence) -> LpResult`. Inputs are `Fraction`, `int` or `str`. Results are `Fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sense` | `int` | none | `MAXIMIZE` (0) or `MINIMIZE` (1) | 0 or 1 |
| `cost` | `Sequence` | none | the cost of each variable | `n` numbers |
| `a` | `Sequence` | none | the constraint matrix, flat, row order | `m * n` numbers |
| `relations` | `Sequence[int]` | none | `LE` (-1), `EQ` (0) or `GE` (1) for each row | `m` codes |
| `b` | `Sequence` | none | the right side of each row | `m` numbers |

- **Result:** `LpResult` with `Fraction` values.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | A size is 0, a code is wrong, or a number is not valid. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. | Give a list with the length that the table says. |

- **Example:**

```python
import pyrmathfinitemath as fm

a = [1, 1, 1, 3]
rel = [fm.LE, fm.LE]
r = fm.lp_solve_exact(fm.MAXIMIZE, [3, 2], a, rel, [4, 6])
print(r.status, r.x, r.objective)
```

Output:

```text
optimal [Fraction(4, 1), Fraction(0, 1)] 12
```

- **Method:** The simplex method in exact fractions.

### `lp_solve_steps`

- **In plain words:** Solves a linear program and shows each tableau to a callback.
- **Call:** `fm.lp_solve_steps(sense: int, cost: Sequence, a: Sequence, relations: Sequence[int], b: Sequence, callback: Callable) -> str`. The callback gets `phase, rows, cols, cells, entering, leaving`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sense` | `int` | none | `MAXIMIZE` (0) or `MINIMIZE` (1) | 0 or 1 |
| `cost` | `Sequence` | none | the cost of each variable | `n` numbers |
| `a` | `Sequence` | none | the constraint matrix, flat, row order | `m * n` numbers |
| `relations` | `Sequence[int]` | none | `LE` (-1), `EQ` (0) or `GE` (1) for each row | `m` codes |
| `b` | `Sequence` | none | the right side of each row | `m` numbers |

- **Result:** The status as a `str`. An exception in the callback is raised again after the C call.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | A size is 0, a code is wrong, or a number is not valid. | Give inputs in the limits of the table above. |
| `LengthMismatchError` | A list has the wrong length. | Give a list with the length that the table says. |

- **Example:**

```python
import pyrmathfinitemath as fm

a = [1, 1, 1, 3]
rel = [fm.LE, fm.LE]
seen = []
status = fm.lp_solve_steps(fm.MAXIMIZE, [3, 2], a, rel, [4, 6], lambda *step: seen.append(step[0]))
print(status, len(seen))
```

Output:

```text
optimal 2
```

- **Method:** The simplex method in exact fractions, with one callback for each tableau.

### `loan_summary`

- **In plain words:** Tells you the whole picture of a loan in one call: payment, totals, first split and last date.
- **Call:** `fm.loan_summary(principal: float, rate_percent_per_year: float, payments_per_year: int, payments: int, first_payment: datetime.date) -> LoanSummary`. It has no `_f32` form. A caller with measured inputs uses the `_u` functions of the loan functions, for example `total_interest_u`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `float` | your currency | amount borrowed | finite, above 0 |
| `rate_percent_per_year` | `float` | percent a year | nominal rate (6.4 is 6.4 %) | finite, 0 to 1000 |
| `payments_per_year` | `int` | payments a year | how often you pay | one of 1, 2, 3, 4, 6, 12, 26 or 52 |
| `payments` | `int` | payments | number of payments | a whole number from 1 to 10000 |
| `first_payment` | `datetime.date` | date | date of the first payment | a real date |

- **Result:** `LoanSummary`, a frozen record with `payment`, `total_paid`, `total_interest`, `first_interest`, `first_principal` and `last_payment` (a `datetime.date`). The schedule is not in the record: call `schedule`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | an input is not finite or is outside its limits, or the last date is after the year 9999. | Give inputs in the limits of the table above. |

- **Example:**

```python
import datetime

import pyrmathfinitemath as fm

s = fm.loan_summary(310000, 6.4, 12, 360, datetime.date(2027, 2, 1))
print(round(s.payment, 4))
```

Output:

```text
1939.0683
```

- **Method:** Calls `schedule`, `total_paid` and `total_interest` with the period rate `rate / 100 / payments_per_year`.

### `loan_compare`

- **In plain words:** Tells you which of two loans costs less, with fees counted.
- **Call:** `fm.loan_compare(a: LoanTerms, b: LoanTerms) -> LoanComparison`. It has no `_f32` form. A caller with measured inputs uses the `_u` functions of the loan functions, for example `total_interest_u`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a, b` | `LoanTerms` | record | terms of each loan: `principal`, `rate_percent_per_year`, `payments_per_year`, `payments`, `fees` | as for `loan_summary`; `fees` finite, 0 or more |

- **Result:** `LoanComparison`, a frozen record with both payments, both total costs, `payment_difference` and `cost_difference` (each is `b - a`) and `cheaper` (`"first"`, `"second"` or `"equal"`).
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | a field of `a` or `b` is not finite or is outside its limits. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

r = fm.loan_compare(fm.LoanTerms(200000, 6.0, 12, 360, 0), fm.LoanTerms(200000, 5.5, 12, 360, 4000))
print(r.cheaper)
```

Output:

```text
second
```

- **Method:** Total cost is the payment times the number of payments plus the fees.

### `extra_payment_effect`

- **In plain words:** Tells you how an extra amount in each period shortens a loan and saves interest.
- **Call:** `fm.extra_payment_effect(principal: float, rate_percent_per_year: float, payments_per_year: int, payments: int, extra_payment: float) -> ExtraPaymentEffect`. It has no `_f32` form. A caller with measured inputs uses the `_u` functions of the loan functions, for example `total_interest_u`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `float` | your currency | amount borrowed | finite, above 0 |
| `rate_percent_per_year` | `float` | percent a year | nominal rate (6.4 is 6.4 %) | finite, 0 to 1000 |
| `payments_per_year` | `int` | payments a year | how often you pay | one of 1, 2, 3, 4, 6, 12, 26 or 52 |
| `payments` | `int` | payments | number of payments | a whole number from 1 to 10000 |
| `extra_payment` | `float` | your currency | extra amount in each period | finite, 0 or more |

- **Result:** `ExtraPaymentEffect`, a frozen record with `payment`, `payments_before`, `payments_after`, `payments_saved`, `interest_before`, `interest_after`, `interest_saved` and `last_payment_amount`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | an input is not finite or is outside its limits. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

e = fm.extra_payment_effect(310000, 6.4, 12, 360, 300)
print(e.payments_saved, round(e.interest_saved, 4))
```

Output:

```text
107 133600.3868
```

- **Method:** Runs the schedule with the payment plus the extra amount until the balance is paid.

### `savings_goal`

- **In plain words:** Tells you the deposit that reaches a savings target, with the interest earned.
- **Call:** `fm.savings_goal(target: float, start_balance: float, rate_percent_per_year: float, deposits_per_year: int, deposits: int, when: When = When.END) -> SavingsGoal`. It has no `_f32` form. A caller with measured inputs uses the `_u` functions of the loan functions, for example `total_interest_u`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `target` | `float` | your currency | amount to reach | finite, above 0 |
| `start_balance` | `float` | your currency | balance now | finite, 0 or more |
| `rate_percent_per_year` | `float` | percent a year | nominal rate (6.4 is 6.4 %) | finite, 0 to 1000 |
| `deposits_per_year` | `int` | deposits a year | how often you deposit | one of 1, 2, 3, 4, 6, 12, 26 or 52 |
| `deposits` | `int` | deposits | number of deposits | a whole number from 1 to 10000 |
| `when` | `When` | timing | `When.END` or `When.BEGIN` | a `When` value |

- **Result:** `SavingsGoal`, a frozen record with `deposit`, `total_deposits`, `value_of_start`, `interest_earned` and `reached_without_deposits`.
- **Errors:**

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidInputError` | an input is not finite or is outside its limits. | Give inputs in the limits of the table above. |

- **Example:**

```python
import pyrmathfinitemath as fm

g = fm.savings_goal(20000, 2000, 3.0, 12, 60)
print(round(g.deposit, 4))
```

Output:

```text
273.4364
```

- **Method:** The deposit is `sinking_fund_payment` for the target minus the grown start balance.

## Uncertain inputs

The plain call above stays the same. A function also takes a measured number in place of a
plain one: any object with numeric `nominal` and `std_dev` attributes, for example from an
uncertainty package. The library does not import or require such a package.

```python
import pyrmathfinitemath as fm

plain = fm.fv(0.05, 10, -100, -1000)  # a plain call: a float
measured = fm.fv(rate, 10, -100, -1000)  # rate is a measured number
```

The two calls side by side: the plain call does not change. It keeps its signature, its
result bits and its error messages. The library looks at `nominal` and `std_dev` only after
the plain path rejects an argument. The measured result has the same nominal bits as the
plain call and is built with the caller's own operators as
`value + sum(g[i] * (x[i] - x[i].nominal))`, so a correlation between inputs is kept across
calls. If the inputs expose `covariance(other)`, the library passes the matching correlation
matrix to the C `_propagate` function. A std_dev or nominal that is out of range raises
`InvalidInputError` naming `std_dev of <input>` or the input. A result near a limit emits
`NearLimitWarning` (a `UserWarning`) naming the input. Integer inputs and `when` are exact.
Arrays (`npv`, `irr`, `mirr`, matrix functions) raise `TypeError` for a measured number.

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Errors

A calculation that fails raises a subclass of `FiniteMathError`.
`FiniteMathError` is a subclass of the built-in `Exception`.
Each error has these attributes:

- `status`: the number of the error kind (1 to 5).
- `status_name`: the name of the error kind, for example `invalid_input`.
- `name`: the name of the argument that has the fault. It can be an empty string.
- `reason`: a short explanation. It can be an empty string.

| Exception | Status | Meaning |
|---|---|---|
| `InvalidInputError` | 1 | An input is not in its permitted range. |
| `LengthMismatchError` | 2 | A sequence has the wrong length. This error also has `expected` and `found`. |
| `SingularError` | 3 | A matrix is singular. |
| `NoValueError` | 4 | The formula has no finite result. |
| `NoSolutionError` | 5 | The solver found no solution. |

`LibraryNotFoundError` is an `OSError`.
It occurs only in a build from source, when the package cannot load its library.
A wrong argument type or integer range can raise the built-in `TypeError`, `ValueError` or `OverflowError`.

Catch one kind of error, or catch the base class:

```python
import pyrmathfinitemath as fm

try:
    fm.add(1, 2, [1], [1, 2])
except fm.LengthMismatchError as error:
    print(error.name, error.expected, error.found)
```

Output:

```text
a 2 1
```

```python
import pyrmathfinitemath as fm

try:
    fm.inverse(2, [1, 2, 2, 4])
except fm.FiniteMathError as error:
    print(type(error).__name__, error.status_name)
```

Output:

```text
SingularError singular
```

## Number types

Give real arguments as Python `float`, `int`, or `fractions.Fraction`. Counts remain integers.
All float arguments use the existing 64-bit calculation and keep its bits.
All integer or Fraction real arguments select the ratio form when the table below permits it.
Mixing floats with integers or Fractions uses the plain form; integers must convert exactly.
An integer such as `2**53 + 1` raises `ValueError` instead of silently rounding.
A ratio passed to the C binding must fit a signed 64-bit numerator and denominator.
A zero denominator raises `ZeroDivisionError` when you construct the Fraction.
Boolean number arguments are refused.

```python
from fractions import Fraction
import pyrmathfinitemath as fm

print(fm.simple_interest(100.0, 0.05, 2.0))
print(fm.simple_interest(100, Fraction(1, 20), 2))
print(fm.simple_interest(100, 1, 2))
print(fm.simple_interest_f32(100.0, 0.05, 2.0))
```

Output:

```text
10.0
10.0
200.0
10.0
```

When every real argument is a `numpy.float32`, the plain name selects its `_f32` form.
The package does not import NumPy; this works after your program has imported NumPy.
For example, `fm.simple_interest(*(np.float32(x) for x in (100, 0.05, 2)))`
returns `10.0` after `import numpy as np`.
You may also call an `_f32` name explicitly; it returns a Python float, rounding inputs to 32 bits.
A value outside that range causes a finite-input error, rather than returning infinity.
Exact results, including the fields from `lp_solve_exact`, are `fractions.Fraction` values.
The package does not round to currency units or use a decimal money type.

<!-- number forms begin -->

The following forms cannot use the present binding. All other scalar ratio
forms return a rounded Python float. No scalar form here returns an exact ratio;
`lp_solve_exact` already returns `fractions.Fraction` values.

| Function | Form | Reason |
| --- | --- | --- |
| `simple_interest_batch` | f32 | The current Python API has no binding for this operation. |
| `simple_interest_batch` | ratio | The current Python API has no binding for this operation. |
| `simple_interest_batch` | integer | The current Python API has no binding for this operation. |
| `straight_line_batch` | f32 | The current Python API has no binding for this operation. |
| `straight_line_batch` | ratio | The current Python API has no binding for this operation. |
| `straight_line_batch` | integer | The current Python API has no binding for this operation. |
| `bond_price` | ratio | The current binding has no matching scalar result or caller work storage. |
| `bond_price` | integer | The current binding has no matching scalar result or caller work storage. |
| `bond_yield` | ratio | The current binding has no matching scalar result or caller work storage. |
| `bond_yield` | integer | The current binding has no matching scalar result or caller work storage. |
| `bond_duration` | ratio | The current binding has no matching scalar result or caller work storage. |
| `bond_duration` | integer | The current binding has no matching scalar result or caller work storage. |
| `npv` | ratio | The current binding has no matching scalar result or caller work storage. |
| `npv` | integer | The current binding has no matching scalar result or caller work storage. |
| `irr` | ratio | The current binding has no matching scalar result or caller work storage. |
| `irr` | integer | The current binding has no matching scalar result or caller work storage. |
| `mirr` | ratio | The current binding has no matching scalar result or caller work storage. |
| `mirr` | integer | The current binding has no matching scalar result or caller work storage. |
| `npv_dated` | ratio | The current binding has no matching scalar result or caller work storage. |
| `npv_dated` | integer | The current binding has no matching scalar result or caller work storage. |
| `xnpv_dates` | f32 | The current Python API has no binding for this operation. |
| `irr_dated` | ratio | The current binding has no matching scalar result or caller work storage. |
| `irr_dated` | integer | The current binding has no matching scalar result or caller work storage. |
| `is_row_stochastic` | ratio | The current binding has no matching scalar result or caller work storage. |
| `is_row_stochastic` | integer | The current binding has no matching scalar result or caller work storage. |
| `loan_summary` | f32 | The current binding has no matching scalar result or caller work storage. |
| `loan_compare` | f32 | The current binding has no matching scalar result or caller work storage. |
| `extra_payment_effect` | f32 | The current binding has no matching scalar result or caller work storage. |
| `extra_payment_effect` | ratio | The current binding has no matching scalar result or caller work storage. |
| `extra_payment_effect` | integer | The current binding has no matching scalar result or caller work storage. |
| `savings_goal` | f32 | The current binding has no matching scalar result or caller work storage. |

<!-- number forms end -->

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/validation-report.json) compares each function with a second calculation at 80 digits.
It covers 42 functions in `f64` (64-bit floats) and `f32`.
It has 3118 `f64` rows (348 error cases) and 3094 `f32` rows (395 error cases).
The largest error is 7.2 for `f64` and 11.66 for `f32`, both in `distribution_after`.
The unit is `eps * scale`, where `eps` is the smallest step of the float type and `scale` is the condition scale of the case.
These values are maxima over the test cases, not limits for all inputs.

## Release notes

The newest release is first.
See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md).

- **Python 0.1.2 and Rust core 0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **Python 0.1.1 (2026-12-11):** The package `pyrmathfinitemath` is on PyPI. It has the same functions as the Rust crate.
- **Rust core 0.1.1 (2026-12-08):** The crate `ricemath-finite-math` is on crates.io. This release has the new version number in the whole package.
- **Rust core 0.1.0 (2026-12-08):** First release of the crate. It has all 42 functions, for `f32` and `f64`, and the results agree with a calculation at 80 digits.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-finite-math/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
