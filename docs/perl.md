# Math::RiceMath::FiniteMath, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/under-construction.md#vb)

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with the questions that people ask about loans, savings, interest and the value of equipment. It also helps with chances that change over time, such as the share of customers that move between shops. You use it when you write a program and you want correct answers without writing the formulas yourself. Students, teachers, and people who write business or finance software use it. For example, you give the library a loan of 10 000, a yearly rate of 6 % and 60 monthly payments. It tells you the amount of each payment and how much interest you pay in total. The library gives the same answer on every computer.

## Install

Install the module from CPAN with `cpanm Math::RiceMath::FiniteMath`. See [Math::RiceMath::FiniteMath on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::FiniteMath).

You can also use it from a checkout:

```text
git clone https://github.com/ricemath/ricemath-finite-math.git
perl -Iricemath-finite-math/perl/lib your_script.pl
```

Or build it in a copy of the `perl` folder:

```text
perl Makefile.PL
make
make test
```

- Perl version: 5.020 or later.
- Platforms: all platforms that run Perl. The module is pure Perl. It needs no compiler and no module outside the Perl core. The tests use `Test2::V0`.
- Import line: `use Math::RiceMath::FiniteMath qw(pmt npv);`. Name the functions that you need.
- The class `Math::RiceMath::FiniteMath::When` gives the timing argument: `Math::RiceMath::FiniteMath::When->end` or `Math::RiceMath::FiniteMath::When->begin`.

## Quick start

This program gets results and catches one error. It is the script `perl/examples/example.pl`.

```perl
package main;

use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(pmt annuity_pv total_interest effective_rate straight_line);

my $end = Math::RiceMath::FiniteMath::When->end;

my $payment = pmt( 0.05 / 12, 360, 200_000, 0, $end );
printf "payment: %.2f\n",        $payment;
printf "annuity_pv: %.2f\n",     annuity_pv( 0.01, 12, 100, $end );
printf "total_interest: %.2f\n", total_interest( 0.01, 12, 1000 );
printf "effective_rate: %.6f\n", effective_rate( 0.12, 12 );
printf "straight_line: %.2f\n",  straight_line( 10_000, 1_000, 9 );

my $ok = eval { pmt( 0.01, 0, 1000, 0, $end ); 1 };
if ( !$ok ) {
    my $err = $@;
    if ( ref $err && $err->isa('Math::RiceMath::FiniteMath::Error') ) {
        print 'error kind: ', $err->kind,    "\n";
        print 'error: ',      $err->message, "\n";
    }
}

1;
```

Its output:

<!-- expected output of perl/examples/example.pl -->

```text
payment: -1073.64
annuity_pv: 1125.51
total_interest: 66.19
effective_rate: 0.126825
straight_line: 1000.00
error kind: InvalidInput
error: invalid input nper: must be finite and greater than 0
```

This program shows the fields of an error. The rate -2 is below the limit, so the call dies.

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(fv);

my $end = Math::RiceMath::FiniteMath::When->end;
my $ok  = eval { fv( -2, 120, -100, 0, $end ); 1 };
if ( !$ok ) {
    my $err = $@;
    print 'kind: ',   $err->kind,   "\n";
    print 'name: ',   $err->{name}, "\n";
    print 'reason: ', $err->{reason}, "\n";
    print 'is InvalidInput: ', ( $err->isa('Math::RiceMath::FiniteMath::Error::InvalidInput') ? 'yes' : 'no' ), "\n";
}
```

```text
kind: InvalidInput
name: rate
reason: must be finite and greater than -1
is InvalidInput: yes
```

## Measured inputs and uncertainty

Plain calls do not change. A measured input is a hash reference `{ value => ..., std_dev => ... }`. You can use it in place of a plain number, and you can mix both in one call. Today the functions `simple_interest`, `compound_amount`, `continuous_amount`, `effective_rate`, `nominal_rate`, `time_to_multiple`, `fv`, `pv` and `pmt` accept it. Integer selectors such as `periods_per_year` and the `When` object stay plain.

Both calls, side by side:

```perl
use Math::RiceMath::FiniteMath qw(simple_interest);

my $plain    = simple_interest( 1000, 0.05, 2 );
my $measured = simple_interest( 1000, { value => 0.05, std_dev => 0.01 }, 2 );
printf "plain: %.2f\n", $plain;
printf "measured: %.2f +/- %.2f\n", $measured->{value}, $measured->{std_dev};
print "gradient: ", join( ", ", map { sprintf "%.1f", $_ } @{ $measured->{gradient} } ), "\n";
```

```text
plain: 100.00
measured: 100.00 +/- 20.00
gradient: 0.1, 2000.0, 50.0
```

A measured input is also accepted by `balance_after`, `total_interest`, `total_paid`, `growing_annuity_pv`, `sinking_fund_payment`, `ipmt`, `ppmt`, `straight_line`, `declining_balance`, `double_declining_balance` and `sum_of_years_digits`. Counts such as `nper` (where the plain function takes a whole number), `k`, `per`, `life` and `period` stay plain.

The plain call gives the same number as before. The measured call returns `value` (the same bits as the plain result), `std_dev` and `gradient`, in input order. A plain input is exact, so it adds no deviation. Measured inputs are independent: `std_dev` is `sqrt(sum (g[i] u[i])^2)`. The gradient holds the partial derivative of each input, also of an exact one.

If your inputs are correlated, use the gradient `g`, the deviations `u` and your own correlation matrix `r`: the variance is the sum of `g[i] g[j] u[i] u[j] r[i][j]` over all pairs.

```perl
use Math::RiceMath::FiniteMath qw(fv);

my $end = Math::RiceMath::FiniteMath::When->end;
my $x = fv( { value => 0.05, std_dev => 0.004 }, 10, { value => -100, std_dev => 5 }, 500, $end );
my @u = ( 0.004, 0, 5, 0 );
my @r = ( [ 1, 0, 0.5, 0 ], [ 0, 1, 0, 0 ], [ 0.5, 0, 1, 0 ], [ 0, 0, 0, 1 ] );
my $var = 0;
for my $i ( 0 .. 3 ) {
    $var += $x->{gradient}[$i] * $x->{gradient}[$_] * $u[$i] * $u[$_] * $r[$i][$_] for 0 .. 3;
}
printf "correlated std_dev: %.4f\n", sqrt $var;
printf "independent std_dev: %.4f\n", $x->{std_dev};
```

```text
correlated std_dev: 66.9805
independent std_dev: 63.3403
```

Errors: a negative, infinite or NaN `std_dev` raises an error that names `std_dev`. A RiceMath Uncertain object is rejected because its correlations would be lost. When a value is within two standard deviations of the edge of its range, the call uses `carp` to report `near_limit: <input>` and still returns the full result. If the gradient is not finite for a measured input, the call raises an error with the reason `unavailable`.

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Functions

Arguments are plain numbers. Matrices are flat array references in row-major order. Money that you pay out is negative. Money that you receive is positive. A `rate` is a decimal rate for one period (0.05 means 5 %). A function that fills an output array reference returns nothing. Each example below is a complete program.

| Function | What it does |
|---|---|
| [`fv`](#fv) | Tells you how much money you will have at the end, when you save a fixed amount each period. |
| [`pv`](#pv) | Tells you what a series of future payments is worth today. |
| [`pmt`](#pmt) | Tells you the payment to make in each period to pay off a loan, or to reach a savings goal. |
| [`nper`](#nper) | Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment. |
| [`rate`](#rate) | Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts. |
| [`ipmt`](#ipmt) | Tells you how much of one payment is interest. |
| [`ppmt`](#ppmt) | Tells you how much of one payment reduces the loan. |
| [`npv`](#npv) | Tells you what a list of payments and receipts is worth today. |
| [`irr`](#irr) | Tells you the return of a project: the rate at which its payments and receipts cancel out. |
| [`mirr`](#mirr) | Tells you the return of a project when you borrow at one rate and invest the gains at another rate. |
| [`simple_interest`](#simple_interest) | Tells you how much interest you earn when the interest is not added to the amount. |
| [`compound_amount`](#compound_amount) | Tells you how much money you have after interest is added to the amount again and again. |
| [`continuous_amount`](#continuous_amount) | Tells you how much money you have when interest is added at every moment. |
| [`effective_rate`](#effective_rate) | Tells you the real yearly rate that you get when interest is added several times a year. |
| [`nominal_rate`](#nominal_rate) | Tells you the quoted yearly rate that gives a known real yearly rate. |
| [`time_to_multiple`](#time_to_multiple) | Tells you how long it takes for money to double, triple or grow by any other factor. |
| [`annuity_pv`](#annuity_pv) | Tells you what a series of equal payments is worth today. |
| [`annuity_fv`](#annuity_fv) | Tells you how much a series of equal payments grows to by the end. |
| [`growing_annuity_pv`](#growing_annuity_pv) | Tells you what a series of payments is worth today when each payment is larger than the one before. |
| [`perpetuity`](#perpetuity) | Tells you what a payment that never ends is worth today. |
| [`growing_perpetuity`](#growing_perpetuity) | Tells you what a never-ending payment that grows each period is worth today. |
| [`sinking_fund_payment`](#sinking_fund_payment) | Tells you how much to save in each period to reach a target amount. |
| [`schedule`](#schedule) | Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe. |
| [`balance_after`](#balance_after) | Tells you how much you still owe on a loan after some payments. |
| [`total_interest`](#total_interest) | Tells you how much interest you pay over the whole life of a loan. |
| [`total_paid`](#total_paid) | Tells you the total of all payments of a loan. |
| [`straight_line`](#straight_line) | Tells you the loss of value of an asset in each period when it loses the same amount every period. |
| [`declining_balance`](#declining_balance) | Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period. |
| [`double_declining_balance`](#double_declining_balance) | Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line. |
| [`sum_of_years_digits`](#sum_of_years_digits) | Tells you the loss of value of an asset in one period when it loses more in the early years. |
| [`add`](#add) | Adds two tables of numbers, cell by cell. |
| [`multiply`](#multiply) | Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities. |
| [`power`](#power) | Applies a table of numbers to itself several times. |
| [`determinant`](#determinant) | Tells you one number that sums up a square table. |
| [`solve`](#solve) | Finds the unknown amounts that satisfy several linked equations at once. |
| [`inverse`](#inverse) | Finds the table that undoes another table. |
| [`is_row_stochastic`](#is_row_stochastic) | Checks that a table of chances is valid: no chance is below 0, and each row sums to 1. |
| [`distribution_after`](#distribution_after) | Tells you how likely each state is after a number of steps. |
| [`stationary_distribution`](#stationary_distribution) | Tells you the long-term share of time in each state, when the chain runs for a very long time. |
| [`fundamental_matrix`](#fundamental_matrix) | Tells you how often the chain visits each transient state before it stops. |
| [`expected_steps`](#expected_steps) | Tells you how many steps the chain takes, on average, before it stops, from each transient state. |
| [`absorption_probabilities`](#absorption_probabilities) | Tells you the chance that the chain ends in each absorbing state, from each start state. |

### `fv`

- **In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
- **Call:** `use Math::RiceMath::FiniteMath qw(fv);` then `fv( $rate, $nper, $pmt, $pv, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | number | periods | number of periods | finite, 0 or more |
| `pmt` | number | currency | payment in each period, in your currency | finite |
| `pv` | number | currency | amount at the start, in your currency | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The future value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(fv);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.2f\n", fv( 0.05 / 12, 120, -100, -100, $end );
```

```text
15692.93
```

- **Method:** Closed form of compound growth, with a stable form when the rate is near 0.

### `pv`

- **In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
- **Call:** `use Math::RiceMath::FiniteMath qw(pv);` then `pv( $rate, $nper, $pmt, $fv, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | number | periods | number of periods | finite, 0 or more |
| `pmt` | number | currency | payment in each period | finite |
| `fv` | number | currency | amount at the end | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The present value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(pv);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.2f\n", pv( 0.05 / 12, 120, -100, 0, $end );
```

```text
9428.14
```

- **Method:** Closed form of discounting, with a stable form when the rate is near 0.

### `pmt`

- **In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
- **Call:** `use Math::RiceMath::FiniteMath qw(pmt);` then `pmt( $rate, $nper, $pv, $fv, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | number | periods | number of periods | finite, greater than 0 |
| `pv` | number | currency | amount at the start | finite |
| `fv` | number | currency | amount at the end | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The payment in each period, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(pmt);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.2f\n", pmt( 0.05 / 12, 360, 200_000, 0, $end );
```

```text
-1073.64
```

- **Method:** Solves the time value of money equation for the payment.

### `nper`

- **In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
- **Call:** `use Math::RiceMath::FiniteMath qw(nper);` then `nper( $rate, $pmt, $pv, $fv, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `pmt` | number | currency | payment in each period | finite |
| `pv` | number | currency | amount at the start | finite |
| `fv` | number | currency | amount at the end | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The number of periods. It can have a fraction.
- **Errors:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(nper);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.2f\n", nper( 0.05 / 12, -100, 5000, 0, $end );
```

```text
56.18
```

- **Method:** Solves the time value of money equation for the number of periods with a logarithm.

### `rate`

- **In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
- **Call:** `use Math::RiceMath::FiniteMath qw(rate);` then `rate( $nper, $pmt, $pv, $fv, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nper` | number | periods | number of periods | finite, greater than 0 |
| `pmt` | number | currency | payment in each period | finite |
| `pv` | number | currency | amount at the start | finite |
| `fv` | number | currency | amount at the end | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The rate for one period, as a decimal.
- **Errors:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoSolution` (field `reason`). The search found no answer. Check the signs of the amounts and the sizes of the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(rate);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.6f\n", rate( 120, -100, 9500, 0, $end );
```

```text
0.004030
```

- **Method:** Searches for the root of the time value of money equation on a grid, then refines it.

### `ipmt`

- **In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
- **Call:** `use Math::RiceMath::FiniteMath qw(ipmt);` then `ipmt( $rate, $per, $nper, $pv, $fv, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `per` | whole number | payment number | the payment number | a whole number from 1 to `nper` |
| `nper` | number | periods | number of periods | finite, greater than 0 |
| `pv` | number | currency | loan amount | finite |
| `fv` | number | currency | amount left at the end | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The interest part of payment number `per`.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(ipmt);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.2f\n", ipmt( 0.05 / 12, 1, 360, 200_000, 0, $end );
```

```text
-833.33
```

- **Method:** Takes the balance before the payment and multiplies it by the rate.

### `ppmt`

- **In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
- **Call:** `use Math::RiceMath::FiniteMath qw(ppmt);` then `ppmt( $rate, $per, $nper, $pv, $fv, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `per` | whole number | payment number | the payment number | a whole number from 1 to `nper` |
| `nper` | number | periods | number of periods | finite, greater than 0 |
| `pv` | number | currency | loan amount | finite |
| `fv` | number | currency | amount left at the end | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The principal part of payment number `per`.
- **Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(ppmt);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.2f\n", ppmt( 0.05 / 12, 1, 360, 200_000, 0, $end );
```

```text
-240.31
```

- **Method:** Takes the whole payment and subtracts the interest part.

### `npv`

- **In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
- **Call:** `use Math::RiceMath::FiniteMath qw(npv);` then `npv( $rate, $values (array ref) )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per step | finite, greater than -1 |
| `values (array ref)` | reference to an array of numbers | currency | the amounts | at least one, all finite |

- **Result:** A number. The net present value, in your currency.
- **Errors:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(npv);

printf "%.2f\n", npv( 0.1, [ -1000, 300, 400, 500 ] );
```

```text
-21.04
```

- **Method:** Divides each amount by the growth factor of its time step and adds them.

### `irr`

- **In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.
- **Call:** `use Math::RiceMath::FiniteMath qw(irr);` then `irr( $values (array ref) )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values (array ref)` | reference to an array of numbers | currency | the amounts | at least two, all finite, with both a negative and a positive amount |

- **Result:** A number. The internal rate of return per time step, as a decimal.
- **Errors:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoSolution` (field `reason`). The search found no answer. Check the signs of the amounts and the sizes of the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(irr);

printf "%.6f\n", irr( [ -1000, 300, 400, 500 ] );
```

```text
0.088963
```

- **Method:** Searches for the rate where the net present value is 0.

### `mirr`

- **In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
- **Call:** `use Math::RiceMath::FiniteMath qw(mirr);` then `mirr( $values (array ref), $finance_rate, $reinvest_rate )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values (array ref)` | reference to an array of numbers | currency | the amounts | at least two, all finite, with both signs |
| `finance_rate` | number | rate per period, decimal | decimal rate that you pay on money you borrow | finite, greater than -1 |
| `reinvest_rate` | number | rate per period, decimal | decimal rate that you earn on gains | finite, greater than -1 |

- **Result:** A number. The modified internal rate of return per time step.
- **Errors:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoSolution` (field `reason`). The search found no answer. Check the signs of the amounts and the sizes of the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(mirr);

printf "%.6f\n", mirr( [ -1000, 300, 400, 500 ], 0.1, 0.12 );
```

```text
0.098157
```

- **Method:** Compares the grown receipts with the discounted payments and takes a root.

### `simple_interest`

- **In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
- **Call:** `use Math::RiceMath::FiniteMath qw(simple_interest);` then `simple_interest( $principal, $rate, $time )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | number | currency | starting amount | finite |
| `rate` | number | rate per period, decimal | decimal rate per time unit | finite |
| `time` | number | time units | number of time units | finite, 0 or more |

- **Result:** A number. The interest earned, in your currency.
- **Errors:** An input is not finite or `time` is below 0. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(simple_interest);

printf "%.2f\n", simple_interest( 1000, 0.05, 3 );
```

```text
150.00
```

- **Method:** Multiplies principal, rate and time.

### `compound_amount`

- **In plain words:** Tells you how much money you have after interest is added to the amount again and again.
- **Call:** `use Math::RiceMath::FiniteMath qw(compound_amount);` then `compound_amount( $principal, $annual_rate, $m, $years )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | number | currency | starting amount | finite |
| `annual_rate` | number | rate per year, decimal | decimal yearly rate | finite |
| `m` | whole number | times a year | how many times a year interest is added | a whole number, 1 or more |
| `years` | number | years | time in years | finite, 0 or more |

- **Result:** A number. The total amount, in your currency.
- **Errors:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(compound_amount);

printf "%.2f\n", compound_amount( 1000, 0.05, 12, 3 );
```

```text
1161.47
```

- **Method:** Raises the growth factor of one period to the number of periods.

### `continuous_amount`

- **In plain words:** Tells you how much money you have when interest is added at every moment.
- **Call:** `use Math::RiceMath::FiniteMath qw(continuous_amount);` then `continuous_amount( $principal, $annual_rate, $years )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | number | currency | starting amount | finite |
| `annual_rate` | number | rate per year, decimal | decimal yearly rate | finite |
| `years` | number | years | time in years | finite, 0 or more |

- **Result:** A number. The total amount, in your currency.
- **Errors:** An input is not finite or `years` is below 0. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(continuous_amount);

printf "%.2f\n", continuous_amount( 1000, 0.05, 3 );
```

```text
1161.83
```

- **Method:** Multiplies the principal by the exponential of rate times years.

### `effective_rate`

- **In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.
- **Call:** `use Math::RiceMath::FiniteMath qw(effective_rate);` then `effective_rate( $nominal, $m )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal` | number | rate per year, decimal | the quoted decimal yearly rate | finite |
| `m` | whole number | times a year | how many times a year interest is added | a whole number, 1 or more |

- **Result:** A number. The effective yearly rate, as a decimal.
- **Errors:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(effective_rate);

printf "%.6f\n", effective_rate( 0.12, 12 );
```

```text
0.126825
```

- **Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### `nominal_rate`

- **In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
- **Call:** `use Math::RiceMath::FiniteMath qw(nominal_rate);` then `nominal_rate( $effective, $m )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effective` | number | rate per year, decimal | the real decimal yearly rate | finite, greater than -1 |
| `m` | whole number | times a year | how many times a year interest is added | a whole number, 1 or more |

- **Result:** A number. The quoted yearly rate, as a decimal.
- **Errors:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(nominal_rate);

printf "%.6f\n", nominal_rate( 0.126825, 12 );
```

```text
0.120000
```

- **Method:** Takes the root of the growth factor and scales the result.

### `time_to_multiple`

- **In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.
- **Call:** `use Math::RiceMath::FiniteMath qw(time_to_multiple);` then `time_to_multiple( $rate, $multiple )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per time unit | finite, greater than -1 |
| `multiple` | number | factor (2 means double) | the growth factor you want (2 means double) | finite, greater than 0 |

- **Result:** A number. The time, in the time unit of the rate.
- **Errors:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(time_to_multiple);

printf "%.4f\n", time_to_multiple( 0.07, 2 );
```

```text
10.2448
```

- **Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

### `annuity_pv`

- **In plain words:** Tells you what a series of equal payments is worth today.
- **Call:** `use Math::RiceMath::FiniteMath qw(annuity_pv);` then `annuity_pv( $rate, $nper, $payment, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | number | periods | number of payments | finite, 0 or more |
| `payment` | number | currency | amount of each payment | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The present value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(annuity_pv);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.2f\n", annuity_pv( 0.01, 12, 100, $end );
```

```text
1125.51
```

- **Method:** Sums the discounted payments with a closed form.

### `annuity_fv`

- **In plain words:** Tells you how much a series of equal payments grows to by the end.
- **Call:** `use Math::RiceMath::FiniteMath qw(annuity_fv);` then `annuity_fv( $rate, $nper, $payment, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | number | periods | number of payments | finite, 0 or more |
| `payment` | number | currency | amount of each payment | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The future value, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(annuity_fv);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.2f\n", annuity_fv( 0.01, 12, 100, $end );
```

```text
1268.25
```

- **Method:** Sums the grown payments with a closed form.

### `growing_annuity_pv`

- **In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.
- **Call:** `use Math::RiceMath::FiniteMath qw(growing_annuity_pv);` then `growing_annuity_pv( $rate, $growth, $nper, $payment )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `growth` | number | rate per period, decimal | decimal growth of the payment per period | finite, greater than -1 |
| `nper` | number | periods | number of payments | finite, 0 or more |
| `payment` | number | currency | the first payment | finite |

- **Result:** A number. The present value, in your currency.
- **Errors:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(growing_annuity_pv);

printf "%.2f\n", growing_annuity_pv( 0.08, 0.03, 10, 100 );
```

```text
755.01
```

- **Method:** Sums the discounted growing payments with a closed form.

### `perpetuity`

- **In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
- **Call:** `use Math::RiceMath::FiniteMath qw(perpetuity);` then `perpetuity( $rate, $payment, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than 0 |
| `payment` | number | currency | amount of each payment | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The present value, in your currency.
- **Errors:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(perpetuity);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.2f\n", perpetuity( 0.05, 100, $end );
```

```text
2000.00
```

- **Method:** Divides the payment by the rate.

### `growing_perpetuity`

- **In plain words:** Tells you what a never-ending payment that grows each period is worth today.
- **Call:** `use Math::RiceMath::FiniteMath qw(growing_perpetuity);` then `growing_perpetuity( $rate, $growth, $payment )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `growth` | number | rate per period, decimal | decimal growth per period | finite, greater than -1; less than `rate` |
| `payment` | number | currency | the first payment | finite |

- **Result:** A number. The present value, in your currency.
- **Errors:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(growing_perpetuity);

printf "%.2f\n", growing_perpetuity( 0.08, 0.03, 100 );
```

```text
2000.00
```

- **Method:** Divides the first payment by the rate minus the growth.

### `sinking_fund_payment`

- **In plain words:** Tells you how much to save in each period to reach a target amount.
- **Call:** `use Math::RiceMath::FiniteMath qw(sinking_fund_payment);` then `sinking_fund_payment( $rate, $nper, $future_value, $when )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | number | periods | number of payments | finite, greater than 0 |
| `future_value` | number | currency | the target amount | finite |
| `when` | `When` object | none | `When->end` or `When->begin` | none |

- **Result:** A number. The payment in each period, in your currency.
- **Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(sinking_fund_payment);

my $end = Math::RiceMath::FiniteMath::When->end;
printf "%.2f\n", sinking_fund_payment( 0.01, 12, 10_000, $end );
```

```text
788.49
```

- **Method:** Divides the target by the growth factor of an annuity.

### `schedule`

- **In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
- **Call:** `use Math::RiceMath::FiniteMath qw(schedule);` then `schedule( $rate, $nper, $principal )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | whole number | periods | number of payments | a whole number, 1 or more |
| `principal` | number | currency | loan amount | finite |

- **Result:** An iterator object. `$schedule->next` gives one `Period` object (a hash with the keys `number`, `payment`, `interest`, `principal` and `balance`) and gives an empty list after the last one. `$schedule->size_hint` gives `[ $left, $left ]`.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(schedule);

my $schedule = schedule( 0.01, 3, 1000 );
while ( my $p = $schedule->next ) {
    printf "%d %.2f %.2f %.2f %.2f\n", @{$p}{qw(number payment interest principal balance)};
}
```

```text
1 340.02 10.00 330.02 669.98
2 340.02 6.70 333.32 336.66
3 340.02 3.37 336.66 0.00
```

- **Method:** Computes the level payment, then steps through the periods one by one.

### `balance_after`

- **In plain words:** Tells you how much you still owe on a loan after some payments.
- **Call:** `use Math::RiceMath::FiniteMath qw(balance_after);` then `balance_after( $rate, $nper, $principal, $k )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | whole number | periods | number of payments | a whole number, 1 or more |
| `principal` | number | currency | loan amount | finite |
| `k` | whole number | payments | the number of payments made | a whole number from 0 to `nper` |

- **Result:** A number. The balance, in your currency. It is 0 when `k` equals `nper`.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(balance_after);

printf "%.2f\n", balance_after( 0.01, 12, 1000, 6 );
```

```text
514.92
```

- **Method:** Uses a closed form for the balance of a level-payment loan.

### `total_interest`

- **In plain words:** Tells you how much interest you pay over the whole life of a loan.
- **Call:** `use Math::RiceMath::FiniteMath qw(total_interest);` then `total_interest( $rate, $nper, $principal )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | whole number | periods | number of payments | a whole number, 1 or more |
| `principal` | number | currency | loan amount | finite |

- **Result:** A number. The total interest, in your currency.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(total_interest);

printf "%.2f\n", total_interest( 0.01, 12, 1000 );
```

```text
66.19
```

- **Method:** Multiplies the level payment by `nper` and subtracts the principal.

### `total_paid`

- **In plain words:** Tells you the total of all payments of a loan.
- **Call:** `use Math::RiceMath::FiniteMath qw(total_paid);` then `total_paid( $rate, $nper, $principal )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | rate per period, decimal | decimal rate per period | finite, greater than -1 |
| `nper` | whole number | periods | number of payments | a whole number, 1 or more |
| `principal` | number | currency | loan amount | finite |

- **Result:** A number. The sum of all payments, in your currency.
- **Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(total_paid);

printf "%.2f\n", total_paid( 0.01, 12, 1000 );
```

```text
1066.19
```

- **Method:** Multiplies the level payment by `nper`.

### `straight_line`

- **In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.
- **Call:** `use Math::RiceMath::FiniteMath qw(straight_line);` then `straight_line( $cost, $salvage, $life )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | number | currency | price of the asset | finite, greater than 0 |
| `salvage` | number | currency | value at the end of life | finite, from 0 to `cost` |
| `life` | whole number | periods | number of periods | a whole number, 1 or more |

- **Result:** A number. The depreciation of one period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(straight_line);

printf "%.2f\n", straight_line( 10_000, 1000, 9 );
```

```text
1000.00
```

- **Method:** Subtracts the salvage from the cost and divides by the life.

### `declining_balance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
- **Call:** `use Math::RiceMath::FiniteMath qw(declining_balance);` then `declining_balance( $cost, $salvage, $life, $period )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | number | currency | price of the asset | finite, greater than 0 |
| `salvage` | number | currency | value at the end of life | finite, from 0 to `cost` |
| `life` | whole number | periods | number of periods | a whole number, 1 or more |
| `period` | whole number | period number | the period you ask about | a whole number from 1 to `life` |

- **Result:** A number. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(declining_balance);

printf "%.2f\n", declining_balance( 10_000, 1000, 5, 1 );
```

```text
3690.43
```

- **Method:** Uses the fixed rate that takes the cost down to the salvage.

### `double_declining_balance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
- **Call:** `use Math::RiceMath::FiniteMath qw(double_declining_balance);` then `double_declining_balance( $cost, $salvage, $life, $period )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | number | currency | price of the asset | finite, greater than 0 |
| `salvage` | number | currency | value at the end of life | finite, from 0 to `cost` |
| `life` | whole number | periods | number of periods | a whole number, 1 or more |
| `period` | whole number | period number | the period you ask about | a whole number from 1 to `life` |

- **Result:** A number. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(double_declining_balance);

printf "%.2f\n", double_declining_balance( 10_000, 1000, 5, 1 );
```

```text
4000.00
```

- **Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

### `sum_of_years_digits`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.
- **Call:** `use Math::RiceMath::FiniteMath qw(sum_of_years_digits);` then `sum_of_years_digits( $cost, $salvage, $life, $period )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | number | currency | price of the asset | finite, greater than 0 |
| `salvage` | number | currency | value at the end of life | finite, from 0 to `cost` |
| `life` | whole number | periods | number of periods | a whole number, 1 or more |
| `period` | whole number | period number | the period you ask about | a whole number from 1 to `life` |

- **Result:** A number. The depreciation of that period, in your currency.
- **Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(sum_of_years_digits);

printf "%.2f\n", sum_of_years_digits( 10_000, 1000, 5, 1 );
```

```text
3000.00
```

- **Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

### `add`

- **In plain words:** Adds two tables of numbers, cell by cell.
- **Call:** `use Math::RiceMath::FiniteMath qw(add);` then `add( $rows, $cols, $a, $b, $out )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rows` | whole number | none | the size of both matrices | 1 or more |
| `cols` | whole number | none | the size of both matrices | 1 or more |
| `a` | number | none | the matrices | `rows * cols` finite numbers each |
| `b` | number | none | the matrices | `rows * cols` finite numbers each |
| `out` | reference to an array of numbers | none | the result | `rows * cols` numbers |

- **Result:** Nothing. The sum is written to `out`.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(add);

my @out = (0) x 4;
add( 2, 2, [ 1, 2, 3, 4 ], [ 5, 6, 7, 8 ], \@out );
print join( ' ', map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
6.0000 8.0000 10.0000 12.0000
```

- **Method:** Adds each pair of cells.

### `multiply`

- **In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
- **Call:** `use Math::RiceMath::FiniteMath qw(multiply);` then `multiply( $m, $k, $p, $a, $b, $out )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | whole number | none | `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns | each 1 or more |
| `k` | whole number | payments | `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns | each 1 or more |
| `p` | number | chance (0 to 1) | `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns | each 1 or more |
| `a` | number | none | the matrices, finite | none |
| `b` | number | none | the matrices, finite | none |
| `out` | reference to an array of numbers | none | the result | `m * p` numbers |

- **Result:** Nothing. The product is written to `out`.
- **Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(multiply);

my @out = (0) x 4;
multiply( 2, 2, 2, [ 1, 2, 3, 4 ], [ 5, 6, 7, 8 ], \@out );
print join( ' ', map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
19.0000 22.0000 43.0000 50.0000
```

- **Method:** Takes the sum of products of each row of `a` with each column of `b`.

### `power`

- **In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.
- **Call:** `use Math::RiceMath::FiniteMath qw(power);` then `power( $n, $a, $e, $out, $work )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | the size of the square matrix | 1 or more |
| `a` | number | none | the matrix | `n * n` finite numbers |
| `e` | whole number | none | the power | a whole number, 0 or more |
| `out` | reference to an array of numbers | none | the result | `n * n` numbers |
| `work` | reference to an array of numbers | none | scratch space | none |

- **Result:** Nothing. The matrix to the power `e` is written to `out`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(power);

my @out  = (0) x 4;
my @work = (0) x 8;
power( 2, [ 1, 1, 1, 0 ], 10, \@out, \@work );
print join( ' ', map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
89.0000 55.0000 55.0000 34.0000
```

- **Method:** Multiplies by repeated squaring.

### `determinant`

- **In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
- **Call:** `use Math::RiceMath::FiniteMath qw(determinant);` then `determinant( $n, $a, $work )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | the size | 1 or more |
| `a` | number | none | the matrix | `n * n` finite numbers |
| `work` | reference to an array of numbers | none | scratch space | none |

- **Result:** A number. The determinant.
- **Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(determinant);

my @work = (0) x 4;
printf "%.2f\n", determinant( 2, [ 4, 3, 6, 3 ], \@work );
```

```text
-6.00
```

- **Method:** Eliminates row by row with pivots and multiplies the pivots.

### `solve`

- **In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
- **Call:** `use Math::RiceMath::FiniteMath qw(solve);` then `solve( $n, $a, $b, $x, $work )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | the number of unknowns | 1 or more |
| `a` | number | none | the coefficient matrix | `n * n` finite numbers |
| `b` | number | none | the right-hand side | `n` finite numbers |
| `x` | reference to an array of numbers | none | the result | `n` numbers |
| `work` | reference to an array of numbers | none | scratch space | none |

- **Result:** Nothing. The unknowns are written to `x`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer). The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  - `Math::RiceMath::FiniteMath::Error::Singular` (no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(solve);

my @x    = (0) x 2;
my @work = (0) x 4;
solve( 2, [ 2, 1, 1, 3 ], [ 3, 5 ], \@x, \@work );
print join( ' ', map { sprintf '%.4f', $_ } @x ), "\n";
```

```text
0.8000 1.4000
```

- **Method:** Eliminates with pivots, then solves backwards.

### `inverse`

- **In plain words:** Finds the table that undoes another table.
- **Call:** `use Math::RiceMath::FiniteMath qw(inverse);` then `inverse( $n, $a, $out, $work )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | the size | 1 or more |
| `a` | number | none | the matrix | `n * n` finite numbers |
| `out` | reference to an array of numbers | none | the result | `n * n` numbers |
| `work` | reference to an array of numbers | none | scratch space | none |

- **Result:** Nothing. The inverse is written to `out`.
- **Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  - `Math::RiceMath::FiniteMath::Error::Singular` (no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(inverse);

my @out  = (0) x 4;
my @work = (0) x 4;
inverse( 2, [ 4, 7, 2, 6 ], \@out, \@work );
print join( ' ', map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
0.6000 -0.7000 -0.2000 0.4000
```

- **Method:** Eliminates with pivots on the matrix next to the identity matrix.

### `is_row_stochastic`

- **In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
- **Call:** `use Math::RiceMath::FiniteMath qw(is_row_stochastic);` then `is_row_stochastic( $n, $p, $tol )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | the number of states | 1 or more |
| `p` | number | chance (0 to 1) | the matrix | `n * n` finite numbers |
| `tol` | number | row sum | the allowed error of a row sum | finite, 0 or more |

- **Result:** `1` when the matrix is valid, `0` when it is not.
- **Errors:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(is_row_stochastic);

print is_row_stochastic( 2, [ 0.9, 0.1, 0.5, 0.5 ], 1e-9 ), "\n";
```

```text
1
```

- **Method:** Checks each entry and compares each row sum with 1.

### `distribution_after`

- **In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
- **Call:** `use Math::RiceMath::FiniteMath qw(distribution_after);` then `distribution_after( $n, $p, $start, $steps, $out, $work )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | the number of states | 1 or more |
| `p` | number | chance (0 to 1) | the transition matrix | `n * n` finite numbers |
| `start` | reference to an array of numbers | chance (0 to 1) | the chances at the start | `n` finite numbers |
| `steps` | whole number | steps | the number of steps | a whole number, 0 or more |
| `out` | reference to an array of numbers | none | the result | `n` numbers |
| `work` | reference to an array of numbers | none | scratch space | none |

- **Result:** Nothing. The chances after `steps` are written to `out`.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  - `Math::RiceMath::FiniteMath::Error::NoValue` (field `reason`). The inputs are valid, but no finite result exists. Read `reason`, then change the inputs.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(distribution_after);

my @out  = (0) x 2;
my @work = (0) x 2;
distribution_after( 2, [ 0.9, 0.1, 0.5, 0.5 ], [ 1, 0 ], 3, \@out, \@work );
print join( ' ', map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
0.8440 0.1560
```

- **Method:** Multiplies the start vector by the matrix power.

### `stationary_distribution`

- **In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.
- **Call:** `use Math::RiceMath::FiniteMath qw(stationary_distribution);` then `stationary_distribution( $n, $p, $out, $work )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | the number of states | 1 or more |
| `p` | number | chance (0 to 1) | the transition matrix | `n * n` finite numbers |
| `out` | reference to an array of numbers | none | the result | `n` numbers |
| `work` | reference to an array of numbers | none | scratch space | none |

- **Result:** Nothing. The long-term chances are written to `out`.
- **Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  - `Math::RiceMath::FiniteMath::Error::Singular` (no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(stationary_distribution);

my @out  = (0) x 2;
my @work = (0) x 10;
stationary_distribution( 2, [ 0.9, 0.1, 0.5, 0.5 ], \@out, \@work );
print join( ' ', map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
0.8333 0.1667
```

- **Method:** Solves the balance equations together with the rule that the chances sum to 1.

### `fundamental_matrix`

- **In plain words:** Tells you how often the chain visits each transient state before it stops.
- **Call:** `use Math::RiceMath::FiniteMath qw(fundamental_matrix);` then `fundamental_matrix( $t, $q, $out, $work )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | whole number | none | the number of transient states | 1 or more |
| `q` | number | chance (0 to 1) | the transient matrix | `t * t` finite numbers |
| `out` | reference to an array of numbers | none | the result | `t * t` numbers |
| `work` | reference to an array of numbers | none | scratch space | none |

- **Result:** Nothing. The fundamental matrix is written to `out`.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  - `Math::RiceMath::FiniteMath::Error::Singular` (no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(fundamental_matrix);

my @out  = (0) x 4;
my @work = (0) x 8;
fundamental_matrix( 2, [ 0.5, 0.25, 0.25, 0.5 ], \@out, \@work );
print join( ' ', map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
2.6667 1.3333 1.3333 2.6667
```

- **Method:** Inverts the identity matrix minus `q`.

### `expected_steps`

- **In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.
- **Call:** `use Math::RiceMath::FiniteMath qw(expected_steps);` then `expected_steps( $t, $q, $out, $work )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | whole number | none | the number of transient states | 1 or more |
| `q` | number | chance (0 to 1) | the transient matrix | `t * t` finite numbers |
| `out` | reference to an array of numbers | none | the result | `t` numbers |
| `work` | reference to an array of numbers | none | scratch space | none |

- **Result:** Nothing. The expected number of steps for each start state is written to `out`.
- **Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  - `Math::RiceMath::FiniteMath::Error::Singular` (no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(expected_steps);

my @out  = (0) x 2;
my @work = (0) x 10;
expected_steps( 2, [ 0.5, 0.25, 0.25, 0.5 ], \@out, \@work );
print join( ' ', map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
4.0000 4.0000
```

- **Method:** Sums each row of the fundamental matrix.

### `absorption_probabilities`

- **In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.
- **Call:** `use Math::RiceMath::FiniteMath qw(absorption_probabilities);` then `absorption_probabilities( $t, $a, $q, $r, $out, $work )`
- **Inputs:** see the table below.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | whole number | none | the number of transient states | 1 or more |
| `a` | number | none | the number of absorbing states | 1 or more |
| `q` | number | chance (0 to 1) | the transient matrix | `t * t` finite numbers |
| `r` | number | chance (0 to 1) | the exit matrix | `t * a` finite numbers |
| `out` | reference to an array of numbers | none | the result | `t * a` numbers |
| `work` | reference to an array of numbers | none | scratch space | none |

- **Result:** Nothing. The chances are written to `out`.
- **Errors:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The error kinds are:
  - `Math::RiceMath::FiniteMath::Error::InvalidInput` (fields `name` and `reason`). An input is outside its limits. `name` names the input. Correct that input.
  - `Math::RiceMath::FiniteMath::Error::LengthMismatch` (fields `name`, `expected` and `found`). An array has the wrong length. Make the array as long as `expected`.
  - `Math::RiceMath::FiniteMath::Error::Singular` (no fields). The matrix has no inverse. Change the matrix, or change the problem so that it has one answer.
  Catch it with `eval`, then test the object with `->isa(...)`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(absorption_probabilities);

my @out  = (0) x 2;
my @work = (0) x 12;
absorption_probabilities( 2, 1, [ 0.5, 0.25, 0.25, 0.5 ], [ 0.25, 0.25 ], \@out, \@work );
print join( ' ', map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
1.0000 1.0000
```

- **Method:** Multiplies the fundamental matrix by `r`.

### Helper functions

The module also exports these input checks: `check_finite`, `check_rate`, `check_non_negative`, `check_positive`, `check_count`, `check_dim`, `check_len`, `check_values`, `value` and `is_finite`. They die with the same error objects as the functions above. `value( $v )` gives `$v`, or dies with a `NoValue` error when `$v` is not finite. `is_finite( $v )` gives true or false. The checks `check_finite`, `check_rate`, `check_non_negative`, `check_positive`, `check_count`, `check_dim`, `check_len` and `check_values` give 1 when the input is valid.

### Dated cash flows

These functions value cash flows that fall on dates. Import them by name, for example `use Math::RiceMath::FiniteMath qw(xnpv xirr);`. This is mathematics, not advice. The Perl module has the same nine functions as the Rust module `dated`.

A date is a whole day number, an array ref `[ $year, $month, $day ]`, or an object with `year`, `mon` and `mday` (`Time::Piece`) or `year`, `month` and `day` (`DateTime`). A time of day is cut to its day. A date must not come before the first date.

| Function | Call | Result |
|---|---|---|
| `npv_dated` | `npv_dated( $rate, $amounts, $times )` | The present value; `$times` are years. |
| `irr_dated` | `irr_dated( $amounts, $times )` | The rate where the value is 0, nearest to 0. |
| `xnpv` | `xnpv( $rate, $amounts, $dates )` | The present value; 365 days make one year. |
| `xnpv_with` | `xnpv_with( $rate, $amounts, $dates, $year_days )` | As `xnpv` with your own year length. |
| `xnpv_dates` | `xnpv_dates( $rate, $amounts, $dates )` | As `xnpv`, for date values. |
| `xirr` | `xirr( $amounts, $dates, $guess )` | The rate where `xnpv` is 0, nearest to `$guess` (0.1 if you give none). |
| `xirr_all` | `xirr_all( $amounts, $dates, $low, $high )` | An array ref of every rate between the limits, in rising order. |
| `xnpv_u` | `xnpv_u( $rate, $rate_sd, $amounts, $sds, $dates )` | A hash ref with `value`, `std_dev` and `gradient` (rate first). |
| `xirr_u` | `xirr_u( $amounts, $sds, $dates, $guess )` | A hash ref with `value`, `std_dev` and `gradient`. |

- **Errors:** an input outside its limits, a date before the first date, or amounts of one sign throw `Math::RiceMath::FiniteMath::Error::InvalidInput`. A sum with no change of sign throws `Math::RiceMath::FiniteMath::Error::NoSolution`. The Perl module has no `f32` form.

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(xnpv);

my @amounts = ( -10000, 2750, 4250, 3250, 2750 );
my @dates   = ( [ 2008, 1, 1 ], [ 2008, 3, 1 ], [ 2008, 10, 30 ], [ 2009, 2, 15 ], [ 2009, 4, 1 ] );
printf "%.4f\n", xnpv( 0.09, \@amounts, \@dates );
```

```text
2086.6476
```

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteMath qw(xirr);

printf "%.6f\n", xirr( [ -10000, 2750, 4250, 3250, 2750 ], [ 0, 60, 303, 411, 456 ], 0.1 );
```

```text
0.373363
```

## Errors

A failed call dies with an object of the class `Math::RiceMath::FiniteMath::Error`. The subclasses are:

| Class (under `Math::RiceMath::FiniteMath::Error::`) | Fields |
|---|---|
| `InvalidInput` | `name`, `reason` |
| `LengthMismatch` | `name`, `expected`, `found` |
| `Singular` | none |
| `NoValue` | `reason` |
| `NoSolution` | `reason` |

- Catch the error with `eval { ... }`, then read `$@`.
- Test the class with `$err->isa('Math::RiceMath::FiniteMath::Error::InvalidInput')`.
- `$err->kind` gives the variant name. `$err->message` gives the text. The object gives the same text when you use it as a string.
- Read a field with `$err->{name}`.
- The second quick start program above shows these calls.

## Number types

- Every number is a Perl number, which is a double-precision float. Perl has no single precision here.
- A count that must be a whole number is a Perl number with no fraction, for example `360` payments.
- A matrix is a flat array reference in row-major order: element `(i, j)` of a matrix with `cols` columns is at index `i * cols + j`.
- You make the output and work array references. They must have the exact length: `power` needs `2*n*n` in `work`, `solve`, `inverse` and `determinant` need `n*n`, `distribution_after` needs `n`, `stationary_distribution` needs `2*n*n+n`, `fundamental_matrix` needs `2*t*t`, `expected_steps` needs `2*t*t+t` and `absorption_probabilities` needs `3*t*t`.
- The module has no money type. Round an amount to cents in your own code.

## Accuracy

The validation report covers 42 functions in both float types. It has 3118 `float64` rows (348 of them error cases) and 3094 `float32` rows (395 error cases). The reference is a calculation at 80 digits (mpmath). The largest error is 7.2 for `float64` and 11.66 for `float32`, both in `distribution_after`. The unit is `eps * scale`: `eps` is the machine epsilon of the type, and `scale` is the condition scale of the case. These values are maxima over the test cases. They are not limits for all inputs. The full report is [docs/validation-report.json](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/validation-report.json).

The Perl module takes the same steps as the Rust library. It uses the Perl `log` and `exp`, so the last bit of some results can differ from the Rust result.

## Release notes

- **0.1.1:** the Perl module has all 42 functions. The version is the version of `Math::RiceMath::FiniteMath` in `perl/lib`.
- The Rust crate `ricemath-finite-math` is on crates.io. Releases: 0.1.0 and 0.1.1, both on 2026-12-08. The Perl module has the same functions.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md).

## Help

If you find a fault or have a question, open an issue: [issues page](https://github.com/ricemath/ricemath-finite-math/issues).

## Technical notes

- The module is a pure Perl port of the public functions of the Rust crate. It has no runtime dependency outside the Perl core.
- `tools/gate.sh` runs these Perl steps: `perl -c` on every Perl file, `podchecker` on every module, `perlcritic` at severity 3 with `perl/.perlcriticrc`, `perltidy` with `perl/.perltidyrc` (no change allowed) and `prove -I perl/lib -r perl/t`.
- Write a lint exception only in this form: `## no critic (Policy::Name) -- reason`.
- `perl/t/20-docs.t` runs the quick start script and compares its output with this page. `perl/t/22-page-examples.t` runs every example of this page and compares its output with the text block after it. `perl/t/21-dist.t` builds the dist in a temporary copy.

## Bonds and day counts

Perl has `is_leap_year`, `days_between`, `day_count_factor`, `zero_coupon_price` and `zero_coupon_yield` (modules `DayCount` and `ZeroCoupon`). A date is an array ref `[year, month, day]`; a convention is a text such as `30/360` or `Actual/Actual ICMA`; `day_count_factor` gives a hash ref with `numerator`, `denominator` and `factor`. A bad input throws `InvalidInput`. Perl also has `bond_price`, `bond_yield` and `bond_duration` (module `Bonds`). `bond_price` and `bond_duration` take `$face, $coupon_rate, $frequency, $periods, $redemption, $next_coupon_fraction, $yield_rate` and give a hash ref (`dirty`, `accrued`, `clean` and `macaulay`, `modified`, `convexity`, `price_change_1bp`); `bond_yield` takes the dirty price first and gives the yield. Perl also has `lp_solve_exact` and `lp_solve_steps` (module `Simplex`). They take `$sense` (`"max"` or `"min"`), `\@c`, `\@a` (row-major), `\@relations` and `\@b`; each value is a number or a text such as `"1/3"`. They give a hash ref with `status`, `objective`, `x`, `slack`, `dual`, `reduced_cost`, `basis`, `pivots` and `alternative_optima`; the fractions are `Math::BigRat` objects, so nothing is rounded. `lp_solve_steps` also takes a code ref that gets each tableau. Perl does not offer the float form `lp_solve`: `lp_solve_exact` takes decimal text and is exact. A bad input throws `InvalidInput` or `LengthMismatch`. The functions are in C, Python, C# and Java, and in Rust; see [the function list](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/functions.md#bonds-and-day-counts).

The whole-task functions `loan_summary`, `loan_compare`, `extra_payment_effect`, `savings_goal` are not in this package. It gives a record of several results; the single functions that it joins are in this language.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
