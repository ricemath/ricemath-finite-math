# ricemath-finite-math

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

## In plain words

`ricemath-finite-math` is a library of ready-made calculations for money and for small tables of numbers. You give it a loan, a savings plan or a list of payments, and it gives you the payment, the interest or the value.

**What you can do with it:**

- Find the payment of a loan with [pmt](#pmt), and split a payment into [interest](https://en.wikipedia.org/wiki/Interest) and <abbr title="the amount that you borrowed, before interest">principal</abbr> with [ipmt](#ipmt) and [ppmt](#ppmt).
- Print the whole loan table and see what you still owe: [schedule](#schedule), [balance_after](#balance_after), [total_interest](#total_interest).
- Find what money in the future is worth today, or the reverse: [pv](#pv), [fv](#fv), [annuity_pv](#annuity_pv), [perpetuity](#perpetuity).
- Compare projects that pay and receive money at different times: [npv](#npv), [irr](#irr), [mirr](#mirr).
- Compare interest offers and answer "when will my money double?": [compound_amount](#compound_amount), [effective_rate](#effective_rate), [time_to_multiple](#time_to_multiple).
- Spread the cost of equipment over its life: [straight_line](#straight_line), [declining_balance](#declining_balance), [sum_of_years_digits](#sum_of_years_digits).
- Solve linked equations and invert a table of numbers: [solve](#solve), [inverse](#inverse), [determinant](#determinant).
- Follow a system that moves between states with fixed chances: [distribution_after](#distribution_after), [stationary_distribution](#stationary_distribution), [expected_steps](#expected_steps).

**Who uses it:**

- Students and teachers of finite mathematics or engineering economics, who check the answers of exercises.
- Developers of banking, accounting or budgeting software, who need a loan table or a present value that is correct.
- Accountants and analysts, who write programs that spread the cost of equipment over its life.
- Operations researchers and data analysts, who study how customers move between shops or how long a process takes to end.

**Main topics:**

- [Time value of money](https://en.wikipedia.org/wiki/Time_value_of_money): money now is worth more than the same money later. [fv](#fv), [pv](#pv), [pmt](#pmt), [nper](#nper) and [rate](#rate) all come from this one idea.
- [Interest](https://en.wikipedia.org/wiki/Interest) and [compound interest](https://en.wikipedia.org/wiki/Compound_interest): the price of using money, and interest that earns interest. See [Interest and rates](#interest-and-rates).
- [Annuities](https://en.wikipedia.org/wiki/Annuity) and [perpetuities](https://en.wikipedia.org/wiki/Perpetuity): series of equal payments, with an end or without one. See [Annuities](#annuities).
- [Amortization schedules](https://en.wikipedia.org/wiki/Amortization_schedule): the table that shows how you pay back a loan. See [Loan tables](#loan-tables).
- [Net present value](https://en.wikipedia.org/wiki/Net_present_value) and [internal rate of return](https://en.wikipedia.org/wiki/Internal_rate_of_return): two ways to judge a project. See [Cash flows](#cash-flows).
- [Depreciation](https://en.wikipedia.org/wiki/Depreciation): the loss of value of an asset over time. See [Depreciation](#depreciation).
- [Matrices](https://en.wikipedia.org/wiki/Matrix_%28mathematics%29) and [systems of linear equations](https://en.wikipedia.org/wiki/System_of_linear_equations): tables of numbers, and equations that you solve together. See [Matrices](#matrices) and [Linear systems](#linear-systems).
- [Markov chains](https://en.wikipedia.org/wiki/Markov_chain) and [absorbing Markov chains](https://en.wikipedia.org/wiki/Absorbing_Markov_chain): a system that moves between states with fixed chances, and one that stops in some states. See [Markov chains](#markov-chains) and [Absorbing chains](#absorbing-chains).
- [Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic): how a computer stores real numbers. The library works with `f32` and `f64` and gives the same answer on every computer.

**A small example.** You save 100 now and 100 at the end of each month for 10 years at 5 % a year. The monthly rate is 0.05 / 12, and there are 120 periods. Money that you pay out is negative, by the <abbr title="Money that you pay out is negative. Money that you receive is positive.">sign rule</abbr>. This code comes from the tests of the library:

```rust
use ricemath_finite_math::{When, fv};
let v = fv(0.05_f64 / 12.0, 120.0, -100.0, -100.0, When::End).unwrap();
// v is 15692.92889433575
```

After 10 years you have about 15 692.93.

![A time line with an arrow up for the money that you receive and arrows down for the payments](../images/cash-flow-timeline.svg)

In Rust, each function `name` takes `f64`, `name_f32` takes `f32` and rounds the result once, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. For example, `simple_interest(100.0, 0.05, 2.0)` gives `10.0`; `simple_interest_f32(100.0_f32, 0.05, 2.0)` gives `10.0`; `simple_interest_u` with measured inputs `100.0`, `0.05` and `2.0` gives nominal value `10.0`; and `simple_interest_ratio(100, (1, 20), 2)` gives `10.0`. A ratio result is exact when its formula uses only addition, subtraction, multiplication, division and whole powers, with no cases. Otherwise the ratio inputs are each rounded once to `f64` and the plain function gives the result. A 64-bit integer that `f64` cannot hold is an error. The list of forms is in `docs/number-forms.tsv`.

## Numbers with an uncertainty

Each function below has a line `With uncertainty`. It names the uncertain form, the limits and corners that give a warning, and the jumps where an output is unavailable. See the [guide](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md).


## Words to know

Each term links to its article on Wikipedia where one exists. Hover over a dotted word to see its short meaning.

- **[Function](https://en.wikipedia.org/wiki/Function_%28computer_programming%29)**: a ready-made calculation that you call with inputs and that gives a result.
- **[Rate](https://en.wikipedia.org/wiki/Interest_rate)**: the share of an amount that is added in one period, written as a decimal. 0.05 means 5 %.
- **Period**: one step of time, for example one month. A rate and a count of periods must use the same step.
- **Principal**: the amount of a loan, or the amount at the start.
- **[Present value](https://en.wikipedia.org/wiki/Present_value)**: what a future amount is worth today.
- **[Future value](https://en.wikipedia.org/wiki/Future_value)**: what an amount is worth at a later time.
- **Payment**: money that you pay or receive in each period.
- **Sign rule**: money that you pay out is negative, and money that you receive is positive.
- **[Interest](https://en.wikipedia.org/wiki/Interest)**: the price of using money for some time.
- **[Nominal rate](https://en.wikipedia.org/wiki/Nominal_interest_rate)**: the yearly rate as quoted, before interest is added several times in the year.
- **[Effective rate](https://en.wikipedia.org/wiki/Effective_interest_rate)**: the real yearly rate after interest is added several times in the year.
- **[Annuity](https://en.wikipedia.org/wiki/Annuity)**: a series of equal payments.
- **[Perpetuity](https://en.wikipedia.org/wiki/Perpetuity)**: a payment that never ends.
- **[Amortization](https://en.wikipedia.org/wiki/Amortization_schedule)**: paying back a loan with payments that cover interest and principal.
- **[Depreciation](https://en.wikipedia.org/wiki/Depreciation)**: the loss of value of an asset as time passes.
- **[Salvage value](https://en.wikipedia.org/wiki/Residual_value)**: the value of an asset at the end of its life.
- **[Matrix](https://en.wikipedia.org/wiki/Matrix_%28mathematics%29)**: a table of numbers with rows and columns. You pass it as one flat list, row by row.
- **[Singular matrix](https://en.wikipedia.org/wiki/Invertible_matrix)**: a matrix that has no inverse. Equations that use it have no single answer.
- **[Markov chain](https://en.wikipedia.org/wiki/Markov_chain)**: a set of states with a fixed chance to move from each state to each other state.
- **[Absorbing state](https://en.wikipedia.org/wiki/Absorbing_Markov_chain)**: a state that the chain never leaves.
- **[Float](https://en.wikipedia.org/wiki/Floating-point_arithmetic)**: a number with a decimal point in a computer. The library works with `f32` and `f64`. It does not round money to cents.
- **Finite**: a normal number. [Not a number (NaN)](https://en.wikipedia.org/wiki/NaN) and [infinity](https://en.wikipedia.org/wiki/Infinity) are not finite.
- **[Time value of money](https://en.wikipedia.org/wiki/Time_value_of_money)**: the idea that money now is worth more than the same money later. The functions of the first group solve one equation that states this idea.
- **[Discounting](https://en.wikipedia.org/wiki/Discounting)**: dividing a future amount by a growth factor to find its value today.
- **[Compound interest](https://en.wikipedia.org/wiki/Compound_interest)**: interest that is added to the amount and then earns interest too.
- **Level payment**: a payment that has the same size in every period.
- **Balance**: the part of a loan that you still owe.
- **[Logarithm](https://en.wikipedia.org/wiki/Logarithm)**: the power to which you raise a base to get a number. The library uses it to find a number of periods.
- **[Root-finding](https://en.wikipedia.org/wiki/Root-finding_algorithm)**: a search for the input at which a function gives 0. [rate](#rate), [irr](#irr) and [mirr](#mirr) use it.
- **[Pivot](https://en.wikipedia.org/wiki/Pivot_element)**: the entry that you divide by in a step of elimination. The library picks the largest entry in the column.
- **[Identity matrix](https://en.wikipedia.org/wiki/Identity_matrix)**: a square matrix with 1 on the diagonal and 0 elsewhere. It changes nothing when you multiply by it.
- **[Row-major order](https://en.wikipedia.org/wiki/Row-_and_column-major_order)**: a table stored as one flat list with row 0 first, then row 1, and so on.
- **[Stochastic matrix](https://en.wikipedia.org/wiki/Stochastic_matrix)**: a matrix of chances in which each row sums to 1.
- **Transient state**: a state of an absorbing chain that the chain can leave for ever.
- **Scratch list (`work`)**: a list that you give to a function for its own use. The library allocates no memory, so you provide it.

## How the parts fit together

![A map of the function groups: interest and rates feed loans and savings, which lead to payment parts and loan tables; matrices lead to linear systems, Markov chains and absorbing chains](../images/function-map.svg)

The library has two kinds of functions: functions for money over time, and functions for tables of numbers.

**Money over time (blue in the drawing):**

- Start with the equation of the time value of money. [fv](#fv), [pv](#pv), [pmt](#pmt), [nper](#nper) and [rate](#rate) each solve it for one unknown. Use the function whose result you want.
- Use [compound_amount](#compound_amount), [continuous_amount](#continuous_amount), [effective_rate](#effective_rate) and [nominal_rate](#nominal_rate) to get the right rate for one period before you call the functions above. [time_to_multiple](#time_to_multiple) answers "how long?" for a growth factor.
- After [pmt](#pmt), call [ipmt](#ipmt) and [ppmt](#ppmt) to split one payment into interest and principal. The two parts add up to the payment.
- For a loan with equal payments and positive amounts, use [schedule](#schedule) to list every payment. Use [balance_after](#balance_after), [total_interest](#total_interest) or [total_paid](#total_paid) when you need one number and no table.

**Other groups on their own (orange):**

- Cash flows: [npv](#npv) values a list at a rate that you choose. [irr](#irr) finds the rate at which [npv](#npv) is 0. [mirr](#mirr) does the same with two named rates.
- Annuities: use [annuity_pv](#annuity_pv) or [annuity_fv](#annuity_fv) for equal payments, [growing_annuity_pv](#growing_annuity_pv) when the payments grow, and [perpetuity](#perpetuity) or [growing_perpetuity](#growing_perpetuity) when they never end. [sinking_fund_payment](#sinking_fund_payment) finds the payment that reaches a target.
- Depreciation: choose one of [straight_line](#straight_line), [declining_balance](#declining_balance), [double_declining_balance](#double_declining_balance) or [sum_of_years_digits](#sum_of_years_digits).

**Tables of numbers (green in the drawing):**

- [add](#add), [multiply](#multiply) and [power](#power) work on matrices. [power](#power) repeats [multiply](#multiply).
- [solve](#solve), [inverse](#inverse) and [determinant](#determinant) work on square matrices. Prefer [solve](#solve) when you want one answer. Call [inverse](#inverse) when you need the whole inverse.
- A Markov chain starts with a matrix of chances. Check it with [is_row_stochastic](#is_row_stochastic). Then call [distribution_after](#distribution_after) to look some steps ahead, or [stationary_distribution](#stationary_distribution) to look very far ahead.
- An absorbing chain splits the matrix into blocks. [fundamental_matrix](#fundamental_matrix) comes first. [expected_steps](#expected_steps) and [absorption_probabilities](#absorption_probabilities) use the same idea.

The `batch` module holds functions that do many calculations of [simple_interest](#simple_interest) or [straight_line](#straight_line) in one call.

## Loans and savings over time

These functions use the sign rule: money that you pay out is negative, and money that you receive is positive. Each `rate` is the rate for one period (for example, the yearly rate divided by 12 for monthly payments), written as a decimal (0.05 means 5 %). `when` is `When::End` (pay at the end of each period, the default) or `When::Begin` (pay at the start).

### fv

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

**More detail:** This is the [future value](https://en.wikipedia.org/wiki/Future_value) in the [time value of money](https://en.wikipedia.org/wiki/Time_value_of_money): what the money is worth at the end. Each period, the balance grows by the rate. Each payment adds to the balance and grows too. With a rate of 0 the formula is just `-(pv + pmt * nper)`. For example, 12 payments of -100 at a rate of 0 give 1200. A rate near 0 uses `ln_1p` and `exp_m1`, so the answer stays accurate there.

**How it fits:** Call [pv](#pv) to go the other way, from the future to today. Call [pmt](#pmt) to find the payment that reaches a given `fv`. For payments that all have the same sign, [annuity_fv](#annuity_fv) is the same idea.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period, in your currency; finite.
- `pv`: amount at the start, in your currency; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The future value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type.

**With uncertainty:** Call `fv_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper >= 0; amounts finite). Corners and jumps: Z, W; nper = 0 is the one-sided domain edge. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Closed form of compound growth, with a stable form when the rate is near 0.

**Sources:** derived in this repository. Method: docs/methods/tvm.md#fv.

### pv

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

**More detail:** This is the [present value](https://en.wikipedia.org/wiki/Present_value): what future money is worth today, after [discounting](https://en.wikipedia.org/wiki/Discounting). The library divides the future amounts by the growth factor `(1 + rate)^nper`. With a rate of 0 the result is `-(fv + pmt * nper)`. For example, 12 payments of -100 at a rate of 0 are worth 1200 today. When the growth is positive, the code multiplies by `exp(-x)` instead of dividing by `exp(x)`, so that no step overflows.

**How it fits:** Call [fv](#fv) for the amount at the end. Call [pmt](#pmt) to turn a loan amount into a payment. [annuity_pv](#annuity_pv) is the same idea with positive amounts.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large.

**With uncertainty:** Call `pv_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper >= 0; amounts finite). Corners and jumps: Z, X, W; nper = 0 is the one-sided domain edge. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Closed form of discounting, with a stable form when the rate is near 0.

**Sources:** derived in this repository. Method: docs/methods/tvm.md#pv.

### pmt

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

**More detail:** This function solves the one equation of the [time value of money](https://en.wikipedia.org/wiki/Time_value_of_money) for the level payment, the payment that is the same in every period. The answer follows the sign rule: a loan of +1200 paid back in 12 periods at a rate of 0 gives -100 each period. At a rate of 0 the formula is `-(fv + pv) / nper`. A result that is not finite is an error.

**How it fits:** Use [ipmt](#ipmt) and [ppmt](#ppmt) to split the payment into interest and principal. Use [nper](#nper) to find how long a payment takes to pay off the loan. [sinking_fund_payment](#sinking_fund_payment) is the same question for a target with positive amounts.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, greater than 0.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The payment in each period, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large.

**With uncertainty:** Call `pmt_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper > 0; amounts finite). Corners and jumps: Z, X, U, W. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Solves the time value of money equation for the payment.

**Sources:** derived in this repository. Method: docs/methods/tvm.md#pmt.

## Number of periods and rate

These functions find an unknown number of periods or an unknown rate. The sign rule of the first group applies.

### nper

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

**More detail:** This function solves the time value of money equation for the number of periods. It uses a [logarithm](https://en.wikipedia.org/wiki/Logarithm), because the number of periods is the exponent in the growth factor. The result can have a fraction, for example 12.5 payments, and the library does not round it to whole payments. At a rate of 0 the formula is `-(fv + pv) / pmt`, so `pmt` must not be 0. For example, a loan of 1200 with payments of -100 at a rate of 0 takes 12 periods.

**How it fits:** Use [rate](#rate) to solve for the rate instead. Use [pmt](#pmt) when you know the number of periods and want the payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The number of periods. It can have a fraction.

**It fails when:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer.

**With uncertainty:** Call `nper_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; amounts finite; at zero rate payment != 0; otherwise denominator != 0 and log argument > -1). Corners and jumps: Z, W; denominator = 0 and log argument = -1 are singular boundaries. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Solves the time value of money equation for the number of periods with a logarithm.

**Sources:** NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function nper in numpy_financial/_financial.py (docstring and code) (formula; read directly); Wheeler, D. A., Rathke, E., Weir, R. (Eds.) (2009), Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12, as cited in the references of nper in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/periods_rate.md#nper.

### rate

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

**More detail:** This function finds the rate that makes the time value of money equation true. No closed formula exists for the rate, so the code uses a [root-finding algorithm](https://en.wikipedia.org/wiki/Root-finding_algorithm). It checks the equation on a grid of rates from `ln(1 + r)` = -40 to 14. It refines the first sign change on each side of 0 with the Illinois method. It returns the root with the smallest absolute rate. Two roots in one grid cell give no sign change, so the search can miss them.

**How it fits:** Use [nper](#nper) to solve for the number of periods instead. For payments that are not equal, use [irr](#irr).

**Inputs:**

- `nper`: number of periods; finite, greater than 0.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The rate for one period, as a decimal.

**It fails when:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root.

**With uncertainty:** Call `rate_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (nper > 0; amounts finite; a root must be found on the search grid). Corners and jumps: R, W; zero residual at r = 0; root collision and loss of bracket. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Searches for the root of the time value of money equation on a grid, then refines it.

**Sources:** NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function rate in numpy_financial/_financial.py (docstring and code) (formula; read directly); Wheeler, D. A., Rathke, E., Weir, R. (Eds.) (2009), Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12, as cited in the references of rate in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/periods_rate.md#rate.

## Interest and principal in a payment

These functions split one payment of a loan into interest and principal. The sign rule applies.

![Six bars of equal height: in each bar the interest part gets smaller and the principal part gets larger from the first payment to the last](../images/loan-payment-split.svg)

### ipmt

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

**More detail:** Each payment of a loan pays the interest first. The rest of the payment reduces the <abbr title="the amount that you borrowed, before interest">principal</abbr>. This function takes the balance just before payment `per` and multiplies it by the rate. The balance comes from [fv](#fv) after `per - 1` payments. With `When::Begin`, the first payment has 0 interest, because you pay before any time has passed. At a rate of 0 the interest is 0.

**How it fits:** [ppmt](#ppmt) gives the other part of the payment. [pmt](#pmt) gives the whole payment, and the two parts add up to it. [schedule](#schedule) lists all payments of a loan with positive amounts.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The interest part of payment number `per`.

**It fails when:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`.

**With uncertainty:** Call `ipmt_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper > 0; 1 <= per <= nper; amounts finite). Corners and jumps: Z, X, W; Begin and per = 1 returns zero. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Takes the balance before the payment and multiplies it by the rate.

**Sources:** NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function ipmt in numpy_financial/_financial.py (docstring and code) (formula; read directly); Wheeler, D. A., Rathke, E., Weir, R. (Eds.) (2009), Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12, as cited in the references of ipmt in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/payment_parts.md#ipmt.

### ppmt

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

**More detail:** The principal part of a payment is the whole payment minus its interest part. Because the sign rule makes loan payments negative, the principal part is also negative for a positive loan. The principal part gets larger from one payment to the next, because the interest part shrinks. At a rate of 0 the whole payment is principal. For example, a loan of 1000 over 10 periods at a rate of 0 gives -100 for payment 1.

**How it fits:** [ipmt](#ipmt) gives the interest part. [pmt](#pmt) gives the whole payment. [balance_after](#balance_after) tells you the loan balance after any number of payments.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The principal part of payment number `per`.

**It fails when:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`.

**With uncertainty:** Call `ppmt_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper > 0; 1 <= per <= nper; amounts finite). Corners and jumps: Z, X, E, W; Begin and per = 1 returns pmt. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Takes the whole payment and subtracts the interest part.

**Sources:** NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function ppmt in numpy_financial/_financial.py (docstring and code) (formula; read directly); Wheeler, D. A., Rathke, E., Weir, R. (Eds.) (2009), Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12, as cited in the references of ppmt in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/payment_parts.md#ppmt.

## Cash flows

A cash flow list holds amounts at equal time steps. The first amount is today. A negative amount is a payment, and a positive amount is a receipt.

### npv

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**More detail:** The [net present value](https://en.wikipedia.org/wiki/Net_present_value) adds up the value today of every amount in the list. The amount at step `t` is divided by `(1 + rate)^t`, and the library writes this as `exp(-t * ln_1p(rate))`. The first amount is at step 0 and is not discounted. A positive result means that the receipts are worth more than the payments at that rate. For example, the list -200, 80, 140 at a rate of 0 gives 20.

**How it fits:** [irr](#irr) finds the rate at which `npv` is 0. [mirr](#mirr) does the same with separate rates for borrowing and investing.

**Inputs:**

- `rate`: decimal rate per step; finite, greater than -1.
- `values`: the amounts; at least one, all finite.

**Result:** The net present value, in your currency.

**It fails when:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Divides each amount by the growth factor of its time step and adds them.

**Sources:** NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function npv in numpy_financial/_financial.py (docstring and code) (formula; read directly); Gitman, L. J. (2003), Principles of Managerial Finance, Brief, as cited in the references of npv in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/cash_flows.md#npv.

### irr

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**More detail:** The [internal rate of return](https://en.wikipedia.org/wiki/Internal_rate_of_return) is the rate at which [npv](#npv) is 0. It is a way to compare projects: a higher rate is a better return. The code searches a grid of rates, finds the first sign change of the net present value on each side of 0, and refines it. It returns the root with the smallest absolute rate. A list with several sign changes can have several returns, and the search can miss two roots that lie in one grid cell. For example, -200 now and 220 one step later give 0.1, which is 10 %.

**How it fits:** Call [npv](#npv) with the result to check that it gives about 0. Call [mirr](#mirr) when you want to name the rates for borrowing and investing. Use [rate](#rate) when the payments are equal.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both a negative and a positive amount.

**Result:** The internal rate of return per time step, as a decimal.

**It fails when:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Searches for the rate where the net present value is 0.

**Sources:** NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function irr in numpy_financial/_financial.py (docstring and code) (formula; read directly); Gitman, L. J. (2003), Principles of Managerial Finance, Brief, as cited in the references of irr in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/cash_flows.md#irr.

### mirr

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

**More detail:** The [modified internal rate of return](https://en.wikipedia.org/wiki/Modified_internal_rate_of_return) avoids a weak point of [irr](#irr): it assumes that you borrow at `finance_rate` and invest gains at `reinvest_rate`. The code grows the receipts at the reinvest rate, discounts the payments at the finance rate, and takes the `(n-1)`th root of their ratio (with `n` amounts), multiplies by `1 + reinvest_rate` and subtracts 1. Zero amounts stay in the list, because they keep the time steps in place. For example, -200 and 220 with both rates 0 give 0.1.

**How it fits:** Use [irr](#irr) when you have no separate rates. Use [npv](#npv) to value the same list at a rate that you choose.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both signs.
- `finance_rate`: decimal rate that you pay on money you borrow; finite, greater than -1.
- `reinvest_rate`: decimal rate that you earn on gains; finite, greater than -1.

**Result:** The modified internal rate of return per time step.

**It fails when:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Compares the grown receipts with the discounted payments and takes a root.

**Sources:** NumPy Developers (2026), numpy-financial, numpy_financial/_financial.py (BSD-3-Clause), function mirr in numpy_financial/_financial.py (docstring and code) (formula; read directly); Wheeler, D. A., Rathke, E., Weir, R. (Eds.) (2009), Open Document Format for Office Applications (OpenDocument) v1.2, Part 2: Recalculated Formula (OpenFormula) Format, Pre-Draft 12, as cited in the references of mirr in numpy_financial/_financial.py (see-also; not read; known through numpy-financial, numpy_financial/_financial.py (BSD-3-Clause)). Method: docs/methods/cash_flows.md#mirr.

## Interest and rates

Rates are decimals (0.05 means 5 %). Match the time unit of the rate and the time.

### simple_interest

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**More detail:** With [simple interest](https://en.wikipedia.org/wiki/Interest) the interest does not earn interest. The formula is `principal * rate * time`. The result is the interest alone, not the interest plus the principal. For example, 100 at 5 % for 2 time units gives 10. The rate and the time must use the same time unit.

**How it fits:** [compound_amount](#compound_amount) is the version where interest earns interest.The function `simple_interest_batch` in the `batch` module does many such calculations at once.

**Inputs:**

- `principal`: starting amount; finite.
- `rate`: decimal rate per time unit; finite.
- `time`: number of time units; finite, 0 or more.

**Result:** The interest earned, in your currency.

**It fails when:** An input is not finite or `time` is below 0.

**With uncertainty:** Call `simple_interest_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (time >= 0; principal and rate finite (rate has no lower bound)). Corners and jumps: none inside the domain, so no output is unavailable. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Multiplies principal, rate and time.

**Sources:** a definition. Method: docs/methods/interest.md#simple_interest.

### compound_amount

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

**More detail:** With [compound interest](https://en.wikipedia.org/wiki/Compound_interest) the interest that you earn is added to the amount, and it earns interest in the next period. The yearly rate is divided by `periods_per_year`, and the growth factor is raised to `periods_per_year * years`. The code writes this as `principal * exp(m * years * ln_1p(annual_rate / m))` with `m` as the number of periods per year. For example, 100 at 10 % once a year for 2 years gives 121. The result includes the principal.

**How it fits:** [continuous_amount](#continuous_amount) is the limit when `m` grows without bound. [effective_rate](#effective_rate) tells you the yearly rate that gives the same result in one step.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**It fails when:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less.

**With uncertainty:** Call `compound_amount_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (m >= 1; years >= 0; annual_rate / T(m) > -1; principal finite). Corners and jumps: M; no interior real-input seam. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Raises the growth factor of one period to the number of periods.

**Sources:** derived in this repository. Method: docs/methods/interest.md#compound_amount.

### continuous_amount

**In plain words:** Tells you how much money you have when interest is added at every moment.

**More detail:** This is [continuous compounding](https://en.wikipedia.org/wiki/Compound_interest#Continuous_compounding): interest is added at every moment. The growth factor is the [exponential function](https://en.wikipedia.org/wiki/Exponential_function) of rate times years, so the amount is `principal * exp(annual_rate * years)`. A continuous rate is not the same as a nominal or an effective yearly rate. For example, with a rate of 0 the amount stays at 100.

**How it fits:** [compound_amount](#compound_amount) adds interest a fixed number of times a year. [simple_interest](#simple_interest) never adds interest to the amount.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**It fails when:** An input is not finite or `years` is below 0.

**With uncertainty:** Call `continuous_amount_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (years >= 0; principal and annual_rate finite). Corners and jumps: none inside the domain, so no output is unavailable. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Multiplies the principal by the exponential of rate times years.

**Sources:** derived in this repository. Method: docs/methods/interest.md#continuous_amount.

### effective_rate

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**More detail:** A quoted yearly rate hides how often the interest is added. The [effective annual rate](https://en.wikipedia.org/wiki/Effective_interest_rate) is the rate that you really get in one year. The formula is `exp_m1(m * ln_1p(nominal_rate / m))`, which is `(1 + nominal_rate / m)^m - 1`. It is the reverse of [nominal_rate](#nominal_rate), and the input is a [nominal rate](https://en.wikipedia.org/wiki/Nominal_interest_rate). For example, 10 % quoted twice a year gives 0.1025.

**How it fits:** [nominal_rate](#nominal_rate) goes the other way. [compound_amount](#compound_amount) gives the amount, not the rate.

**Inputs:**

- `nominal_rate`: the quoted decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The effective yearly rate, as a decimal.

**It fails when:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less.

**With uncertainty:** Call `effective_rate_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (m >= 1; nominal_rate / T(m) > -1). Corners and jumps: M; no interior real-input seam. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

**Sources:** derived in this repository. Method: docs/methods/interest.md#effective_rate.

### nominal_rate

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**More detail:** This function turns a real yearly rate back into the [nominal rate](https://en.wikipedia.org/wiki/Nominal_interest_rate) that a bank quotes for `periods_per_year` additions a year. It takes the root of the growth factor, subtracts 1 and multiplies by the number of periods: `m * exp_m1(ln_1p(effective_rate) / m)`. For example, an effective rate of 0.1025 with 2 periods a year gives 0.1.

**How it fits:** [effective_rate](#effective_rate) is the reverse. Use both to compare two offers that add interest at different times.

**Inputs:**

- `effective_rate`: the real decimal yearly rate; finite, greater than -1.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The quoted yearly rate, as a decimal.

**It fails when:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0.

**With uncertainty:** Call `nominal_rate_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (m >= 1; effective_rate > -1). Corners and jumps: M; no interior real-input seam. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Takes the root of the growth factor and scales the result.

**Sources:** derived in this repository. Method: docs/methods/interest.md#nominal_rate.

### time_to_multiple

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

**More detail:** This function answers questions like "how long until my money doubles?". It divides the [logarithm](https://en.wikipedia.org/wiki/Logarithm) of the multiple by the logarithm of the growth factor: `ln(multiple) / ln_1p(rate)`. People use the [rule of 72](https://en.wikipedia.org/wiki/Rule_of_72) as a quick estimate of the same time. For example, a rate of 1.0 (100 %) doubles the money in 1 time unit.

**How it fits:** [compound_amount](#compound_amount) checks the answer: grow the money for the time that this function gives. [nper](#nper) answers a similar question for loans.

**Inputs:**

- `rate`: decimal rate per time unit; finite, greater than -1.
- `multiple`: the growth factor you want (2 means double); finite, greater than 0.

**Result:** The time, in the time unit of the rate.

**It fails when:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0.

**With uncertainty:** Call `time_to_multiple_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1 and rate != 0; multiple > 0). Corners and jumps: rate = 0 is a pole; multiple = 1 gives zero except at the excluded pole. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

**Sources:** derived in this repository. Method: docs/methods/interest.md#time_to_multiple.

## Annuities

An annuity is a series of equal payments. `rate` is a decimal rate per period.

### annuity_pv

**In plain words:** Tells you what a series of equal payments is worth today.

**More detail:** An [annuity](https://en.wikipedia.org/wiki/Annuity) is a series of equal payments. This function gives its present value: `payment * (1 + rate*w) * (1 - (1+rate)^-nper) / rate`. Here `w` is 1 for `When::Begin` and 0 for `When::End`. At a rate of 0 the value is `payment * nper`. For example, 10 payments of 5 at a rate of 0 are worth 50. Unlike [pv](#pv), this function does not flip the sign: positive payments give a positive value.

**How it fits:** [annuity_fv](#annuity_fv) gives the value at the end. [growing_annuity_pv](#growing_annuity_pv) is for payments that grow. [perpetuity](#perpetuity) is for payments that never stop.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large.

**With uncertainty:** Call `annuity_pv_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper >= 0; payment finite). Corners and jumps: Z, W; nper = 0 domain edge. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Sums the discounted payments with a closed form.

**Sources:** derived in this repository. Method: docs/methods/annuity.md#annuity_pv.

### annuity_fv

**In plain words:** Tells you how much a series of equal payments grows to by the end.

**More detail:** This function gives the [future value](https://en.wikipedia.org/wiki/Future_value) of a series of equal payments, with each payment growing from the time it is paid. The formula is `payment * (1 + rate*w) * ((1+rate)^nper - 1) / rate`. At a rate of 0 the value is `payment * nper`. For example, 10 payments of 5 at a rate of 0 give 50. A large rate or a long term can overflow, and then the function reports an error.

**How it fits:** [annuity_pv](#annuity_pv) discounts the same payments to today. [sinking_fund_payment](#sinking_fund_payment) solves for the payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The future value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large.

**With uncertainty:** Call `annuity_fv_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper >= 0; payment finite). Corners and jumps: Z, W; nper = 0 domain edge. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Sums the grown payments with a closed form.

**Sources:** derived in this repository. Method: docs/methods/annuity.md#annuity_fv.

### growing_annuity_pv

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

**More detail:** A [growing annuity](https://en.wikipedia.org/wiki/Time_value_of_money#Present_value_of_a_growing_annuity) pays a first amount and then more each period, by a fixed share `growth`. The formula is `payment * (1 - ((1+growth)/(1+rate))^nper) / (rate - growth)`. The first payment is at the end of period 1. If `rate` equals `growth`, the formula would divide by 0, so the code uses `payment * nper / (1+rate)` instead. For example, with both rates 0, 10 payments of 5 are worth 50.

**How it fits:** [annuity_pv](#annuity_pv) is the case without growth. [growing_perpetuity](#growing_perpetuity) is the case with no end.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth of the payment per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite.

**With uncertainty:** Call `growing_annuity_pv_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; growth > -1; nper >= 0; payment finite). Corners and jumps: G; nper = 0 domain edge. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Sums the discounted growing payments with a closed form.

**Sources:** derived in this repository. Method: docs/methods/annuity.md#growing_annuity_pv.

### perpetuity

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**More detail:** A [perpetuity](https://en.wikipedia.org/wiki/Perpetuity) pays the same amount for ever. The sum of all discounted payments has a closed form: `payment * (1 + rate*w) / rate`. This only makes sense when `rate` is above 0, because with a rate of 0 or below the sum has no finite value. For example, 10 each period at a rate of 0.5 is worth 20.

**How it fits:** [annuity_pv](#annuity_pv) is the version with a finite term. [growing_perpetuity](#growing_perpetuity) lets the payment grow.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than 0.
- `payment`: amount of each payment; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below.

**With uncertainty:** Call `perpetuity_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > 0 for a value; payment finite; -1 < rate <= 0 returns NoValue). Corners and jumps: W; rate = 0 is a pole. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Divides the payment by the rate.

**Sources:** derived in this repository. Method: docs/methods/annuity.md#perpetuity.

### growing_perpetuity

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**More detail:** This is a [growing perpetuity](https://en.wikipedia.org/wiki/Time_value_of_money#Present_value_of_a_growing_perpetuity): a payment that grows by `growth` each period and never stops. Its present value is the first payment divided by `rate - growth`. The sum has a finite value only when `rate` is above `growth`. For example, a first payment of 10 at a rate of 0.5 and growth of 0.25 is worth 40.

**How it fits:** [perpetuity](#perpetuity) is the case with no growth. [growing_annuity_pv](#growing_annuity_pv) is the case with a finite end.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth per period; finite, greater than -1; less than `rate`.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`.

**With uncertainty:** Call `growing_perpetuity_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > growth > -1 for a value; payment finite). Corners and jumps: rate = growth is a pole. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Divides the first payment by the rate minus the growth.

**Sources:** derived in this repository. Method: docs/methods/annuity.md#growing_perpetuity.

### sinking_fund_payment

**In plain words:** Tells you how much to save in each period to reach a target amount.

**More detail:** A [sinking fund](https://en.wikipedia.org/wiki/Sinking_fund) is a pot of money that you fill with equal payments to reach a target. This function divides the target by the growth factor of an annuity: `future_value * rate / ((1 + rate*w) * ((1+rate)^nper - 1))`. At a rate of 0 the payment is `future_value / nper`. For example, a target of 50 in 10 payments at a rate of 0 needs 5 each period.

**How it fits:** [annuity_fv](#annuity_fv) is the reverse: it gives the target for a given payment. [pmt](#pmt) is the same question with the sign rule.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, greater than 0.
- `future_value`: the target amount; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The payment in each period, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below.

**With uncertainty:** Call `sinking_fund_payment_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper > 0; future_value finite). Corners and jumps: Z, X, U, W. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Divides the target by the growth factor of an annuity.

**Sources:** derived in this repository. Method: docs/methods/annuity.md#sinking_fund_payment.

## Loan tables

These functions work on a loan that you pay back with equal payments. `nper` is a whole number of payments.

### schedule

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**More detail:** The table is an [amortization schedule](https://en.wikipedia.org/wiki/Amortization_schedule). The code first computes the level payment `principal * rate / (1 - (1 + rate)^-nper)`, which is `principal / nper` at a rate of 0. Then it steps through the periods: the interest is `rate` times the balance before the payment, and the rest of the payment reduces the balance. The result is an iterator, so the library does not allocate memory for the table. The last balance is exactly 0. For example, a loan of 100 over 2 payments at a rate of 0 has a last payment of 50.

**How it fits:** [balance_after](#balance_after) gives one balance without the table. [total_interest](#total_interest) and [total_paid](#total_paid) give the totals. [ipmt](#ipmt) and [ppmt](#ppmt) give one row with the sign rule.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** A `Schedule`, which gives one `Period` at a time. A `Period` has `number`, `payment`, `interest`, `principal` and `balance`.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**With uncertainty:** This function takes plain numbers only (returns an iterator, not a small numeric record).

**Method:** Computes the level payment, then steps through the periods one by one.

**Sources:** derived in this repository. Method: docs/methods/amortization.md#schedule.

### balance_after

**In plain words:** Tells you how much you still owe on a loan after some payments.

**More detail:** The balance is the part of the <abbr title="the amount that you borrowed, before interest">principal</abbr> that you still owe. The code does not step through the periods. It uses a closed form: `principal * (1+r)^k * ((1+r)^(nper-k) - 1) / ((1+r)^nper - 1)`, so rounding errors do not add up. With `k = 0` the result is the principal, and with `k = nper` it is exactly 0. For example, a loan of 100 over 2 payments at a rate of 0 has a balance of 50 after 1 payment.

**How it fits:** [schedule](#schedule) shows every payment. [ppmt](#ppmt) shows how much of one payment reduces this balance.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.
- `k`: the number of payments made; a whole number from 0 to `nper`.

**Result:** The balance, in your currency. It is 0 when `k` equals `nper`.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`.

**With uncertainty:** Call `balance_after_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper >= 1; 0 <= k <= nper; principal finite). Corners and jumps: Z, X; k = 0 returns principal, k = nper returns exactly zero; integer k is fixed. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Uses a closed form for the balance of a level-payment loan.

**Sources:** derived in this repository. Method: docs/methods/amortization.md#balance_after.

### total_interest

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**More detail:** The [interest](https://en.wikipedia.org/wiki/Interest) over the life of a loan is everything that you pay minus what you borrowed. The code finds the level payment, multiplies it by `nper`, and subtracts the principal. At a rate of 0 the interest is 0. The result is not rounded to cents.

**How it fits:** [total_paid](#total_paid) includes the principal. [schedule](#schedule) shows the interest of each payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The total interest, in your currency.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**With uncertainty:** Call `total_interest_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper >= 1; principal finite). Corners and jumps: Z, X; integer nper is fixed. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Multiplies the level payment by `nper` and subtracts the principal.

**Sources:** derived in this repository. Method: docs/methods/amortization.md#total_interest.

### total_paid

**In plain words:** Tells you the total of all payments of a loan.

**More detail:** This is the sum of all payments of a loan: the level payment times `nper`. It is the principal plus the total interest. At a rate of 0 it equals the principal. For example, a loan of 100 over 2 payments at a rate of 0 gives 100.

**How it fits:** [total_interest](#total_interest) is the same total without the principal. [schedule](#schedule) lists each payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The sum of all payments, in your currency.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**With uncertainty:** Call `total_paid_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (rate > -1; nper >= 1; principal finite). Corners and jumps: Z, X; integer nper is fixed. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Multiplies the level payment by `nper`.

**Sources:** derived in this repository. Method: docs/methods/amortization.md#total_paid.

## Whole tasks in one call

Each function here answers a whole question in one record, so that you do not select and join small functions. Money is in one currency and is not rounded to cents; the period rate is `rate / 100 / payments_per_year`; payments are at the end of each period.

**Languages:** these functions are in Rust (`ricemath_finite_math::whole_task`), Ada (`Ricemath_Finite_Math.Whole_Task`; see the [Ada guide](../ada.md#whole-loan-and-savings-answers)), C and Java (`FiniteMath.loanSummary`, `loanCompare`, `extraPaymentEffect`, `savingsGoal`; immutable `WholeTask` records). See the [Java page](../../java/README.md#loan-and-savings-summaries). There is no `_u` form: for a measured rate or principal use `total_interest_u`, `total_paid_u` and the other `_u` functions.

### loan_summary

Excel Office.js exposes `LOAN_SUMMARY`, `LOAN_COMPARE`, `EXTRA_PAYMENT_EFFECT` and `SAVINGS_GOAL` as label/value spill ranges; see [Excel](../excel.md#loan-and-savings-helpers).

**In plain words:** Tells you the whole picture of a loan in one record.

**More detail:** Gives the payment, total paid, total interest, the interest and principal of the first payment, the date of the last payment and the schedule. Dates are 12/n months after the first date, always counted from it (31 January gives 28 February, then 31 March), or 14 or 7 days for 26 or 52 payments a year.

**How it fits:** [loan_compare](#loan_compare) compares two loans; [extra_payment_effect](#extra_payment_effect) adds an extra payment; [schedule](#schedule) is the table.

**Inputs:**

- `principal`: amount borrowed; above 0.
- `rate_percent_per_year`: nominal rate in percent (6.4 is 6.4 %); from 0 to 1000.
- `payments_per_year`: 1, 2, 3, 4, 6, 12, 26 or 52.
- `payments`: number of payments; a whole number from 1 to 10000.
- `first_payment`: date of the first payment, `(year, month, day)`.

**Result:** A record: payment, total_paid, total_interest, first_interest, first_principal, last_payment and schedule.

**It fails when:** an input is NaN, infinite or out of its range; the error names the argument and says what is permitted. A last date after the year 9999 gives no value.

**Example (Rust):**

```rust
let s = loan_summary(1200.0_f64, 0.0, 12, 12, (2027, 1, 1)).unwrap();
assert_eq!(s.payment, 100.0);
```

**With uncertainty:** There is no uncertainty form of this function, because the number of payments and the comparison are steps. For a measured rate or principal call `total_interest_u`, `total_paid_u` or the other `_u` functions of the crate for each part.

**Method:** Calls `schedule`, `total_paid` and `total_interest` with the period rate.

**Sources:** derived in this repository. Method: docs/methods/whole_task.md#loan_summary.

### loan_compare

**In plain words:** Tells you which of two loans costs less.

**More detail:** Each loan has a principal, rate, payments per year, number of payments and one-time fees. The total cost is total paid plus fees; it is not discounted to present value. Differences are b - a.

**How it fits:** [loan_summary](#loan_summary) gives one loan in full.

**Inputs:**

- `a`, `b`: the terms of each loan (`principal`, `rate_percent_per_year`, `payments_per_year`, `payments`, `fees`); `fees` is 0 or more.

**Result:** payment_a, payment_b, total_cost_a, total_cost_b, payment_difference, cost_difference and cheaper (First, Second or Equal).

**It fails when:** an input is NaN, infinite or out of its range; the error names the argument and says what is permitted.

**Example (Rust):**

```rust
let t = LoanTerms { principal: 1200.0_f64, rate_percent_per_year: 0.0, payments_per_year: 12, payments: 12, fees: 0.0 };
assert_eq!(loan_compare(t, LoanTerms { fees: 10.0, ..t }).unwrap().cheaper, Cheaper::First);
```

**With uncertainty:** `whole_task::loan_compare_u` takes measured principals, annual percent rates and fees in `LoanTerms<Measured<T>>`. It returns six money fields with standard deviations; counts stay exact and `cheaper` is the nominal classification. This form is available in Rust.

**Method:** Adds the fees to `total_paid` of each loan and compares.

**Sources:** derived in this repository. Method: docs/methods/whole_task.md#loan_compare.

### extra_payment_effect

**In plain words:** Tells you how much sooner a loan ends, and how much interest you save, with an extra payment each period.

**More detail:** Goes through the periods: interest is the balance times the period rate; when balance plus interest is at most payment plus extra, that is the last payment.

**How it fits:** [loan_summary](#loan_summary) is the loan with no extra payment.

**Inputs:**

- `principal`: amount borrowed; above 0.
- `rate_percent_per_year`: nominal rate in percent (6.4 is 6.4 %); from 0 to 1000.
- `payments_per_year`: 1, 2, 3, 4, 6, 12, 26 or 52.
- `payments`: number of payments; a whole number from 1 to 10000.
- `extra_payment`: paid on top of each payment; 0 or more.

**Result:** payment, payments_before, payments_after, payments_saved, interest_before, interest_after, interest_saved and last_payment_amount.

**It fails when:** an input is NaN, infinite or out of its range; the error names the argument and says what is permitted.

**Example (Rust):**

```rust
let e = extra_payment_effect(1200.0_f64, 0.0, 12, 12, 100.0).unwrap();
assert_eq!(e.payments_after, 6);
```

**With uncertainty:** There is no uncertainty form of this function, because the number of payments and the comparison are steps. For a measured rate or principal call `total_interest_u`, `total_paid_u` or the other `_u` functions of the crate for each part.

**Method:** A loop of at most `payments` steps over the balance.

**Sources:** derived in this repository. Method: docs/methods/whole_task.md#extra_payment_effect.

### savings_goal

**In plain words:** Tells you the deposit that reaches a savings target.

**More detail:** The start balance grows by itself; the deposits make up the rest. If the start balance alone reaches the target, the deposit is 0.

**How it fits:** [sinking_fund_payment](#sinking_fund_payment) is the same question with no start balance.

**Inputs:**

- `target`: money to reach; above 0.
- `start_balance`: money now; 0 or more.
- `rate_percent_per_year`: nominal rate in percent (6.4 is 6.4 %); from 0 to 1000.
- `deposits_per_year`: 1, 2, 3, 4, 6, 12, 26 or 52.
- `deposits`: number of deposits; 1 to 10000.
- `when`: `End` or `Begin` of each period.

**Result:** deposit, total_deposits, value_of_start, interest_earned and reached_without_deposits.

**It fails when:** an input is NaN, infinite or out of its range; the error names the argument and says what is permitted.

**Example (Rust):**

```rust
let g = savings_goal(10000.0_f64, 0.0, 0.0, 12, 40, When::End).unwrap();
assert_eq!(g.deposit, 250.0);
```

**With uncertainty:** There is no uncertainty form of this function, because the number of payments and the comparison are steps. For a measured rate or principal call `total_interest_u`, `total_paid_u` or the other `_u` functions of the crate for each part.

**Method:** Calls `sinking_fund_payment` for `target - start (1+r)^n`.

**Sources:** derived in this repository. Method: docs/methods/whole_task.md#savings_goal.

## Depreciation

Depreciation spreads the cost of an asset over its life. `salvage` is the value at the end of the life.

### straight_line

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**More detail:** [Straight-line depreciation](https://en.wikipedia.org/wiki/Depreciation#Straight-line_depreciation) spreads the cost evenly over the life of the asset. The formula is `(cost - salvage) / life`. If the cost equals the salvage value, the result is 0. For example, a cost of 120, a salvage value of 20 and a life of 5 periods give 20 in each period.

**How it fits:** The next three functions give larger amounts in the early periods: [declining_balance](#declining_balance), [double_declining_balance](#double_declining_balance) and [sum_of_years_digits](#sum_of_years_digits). The function `straight_line_batch` in the `batch` module does many assets at once.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.

**Result:** The depreciation of one period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0.

**With uncertainty:** Call `straight_line_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (cost > 0; 0 <= salvage <= cost; life >= 1). Corners and jumps: no interior seam; integer life is fixed. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Subtracts the salvage from the cost and divides by the life.

**Sources:** a definition. Method: docs/methods/depreciation.md#straight_line.

### declining_balance

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

**More detail:** With the [declining balance method](https://en.wikipedia.org/wiki/Depreciation#Diminishing_balance_method) the asset loses the same share of its remaining value each period. The code finds the share that takes the cost down to the salvage value in `life` periods. With `x = ln(salvage / cost) / life`, the result is `cost * exp((period - 1) * x) * (-exp_m1(x))`. A salvage value of 0 writes off the whole cost in period 1. Periods start at 1, and the rate is not rounded.

**How it fits:** [double_declining_balance](#double_declining_balance) uses a fixed rate of `2 / life` instead. [straight_line](#straight_line) gives equal amounts.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**With uncertainty:** Call `declining_balance_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (cost > 0; 0 <= salvage <= cost; life >= 1; 1 <= period <= life). Corners and jumps: D0, DH, DU; integer life and period are fixed; `_u`: salvage = 0 has an infinite slope in salvage (life above 1), so an uncertain salvage there is unavailable. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Uses the fixed rate that takes the cost down to the salvage.

**Sources:** derived in this repository. Method: docs/methods/depreciation.md#declining_balance.

### double_declining_balance

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

**More detail:** The [double declining balance](https://en.wikipedia.org/wiki/Depreciation#Diminishing_balance_method) method takes twice the straight-line rate of the value that is left. In each period the amount is `min(book * (2 / life), max(book - salvage, 0))`, where `book` is the remaining value. So the value never falls below the salvage value. The method does not switch to straight line late in the life, so the last period may not use up all of the depreciable amount. For example, a cost of 100, a salvage value of 20 and a life of 5 give 40 in period 1.

**How it fits:** [declining_balance](#declining_balance) finds its rate from the salvage value. [straight_line](#straight_line) and [sum_of_years_digits](#sum_of_years_digits) are the other methods.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**With uncertainty:** Call `double_declining_balance_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (cost > 0; 0 <= salvage <= cost; life >= 1; 1 <= period <= life). Corners and jumps: DC, DZ; life <= 2 consumes the remaining amount; integer life and period are fixed; `_u`: both seams (cap starts, cap ends) are continuous (step 0), the largest std_dev of the sides is used with the near_limit warning. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

**Sources:** a definition. Method: docs/methods/depreciation.md#double_declining_balance.

### sum_of_years_digits

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

**More detail:** The [sum-of-years-digits method](https://en.wikipedia.org/wiki/Depreciation#Sum-of-years-digits_method) gives the largest amount in the first period and less in each later period. The weight of a period is the number of periods left, including that one. The weights add up to `life * (life + 1) / 2`, which is the sum of the numbers 1 to `life`. The amount is `(cost - salvage) * 2 * (life - period + 1) / (life * (life + 1))`. For example, a cost of 120, a salvage value of 20 and a life of 4 give 40 in period 1.

**How it fits:** [straight_line](#straight_line) gives equal amounts. [declining_balance](#declining_balance) and [double_declining_balance](#double_declining_balance) are the other accelerated methods.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**With uncertainty:** Call `sum_of_years_digits_u` in Rust, or the same name in the other languages, with one measured number (value, std_dev) for each real input, in the order of the plain call. Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range (cost > 0; 0 <= salvage <= cost; life >= 1; 1 <= period <= life). Corners and jumps: no interior seam; integer life and period are fixed. At a corner you get the result with a `near_limit` warning and the larger +/-. At a jump the output is unavailable, with the reason.

**Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

**Sources:** a definition. Method: docs/methods/depreciation.md#sum_of_years_digits.

## Matrices

A matrix is a table of numbers. You pass it as one flat list, row by row. All sizes must be 1 or more. Each list must have exactly the right length. You pass an output list, and the function writes into it. Some functions also need a `work` list for scratch space.

### add

**In plain words:** Adds two tables of numbers, cell by cell.

**More detail:** [Matrix addition](https://en.wikipedia.org/wiki/Matrix_addition) adds the entries that sit in the same row and the same column: `out[i,j] = a[i,j] + b[i,j]`. Both matrices need the same number of rows and columns. The matrices are flat lists in row-major order, which means row 0 first, then row 1, and so on. For example, adding the 1 by 1 matrices [2] and [3] gives [5].

**How it fits:** [multiply](#multiply) is the matrix product, which is a different operation. [power](#power) repeats the product.

**Inputs:**

- `rows`, `cols`: the size of both matrices; 1 or more.
- `a`, `b`: the matrices; `rows * cols` finite numbers each.
- `out`: the result; `rows * cols` numbers.

**Result:** The sum is written to `out`.

**It fails when:** A size is 0 or too large, a list has the wrong length, or a number is not finite.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Adds each pair of cells.

**Sources:** a definition. Method: docs/methods/matrix.md#add.

### multiply

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**More detail:** [Matrix multiplication](https://en.wikipedia.org/wiki/Matrix_multiplication) takes the sum of products of a row of `a` with a column of `b`: `out[i,j] = sum(a[i,h] * b[h,j])`. The number of columns of `a` must equal the number of rows of `b`. The result has the rows of `a` and the columns of `b`. For example, the row [2, 3] times the column [4, 5] gives 2 * 4 + 3 * 5 = 23.

**How it fits:** [add](#add) adds two matrices of the same size. [power](#power) multiplies a square matrix by itself. [distribution_after](#distribution_after) uses this product for Markov chains.

**Inputs:**

- `m`, `k`, `p`: `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns; each 1 or more.
- `a`, `b`: the matrices, finite.
- `out`: the result; `m * p` numbers.

**Result:** The product is written to `out`.

**It fails when:** A size is 0 or too large, a list has the wrong length, or a number is not finite.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Takes the sum of products of each row of `a` with each column of `b`.

**Sources:** a definition. Method: docs/methods/matrix.md#multiply.

### power

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

**More detail:** This function multiplies a square matrix by itself `e` times, with [exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring). That method needs a number of products that grows with `log2(e)`, not with `e`. A power of 0 gives the identity matrix, which has 1 on the diagonal and 0 elsewhere. The `work` list must hold `2 * n * n` numbers.

**How it fits:** [multiply](#multiply) is the single product. [distribution_after](#distribution_after) looks ahead in a Markov chain without forming the full matrix power.

**Inputs:**

- `n`: the size of the square matrix; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `e`: the power; a whole number, 0 or more.
- `out`: the result; `n * n` numbers.
- `work`: scratch space.

**Result:** The matrix to the power `e` is written to `out`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, or a number is not finite.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Multiplies by repeated squaring.

**Sources:** derived in this repository. Method: docs/methods/matrix.md#power.

## Linear systems

These functions work on a square matrix with `n` rows and `n` columns, in one flat list, row by row. They need a `work` list for scratch space.

### determinant

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**More detail:** The [determinant](https://en.wikipedia.org/wiki/Determinant) is one number that tells you if a square matrix can be reversed: 0 means no. The code uses [Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) with partial pivoting and then multiplies the pivots, with a sign that depends on the row swaps. An exact zero pivot gives exactly 0. This function does not use the near-singular limit that [solve](#solve) uses. For example, the matrix [[0, 1], [1, 0]] has the determinant -1.

**How it fits:** [solve](#solve) and [inverse](#inverse) fail when the matrix is singular. Do not use a small determinant as the only test for that: the pivot test inside them is the better check.

**Inputs:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `work`: scratch space.

**Result:** The determinant.

**It fails when:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Eliminates row by row with pivots and multiplies the pivots.

**Sources:** textbook. Method: docs/methods/linsys.md#determinant. Not complete: textbook method (elimination with partial pivoting); no textbook was read and the section has no full derivation yet.

### solve

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

**More detail:** A [system of linear equations](https://en.wikipedia.org/wiki/System_of_linear_equations) `a * x = b` asks for the unknowns `x`. The code uses [Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) with partial pivoting: at each step it picks the largest entry in the column as the [pivot](https://en.wikipedia.org/wiki/Pivot_element), which keeps rounding errors small. Then it solves backwards from the last unknown (back substitution). It reports an error when a pivot `p` has `|p| <= n * EPSILON * max |a_ij|`, which means the matrix is singular or nearly so. For example, the matrix [[0, 1], [1, 0]] and the right-hand side [2, 3] give x = [3, 2].

**How it fits:** [inverse](#inverse) gives the whole inverse matrix, which costs more. [determinant](#determinant) tells you if the matrix is singular. [stationary_distribution](#stationary_distribution) uses this solver.

**Inputs:**

- `n`: the number of unknowns; 1 or more.
- `a`: the coefficient matrix; `n * n` finite numbers.
- `b`: the right-hand side; `n` finite numbers.
- `x`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The unknowns are written to `x`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer).

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Eliminates with pivots, then solves backwards.

**Sources:** textbook. Method: docs/methods/linsys.md#solve. Not complete: textbook method (elimination with partial pivoting); no textbook was read and the section has no full derivation yet.

### inverse

**In plain words:** Finds the table that undoes another table.

**More detail:** The [inverse matrix](https://en.wikipedia.org/wiki/Invertible_matrix) undoes the matrix: `a * inverse(a)` is the identity matrix. The code solves `a * out = I` with the same pivoting and the same singular test as [solve](#solve). For example, the matrix [[0, 1], [1, 0]] is its own inverse. If you only need to solve one system, [solve](#solve) does less work.

**How it fits:** [solve](#solve) answers one right-hand side directly. [determinant](#determinant) checks for a singular matrix. [fundamental_matrix](#fundamental_matrix) is an inverse of `I - Q`.

**Inputs:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `out`: the result; `n * n` numbers.
- `work`: scratch space.

**Result:** The inverse is written to `out`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Eliminates with pivots on the matrix next to the identity matrix.

**Sources:** textbook. Method: docs/methods/linsys.md#inverse. Not complete: textbook method (elimination with partial pivoting); no textbook was read and the section has no full derivation yet.

## Markov chains

A Markov chain is a set of states with a chance to move from each state to each other state. The transition matrix `p` has `n * n` numbers, row by row. Row `i` holds the chances to move from state `i`. Each row sums to 1.

### is_row_stochastic

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**More detail:** A [stochastic matrix](https://en.wikipedia.org/wiki/Stochastic_matrix) whose rows are chances must have no negative entry, and each row must sum to 1. The test allows an error `tol` in each row sum, because floating-point sums are not exact. The result is `true` or `false`; a matrix that fails the test is not an error. For example, a 2 by 2 matrix with all entries 0.5 passes with `tol` of 1e-12.

**How it fits:** Call this before [distribution_after](#distribution_after) or [stationary_distribution](#stationary_distribution). Those two do not check the matrix themselves.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the matrix; `n * n` finite numbers.
- `tol`: the allowed error of a row sum; finite, 0 or more.

**Result:** `true` when the matrix is valid, `false` when it is not.

**It fails when:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Checks each entry and compares each row sum with 1.

**Sources:** a definition. Method: docs/methods/markov.md#is_row_stochastic.

### distribution_after

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

**More detail:** A [Markov chain](https://en.wikipedia.org/wiki/Markov_chain) moves from state to state at each step. The row vector `start` holds the chance of each state at the start. After one step it is `start * p`, and after `steps` steps it is `start * p^steps`. The code makes `steps` vector-matrix products, so it needs no full matrix power. With 0 steps the result is `start` itself. For example, from state 0 with all transition chances 0.5, one step gives [0.5, 0.5].

**How it fits:** [stationary_distribution](#stationary_distribution) is the limit when `steps` grows without bound. [is_row_stochastic](#is_row_stochastic) checks `p` first.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the transition matrix; `n * n` finite numbers.
- `start`: the chances at the start; `n` finite numbers.
- `steps`: the number of steps; a whole number, 0 or more.
- `out`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The chances after `steps` are written to `out`.

**It fails when:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Multiplies the start vector by the matrix power.

**Sources:** Kemeny, J. G., Snell, J. L. (1960), Finite Markov Chains, missing (see-also; not read by the authors). Method: docs/methods/markov.md#distribution_after.

### stationary_distribution

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

**More detail:** A [stationary distribution](https://en.wikipedia.org/wiki/Stationary_distribution) `pi` is a set of chances that a step of the chain does not change: `pi = pi * p`. The code solves `(p^T - I) * pi = 0` and replaces the last equation with `sum(pi) = 1`. It does not check that the chain is regular. A periodic chain that can reach every state also has a solution, and two closed groups of states make the system singular, which is an error. For example, a chain that swaps between two states at each step gives [0.5, 0.5].

**How it fits:** [distribution_after](#distribution_after) shows how a chain gets there from a chosen start. [is_row_stochastic](#is_row_stochastic) checks the matrix. The solver is the same one as in [solve](#solve).

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the transition matrix; `n * n` finite numbers.
- `out`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The long-term chances are written to `out`.

**It fails when:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Solves the balance equations together with the rule that the chances sum to 1.

**Sources:** Kemeny, J. G., Snell, J. L. (1960), Finite Markov Chains, missing (see-also; not read by the authors). Method: docs/methods/markov.md#stationary_distribution.

## Absorbing chains

An absorbing chain has states that it never leaves. The matrix `q` holds the chances to move between the other states (transient states). The matrix `r` holds the chances to move from a transient state into an absorbing state.

![Two transient states T1 and T2 with arrows between them (matrix Q) and arrows to two absorbing states A1 and A2 (matrix R)](../images/absorbing-chain.svg)

### fundamental_matrix

**In plain words:** Tells you how often the chain visits each transient state before it stops.

**More detail:** In an [absorbing Markov chain](https://en.wikipedia.org/wiki/Absorbing_Markov_chain) you split the states into transient ones and absorbing ones. `Q` holds the chances to move between transient states. The fundamental matrix is `N = (I - Q)^-1`, and its entry `N[i,j]` is the expected number of visits to transient state `j` that start in state `i`. The code uses partial pivoting on `I - Q`. For example, one transient state with a chance 0.5 to stay gives N = 2.

**How it fits:** [expected_steps](#expected_steps) sums each row of `N`. [absorption_probabilities](#absorption_probabilities) multiplies `N` by `r`. [inverse](#inverse) is the general matrix inverse.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `out`: the result; `t * t` numbers.
- `work`: scratch space.

**Result:** The fundamental matrix is written to `out`.

**It fails when:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Inverts the identity matrix minus `q`.

**Sources:** Kemeny, J. G., Snell, J. L. (1960), Finite Markov Chains, missing (see-also; not read by the authors). Method: docs/methods/absorbing.md#fundamental_matrix.

### expected_steps

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

**More detail:** This is the average number of steps before the chain is absorbed, for each transient start state. It equals the sum of each row of the fundamental matrix, and the code gets it by solving `(I - Q) * x = 1` directly. For a valid absorbing chain each value is at least 1. For example, one transient state with a chance 0.5 to stay takes 2 steps on average.

**How it fits:** [fundamental_matrix](#fundamental_matrix) gives the visits to each state. [absorption_probabilities](#absorption_probabilities) tells you where the chain ends.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `out`: the result; `t` numbers.
- `work`: scratch space.

**Result:** The expected number of steps for each start state is written to `out`.

**It fails when:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Sums each row of the fundamental matrix.

**Sources:** Kemeny, J. G., Snell, J. L. (1960), Finite Markov Chains, missing (see-also; not read by the authors). Method: docs/methods/absorbing.md#expected_steps.

### absorption_probabilities

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

**More detail:** The result `B = N * R` has a row for each transient start state and a column for each absorbing state. Each entry is the chance that the chain ends in that absorbing state. For a valid chain each row of `B` sums to 1, up to floating-point error. For example, one transient state with a chance 0.5 to stay and chances 0.25 and 0.25 to leave ends in each absorbing state with chance 0.5.

**How it fits:** [fundamental_matrix](#fundamental_matrix) is the first step. [expected_steps](#expected_steps) tells you how long it takes.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `a`: the number of absorbing states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `r`: the exit matrix; `t * a` finite numbers.
- `out`: the result; `t * a` numbers.
- `work`: scratch space.

**Result:** The chances are written to `out`.

**It fails when:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**With uncertainty:** This function takes plain numbers only (takes arrays).

**Method:** Multiplies the fundamental matrix by `r`.

**Sources:** Kemeny, J. G., Snell, J. L. (1960), Finite Markov Chains, missing (see-also; not read by the authors). Method: docs/methods/absorbing.md#absorption_probabilities.

## Bonds and day counts

These functions are in Rust, in C, in Python (the ctypes layer and the compiled module), in C# and in Java. They are also in Go and Ada (native ports of the Rust code), in JavaScript and TypeScript over WebAssembly (`bondPrice`, `bondYield`, `bondDuration`, `zeroCouponPrice`, `zeroCouponYield`, `dayCountFactor`, `daysBetween`, `isLeapYear`) and in the Excel Office add-in (`BOND_PRICE`, `DAY_COUNT_FACTOR` and the other ids; Actual/Actual ICMA is `DAY_COUNT_FACTOR_ICMA`). See [Go](../go.md#bonds-and-day-counts), [Ada](../ada.md#bonds-and-day-counts), [WebAssembly](../wasm.md#bonds-and-day-counts) and [Excel](../excel.md#bonds-and-day-counts). R has them too (`bond_price`, `day_count_factor` and the other names; a date is `c(year, month, day)`). Perl has `is_leap_year`, `days_between`, `day_count_factor`, `zero_coupon_price`, `zero_coupon_yield`, `bond_price`, `bond_yield` and `bond_duration` (a bond price and a duration are hash refs). In C the bond terms are six plain arguments, a result with several values goes to an array that you give, and a day count factor also gives its exact fraction; see [the C page](../c-api.md#bonds-and-day-counts). In Python, C# and Java the function names are the same as here. A date is a tuple or an array `(year, month, day)` in Python and Java, and a `Date` value in C#. They are mathematics, not advice: a contract can have other rules (end-of-month rules, holidays, ex-coupon periods, call dates, taxes). A date is `(year, month, day)` of the Gregorian calendar, with the year from 1 to 9999. Bond terms go in a `Bond` value: `face`, `coupon_rate` (a year), `frequency` (coupons a year), `periods` (coupons left), `redemption` and `next_coupon_fraction` (the part of a period from the settlement day to the next coupon, more than 0 and at most 1). The same functions are in Fortran (64-bit; arrays for the several results, see [the Fortran page](../../fortran/README.md)), in MATLAB and Octave (a column vector for the several results, see [the MATLAB page](../matlab.md#bonds-and-day-counts)) and in the Excel XLL (`BOND_PRICE` and others, one row for the several results, see [the XLL page](../excel-xll.md)). `lp_solve_steps` is in Fortran; in the XLL it is not offered, because a worksheet function cannot give a callback.

### is_leap_year

**In plain words:** Tells you whether a year has 366 days.

**More detail:** A year is a leap year if 4 divides it, except when 100 divides it, unless 400 divides it. So 2000 and 2024 are leap years, and 1900 is not.

**Inputs:**

- `year`: a calendar year.

**Result:** `true` or `false`.

**It fails when:** It never fails.

**With uncertainty:** There is no uncertainty form. The year is an exact whole number.

**Example:**

```rust
use ricemath_finite_math::daycount::is_leap_year;
assert!(is_leap_year(2000) && !is_leap_year(1900));
```

**Method:** The rule of the Gregorian calendar with integer remainders.

**Sources:** a definition. Method: docs/methods/daycount.md#is_leap_year.

### days_between

**In plain words:** Tells you how many days there are from one date to another.

**More detail:** The result is negative if the end date comes first. For example, from 28 February 2024 to 1 March 2024 there are 2 days, because 2024 is a leap year.

**Inputs:**

- `start`: a date `(year, month, day)`; it must exist.
- `end`: a date `(year, month, day)`; it must exist.

**Result:** The number of days, a whole number.

**It fails when:** A date does not exist (month 13, 30 February, year 0 or over 9999).

**With uncertainty:** There is no uncertainty form. Dates are exact.

**Example:**

```rust
use ricemath_finite_math::daycount::days_between;
assert_eq!(days_between((2024, 2, 28), (2024, 3, 1)).unwrap(), 2);
```

**Method:** The difference of two day numbers, counted from 1 January of year 1.

**Sources:** a definition. Method: docs/methods/daycount.md#days_between.

### day_count_factor

**In plain words:** Tells you what part of a year lies between two dates, by the rule that a bond or loan contract names.

**More detail:** The conventions are `Thirty360BondBasis`, `Thirty360European`, `Actual360`, `Actual365Fixed`, `Actual364`, `ActualActualIsda` and `ActualActualIcma`. The result has the numerator and the denominator as whole numbers, and the quotient. For the ISDA rule the start day counts and the end day does not. The ICMA rule is for regular periods only and needs the next coupon date and the coupons a year.

**Inputs:**

- `start`: a date; it must not be after `end`.
- `end`: a date.
- `convention`: the rule. For ICMA: `next_coupon` after `start` and not before `end`, and `frequency` at least 1.

**Result:** A `DayCountFactor` with `numerator`, `denominator` and `factor`, in years.

**It fails when:** A date does not exist, `end` is before `start`, or the ICMA data do not fit.

**With uncertainty:** There is no uncertainty form. Dates are exact.

**Example:**

```rust
use ricemath_finite_math::daycount::{day_count_factor, Convention};
let f = day_count_factor::<f64>((2024, 1, 31), (2024, 3, 31), Convention::Thirty360BondBasis).unwrap();
assert_eq!((f.numerator, f.denominator), (60, 360));
```

**Method:** The rules of the article "Day count convention" of Wikipedia, as written in the task that added them.

**Sources:** Wikipedia contributors (2026), Day count convention, article 'Day count convention'; conventions of the Convention enum (formula; read directly). Method: docs/methods/daycount.md#day_count_factor.

### bond_price

**In plain words:** Tells you what a bond is worth at a yield: the dirty price, the accrued interest and the clean price.

**More detail:** The dirty price is the value now of all the coming coupons and of the redemption. The accrued interest is the coupon times the part of the period that has passed. The clean price is the dirty price minus the accrued interest. A bond whose coupon rate equals the yield, with `next_coupon_fraction` 1 and redemption equal to the face, has the face as its price. The sum of the coupons has a closed form, and `expm1` keeps a yield near 0 exact.

**Inputs:**

- `bond`: the terms (see above); `face` more than 0, `coupon_rate` and `redemption` at least 0, `frequency` and `periods` at least 1.
- `yield_rate`: yearly yield as a decimal, compounded `frequency` times a year; finite and more than `-frequency`.

**Result:** `BondPrice` with `dirty`, `accrued` and `clean`, in the currency of `face`.

**It fails when:** An input is outside its range, or the result is not finite.

**With uncertainty:** There is no uncertainty form yet; `docs/uncertainty-scope.md` gives the reason.

**Example:**

```rust
use ricemath_finite_math::bonds::{bond_price, Bond};
let b = Bond { face: 100.0_f64, coupon_rate: 0.05, frequency: 2, periods: 10,
    redemption: 100.0, next_coupon_fraction: 1.0 };
assert!((bond_price(&b, 0.05).unwrap().dirty - 100.0).abs() < 1e-12);
```

**Method:** `P = sum of (F c / f) v^(w+i) for i = 0 to n-1, plus R v^(w+n-1)`, with `v = 1 / (1 + y / f)`.

**Sources:** derived in this repository. Method: docs/methods/bonds.md#bond_price.

### bond_yield

**In plain words:** Tells you the yield that a given dirty price means.

**More detail:** The price falls when the yield rises, so there is one answer. The search starts in a bracket from just above `-frequency`, and keeps each step inside it.

**Inputs:**

- `dirty_price`: more than 0, in the currency of `face`.
- `bond`: the terms; the coupon rate or the redemption must be more than 0.

**Result:** The yearly yield as a decimal, compounded `frequency` times a year.

**It fails when:** An input is outside its range, or no yield gives the price.

**With uncertainty:** There is no uncertainty form yet; `docs/uncertainty-scope.md` gives the reason.

**Example:**

```rust
use ricemath_finite_math::bonds::{bond_price, bond_yield, Bond};
let b = Bond { face: 100.0_f64, coupon_rate: 0.04, frequency: 2, periods: 8,
    redemption: 100.0, next_coupon_fraction: 0.5 };
let p = bond_price(&b, 0.06).unwrap().dirty;
assert!((bond_yield(p, &b).unwrap() - 0.06).abs() < 1e-12);
```

**Method:** Newton steps in `ln(1 + y / f)` inside a bracket, with bisection when a step leaves it.

**Sources:** algorithm. Method: docs/methods/bonds.md#bond_yield. Not complete: an algorithm of this repository (a search or a series); no source was read and the section has no full derivation yet.

### bond_duration

**In plain words:** Tells you how much the price of a bond moves when the yield moves.

**More detail:** Macaulay duration is the average time to the cash flows, weighted by their value, in years. Modified duration is Macaulay divided by `1 + y / f`. Convexity is the second derivative of the price by the yield, divided by the price. `price_change_1bp` is the first-order change of the price for a rise of the yield by 0.0001.

**Inputs:**

- `bond`: the terms, as in `bond_price`.
- `yield_rate`: yearly yield; finite and more than `-frequency`.

**Result:** `BondDuration` with `macaulay`, `modified` (years), `convexity` (years squared) and `price_change_1bp` (currency).

**It fails when:** An input is outside its range, or the price or a result is not finite.

**With uncertainty:** There is no uncertainty form yet; `docs/uncertainty-scope.md` gives the reason.

**Example:**

```rust
use ricemath_finite_math::bonds::{bond_duration, Bond};
let b = Bond { face: 100.0_f64, coupon_rate: 0.0, frequency: 1, periods: 5,
    redemption: 100.0, next_coupon_fraction: 1.0 };
assert!((bond_duration(&b, 0.05).unwrap().macaulay - 5.0).abs() < 1e-12);
```

**Method:** Closed forms of the sums of `t v^t` and `t^2 v^t`, with series near a yield of 0.

**Sources:** algorithm. Method: docs/methods/bonds.md#bond_duration. Not complete: an algorithm of this repository (a search or a series); no source was read and the section has no full derivation yet.

### zero_coupon_price

**In plain words:** Tells you what a bond without coupons is worth now.

**More detail:** The one payment of the face value is discounted for the years that are left.

**Inputs:**

- `face`: more than 0.
- `yield_rate`: yearly yield, compounded `frequency` times a year; more than `-frequency`.
- `frequency`: at least 1.
- `years`: time to payment, at least 0.

**Result:** The price, in the currency of `face`.

**It fails when:** An input is outside its range, or the result is not finite.

**With uncertainty:** There is no uncertainty form yet; `docs/uncertainty-scope.md` gives the reason.

**Example:**

```rust
use ricemath_finite_math::bonds::zero_coupon_price;
let p = zero_coupon_price(100.0_f64, 0.05, 1, 2.0).unwrap();
assert!((p - 100.0 / 1.1025).abs() < 1e-12);
```

**Method:** `P = F (1 + y / f)^(-f t)`, computed with `ln_1p` and `exp`.

**Sources:** derived in this repository. Method: docs/methods/bonds.md#zero_coupon_price.

### zero_coupon_yield

**In plain words:** Tells you the yield of a bond without coupons, from its price.

**More detail:** This is the inverse of `zero_coupon_price`.

**Inputs:**

- `price`: more than 0.
- `face`: more than 0.
- `frequency`: at least 1.
- `years`: more than 0.

**Result:** The yearly yield as a decimal, compounded `frequency` times a year.

**It fails when:** An input is outside its range, or the result is not finite.

**With uncertainty:** There is no uncertainty form yet; `docs/uncertainty-scope.md` gives the reason.

**Example:**

```rust
use ricemath_finite_math::bonds::zero_coupon_yield;
let y = zero_coupon_yield(100.0 / 1.1025_f64, 100.0, 1, 2.0).unwrap();
assert!((y - 0.05).abs() < 1e-12);
```

**Method:** `y = f ((F / P)^(1 / (f t)) - 1)`, computed with `ln` and `exp_m1`.

**Sources:** derived in this repository. Method: docs/methods/bonds.md#zero_coupon_yield.

## Dated cash flows

**Languages:** these functions are in Rust, C (`rm_finite_xnpv` and the others in the header), C#, Java, Python (ctypes and pyo3), Perl, R, Fortran, Go, Ada, WebAssembly and JavaScript, and the Excel add-in (`excel/`, with the names `NPV_ON_DATES`, `IRR_ON_DATES` and others, not `XNPV` and `XIRR`). Go and Ada are native ports; the WebAssembly module has its own entry points for them. In C, dates are 64-bit day numbers. Each language also takes its own date type and cuts a time of day to its day. `xnpv_dates` is only in Rust, because a date record is a Rust type. MATLAB and Octave have them as `ricemath.finitemath.xnpv` and the others (day numbers as whole-number vectors; see the MATLAB page). COBOL and the Excel XLL add-in (`excel-xll/`) do not have them: their pages say why (Excel has `XNPV` and `XIRR` itself).

Present value and rate of return for money paid on dates (module `ricemath_finite_math::dated`). The first payment is the date of the present value. The times are in years of 365 days. This is mathematics, not advice. The powers have fractional exponents, so there is no exact (rational) form of these functions. The correlated form (`_propagate`) is not built: the inputs are slices, and `docs/expansion/dated-cash-flows-rs.md` gives the reason.

### npv_dated

**In plain words:** Tells you what money paid at given times is worth now, when the times are in years.

**More detail:** The value is the sum of each amount divided by `(1 + rate)` to the power of its time. The first time need not be 0. The powers have fractional exponents, so there is no exact form.

**Inputs:**

- `rate`: yearly rate as a decimal; finite and more than -1.
- `amounts`: at least 1 finite amount.
- `times`: years from today, one for each amount; finite and at least 0.

**Result:** The present value, in the currency of the amounts.

**It fails when:** A rate, an amount or a time is outside its range, `times` has another length than `amounts`, or the sum is not finite.

**With uncertainty:** `xnpv_u` gives first-order uncertainty for days; `npv_dated` itself has no uncertain form.

**Example:**

```rust
use ricemath_finite_math::dated::npv_dated;
let v = npv_dated(0.1_f64, &[-100.0, 110.0], &[0.0, 1.0]).unwrap();
assert!(v.abs() < 1e-12);
```

**Method:** `sum of P_i (1 + rate)^(-t_i)`; the draft of `npv_dated` of an earlier task and the `present_value_at_times` of the task text are this one function.

**Sources:** a definition. Method: docs/methods/dated.md#npv_dated.

### irr_dated

**In plain words:** Tells you the yearly rate of return of money paid at given times in years.

**More detail:** It finds the rate where `npv_dated` is 0. It scans outward from rate 0 for a change of sign, so it gives the root nearest to 0. A double root can be missed.

**Inputs:**

- `amounts`: one flow above 0 and one below 0.
- `times`: years, one for each amount, at least 0.

**Result:** The rate as a decimal.

**It fails when:** The amounts have one sign, a slice is wrong, or the sum has no change of sign (`no rate found`; also when all the times are equal).

**With uncertainty:** `xirr_u` gives first-order uncertainty for days; `irr_dated` itself has no uncertain form.

**Example:**

```rust
use ricemath_finite_math::dated::irr_dated;
let r = irr_dated(&[-100.0_f64, 110.0], &[0.0, 1.0]).unwrap();
assert!((r - 0.1).abs() < 1e-12);
```

**Method:** The root of `sum of P_i x^(-t_i)` in `x = 1 + rate`, scanned in `u = ln(1 + rate)` and refined to 1e-14 relative in `1 + rate`.

**Sources:** algorithm. Method: docs/methods/dated.md#irr_dated. Not complete: an algorithm of this repository (a search or a series); no source was read and the section has no full derivation yet.

### xnpv

**In plain words:** Tells you what money paid on given days is worth on the first day (the spreadsheet function XNPV).

**More detail:** The times are the days since the first day divided by 365. A day before the first day is an error. The powers have fractional exponents, so there is no exact form.

**Inputs:**

- `rate`: yearly rate as a decimal; finite and more than -1.
- `amounts`: at least 1 finite amount.
- `day_numbers`: whole day numbers in any one scale, none before the first.
- `work`: a slice as long as `amounts`; the function fills it with the times in years.

**Result:** The present value on the first day.

**It fails when:** An input is outside its range, a slice has the wrong length, a day is before the first day, or the sum is not finite.

**With uncertainty:** `xnpv_u` gives first-order uncertainty for days; `xnpv` itself has no uncertain form.

**Example:**

```rust
use ricemath_finite_math::dated::xnpv;
let mut w = [0.0_f64; 5];
let v = xnpv(0.09, &[-10000.0, 2750.0, 4250.0, 3250.0, 2750.0], &[0, 60, 303, 411, 456], &mut w).unwrap();
assert!((v - 2086.65).abs() < 0.01);
```

**Method:** `sum of P_i / (1 + rate)^((d_i - d_1) / 365)` (Microsoft support page of XNPV, via the task text).

**Sources:** same method as `xnpv_with`.

### xnpv_with

**In plain words:** Tells you the same as `xnpv`, with a year of another length.

**More detail:** Use 365.25 or 360 days for a year. Only 365 matches the spreadsheet function.

**Inputs:**

- As `xnpv`, and `year_days`: more than 0, finite.

**Result:** The present value on the first day.

**It fails when:** As `xnpv`; also a `year_days` that is not more than 0.

**With uncertainty:** `xnpv_u` gives first-order uncertainty for days; `xnpv_with` itself has no uncertain form.

**Example:**

```rust
use ricemath_finite_math::dated::xnpv_with;
let mut w = [0.0_f64; 2];
let v = xnpv_with(0.1, &[-100.0, 110.0], &[0, 360], 360.0, &mut w).unwrap();
assert!(v.abs() < 1e-12);
```

**Method:** `sum of P_i / (1 + rate)^((d_i - d_1) / year_days)`.

**Sources:** a definition. Method: docs/methods/dated.md#xnpv_with.

### xnpv_dates

**In plain words:** Tells you the same as `xnpv`, with calendar dates.

**More detail:** The days between the dates are counted with `days_between` of the `daycount` module.

**Inputs:**

- As `xnpv`, and `dates`: `(year, month, day)` as `daycount::Date`, none before the first.

**Result:** The present value on the first date.

**It fails when:** As `xnpv`; also a date that does not exist.

**With uncertainty:** `xnpv_u` gives first-order uncertainty for days; `xnpv_dates` itself has no uncertain form.

**Example:**

```rust
use ricemath_finite_math::dated::xnpv_dates;
let mut w = [0.0_f64; 2];
let v = xnpv_dates(0.1, &[-100.0, 110.0], &[(2023, 1, 1), (2024, 1, 1)], &mut w).unwrap();
assert!(v.abs() < 1e-12);
```

**Method:** As `xnpv`.

**Sources:** same method as `xnpv_with`.

### xirr

**In plain words:** Tells you the yearly rate of return of money paid on given days (the spreadsheet function XIRR).

**More detail:** It finds the rate where `xnpv` is 0. The search runs outward from the guess in `u = ln(1 + rate)`, in steps of 0.01, for rates between -0.999999 and 1e6. The nearest change of sign is refined to 1e-14 relative in `1 + rate`. A double root can be missed.

**Inputs:**

- `amounts`: one flow above 0 and one below 0.
- `day_numbers`, `work`: as `xnpv`.
- `guess`: start of the search, more than -1 (0.1 is usual).

**Result:** The rate as a decimal.

**It fails when:** The amounts have one sign, an input is wrong, or the sum has no change of sign (`no rate found`).

**With uncertainty:** `xirr_u` gives first-order uncertainty for days; `xirr` itself has no uncertain form.

**Example:**

```rust
use ricemath_finite_math::dated::xirr;
let mut w = [0.0_f64; 5];
let r = xirr(&[-10000.0, 2750.0, 4250.0, 3250.0, 2750.0], &[0, 60, 303, 411, 456], 0.1, &mut w).unwrap();
assert!((r - 0.373362535).abs() < 1e-8);
```

**Method:** The root of `xnpv`, with a solver of the crate; the page of Microsoft prints 0.373362535 for this example.

**Sources:** algorithm. Method: docs/methods/dated.md#xirr. Not complete: an algorithm of this repository (a search or a series); no source was read and the section has no full derivation yet.

### xirr_all

**In plain words:** Tells you every yearly rate of return in a range, when there may be more than one.

**More detail:** The range is cut into 2000 equal steps in `u = ln(1 + rate)`. Each step with a change of sign gives one root. A double root, or two roots in one step, can be missed.

**Inputs:**

- `amounts`, `day_numbers`, `work`: as `xirr`.
- `low`, `high`: rates with `-0.999999 <= low < high <= 1e6`.
- `out`: room for the roots.

**Result:** The number of roots; `out` holds them in rising order.

**It fails when:** An input is wrong, or `out` is too short (`LengthMismatch`).

**With uncertainty:** There is no uncertainty form; the roots are many, so `xirr_u` takes one root nearest to a guess.

**Example:**

```rust
use ricemath_finite_math::dated::xirr_all;
let (mut w, mut out) = ([0.0_f64; 3], [0.0_f64; 4]);
let n = xirr_all(&[-1000.0, 2300.0, -1320.0], &[0, 365, 730], -0.5, 5.0, &mut out, &mut w).unwrap();
assert_eq!(n, 2);
assert!((out[0] - 0.1).abs() < 1e-12);
```

**Method:** Scan and refine as `xirr`.

**Sources:** algorithm. Method: docs/methods/dated.md#xirr_all. Not complete: an algorithm of this repository (a search or a series); no source was read and the section has no full derivation yet.

### xnpv_u

**In plain words:** Tells you `xnpv` with the uncertainty that comes from an uncertain rate and uncertain amounts.

**More detail:** The inputs are independent. `grad` receives `dXNPV/drate` first and then `dXNPV/dP_i = (1 + rate)^(-t_i)`. The standard deviation is the root of the sum of squares of slope times standard deviation. The slopes are derived for this crate.

**Inputs:**

- As `xnpv`, and `rate_std_dev`, `amount_std_devs`: finite, at least 0.
- `grad`: a slice of length `amounts.len() + 1`.

**Result:** A `DatedUncertain` with `value` and `std_dev`.

**It fails when:** As `xnpv`; also a bad standard deviation or a wrong `grad` length.

**With uncertainty:** This is the uncertain form of `xnpv`.

**Example:**

```rust
use ricemath_finite_math::dated::xnpv_u;
let (mut w, mut g) = ([0.0_f64; 2], [0.0_f64; 3]);
let u = xnpv_u(0.1, 0.01, &[-100.0, 110.0], &[0.0, 0.0], &[0, 365], &mut w, &mut g).unwrap();
assert!((u.std_dev - 0.01 * 110.0 / 1.21).abs() < 1e-12);
```

**Method:** `dXNPV/drate = sum of -P_i t_i (1 + rate)^(-t_i - 1)`. This is the first-order form of `xnpv` and has no further uncertain form.

**Sources:** same method as `xnpv`.

### xirr_u

**In plain words:** Tells you `xirr` with the uncertainty that comes from uncertain amounts.

**More detail:** By the implicit function rule, the slope of the rate for amount `i` is `-(1 + rate)^(-t_i) / (dXNPV/drate)` at the root. The inputs are independent.

**Inputs:**

- As `xirr`, and `amount_std_devs`: finite, at least 0.
- `grad`: a slice as long as `amounts`.

**Result:** A `DatedUncertain` with `value` and `std_dev`.

**It fails when:** As `xirr`; also a zero slope at the root, a bad standard deviation or a wrong `grad` length.

**With uncertainty:** This is the uncertain form of `xirr`.

**Example:**

```rust
use ricemath_finite_math::dated::xirr_u;
let (mut w, mut g) = ([0.0_f64; 2], [0.0_f64; 2]);
let u = xirr_u(&[-100.0, 110.0], &[1.0, 0.0], &[0, 365], 0.1, &mut w, &mut g).unwrap();
assert!((u.value - 0.1).abs() < 1e-12);
```

**Method:** The first-order form of `xirr`.

**Sources:** same method as `xirr`.

## Linear programming (exact)

The Office.js add-in also exposes `FINITEMATH.LP_SOLVE_STEPS` as an eight-column tableau trace; see [Excel](../excel.md#simplex-tableau-trace).

**Languages now:** Rust and C (`rm_finite_lp_solve`, `rm_finite_lp_solve_exact`, `rm_finite_lp_solve_steps`, see the C page), C# (`Calc.LpSolve`, `LpSolveExact`, `LpSolveSteps`), Python (`lp_solve`, `lp_solve_exact`, `lp_solve_steps`), Java (`LinearProgramming.solve`, `solveExact`, `solveSteps`), Fortran (`lp_solve`, `lp_solve_exact`) Perl (`lp_solve_exact`, `lp_solve_steps` with `Math::BigRat` fractions; no float form), and R (`lp_solve`, `lp_solve_exact`, with character fractions such as "3/4"; `lp_solve_steps` gives a list of tableaux), Go (`LpSolve`, `LpSolveSteps`, `LpSolveFloat64`, exact `Frac` values from `math/big`), Ada (`Simplex.Solve` with `Frac` values and a step callback), JavaScript and WebAssembly (`lpSolve`, floats in, exact optimum, floats out; `lpSolveExact` with fractions of at most 2^53 in each part; `lpSolveSteps` with a callback for each table) and the Excel add-in (`LP_SOLVE`, a float and a fraction text such as 3/2 for each value; `LP_SOLVE_EXACT`, numerator and denominator; `LP_SOLVE_STEPS`, an eight-column spill of the tableau trace). COBOL calls `rm_finite_lp_solve`, `rm_finite_lp_solve_exact` and `rm_finite_lp_solve_steps` directly (the step form takes a procedure pointer; see the section Linear programming of the COBOL page). MATLAB and Octave have `ricemath.finitemath.lp_solve` and `lp_solve_exact`, with one column vector as the result; `lp_solve_steps` takes a callback and is not there (named on the MATLAB page). The Excel XLL has `LP_SOLVE` and `LP_SOLVE_EXACT` (ranges in, one column or a two-column table out; see the Excel XLL page); the step form takes a callback and is not in the XLL (named on the Excel XLL page). The step form with a callback is not in Fortran yet (a tableau list is the planned form there); R returns the tableau list. Fractions in the exact forms have 64-bit parts; a result that does not fit is an error.

### lp_solve

**In plain words:** Finds the best value of a linear goal, such as a profit, when the rows limit what you can do. It gives the answer in exact fractions, with the shadow price of each row.

**More detail:** The method is the two-phase simplex method with Bland's rule, so it ends on degenerate problems too. The numbers are `Fraction` values (the shared exact fraction type `ricemath_core::Fraction`, two `i128` integers; the old name `Frac` is a deprecated alias), and each step is checked: an overflow is an error, never a wrong result. The shadow price of a row is the change of the best value for a rise of 1 in the right-hand side; the sum of right-hand side times shadow price equals the best value. The caller gives the work memory; its length is `lp_work_len(m, n)`.

**Inputs:**

- `sense`: `Sense::Maximize` or `Sense::Minimize`.
- `c`: the goal, `n` entries, 1 to 64 variables (all `x >= 0`).
- `a`: the rows, row by row, `m * n` entries, `m` from 1 to 64.
- `relations`: `Relation::Le`, `Ge` or `Eq` for each row.
- `b`: the right-hand sides, `m` entries.
- `work`: at least `lp_work_len(m, n)` entries; it is overwritten.

**Result:** `LpResult` with `status` (`Optimal`, `Infeasible` or `Unbounded`), `x`, `objective`, `slack`, `dual`, `reduced_cost`, `basis`, `pivots` and `alternative_optima`, all exact.

**It fails when:** `n` or `m` is outside 1 to 64, a length does not fit, or an `i128` operation overflows.

**With uncertainty:** There is no uncertainty form yet; the answer is a vertex, so it is piecewise linear and has no useful first-order rule. A later task can give the change of the best value for a change of `b` through the shadow prices.

**Example:**

```rust
use ricemath_finite_math::simplex::*;
let f = Fraction::from_int;
let a = [f(1), f(0), f(0), f(2), f(3), f(2)];
let mut work = [Fraction::ZERO; 64];
let r = lp_solve(Sense::Maximize, &[f(3), f(5)], &a, &[Relation::Le; 3], &[f(4), f(12), f(18)], &mut work).unwrap();
assert_eq!(r.objective, f(36));
assert_eq!(r.dual[1], Fraction::new(3, 2).unwrap());
```

**Method:** Two-phase simplex written from general knowledge (no source code read), see `spec/simplex.md`.

**Sources:** algorithm. Method: docs/methods/simplex.md#lp_solve. Not complete: an algorithm of this repository (two-phase simplex with Bland's rule); no source was read and the section has no full derivation yet.

### lp_solve_steps

**In plain words:** Solves the same problem as `lp_solve` and shows you every table of the work, so you can print each step as in a textbook.

**More detail:** Before each pivot, and once at the end, it calls your function with the table, the entering column and the leaving row. At the end both are `None`.

**Inputs:**

- The inputs of `lp_solve`, and `on_tableau`, a function that takes the `Tableau`, `Option<usize>` for the entering column and `Option<usize>` for the leaving row.

**Result:** The same `LpResult` as `lp_solve`.

**It fails when:** The same cases as `lp_solve`.

**With uncertainty:** There is no uncertainty form; it is a teaching tool, see `lp_solve`.

**Example:**

```rust
use ricemath_finite_math::simplex::*;
let f = Fraction::from_int;
let mut work = [Fraction::ZERO; 16];
let mut calls = 0;
let r = lp_solve_steps(Sense::Maximize, &[f(1)], &[f(1)], &[Relation::Le], &[f(2)], &mut work, |_t, _e, _l| calls += 1).unwrap();
assert_eq!((r.objective, calls), (f(2), 2));
```

**Method:** As `lp_solve`.

**Sources:** algorithm. Method: docs/methods/simplex.md#lp_solve_steps. Not complete: an algorithm of this repository (two-phase simplex with Bland's rule); no source was read and the section has no full derivation yet.

### lp_solve_f64

**In plain words:** Solves a linear program given as ordinary decimal numbers and gives the answer as decimal numbers, but the work is exact.

**More detail:** Each float is turned into its exact fraction (a power of 2 below the line). Whole numbers, halves and quarters are safe. A general float such as `0.1` has a denominator of `2^55`, and a problem with many of them can overflow; then you get an error, not a wrong answer. It needs the `std` feature because it allocates the work memory.

**Inputs:**

- `sense`, `c`, `a`, `relations`, `b` as in `lp_solve`, with `f64` values that are finite.

**Result:** `LpResultF64` with the same fields as `LpResult`, as `f64` values and vectors.

**It fails when:** An input is NaN or infinite, a size is outside 1 to 64, or an `i128` operation overflows.

**With uncertainty:** There is no uncertainty form; see `lp_solve`.

**Example:**

```rust
use ricemath_finite_math::simplex::*;
let r = lp_solve_f64(Sense::Maximize, &[1.0], &[1.0], &[Relation::Le], &[2.5]).unwrap();
assert_eq!(r.objective, 2.5);
```

**Method:** Exact conversion of each float, then `lp_solve`.

**Sources:** algorithm. Method: docs/methods/simplex.md#lp_solve_f64. Not complete: an algorithm of this repository (two-phase simplex with Bland's rule); no source was read and the section has no full derivation yet.

## Numbers with an uncertainty (Rust)

Each function below has a `_u` form that takes a measured number (value and standard deviation) for each real input, in the order of the plain call, and a `_propagate` form with arrays and an optional correlation matrix. The value is the same as the plain result. A warning `near_limit` names an input that is within 2 standard deviations of its limit or of a corner. Where an output has no single finite slope, the call gives an error `Unavailable` that names the input.

- `annuity_pv_u`, `annuity_fv_u`: warning when `rate` is within 2 standard deviations of -1 or 0 (smooth at 0), or `nper` of 0.
- `growing_annuity_pv_u`, `perpetuity_u`, `growing_perpetuity_u`, `sinking_fund_payment_u`: warning near the limits and the corner of the rate; unavailable at a pole.
- `balance_after_u`, `total_interest_u`, `total_paid_u`: inputs `rate` and `principal`; warning when `rate` is within 2 standard deviations of -1 or 0; `nper` and `k` stay plain numbers.
- `straight_line_u`: inputs `cost` and `salvage`; warning when `salvage` is within 2 standard deviations of `cost` or of 0.
- `declining_balance_u`: the same warning; unavailable when `salvage` is 0 and has a standard deviation (the slope is infinite), unless `life` is 1.
- `double_declining_balance_u`: the same warning, also near the point where the cap starts or ends; the value is continuous there, so no output is unavailable.
- `schedule` has no uncertain form: it returns an iterator, see `uncertainty-scope.md`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
