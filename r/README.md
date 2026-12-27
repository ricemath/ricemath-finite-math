# finitemath, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#vb)

`ricemathfinitemath` is an R package of ready-made calculations for money and for tables of numbers. It answers questions about loans, savings, interest, the value of equipment, matrices and chances that change over time. It gives the same results as the C library that it calls.

The source is in the [r folder](https://github.com/ricemath/ricemath-finite-math/tree/main/r).

## Install

You need R, a C compiler, and the Rust tools (`cargo`). The package is not on CRAN.

```bash
git clone https://github.com/ricemath/ricemath-finite-math.git
cd ricemath-finite-math
cargo build --release -p ricemath-finite-math-capi
export RICEMATH_INCLUDE="$PWD/capi/include"
export RICEMATH_LIB="$PWD/target/release/libricemath_finite_math_capi.a"
R CMD INSTALL r
```

`RICEMATH_INCLUDE` names the folder of the C header. `RICEMATH_LIB` names the C library file.

## Example

```r
library(ricemathfinitemath)

# A loan of 10 000 at 6 % a year, paid in 60 monthly payments.
rate <- 0.06 / 12
cat(sprintf("monthly payment: %.2f\n", pmt(rate, 60, 10000, 0)))
cat(sprintf("total interest: %.2f\n", total_interest(rate, 60, 10000)))

# A rate of -200 % is not accepted.
text <- tryCatch(pmt(-2, 60, 10000, 0), ricemath_error = conditionMessage)
cat(text, "\n", sep = "")
```

Output:

<!-- example output -->
```text
monthly payment: -193.33
total interest: 1599.68
ricemath: invalid_input (rate): must be finite and greater than -1
```

## How to use it

- Each function takes single numbers, vectors or matrices. It does not repeat itself over a vector of rates.
- Give a matrix as an R matrix. The package handles the row order for you.
- Set `single = TRUE` to calculate with 32-bit numbers. The default is 64-bit.
- The package has functions named `solve`, `determinant` and `power`. They hide the R functions of the same names. Write `base::solve` to use the R one.
- `error_kind(code)`, `error_kind_name(code)`, `status_name(status)` and `library_version()` give information from the C library.

## Read an error

A function that cannot give a result raises an R error of class `ricemath_error`. Your program does not stop if you catch it.

```r
e <- tryCatch(pmt(-2, 60, 10000, 0), ricemath_error = function(e) e)
e$kind_name  # what went wrong
e$field      # which input
e$reason     # why
```

The error also has `kind` (a number) and `code` (the full code of the C library). The kinds are: 1 invalid input, 2 wrong length or shape, 3 singular matrix, 4 no finite value, 5 no solution, 6 null pointer, 7 internal failure, 8 unknown error.

## Functions

Money that you pay out is negative, and money that you receive is positive. Each rate is the rate for one period, written as a decimal (0.05 means 5 %). Amounts are in your currency. A period is one step of time, for example one month.

<!-- functions -->

### fv

`fv(rate, nper, pmt, pv, when = "end", single = FALSE)`

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period, in your currency; finite.
- `pv`: amount at the start, in your currency; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The future value, in your currency.

### pv

`pv(rate, nper, pmt, fv, when = "end", single = FALSE)`

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period; finite.
- `fv`: amount at the end; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The present value, in your currency.

### pmt

`pmt(rate, nper, pv, fv, when = "end", single = FALSE)`

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, greater than 0.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The payment in each period, in your currency.

### nper

`nper(rate, pmt, pv, fv, when = "end", single = FALSE)`

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The number of periods. It can have a fraction.

### rate

`rate(nper, pmt, pv, fv, when = "end", single = FALSE)`

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

**Inputs:**

- `nper`: number of periods; finite, greater than 0.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The rate for one period, as a decimal.

### ipmt

`ipmt(rate, per, nper, pv, fv, when = "end", single = FALSE)`

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The interest part of payment number `per`.

### ppmt

`ppmt(rate, per, nper, pv, fv, when = "end", single = FALSE)`

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The principal part of payment number `per`.

### simple_interest

`simple_interest(principal, rate, time, single = FALSE)`

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**Inputs:**

- `principal`: starting amount; finite.
- `rate`: decimal rate per time unit; finite.
- `time`: number of time units; finite, 0 or more.

**Result:** The interest earned, in your currency.

### compound_amount

`compound_amount(principal, annual_rate, periods_per_year, years, single = FALSE)`

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

### continuous_amount

`continuous_amount(principal, annual_rate, years, single = FALSE)`

**In plain words:** Tells you how much money you have when interest is added at every moment.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

### effective_rate

`effective_rate(nominal_rate, periods_per_year, single = FALSE)`

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**Inputs:**

- `nominal_rate`: the quoted decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The effective yearly rate, as a decimal.

### nominal_rate

`nominal_rate(effective_rate, periods_per_year, single = FALSE)`

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**Inputs:**

- `effective_rate`: the real decimal yearly rate; finite, greater than -1.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The quoted yearly rate, as a decimal.

### time_to_multiple

`time_to_multiple(rate, multiple, single = FALSE)`

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

**Inputs:**

- `rate`: decimal rate per time unit; finite, greater than -1.
- `multiple`: the growth factor you want (2 means double); finite, greater than 0.

**Result:** The time, in the time unit of the rate.

### annuity_pv

`annuity_pv(rate, nper, payment, when = "end", single = FALSE)`

**In plain words:** Tells you what a series of equal payments is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The present value, in your currency.

### annuity_fv

`annuity_fv(rate, nper, payment, when = "end", single = FALSE)`

**In plain words:** Tells you how much a series of equal payments grows to by the end.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The future value, in your currency.

### growing_annuity_pv

`growing_annuity_pv(rate, growth, nper, payment, single = FALSE)`

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth of the payment per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

### perpetuity

`perpetuity(rate, payment, when = "end", single = FALSE)`

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than 0.
- `payment`: amount of each payment; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The present value, in your currency.

### growing_perpetuity

`growing_perpetuity(rate, growth, payment, single = FALSE)`

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth per period; finite, greater than -1; less than `rate`.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

### sinking_fund_payment

`sinking_fund_payment(rate, nper, future_value, when = "end", single = FALSE)`

**In plain words:** Tells you how much to save in each period to reach a target amount.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, greater than 0.
- `future_value`: the target amount; finite.
- `when`: `"end"` (the default) or `"begin"`.

**Result:** The payment in each period, in your currency.

### straight_line

`straight_line(cost, salvage, life, single = FALSE)`

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.

**Result:** The depreciation of one period, in your currency.

### declining_balance

`declining_balance(cost, salvage, life, period, single = FALSE)`

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

### double_declining_balance

`double_declining_balance(cost, salvage, life, period, single = FALSE)`

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

### sum_of_years_digits

`sum_of_years_digits(cost, salvage, life, period, single = FALSE)`

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

### balance_after

`balance_after(rate, nper, principal, k, single = FALSE)`

**In plain words:** Tells you how much you still owe on a loan after some payments.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.
- `k`: the number of payments made; a whole number from 0 to `nper`.

**Result:** The balance, in your currency. It is 0 when `k` equals `nper`.

### total_interest

`total_interest(rate, nper, principal, single = FALSE)`

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The total interest, in your currency.

### total_paid

`total_paid(rate, nper, principal, single = FALSE)`

**In plain words:** Tells you the total of all payments of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The sum of all payments, in your currency.

### npv

`npv(rate, values, single = FALSE)`

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**Inputs:**

- `rate`: decimal rate per step; finite, greater than -1.
- `values`: the amounts; at least one, all finite.

**Result:** The net present value, in your currency.

### irr

`irr(values, single = FALSE)`

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both a negative and a positive amount.

**Result:** The internal rate of return per time step, as a decimal.

### mirr

`mirr(values, finance_rate, reinvest_rate, single = FALSE)`

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both signs.
- `finance_rate`: decimal rate that you pay on money you borrow; finite, greater than -1.
- `reinvest_rate`: decimal rate that you earn on gains; finite, greater than -1.

**Result:** The modified internal rate of return per time step.

### add

`add(a, b, single = FALSE)`

**In plain words:** Adds two tables of numbers, cell by cell.

**Inputs:**

- `a`, `b`: matrices of the same size; finite numbers.

**Result:** The sum is returned.

### multiply

`multiply(a, b, single = FALSE)`

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**Inputs:**

- `a`, `b`: matrices of finite numbers; `b` has as many rows as `a` has columns.

**Result:** The product is returned.

### power

`power(a, e, single = FALSE)`

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

**Inputs:**

- `a`: the matrix; `n` by `n` finite numbers.
- `e`: the power; a whole number, 0 or more.

**Result:** The matrix to the power `e` is returned.

### determinant

`determinant(a, single = FALSE)`

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**Inputs:**

- `a`: the matrix; `n` by `n` finite numbers.

**Result:** The determinant.

### solve

`solve(a, b, single = FALSE)`

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

**Inputs:**

- `a`: the coefficient matrix; `n` by `n` finite numbers.
- `b`: the right-hand side; `n` finite numbers.

**Result:** The unknowns are returned.

### inverse

`inverse(a, single = FALSE)`

**In plain words:** Finds the table that undoes another table.

**Inputs:**

- `a`: the matrix; `n` by `n` finite numbers.

**Result:** The inverse is returned.

### is_row_stochastic

`is_row_stochastic(p, tol, single = FALSE)`

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**Inputs:**

- `p`: the matrix; `n` by `n` finite numbers.
- `tol`: the allowed error of a row sum; finite, 0 or more.

**Result:** `TRUE` when the matrix is valid, `FALSE` when it is not.

### distribution_after

`distribution_after(p, start, steps, single = FALSE)`

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

**Inputs:**

- `p`: the transition matrix; `n` by `n` finite numbers.
- `start`: the chances at the start; `n` finite numbers.
- `steps`: the number of steps; a whole number, 0 or more.

**Result:** The chances after `steps` are returned.

### stationary_distribution

`stationary_distribution(p, single = FALSE)`

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

**Inputs:**

- `p`: the transition matrix; `n` by `n` finite numbers.

**Result:** The long-term chances are returned.

### fundamental_matrix

`fundamental_matrix(q, single = FALSE)`

**In plain words:** Tells you how often the chain visits each transient state before it stops.

**Inputs:**

- `q`: the transient matrix; `t` by `t` finite numbers.

**Result:** The fundamental matrix is returned.

### expected_steps

`expected_steps(q, single = FALSE)`

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

**Inputs:**

- `q`: the transient matrix; `t` by `t` finite numbers.

**Result:** The expected number of steps for each start state is returned.

### absorption_probabilities

`absorption_probabilities(q, r, single = FALSE)`

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

**Inputs:**

- `q`: the transient matrix; `t` by `t` finite numbers.
- `r`: the exit matrix; `t` by `a` finite numbers.

**Result:** The chances are returned.

### npv_dated

`npv_dated(rate, amounts, times, single = FALSE)`

**In plain words:** Tells you what money paid at given times is worth now, when the times are in years.

**Inputs:**

- `rate`: yearly rate as a decimal; finite and more than -1.
- `amounts`: at least 1 finite amount.
- `times`: years from today, one for each amount; finite and at least 0.

**Result:** The present value, in the currency of the amounts.

### irr_dated

`irr_dated(amounts, times, single = FALSE)`

**In plain words:** Tells you the yearly rate of return of money paid at given times in years.

**Inputs:**

- `amounts`: one flow above 0 and one below 0.
- `times`: years, one for each amount, at least 0.

**Result:** The rate as a decimal.

### xnpv

`xnpv(rate, amounts, day_numbers, single = FALSE)`

**In plain words:** Tells you what money paid on given days is worth on the first day (the spreadsheet function XNPV).

**Inputs:**

- `rate`: yearly rate as a decimal; finite and more than -1.
- `amounts`: at least 1 finite amount.
- `day_numbers`: whole day numbers in any one scale, none before the first.

**Result:** The present value on the first day.

### xnpv_with

`xnpv_with(rate, amounts, day_numbers, year_days, single = FALSE)`

**In plain words:** Tells you the same as `xnpv`, with a year of another length.

**Inputs:**

- As `xnpv`, and `year_days`: more than 0, finite.

**Result:** The present value on the first day.

### xirr

`xirr(amounts, day_numbers, guess = 0.1, single = FALSE)`

**In plain words:** Tells you the yearly rate of return of money paid on given days (the spreadsheet function XIRR).

**Inputs:**

- `amounts`: one flow above 0 and one below 0.
- `day_numbers`, `work`: as `xnpv`.
- `guess`: start of the search, more than -1 (0.1 is usual).

**Result:** The rate as a decimal.

### xirr_all

`xirr_all(amounts, day_numbers, low, high, max_roots = 20, single = FALSE)`

**In plain words:** Tells you every yearly rate of return in a range, when there may be more than one.

**Inputs:**

- `amounts`, `day_numbers`, `work`: as `xirr`.
- `low`, `high`: rates with `-0.999999 <= low < high <= 1e6`.

**Result:** The number of roots; `out` holds them in rising order.

### xnpv_u

`xnpv_u(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, single = FALSE)`

**In plain words:** Tells you `xnpv` with the uncertainty that comes from an uncertain rate and uncertain amounts.

**Inputs:**

- As `xnpv`, and `rate_std_dev`, `amount_std_devs`: finite, at least 0.
- `grad`: a slice of length `amounts.len() + 1`.

**Result:** A `DatedUncertain` with `value` and `std_dev`.

### xirr_u

`xirr_u(amounts, amount_std_devs, day_numbers, guess = 0.1, single = FALSE)`

**In plain words:** Tells you `xirr` with the uncertainty that comes from uncertain amounts.

**Inputs:**

- As `xirr`, and `amount_std_devs`: finite, at least 0.
- `grad`: a slice as long as `amounts`.

**Result:** A `DatedUncertain` with `value` and `std_dev`.

### schedule

`schedule(rate, nper, principal, single = FALSE)`

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** A data frame with one row for each payment and the columns `number`, `payment`, `interest`, `principal` and `balance`.

<!-- end functions -->

## Cash flows on dates

`day_numbers` takes a vector of `Date` values or of whole day numbers. A `POSIXct` value is cut to
its day (in UTC); the time of day is dropped. Over the C call the dates are 64-bit day numbers, and
only the difference to the first day counts. `amounts`, `times`, `amount_std_devs` and the dates
must have the same length, or the call stops with a `LengthMismatch` error that names the argument.
`xirr_all` returns the rates found, at most `max_roots` of them. `xnpv_u` and `xirr_u` return a
named vector `c(value, std_dev)`. A year has 365 days (see `docs/pages/functions.md`). The test
`tests/testthat/test-dated.R` replays the common reference file of the tests folder (`dated.tsv`) and tests invalid input.

## Measured numbers

You can give a function a measured number in place of a plain number. A measured number is an R object of S3 class `"uncertain"`. Its class gives the functions `nominal(x)` and `std_dev(x)`. It can also give `covariance(x, y)`. Find them in the global search path, or give a list with the fields `nominal` and `std_dev`. The package adds no import and does not need a measured-number package.

Both calls side by side:

```r
# A rate of 5 % with a standard deviation of 0.1 percentage points: a list with the fields nominal and std_dev, of class "uncertain".
rate_measured <- structure(list(nominal = 0.05, std_dev = 0.001), class = "uncertain")
fv(0.05, 10, -100, -1000)               # plain call: a number
fv(rate_measured, 10, -100, -1000)      # same call, one measured input: a measured number
```

Plain calls do not change: the same arguments give the same type, the same bits, the same errors and the same speed as before.

- Plain and measured numbers can be mixed in any real argument. The result is made with your own operators from the plain result and the slope of each input, so its nominal value has the bits of the plain call.
- A measured number that is used twice, or that has a `covariance`, keeps its correlation. The difference of two results that use the same input has the standard deviation of the combined slope.
- A whole-number input (`per`, `periods_per_year`, `life`, `period`, `nper` of the loan functions, `k`) and `when` are exact. A measured number there raises an error of class `ricemath_type_error`.
- A bad `std_dev`, an input out of range or a C error raises `ricemath_error`; `e$field` names `std_dev of <input>`, the input or the output.
- An input near a limit gives a warning of class `near_limit` (also `ricemath_warning`); its field `input` names the input. The result is still given.
- A result with no finite standard deviation raises `ricemath_error` for a single output. For a result with several outputs, an unavailable field is `NA` and `unavailable` maps its name to the reason, which `print` shows.
- Arrays (`npv`, `irr`, `mirr`, matrices) take plain numbers only; a measured number there raises `ricemath_type_error`. The library has no Fourier sample arrays, so the `_u` array rule has nothing to apply to.

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Release notes

- **0.1.1 (in the repository, no tag yet):** the first R package. It has all the functions of the C library in 64-bit and 32-bit numbers. The version is the version of the Rust crate.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md).

## Help

If you find a fault or have a question, open an issue: [issues page](https://github.com/ricemath/ricemath-finite-math/issues).

## Bonds and day counts

R has `bond_price` (dirty price, accrued interest, clean price), `bond_yield`, `bond_duration` (Macaulay and modified duration, convexity, price change for one basis point), `zero_coupon_price`, `zero_coupon_yield`, `day_count_factor` (the factor and its exact fraction), `days_between` and `is_leap_year`. They are written by hand in `r/src/bonds.c` and `r/R/bonds.R`, because the generator covers only scalar results and plain arrays. A date is `c(year, month, day)`; a convention is a text such as `"30/360"` or `"Actual/Actual ICMA"`. They have no `single` form and no uncertainty form in R. `lp_solve_steps(sense, c, a, relations, b, on_tableau = NULL)` solves exactly and gives each tableau; the C callback is replaced by a list of tableaux that `on_tableau` receives after the solve. An invalid input is an error of class `ricemath_error`. Tests: `r/tests/testthat/test-bonds.R`.

R does not have `loan_summary`, `loan_compare`, `extra_payment_effect` and `savings_goal`. They give a record of several results; the single functions that they join are in this language.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
