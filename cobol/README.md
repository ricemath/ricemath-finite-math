# finitemath, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#vb)

`ricemath_finite_math` lets a COBOL program call ready-made calculations for money and for tables of numbers. It answers questions about loans, savings, interest, the value of equipment, matrices and chances that change over time. You call the C library with `CALL`, and you get the same results as every other language of this library.

The source is in the [cobol folder](https://github.com/ricemath/ricemath-finite-math/tree/main/cobol).

## Install

You need GnuCOBOL 3 or later (`cobc --version` shows it) and the Rust tools (`cargo`). The steps are for Linux.

Build the C library, then compile your program and link the library:

```bash
git clone https://github.com/ricemath/ricemath-finite-math.git
cd ricemath-finite-math
cargo build --release -p ricemath-finite-math-capi
cobc -x -free -fstatic-call -I cobol/copy -o myprog myprog.cob \
    target/release/libricemath_finite_math_capi.a -lpthread -ldl -lm
```

To use the shared library instead, give `-Ltarget/release -lricemath_finite_math_capi` to `cobc` in place of the `.a` file, and set `LD_LIBRARY_PATH=target/release` when you run the program.

In your program, put `COPY "rmfinite.cpy".` in `WORKING-STORAGE SECTION`. It holds the status codes, the constants and the record `RM-DETAIL` of the C library.

## Example

```cobol
      *> A loan of 10 000 at 6 % a year, paid in 60 monthly payments.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rmfinite.cpy".
       01 MONTHLY-RATE COMP-2.
       01 NPER COMP-2 VALUE 60.
       01 PRINCIPAL COMP-2 VALUE 10000.
       01 ZERO-VALUE COMP-2 VALUE 0.
       01 BAD-RATE COMP-2 VALUE -2.
       01 NPER-INT PIC 9(9) COMP-5 VALUE 60.
       01 WHEN-FLAG PIC S9(9) COMP-5 VALUE RM-FINITE-WHEN-END.
       01 RESULT-VALUE COMP-2.
       01 CODE-VALUE PIC S9(9) COMP-5.
       01 SHOWN PIC -(7)9.99.
       01 KIND-PTR USAGE POINTER.
       01 KIND-NAME PIC X(40) BASED.
       01 KIND-TEXT PIC X(40).
       PROCEDURE DIVISION.
           COMPUTE MONTHLY-RATE = 0.06 / 12
           CALL "rm_finite_pmt" USING BY VALUE MONTHLY-RATE NPER
               PRINCIPAL ZERO-VALUE WHEN-FLAG
               BY REFERENCE RESULT-VALUE RM-DETAIL
               RETURNING CODE-VALUE
           COMPUTE SHOWN ROUNDED = RESULT-VALUE
           DISPLAY "monthly payment: " FUNCTION TRIM(SHOWN)
           CALL "rm_finite_total_interest" USING BY VALUE MONTHLY-RATE
               NPER-INT PRINCIPAL
               BY REFERENCE RESULT-VALUE RM-DETAIL
               RETURNING CODE-VALUE
           COMPUTE SHOWN ROUNDED = RESULT-VALUE
           DISPLAY "total interest: " FUNCTION TRIM(SHOWN)
      *> A rate of -200 % is not accepted.
           CALL "rm_finite_pmt" USING BY VALUE BAD-RATE NPER
               PRINCIPAL ZERO-VALUE WHEN-FLAG
               BY REFERENCE RESULT-VALUE RM-DETAIL
               RETURNING CODE-VALUE
           IF CODE-VALUE NOT = RM-FINITE-OK
               CALL "rm_finite_error_kind_name" USING BY VALUE
                   CODE-VALUE RETURNING KIND-PTR
               SET ADDRESS OF KIND-NAME TO KIND-PTR
               UNSTRING KIND-NAME DELIMITED BY X"00" INTO KIND-TEXT
               INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
               INSPECT RM-DETAIL-REASON REPLACING ALL X"00" BY SPACE
               DISPLAY FUNCTION TRIM(KIND-TEXT) " ("
                   FUNCTION TRIM(RM-DETAIL-FIELD) "): "
                   FUNCTION TRIM(RM-DETAIL-REASON)
           END-IF
           STOP RUN.
```

Output:

<!-- example output -->
```text
monthly payment: -193.33
total interest: 1599.68
invalid_input (rate): must be finite and greater than -1
```

## How to use it

- Each function is a C function. Call it with `CALL "rm_finite_name" USING ... RETURNING code`. The name is `rm_finite_` and the function name.
- A real number of 64 bits is `COMP-2`. Give it `BY VALUE`, as the C function takes it by value.
- A whole number of 32 bits that is not negative is `PIC 9(9) COMP-5`, and of 64 bits (a count or a size) is `PIC 9(18) COMP-5`. `when` is `PIC S9(9) COMP-5`. Give them `BY VALUE`.
- A result, a list or a matrix is a `COMP-2` item (or a table of them). Give it `BY REFERENCE`. A matrix is a flat table, row by row.
- The last argument is the record `RM-DETAIL`, `BY REFERENCE`. It can hold the reason of an error.
- `when` is `RM-FINITE-WHEN-END` (0, the default of the finance rules) or `RM-FINITE-WHEN-BEGIN` (1).
- The functions with the name end `_f32` use 32-bit numbers (`COMP-1`). GnuCOBOL cannot pass a `COMP-1` `BY VALUE`. Put the number in a `COMP-1` item that is followed by 4 bytes of `LOW-VALUES`, and pass the 8 bytes as a `COMP-2` `BY VALUE`. The file `cobol/test/replay.cob` shows it (`BOX-TAB`). A list or a matrix of `COMP-1` goes `BY REFERENCE` as it is.
- A negative zero in a `COMP-2` item breaks the decimal arithmetic of GnuCOBOL. Test for it before you use `COMPUTE`.
- Every C function can be called from COBOL. Only `lp_solve_steps` takes a C callback; see the section Linear programming. The functions `rm_finite_error_kind_name`, `rm_finite_status_name` and `rm_finite_version` give a C string. Take it with `RETURNING` a `POINTER` and `SET ADDRESS OF` an item that is `BASED`.
- `rm_finite_schedule` writes one record for each payment. The copybooks `rmperiod.cpy` (64-bit) and `rmperiod32.cpy` (32-bit) give the record. Put them after `01 RM-PERIODS.` or `01 RM-PERIODS-F32.`

## Read an error

Your program does not stop when a call cannot give a result. Each function gives back a status number. 0 is good. If it is not 0, do not use the result.

- The kind of the error is the status modulo 256. `CALL "rm_finite_error_kind"` gives it, and `rm_finite_error_kind_name` gives its name.
- The place of the input that is wrong is the status divided by 256, minus 1. It counts every argument of the C function, from 0.
- `RM-DETAIL-FIELD` names the input, and `RM-DETAIL-REASON` says why. They end with a zero byte.

The kinds are: 1 invalid input (`RM-FINITE-INVALID-INPUT`), 2 wrong length or shape (`RM-FINITE-LENGTH-MISMATCH`), 3 singular matrix (`RM-FINITE-SINGULAR`), 4 no finite value (`RM-FINITE-NO-VALUE`), 5 no solution (`RM-FINITE-NO-SOLUTION`), 6 null pointer (`RM-FINITE-NULL-POINTER`), 7 internal failure (`RM-FINITE-PANIC`), 8 unknown error (`RM-FINITE-UNKNOWN-ERROR`).

## Functions

Money that you pay out is negative, and money that you receive is positive. Each rate is the rate for one period, written as a decimal (0.05 means 5 %). Amounts are in your currency. A period is one step of time, for example one month.

<!-- functions -->

### fv

`CALL "rm_finite_fv" USING BY VALUE rate BY VALUE nper BY VALUE pmt BY VALUE pv BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period, in your currency; finite.
- `pv`: amount at the start, in your currency; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The future value, in your currency.

### pv

`CALL "rm_finite_pv" USING BY VALUE rate BY VALUE nper BY VALUE pmt BY VALUE fv BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period; finite.
- `fv`: amount at the end; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The present value, in your currency.

### pmt

`CALL "rm_finite_pmt" USING BY VALUE rate BY VALUE nper BY VALUE pv BY VALUE fv BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, greater than 0.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The payment in each period, in your currency.

### nper

`CALL "rm_finite_nper" USING BY VALUE rate BY VALUE pmt BY VALUE pv BY VALUE fv BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The number of periods. It can have a fraction.

### rate

`CALL "rm_finite_rate" USING BY VALUE nper BY VALUE pmt BY VALUE pv BY VALUE fv BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

**Inputs:**

- `nper`: number of periods; finite, greater than 0.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The rate for one period, as a decimal.

### ipmt

`CALL "rm_finite_ipmt" USING BY VALUE rate BY VALUE per BY VALUE nper BY VALUE pv BY VALUE fv BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The interest part of payment number `per`.

### ppmt

`CALL "rm_finite_ppmt" USING BY VALUE rate BY VALUE per BY VALUE nper BY VALUE pv BY VALUE fv BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The principal part of payment number `per`.

### simple_interest

`CALL "rm_finite_simple_interest" USING BY VALUE principal BY VALUE rate BY VALUE time BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**Inputs:**

- `principal`: starting amount; finite.
- `rate`: decimal rate per time unit; finite.
- `time`: number of time units; finite, 0 or more.

**Result:** The interest earned, in your currency.

### compound_amount

`CALL "rm_finite_compound_amount" USING BY VALUE principal BY VALUE annual_rate BY VALUE periods_per_year BY VALUE years BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

### continuous_amount

`CALL "rm_finite_continuous_amount" USING BY VALUE principal BY VALUE annual_rate BY VALUE years BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how much money you have when interest is added at every moment.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

### effective_rate

`CALL "rm_finite_effective_rate" USING BY VALUE nominal_rate BY VALUE periods_per_year BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**Inputs:**

- `nominal_rate`: the quoted decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The effective yearly rate, as a decimal.

### nominal_rate

`CALL "rm_finite_nominal_rate" USING BY VALUE effective_rate BY VALUE periods_per_year BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**Inputs:**

- `effective_rate`: the real decimal yearly rate; finite, greater than -1.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The quoted yearly rate, as a decimal.

### time_to_multiple

`CALL "rm_finite_time_to_multiple" USING BY VALUE rate BY VALUE multiple BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

**Inputs:**

- `rate`: decimal rate per time unit; finite, greater than -1.
- `multiple`: the growth factor you want (2 means double); finite, greater than 0.

**Result:** The time, in the time unit of the rate.

### annuity_pv

`CALL "rm_finite_annuity_pv" USING BY VALUE rate BY VALUE nper BY VALUE payment BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you what a series of equal payments is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The present value, in your currency.

### annuity_fv

`CALL "rm_finite_annuity_fv" USING BY VALUE rate BY VALUE nper BY VALUE payment BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how much a series of equal payments grows to by the end.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The future value, in your currency.

### growing_annuity_pv

`CALL "rm_finite_growing_annuity_pv" USING BY VALUE rate BY VALUE growth BY VALUE nper BY VALUE payment BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth of the payment per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

### perpetuity

`CALL "rm_finite_perpetuity" USING BY VALUE rate BY VALUE payment BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than 0.
- `payment`: amount of each payment; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The present value, in your currency.

### growing_perpetuity

`CALL "rm_finite_growing_perpetuity" USING BY VALUE rate BY VALUE growth BY VALUE payment BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth per period; finite, greater than -1; less than `rate`.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

### sinking_fund_payment

`CALL "rm_finite_sinking_fund_payment" USING BY VALUE rate BY VALUE nper BY VALUE future_value BY VALUE when BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how much to save in each period to reach a target amount.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, greater than 0.
- `future_value`: the target amount; finite.
- `when`: `RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1).

**Result:** The payment in each period, in your currency.

### straight_line

`CALL "rm_finite_straight_line" USING BY VALUE cost BY VALUE salvage BY VALUE life BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.

**Result:** The depreciation of one period, in your currency.

### declining_balance

`CALL "rm_finite_declining_balance" USING BY VALUE cost BY VALUE salvage BY VALUE life BY VALUE period BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

### double_declining_balance

`CALL "rm_finite_double_declining_balance" USING BY VALUE cost BY VALUE salvage BY VALUE life BY VALUE period BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

### sum_of_years_digits

`CALL "rm_finite_sum_of_years_digits" USING BY VALUE cost BY VALUE salvage BY VALUE life BY VALUE period BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

### balance_after

`CALL "rm_finite_balance_after" USING BY VALUE rate BY VALUE nper BY VALUE principal BY VALUE k BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how much you still owe on a loan after some payments.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.
- `k`: the number of payments made; a whole number from 0 to `nper`.

**Result:** The balance, in your currency. It is 0 when `k` equals `nper`.

### total_interest

`CALL "rm_finite_total_interest" USING BY VALUE rate BY VALUE nper BY VALUE principal BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The total interest, in your currency.

### total_paid

`CALL "rm_finite_total_paid" USING BY VALUE rate BY VALUE nper BY VALUE principal BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the total of all payments of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The sum of all payments, in your currency.

### npv

`CALL "rm_finite_npv" USING BY VALUE rate BY REFERENCE values BY VALUE count BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**Inputs:**

- `rate`: decimal rate per step; finite, greater than -1.
- `values`: the amounts; at least one, all finite.

**Result:** The net present value, in your currency.

### irr

`CALL "rm_finite_irr" USING BY REFERENCE values BY VALUE count BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both a negative and a positive amount.

**Result:** The internal rate of return per time step, as a decimal.

### mirr

`CALL "rm_finite_mirr" USING BY REFERENCE values BY VALUE count BY VALUE finance_rate BY VALUE reinvest_rate BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both signs.
- `finance_rate`: decimal rate that you pay on money you borrow; finite, greater than -1.
- `reinvest_rate`: decimal rate that you earn on gains; finite, greater than -1.

**Result:** The modified internal rate of return per time step.

### add

`CALL "rm_finite_add" USING BY VALUE rows BY VALUE cols BY REFERENCE a BY REFERENCE b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Adds two tables of numbers, cell by cell.

**Inputs:**

- `a`, `b`: matrices of the same size; finite numbers.

**Result:** The sum is written to `out`.

### multiply

`CALL "rm_finite_multiply" USING BY VALUE m BY VALUE k BY VALUE p BY REFERENCE a BY REFERENCE b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**Inputs:**

- `a`, `b`: matrices of finite numbers; `b` has as many rows as `a` has columns.

**Result:** The product is written to `out`.

### power

`CALL "rm_finite_power" USING BY VALUE n BY REFERENCE a BY VALUE e BY REFERENCE out BY REFERENCE work BY REFERENCE detail RETURNING code`

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

**Inputs:**

- `a`: the matrix; `n` by `n` finite numbers.
- `e`: the power; a whole number, 0 or more.

**Result:** The matrix to the power `e` is written to `out`.

### determinant

`CALL "rm_finite_determinant" USING BY VALUE n BY REFERENCE a BY REFERENCE work BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**Inputs:**

- `a`: the matrix; `n` by `n` finite numbers.

**Result:** The determinant.

### solve

`CALL "rm_finite_solve" USING BY VALUE n BY REFERENCE a BY REFERENCE b BY REFERENCE x BY REFERENCE work BY REFERENCE detail RETURNING code`

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

**Inputs:**

- `a`: the coefficient matrix; `n` by `n` finite numbers.
- `b`: the right-hand side; `n` finite numbers.

**Result:** The unknowns are written to `out`.

### inverse

`CALL "rm_finite_inverse" USING BY VALUE n BY REFERENCE a BY REFERENCE out BY REFERENCE work BY REFERENCE detail RETURNING code`

**In plain words:** Finds the table that undoes another table.

**Inputs:**

- `a`: the matrix; `n` by `n` finite numbers.

**Result:** The inverse is written to `out`.

### is_row_stochastic

`CALL "rm_finite_is_row_stochastic" USING BY VALUE n BY REFERENCE p BY VALUE tol BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**Inputs:**

- `p`: the matrix; `n` by `n` finite numbers.
- `tol`: the allowed error of a row sum; finite, 0 or more.

**Result:** `out` is 1 when the matrix is valid, 0 when it is not.

### distribution_after

`CALL "rm_finite_distribution_after" USING BY VALUE n BY REFERENCE p BY REFERENCE start BY VALUE steps BY REFERENCE out BY REFERENCE work BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

**Inputs:**

- `p`: the transition matrix; `n` by `n` finite numbers.
- `start`: the chances at the start; `n` finite numbers.
- `steps`: the number of steps; a whole number, 0 or more.

**Result:** The chances after `steps` are written to `out`.

### stationary_distribution

`CALL "rm_finite_stationary_distribution" USING BY VALUE n BY REFERENCE p BY REFERENCE out BY REFERENCE work BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

**Inputs:**

- `p`: the transition matrix; `n` by `n` finite numbers.

**Result:** The long-term chances are written to `out`.

### fundamental_matrix

`CALL "rm_finite_fundamental_matrix" USING BY VALUE t BY REFERENCE q BY REFERENCE out BY REFERENCE work BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how often the chain visits each transient state before it stops.

**Inputs:**

- `q`: the transient matrix; `t` by `t` finite numbers.

**Result:** The fundamental matrix is written to `out`.

### expected_steps

`CALL "rm_finite_expected_steps" USING BY VALUE t BY REFERENCE q BY REFERENCE out BY REFERENCE work BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

**Inputs:**

- `q`: the transient matrix; `t` by `t` finite numbers.

**Result:** The expected number of steps for each start state is written to `out`.

### absorption_probabilities

`CALL "rm_finite_absorption_probabilities" USING BY VALUE t BY VALUE a BY REFERENCE q BY REFERENCE r BY REFERENCE out BY REFERENCE work BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

**Inputs:**

- `q`: the transient matrix; `t` by `t` finite numbers.
- `r`: the exit matrix; `t` by `a` finite numbers.

**Result:** The chances are written to `out`.

### schedule

`CALL "rm_finite_schedule" USING BY VALUE rate BY VALUE nper BY VALUE principal BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** `out` has one period record for each payment, with `number`, `payment`, `interest`, `principal` and `balance`.

<!-- end functions -->

## Uncertainty: inputs with a standard deviation

The plain calls above do not change. Their signatures, status codes, results and speed are the same as before. This section is for a program that knows how far each input can be wrong.

For each function there is a second entry that ends in `-U`. It is a paragraph in `rmfinite-u-proc.cpy`; you run it with `PERFORM RM-PMT-U`. It calls `rm_finite_pmt_propagate` from the C library with the arrays by reference.

| | Plain call | `-U` entry |
|---|---|---|
| Call | `CALL "rm_finite_pmt" USING BY VALUE ...` | `PERFORM RM-PMT-U` |
| Input | one number for each input | one value and one `std_dev` for each real input, in the plain order (`RMU-VALUE(n)`, `RMU-STD-DEV(n)`) |
| Result | `RESULT-VALUE` | `RMU-OUT-VALUE` (the same bits as the plain call), `RMU-OUT-STD-DEV`, and the gradient `RMU-GRAD(n)` |
| Integer and `when` inputs | by value | `RMU-INT-<NAME>` and `RMU-WHEN` (exact, no deviation) |
| Correlations | not used | none (the identity) unless `RMU-USE-CORR` is 1; then `RMU-CORR`, row by row |
| Note | not used | `RMU-NOTE-KIND`, `RMU-NOTE-POSITION` and `RMU-NOTE-TEXT` |

Put `COPY "rmfinite-u-data.cpy".` in `WORKING-STORAGE SECTION`, after `rmfinite.cpy`, and `COPY "rmfinite-u-proc.cpy".` at the end of `PROCEDURE DIVISION`, after `STOP RUN`. A negative or nonfinite `std_dev` gives the status `RM-FINITE-INVALID-STD-DEV` (16), and `RM-DETAIL-REASON` names `std_dev`.

Read the note after every call. When `RMU-CODE` is 0, `RMU-NOTE-KIND` is 0 (nothing to report), `RM-FINITE-NOTE-NEAR-LIMIT` (1: two deviations of the input at `RMU-NOTE-POSITION` leave its range, the result is still good) or `RM-FINITE-NOTE-UNAVAILABLE` (2: the deviation has no value). `RMU-NOTE-TEXT` holds the text from `rm_finite_math_note_text`.

The example `cobol/example/uncertain.cob` runs the entry of `pmt` with a measured rate, then reads a `near_limit` note, then shows the refusal of a negative deviation:

<!-- uncertain example output -->
```
monthly payment: -193.33
std_dev: 2.79
gradient of pv: -0.0193
note kind: 0000000000
note kind: 0000000001 input: 0000000001
note text: near_limit
refused: std_dev is negative, infinite or NaN
```

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Release notes

- **0.1.1 (in the repository, no tag yet):** the first COBOL binding. It has copybooks and the call rules for all the functions of the C library in 64-bit and 32-bit numbers. The version is the version of the Rust crate.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md).

## Help

If you find a fault or have a question, open an issue: [issues page](https://github.com/ricemath/ricemath-finite-math/issues).

## Linear programming

The functions `lp_solve`, `lp_solve_exact` and `lp_solve_steps` are in the COBOL package. You call the C function directly with `CALL "rm_finite_lp_solve"`, and so on. The call table of the generator has no part in it, so there are no wrapper paragraphs and no new copybook fields.

- `sense` is 0 to maximize and 1 to minimize. `n` and `m` are `PIC 9(18) COMP-5`, `BY VALUE`. They must be 1 to 64.
- `relations` is a table of `PIC S9(9) COMP-5`: -1 for `<=`, 0 for `=`, 1 for `>=`.
- `lp_solve` takes `COMP-2` tables. `a` has `m` rows of `n` columns, row by row.
- `lp_solve_exact` and `lp_solve_steps` take tables of `PIC S9(18) COMP-5` for each numerator and each denominator.
- The result record of `lp_solve_exact` is ten pointers: `x_num`, `x_den`, `objective_num`, `objective_den`, `slack_num`, `slack_den`, `dual_num`, `dual_den`, `reduced_cost_num`, `reduced_cost_den`. Fill each with `SET pointer TO ADDRESS OF item`, and pass the record `BY REFERENCE`.
- `lp_solve_steps` takes a callback. Get its address with `SET step-pointer TO ENTRY "name"` and pass the `PROCEDURE-POINTER` `BY VALUE`. The entry gets `user`, `phase`, `rows`, `cols`, `num`, `den`, `entering` and `leaving`, all `BY VALUE`. It gives the result in `RETURN-CODE`: 0 to go on. This replaces the statement above that no function takes a callback.
- An invalid input (for example `n` = 0) gives the status code of kind 1 and the program goes on.

The test `cobol/test/lp.cob` shows all three calls and one invalid input.

## Bonds and day counts

COBOL does not offer `bond_price`, `bond_yield`, `bond_duration`, `zero_coupon_price`, `zero_coupon_yield`, `day_count_factor`, `days_between` and `is_leap_year` yet. The reason: The COBOL calls are made from the C header by a generator that handles only one result for each call; these functions return several values and take dates, and the generator does not cover that shape yet. The functions are in C, Python, C# and Java, and in Rust; see [the function list](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/functions.md#bonds-and-day-counts).

The whole-task functions `loan_summary`, `loan_compare`, `extra_payment_effect`, `savings_goal` are not in this package. It gives a record of several results; the single functions that it joins are in this language.

## Cash flows on dates

The dated cash flow functions (`xnpv`, `xnpv_with`, `xirr`, `xirr_all`, `npv_dated`, `irr_dated`, `xnpv_u`, `xirr_u`) are not in the COBOL package yet. The call table has no 64-bit day array and no call with two results. Use the C library. `xnpv_dates` is only in Rust.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
