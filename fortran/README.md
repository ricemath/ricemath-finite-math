# finitemath, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

`ricemath_finite_math` is a Fortran module of ready-made calculations for money and for tables of numbers. It answers questions about loans, savings, interest, the value of equipment, matrices and chances that change over time. It gives the same results as the C library that it calls.

The source is in the [fortran folder](https://github.com/ricemath/ricemath-finite-math/tree/main/fortran).

## Install

You need a Fortran 2008 compiler such as `gfortran`, the Fortran package manager (`fpm`), and the Rust tools (`cargo`). The steps are for Linux.

First build the C library:

```bash
git clone https://github.com/ricemath/ricemath-finite-math.git
cd ricemath-finite-math
cargo build --release -p ricemath-finite-math-capi
mkdir -p target/fortran/lib
cp target/release/libricemath_finite_math_capi.a target/fortran/lib/
export RICEMATH_LIB="$PWD/target/fortran/lib"
```

Then name the module in the `fpm.toml` of your project. Change the path to the place of your copy:

```toml
[dependencies]
ricemath_finite_math = { path = "../ricemath-finite-math/fortran" }
```

In your project, give the folder of the C library to `fpm`:

```bash
fpm run --link-flag "-L$RICEMATH_LIB"
```

## Example

```fortran
program example
   use, intrinsic :: iso_fortran_env, only: real64
   use, intrinsic :: iso_c_binding, only: c_int64_t
   use ricemath_finite_math
   implicit none
   real(real64) :: monthly_rate, payment, interest
   real(real64) :: dated_value
   type(rm_error) :: err

   ! A loan of 10 000 at 6 % a year, paid in 60 monthly payments.
   monthly_rate = 0.06_real64 / 12
   call pmt(monthly_rate, 60.0_real64, 10000.0_real64, 0.0_real64, payment, err)
   print '(a,f0.2)', 'monthly payment: ', payment
   call total_interest(monthly_rate, 60, 10000.0_real64, interest, err)
   print '(a,f0.2)', 'total interest: ', interest

   ! Present value of cash flows on dates (day numbers, as the spreadsheet XNPV).
   call xnpv(0.09_real64, [-10000.0_real64, 2750.0_real64, 4250.0_real64, 3250.0_real64, &
      2750.0_real64], [0_c_int64_t, 60_c_int64_t, 303_c_int64_t, 411_c_int64_t, &
      456_c_int64_t], dated_value, err)
   print '(a,f0.2)', 'xnpv: ', dated_value

   ! A rate of -200 % is not accepted.
   call pmt(-2.0_real64, 60.0_real64, 10000.0_real64, 0.0_real64, payment, err)
   if (err%failed()) then
      print '(6a)', trim(err%kind_name), ' (', trim(err%field), '): ', trim(err%reason)
   end if
end program example
```

Output:

<!-- example output -->
```text
monthly payment: -193.33
total interest: 1599.68
xnpv: 2086.65
invalid_input (rate): must be finite and greater than -1
```

## How to use it

- Each function is a subroutine. You give the inputs, then `res` for the result, then `err`.
- The module uses the names of the functions, such as `rate`, `add` and `solve`. Give your own variables other names, or import only what you need: `use ricemath_finite_math, only: pmt, rm_error`.
- Real inputs and results are all `real64`, or all `real32`. Do not mix them in one call.
- Counts such as `nper` and `life` are default integers.
- `when` is the last argument and you can leave it out. It is `RM_END` (the default) or `RM_BEGIN`.
- Give a matrix as a Fortran array `a(row, column)`. The module handles the row order for you.
- A result that is a list or a matrix is an `allocatable` array. The subroutine allocates it.
- `error_kind(code)`, `error_kind_name(code)`, `status_name(status)` and `library_version()` give information from the C library.

## Read an error

Your program does not stop when a call cannot give a result. Test `err%failed()` after each call. If it is true, do not use `res`: a number is not a result, and an array is not allocated.

- `err%kind` and `err%kind_name`: what went wrong.
- `err%field`: which input.
- `err%reason`: why.
- `err%code`: the full code of the C library.

The kinds are: 1 invalid input (`RM_INVALID_INPUT`), 2 wrong length or shape (`RM_LENGTH_MISMATCH`), 3 singular matrix (`RM_SINGULAR`), 4 no finite value (`RM_NO_VALUE`), 5 no solution (`RM_NO_SOLUTION`), 6 null pointer (`RM_NULL_POINTER`), 7 internal failure (`RM_PANIC`), 8 unknown error (`RM_UNKNOWN_ERROR`).

## Functions

Money that you pay out is negative, and money that you receive is positive. Each rate is the rate for one period, written as a decimal (0.05 means 5 %). Amounts are in your currency. A period is one step of time, for example one month.

<!-- functions -->

### fv

`call fv(rate, nper, pmt, pv, res, err, when)`

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period, in your currency; finite.
- `pv`: amount at the start, in your currency; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The future value, in your currency.

### pv

`call pv(rate, nper, pmt, fv, res, err, when)`

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period; finite.
- `fv`: amount at the end; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The present value, in your currency.

### pmt

`call pmt(rate, nper, pv, fv, res, err, when)`

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, greater than 0.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The payment in each period, in your currency.

### nper

`call nper(rate, pmt, pv, fv, res, err, when)`

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The number of periods. It can have a fraction.

### rate

`call rate(nper, pmt, pv, fv, res, err, when)`

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

**Inputs:**

- `nper`: number of periods; finite, greater than 0.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The rate for one period, as a decimal.

### ipmt

`call ipmt(rate, per, nper, pv, fv, res, err, when)`

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The interest part of payment number `per`.

### ppmt

`call ppmt(rate, per, nper, pv, fv, res, err, when)`

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The principal part of payment number `per`.

### simple_interest

`call simple_interest(principal, rate, time, res, err)`

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**Inputs:**

- `principal`: starting amount; finite.
- `rate`: decimal rate per time unit; finite.
- `time`: number of time units; finite, 0 or more.

**Result:** The interest earned, in your currency.

### compound_amount

`call compound_amount(principal, annual_rate, periods_per_year, years, res, err)`

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

### continuous_amount

`call continuous_amount(principal, annual_rate, years, res, err)`

**In plain words:** Tells you how much money you have when interest is added at every moment.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

### effective_rate

`call effective_rate(nominal_rate, periods_per_year, res, err)`

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**Inputs:**

- `nominal_rate`: the quoted decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The effective yearly rate, as a decimal.

### nominal_rate

`call nominal_rate(effective_rate, periods_per_year, res, err)`

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**Inputs:**

- `effective_rate`: the real decimal yearly rate; finite, greater than -1.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The quoted yearly rate, as a decimal.

### time_to_multiple

`call time_to_multiple(rate, multiple, res, err)`

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

**Inputs:**

- `rate`: decimal rate per time unit; finite, greater than -1.
- `multiple`: the growth factor you want (2 means double); finite, greater than 0.

**Result:** The time, in the time unit of the rate.

### annuity_pv

`call annuity_pv(rate, nper, payment, res, err, when)`

**In plain words:** Tells you what a series of equal payments is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The present value, in your currency.

### annuity_fv

`call annuity_fv(rate, nper, payment, res, err, when)`

**In plain words:** Tells you how much a series of equal payments grows to by the end.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The future value, in your currency.

### growing_annuity_pv

`call growing_annuity_pv(rate, growth, nper, payment, res, err)`

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth of the payment per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

### perpetuity

`call perpetuity(rate, payment, res, err, when)`

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than 0.
- `payment`: amount of each payment; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The present value, in your currency.

### growing_perpetuity

`call growing_perpetuity(rate, growth, payment, res, err)`

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth per period; finite, greater than -1; less than `rate`.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

### sinking_fund_payment

`call sinking_fund_payment(rate, nper, future_value, res, err, when)`

**In plain words:** Tells you how much to save in each period to reach a target amount.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, greater than 0.
- `future_value`: the target amount; finite.
- `when`: `RM_END` (the default) or `RM_BEGIN`.

**Result:** The payment in each period, in your currency.

### straight_line

`call straight_line(cost, salvage, life, res, err)`

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.

**Result:** The depreciation of one period, in your currency.

### declining_balance

`call declining_balance(cost, salvage, life, period, res, err)`

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

### double_declining_balance

`call double_declining_balance(cost, salvage, life, period, res, err)`

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

### sum_of_years_digits

`call sum_of_years_digits(cost, salvage, life, period, res, err)`

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

### balance_after

`call balance_after(rate, nper, principal, k, res, err)`

**In plain words:** Tells you how much you still owe on a loan after some payments.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.
- `k`: the number of payments made; a whole number from 0 to `nper`.

**Result:** The balance, in your currency. It is 0 when `k` equals `nper`.

### total_interest

`call total_interest(rate, nper, principal, res, err)`

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The total interest, in your currency.

### total_paid

`call total_paid(rate, nper, principal, res, err)`

**In plain words:** Tells you the total of all payments of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The sum of all payments, in your currency.

### npv

`call npv(rate, values, res, err)`

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**Inputs:**

- `rate`: decimal rate per step; finite, greater than -1.
- `values`: the amounts; at least one, all finite.

**Result:** The net present value, in your currency.

### irr

`call irr(values, res, err)`

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both a negative and a positive amount.

**Result:** The internal rate of return per time step, as a decimal.

### mirr

`call mirr(values, finance_rate, reinvest_rate, res, err)`

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both signs.
- `finance_rate`: decimal rate that you pay on money you borrow; finite, greater than -1.
- `reinvest_rate`: decimal rate that you earn on gains; finite, greater than -1.

**Result:** The modified internal rate of return per time step.

### add

`call add(a, b, res, err)`

**In plain words:** Adds two tables of numbers, cell by cell.

**Inputs:**

- `a`, `b`: matrices of the same size; finite numbers.

**Result:** The sum is given in `res`.

### multiply

`call multiply(a, b, res, err)`

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**Inputs:**

- `a`, `b`: matrices of finite numbers; `b` has as many rows as `a` has columns.

**Result:** The product is given in `res`.

### power

`call power(a, e, res, err)`

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

**Inputs:**

- `a`: the matrix; `n` by `n` finite numbers.
- `e`: the power; a whole number, 0 or more.

**Result:** The matrix to the power `e` is given in `res`.

### determinant

`call determinant(a, res, err)`

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**Inputs:**

- `a`: the matrix; `n` by `n` finite numbers.

**Result:** The determinant.

### solve

`call solve(a, b, res, err)`

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

**Inputs:**

- `a`: the coefficient matrix; `n` by `n` finite numbers.
- `b`: the right-hand side; `n` finite numbers.

**Result:** The unknowns are given in `res`.

### inverse

`call inverse(a, res, err)`

**In plain words:** Finds the table that undoes another table.

**Inputs:**

- `a`: the matrix; `n` by `n` finite numbers.

**Result:** The inverse is given in `res`.

### is_row_stochastic

`call is_row_stochastic(p, tol, res, err)`

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**Inputs:**

- `p`: the matrix; `n` by `n` finite numbers.
- `tol`: the allowed error of a row sum; finite, 0 or more.

**Result:** `res` is `.true.` when the matrix is valid, `.false.` when it is not.

### distribution_after

`call distribution_after(p, start, steps, res, err)`

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

**Inputs:**

- `p`: the transition matrix; `n` by `n` finite numbers.
- `start`: the chances at the start; `n` finite numbers.
- `steps`: the number of steps; a whole number, 0 or more.

**Result:** The chances after `steps` are given in `res`.

### stationary_distribution

`call stationary_distribution(p, res, err)`

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

**Inputs:**

- `p`: the transition matrix; `n` by `n` finite numbers.

**Result:** The long-term chances are given in `res`.

### fundamental_matrix

`call fundamental_matrix(q, res, err)`

**In plain words:** Tells you how often the chain visits each transient state before it stops.

**Inputs:**

- `q`: the transient matrix; `t` by `t` finite numbers.

**Result:** The fundamental matrix is given in `res`.

### expected_steps

`call expected_steps(q, res, err)`

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

**Inputs:**

- `q`: the transient matrix; `t` by `t` finite numbers.

**Result:** The expected number of steps for each start state is given in `res`.

### absorption_probabilities

`call absorption_probabilities(q, r, res, err)`

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

**Inputs:**

- `q`: the transient matrix; `t` by `t` finite numbers.
- `r`: the exit matrix; `t` by `a` finite numbers.

**Result:** The chances are given in `res`.

### schedule

`call schedule(rate, nper, principal, res, err)`

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** `res` has one `rm_period` for each payment, with `number`, `payment`, `interest`, `principal` and `balance`.

<!-- end functions -->

## Cash flows on dates

These subroutines take the day of each amount as a 64-bit whole day number (`integer(c_int64_t)`).
Only the difference to the first day counts. Fortran has no date type, so there is no date form: the
caller converts a date to a day number. A time of day does not exist here. All the arrays have the
same length; if not, `err` has the kind `RM_LENGTH_MISMATCH` and names the array. Each subroutine
exists for `real64` and for `real32`. A year has 365 days (see `docs/pages/functions.md`).

- `call npv_dated(rate, amounts, times, res, err)`: present value, `times` in years.
- `call irr_dated(amounts, times, res, err)`: rate of return, `times` in years.
- `call xnpv(rate, amounts, day_numbers, res, err)`: present value on the first day.
- `call xnpv_with(rate, amounts, day_numbers, year_days, res, err)`: the same with a year of `year_days` days.
- `call xirr(amounts, day_numbers, guess, res, err)`: the rate where the present value is 0.
- `call xirr_all(amounts, day_numbers, low, high, out, found, err)`: the rates between `low` and `high`; `out` is the buffer of the caller, `found` the number written.
- `call xnpv_u(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, value, std_dev, err)`: present value and its standard deviation.
- `call xirr_u(amounts, amount_std_devs, day_numbers, guess, value, std_dev, err)`: rate and its standard deviation.

The test `fortran/test/dated.f90` replays the common reference file of the tests folder (`dated.tsv`) and tests invalid input.

## Measured inputs and uncertainty

This section is optional. A plain call, as shown above, does not change: it takes the same
arguments, gives the same result bit for bit and reports the same errors. The calls below use the
same name and a new argument type.

A measured input is `rm_measured(value, std_dev)`, a number with its standard deviation. A zero
deviation means the number is exact. Use `rm_measured_f32` for 32-bit numbers. Give the measured
inputs in the same order as a plain call. Whole numbers and `when` stay plain. The result is a
`rm_measured_result` (or `rm_measured_result_f32`), and an optional last argument `corr` is a
correlation matrix with one row and one column for each measured input (the default is no
correlation).

Plain call and measured call, side by side:

```fortran
use ricemath_finite_math
real(real64) :: cost
type(rm_measured_result) :: m
type(rm_error) :: err

call simple_interest(1000.0_real64, 0.05_real64, 2.0_real64, cost, err)
call simple_interest(rm_measured(1000.0_real64, 10.0_real64), rm_measured(0.05_real64, 0.01_real64), &
                     rm_measured(2.0_real64, 0.1_real64), m, err)
```

`m%value` is the number the plain call gives. `m%std_dev` is its standard deviation, and
`m%grad` has the slope of the result for each input, in input order.

How to read the note of a result:

- `m%note%kind` is `RM_NOTE_NONE` when there is nothing to report, `RM_NOTE_NEAR_LIMIT` when an
  input is close to the edge of its allowed range, and `RM_NOTE_UNAVAILABLE` when the output has
  no usable value (`m%available` is then `.false.`).
- `note_text(m%note)` gives the text, for example `near_limit: nominal_rate`. It is empty when
  there is no note, and it names the input when one input is the cause.
- A call with a note still succeeds. Check `err%failed()` for an error.
- A negative, infinite or NaN `std_dev` is an error of kind `RM_INVALID_STD_DEV`. `err%field` names the input that has the bad deviation.
- A value that is not allowed in a plain call gives the same error as the plain call.
- When no output remains usable, the call returns an error.

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Release notes

- **0.1.1 (in the repository, no tag yet):** the first Fortran module. It has all the functions of the C library in 64-bit and 32-bit numbers. The version is the version of the Rust crate.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md).

## Help

If you find a fault or have a question, open an issue: [issues page](https://github.com/ricemath/ricemath-finite-math/issues).

## Bonds and day counts

These routines are in 64-bit numbers. Each routine has the last argument `err` (a `rm_error`). A wrong input sets `err` and gives a zero result. A count that is negative gives the kind `RM_INVALID_INPUT`.

- `bond_price(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate, res, err)`: `res(3)` is the dirty price, the accrued interest and the clean price.
- `bond_yield(dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, res, err)`: `res` is the yield.
- `bond_duration(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate, res, err)`: `res(4)` is the Macaulay duration, the modified duration, the convexity and the price change for 1 basis point.
- `zero_coupon_price(face, yield_rate, frequency, years, res, err)` and `zero_coupon_yield(price, face, frequency, years, res, err)`.
- `day_count_factor(start, end_date, convention, next_date, frequency, factor, fraction, err)`: each date is an integer array `(year, month, day)`. `convention` is 0 to 6 as on the function page. `fraction(2)` is the numerator and the denominator.
- `days_between(start, end_date, res, err)`: `res` is an `integer(c_int64_t)`.
- `is_leap_year(year, res, err)`: `res` is a `logical`.

## Linear programming with steps

`lp_solve_steps(sense, c_num, c_den, a_num, a_den, relations, b_num, b_den, callback, status, err)` solves an exact linear program and calls `callback` for each tableau. The callback has the interface `lp_step_callback(phase, rows, cols, num, den, entering, leaving)`. `num` and `den` are 64-bit arrays with `rows + 1` rows and `cols + 1` columns. The callback returns 0 to go on. Any other value stops the solve and gives an error.

The whole-task functions `loan_summary`, `loan_compare`, `extra_payment_effect`, `savings_goal` are not in this package. It gives a record of several results; the single functions that it joins are in this language.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
