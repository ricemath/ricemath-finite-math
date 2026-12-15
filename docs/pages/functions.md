# ricemath-finite-math

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#vb)

## In plain words

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with the questions that people ask about loans, savings, interest and the value of equipment. It also helps with chances that change over time, such as the share of customers that move between shops. You use it when you write a program and you want correct answers without writing the formulas yourself. Students, teachers, and people who write business or finance software use it. For example, you give the library a loan of 10 000, a yearly rate of 6 % and 60 monthly payments. It tells you the amount of each payment and how much interest you pay in total. The library gives the same answer on every computer.

## Words to know

- **Function**: a ready-made calculation that you call with inputs and that gives a result.
- **Rate**: the share of an amount that is added in one period, written as a decimal. 0.05 means 5 %.
- **Period**: one step of time, for example one month. A rate and a count of periods must use the same step.
- **Principal**: the amount of a loan, or the amount at the start.
- **Present value**: what a future amount is worth today.
- **Future value**: what an amount is worth at a later time.
- **Payment**: money that you pay or receive in each period.
- **Sign rule**: money that you pay out is negative, and money that you receive is positive.
- **Interest**: the price of using money for some time.
- **Nominal rate**: the yearly rate as quoted, before interest is added several times in the year.
- **Effective rate**: the real yearly rate after interest is added several times in the year.
- **Annuity**: a series of equal payments.
- **Perpetuity**: a payment that never ends.
- **Amortization**: paying back a loan with payments that cover interest and principal.
- **Depreciation**: the loss of value of an asset as time passes.
- **Salvage value**: the value of an asset at the end of its life.
- **Matrix**: a table of numbers with rows and columns. You pass it as one flat list, row by row.
- **Singular matrix**: a matrix that has no inverse. Equations that use it have no single answer.
- **Markov chain**: a set of states with a fixed chance to move from each state to each other state.
- **Absorbing state**: a state that the chain never leaves.
- **Float**: a number with a decimal point in a computer. The library works with `f32` and `f64`. It does not round money to cents.
- **Finite**: a normal number. Not a number (NaN) and infinity are not finite.

## Loans and savings over time

These functions use the sign rule: money that you pay out is negative, and money that you receive is positive. Each `rate` is the rate for one period (for example, the yearly rate divided by 12 for monthly payments), written as a decimal (0.05 means 5 %). `when` is `When::End` (pay at the end of each period, the default) or `When::Begin` (pay at the start).

### fv

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period, in your currency; finite.
- `pv`: amount at the start, in your currency; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The future value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type.

**Method:** Closed form of compound growth, with a stable form when the rate is near 0.

### pv

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large.

**Method:** Closed form of discounting, with a stable form when the rate is near 0.

### pmt

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, greater than 0.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The payment in each period, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large.

**Method:** Solves the time value of money equation for the payment.

## Number of periods and rate

These functions find an unknown number of periods or an unknown rate. The sign rule of the first group applies.

### nper

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The number of periods. It can have a fraction.

**It fails when:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer.

**Method:** Solves the time value of money equation for the number of periods with a logarithm.

### rate

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

**Inputs:**

- `nper`: number of periods; finite, greater than 0.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The rate for one period, as a decimal.

**It fails when:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root.

**Method:** Searches for the root of the time value of money equation on a grid, then refines it.

## Interest and principal in a payment

These functions split one payment of a loan into interest and principal. The sign rule applies.

### ipmt

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The interest part of payment number `per`.

**It fails when:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`.

**Method:** Takes the balance before the payment and multiplies it by the rate.

### ppmt

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The principal part of payment number `per`.

**It fails when:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`.

**Method:** Takes the whole payment and subtracts the interest part.

## Cash flows

A cash flow list holds amounts at equal time steps. The first amount is today. A negative amount is a payment, and a positive amount is a receipt.

### npv

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**Inputs:**

- `rate`: decimal rate per step; finite, greater than -1.
- `values`: the amounts; at least one, all finite.

**Result:** The net present value, in your currency.

**It fails when:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite.

**Method:** Divides each amount by the growth factor of its time step and adds them.

### irr

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both a negative and a positive amount.

**Result:** The internal rate of return per time step, as a decimal.

**It fails when:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root.

**Method:** Searches for the rate where the net present value is 0.

### mirr

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both signs.
- `finance_rate`: decimal rate that you pay on money you borrow; finite, greater than -1.
- `reinvest_rate`: decimal rate that you earn on gains; finite, greater than -1.

**Result:** The modified internal rate of return per time step.

**It fails when:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign.

**Method:** Compares the grown receipts with the discounted payments and takes a root.

## Interest and rates

Rates are decimals (0.05 means 5 %). Match the time unit of the rate and the time.

### simple_interest

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**Inputs:**

- `principal`: starting amount; finite.
- `rate`: decimal rate per time unit; finite.
- `time`: number of time units; finite, 0 or more.

**Result:** The interest earned, in your currency.

**It fails when:** An input is not finite or `time` is below 0.

**Method:** Multiplies principal, rate and time.

### compound_amount

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**It fails when:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less.

**Method:** Raises the growth factor of one period to the number of periods.

### continuous_amount

**In plain words:** Tells you how much money you have when interest is added at every moment.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**It fails when:** An input is not finite or `years` is below 0.

**Method:** Multiplies the principal by the exponential of rate times years.

### effective_rate

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**Inputs:**

- `nominal_rate`: the quoted decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The effective yearly rate, as a decimal.

**It fails when:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less.

**Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### nominal_rate

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**Inputs:**

- `effective_rate`: the real decimal yearly rate; finite, greater than -1.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The quoted yearly rate, as a decimal.

**It fails when:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0.

**Method:** Takes the root of the growth factor and scales the result.

### time_to_multiple

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

**Inputs:**

- `rate`: decimal rate per time unit; finite, greater than -1.
- `multiple`: the growth factor you want (2 means double); finite, greater than 0.

**Result:** The time, in the time unit of the rate.

**It fails when:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0.

**Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

## Annuities

An annuity is a series of equal payments. `rate` is a decimal rate per period.

### annuity_pv

**In plain words:** Tells you what a series of equal payments is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large.

**Method:** Sums the discounted payments with a closed form.

### annuity_fv

**In plain words:** Tells you how much a series of equal payments grows to by the end.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The future value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large.

**Method:** Sums the grown payments with a closed form.

### growing_annuity_pv

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth of the payment per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite.

**Method:** Sums the discounted growing payments with a closed form.

### perpetuity

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than 0.
- `payment`: amount of each payment; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below.

**Method:** Divides the payment by the rate.

### growing_perpetuity

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth per period; finite, greater than -1; less than `rate`.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`.

**Method:** Divides the first payment by the rate minus the growth.

### sinking_fund_payment

**In plain words:** Tells you how much to save in each period to reach a target amount.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, greater than 0.
- `future_value`: the target amount; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The payment in each period, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below.

**Method:** Divides the target by the growth factor of an annuity.

## Loan tables

These functions work on a loan that you pay back with equal payments. `nper` is a whole number of payments.

### schedule

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** A `Schedule`, which gives one `Period` at a time. A `Period` has `number`, `payment`, `interest`, `principal` and `balance`.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Computes the level payment, then steps through the periods one by one.

### balance_after

**In plain words:** Tells you how much you still owe on a loan after some payments.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.
- `k`: the number of payments made; a whole number from 0 to `nper`.

**Result:** The balance, in your currency. It is 0 when `k` equals `nper`.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`.

**Method:** Uses a closed form for the balance of a level-payment loan.

### total_interest

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The total interest, in your currency.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Multiplies the level payment by `nper` and subtracts the principal.

### total_paid

**In plain words:** Tells you the total of all payments of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The sum of all payments, in your currency.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Multiplies the level payment by `nper`.

## Depreciation

Depreciation spreads the cost of an asset over its life. `salvage` is the value at the end of the life.

### straight_line

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.

**Result:** The depreciation of one period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0.

**Method:** Subtracts the salvage from the cost and divides by the life.

### declining_balance

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**Method:** Uses the fixed rate that takes the cost down to the salvage.

### double_declining_balance

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

### sum_of_years_digits

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

## Matrices

A matrix is a table of numbers. You pass it as one flat list, row by row. All sizes must be 1 or more. Each list must have exactly the right length. You pass an output list, and the function writes into it. Some functions also need a `work` list for scratch space.

### add

**In plain words:** Adds two tables of numbers, cell by cell.

**Inputs:**

- `rows`, `cols`: the size of both matrices; 1 or more.
- `a`, `b`: the matrices; `rows * cols` finite numbers each.
- `out`: the result; `rows * cols` numbers.

**Result:** The sum is written to `out`.

**It fails when:** A size is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Adds each pair of cells.

### multiply

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**Inputs:**

- `m`, `k`, `p`: `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns; each 1 or more.
- `a`, `b`: the matrices, finite.
- `out`: the result; `m * p` numbers.

**Result:** The product is written to `out`.

**It fails when:** A size is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Takes the sum of products of each row of `a` with each column of `b`.

### power

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

**Inputs:**

- `n`: the size of the square matrix; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `e`: the power; a whole number, 0 or more.
- `out`: the result; `n * n` numbers.
- `work`: scratch space.

**Result:** The matrix to the power `e` is written to `out`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Multiplies by repeated squaring.

## Linear systems

These functions work on a square matrix with `n` rows and `n` columns, in one flat list, row by row. They need a `work` list for scratch space.

### determinant

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**Inputs:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `work`: scratch space.

**Result:** The determinant.

**It fails when:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows.

**Method:** Eliminates row by row with pivots and multiplies the pivots.

### solve

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

**Inputs:**

- `n`: the number of unknowns; 1 or more.
- `a`: the coefficient matrix; `n * n` finite numbers.
- `b`: the right-hand side; `n` finite numbers.
- `x`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The unknowns are written to `x`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer).

**Method:** Eliminates with pivots, then solves backwards.

### inverse

**In plain words:** Finds the table that undoes another table.

**Inputs:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `out`: the result; `n * n` numbers.
- `work`: scratch space.

**Result:** The inverse is written to `out`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular.

**Method:** Eliminates with pivots on the matrix next to the identity matrix.

## Markov chains

A Markov chain is a set of states with a chance to move from each state to each other state. The transition matrix `p` has `n * n` numbers, row by row. Row `i` holds the chances to move from state `i`. Each row sums to 1.

### is_row_stochastic

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the matrix; `n * n` finite numbers.
- `tol`: the allowed error of a row sum; finite, 0 or more.

**Result:** `true` when the matrix is valid, `false` when it is not.

**It fails when:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite.

**Method:** Checks each entry and compares each row sum with 1.

### distribution_after

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the transition matrix; `n * n` finite numbers.
- `start`: the chances at the start; `n` finite numbers.
- `steps`: the number of steps; a whole number, 0 or more.
- `out`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The chances after `steps` are written to `out`.

**It fails when:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid.

**Method:** Multiplies the start vector by the matrix power.

### stationary_distribution

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the transition matrix; `n * n` finite numbers.
- `out`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The long-term chances are written to `out`.

**It fails when:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer.

**Method:** Solves the balance equations together with the rule that the chances sum to 1.

## Absorbing chains

An absorbing chain has states that it never leaves. The matrix `q` holds the chances to move between the other states (transient states). The matrix `r` holds the chances to move from a transient state into an absorbing state.

### fundamental_matrix

**In plain words:** Tells you how often the chain visits each transient state before it stops.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `out`: the result; `t * t` numbers.
- `work`: scratch space.

**Result:** The fundamental matrix is written to `out`.

**It fails when:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**Method:** Inverts the identity matrix minus `q`.

### expected_steps

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `out`: the result; `t` numbers.
- `work`: scratch space.

**Result:** The expected number of steps for each start state is written to `out`.

**It fails when:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**Method:** Sums each row of the fundamental matrix.

### absorption_probabilities

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `a`: the number of absorbing states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `r`: the exit matrix; `t * a` finite numbers.
- `out`: the result; `t * a` numbers.
- `work`: scratch space.

**Result:** The chances are written to `out`.

**It fails when:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**Method:** Multiplies the fundamental matrix by `r`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
