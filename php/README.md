# ricemath-finite-math for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

## What it does

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with loans, savings, interest, the value of equipment, bonds, matrices and chances that change over time. The PHP package `ricemath/finite-math` gives you all of them as static methods of the class `RiceMath\FiniteMath\FiniteMath`.

The package needs PHP 8.2 or newer and the `ffi` extension. It calls the C library `ricemath_finite_math_capi` with FFI. It uses no other package. This package is not on Packagist. Install it from a copy of this repository.

## Install

1. Copy the folder `php/` of this repository into your project, for example to `libs/finite-math`.
2. Build the C library with cargo: `cargo build --release -p ricemath-finite-math-capi`. This makes `target/release/libricemath_finite_math_capi.so` (on macOS the file ends in `.dylib`, on Windows in `.dll`).
3. Put the library where the package can find it. The package looks in this order:
   1. the file named by the environment variable `RICEMATH_FINITE_MATH_LIB`;
   2. the folder `php/lib/` of the package;
   3. the system search of your operating system (for example `LD_LIBRARY_PATH`).

   When no place works, the exception names each place that it tried.
4. Add a Composer path repository to the `composer.json` of your project, and require the package:

```json
{
    "repositories": [{"type": "path", "url": "libs/finite-math"}],
    "require": {"ricemath/finite-math": "*@dev"}
}
```

Then run `composer update`. Without Composer, use `require 'libs/finite-math/src/autoload.php';`.

### Turn on FFI

PHP does not let a script use FFI by default. The setting `ffi.enable` has three values:

- `preload` (the default): only a script that the server preloads can use FFI. A command line script cannot.
- `1`: every script can use FFI. Use this for the command line: `php -d ffi.enable=1 example.php`.
- `0`: FFI is off.

For a web server, use PHP-FPM or Apache and keep `ffi.enable=preload`. Write a preload file that loads this package, and name it in `opcache.preload`:

```php
<?php
require '/path/to/libs/finite-math/src/autoload.php';
RiceMath\FiniteMath\Library::ffi();
```

With `preload`, a request cannot call `FFI::cdef` itself, and the package is ready at the start of the server. Set `RICEMATH_FINITE_MATH_LIB` in the environment of the server.

## A complete example

Save this as `example.php` in the folder of your `composer.json`:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\FiniteMath\FiniteMath;
use RiceMath\FiniteMath\FiniteMathException;
use RiceMath\FiniteMath\Measured;
use RiceMath\FiniteMath\When;

$fv = FiniteMath::fv(0.05, 10.0, -100.0, 0.0, When::End);
printf("future value: %.2f\n", $fv);

$schedule = FiniteMath::schedule(0.01, 3, 1000.0);
printf("first payment: %.2f, balance after it: %.2f\n", $schedule[0]->payment, $schedule[0]->balance);

$measured = FiniteMath::fvU(
    new Measured(0.05, 0.01),
    new Measured(10.0, 0.0),
    new Measured(-100.0, 0.0),
    new Measured(0.0, 0.0),
    When::End,
);
printf("future value: %.2f, standard deviation %.2f, note %d\n", $measured->value, $measured->stdDev, $measured->note);

try {
    FiniteMath::fv(-2.0, 10.0, -100.0, 0.0, When::End);
} catch (FiniteMathException $e) {
    printf("error: %s, input %s\n", $e->kind->name, $e->field);
}
```

Run it with `RICEMATH_FINITE_MATH_LIB=/path/to/libricemath_finite_math_capi.so php -d ffi.enable=1 example.php`. It prints:

```text
future value: 1257.79
first payment: 340.02, balance after it: 669.98
future value: 1257.79, standard deviation 58.71, note 0
error: InvalidInput, input rate
```

## How to read an error

Each call that fails throws one exception, `RiceMath\FiniteMath\FiniteMathException`. It has these fields:

- `kind`: a case of the enum `ErrorKind`: `InvalidInput`, `LengthMismatch`, `Singular`, `NoValue`, `NoSolution`, `NullPointer`, `Panic`, `UnknownError` or `InvalidStdDev`.
- `errorCode`: the code of the C library. It is the kind plus 256 times the place of the input plus 1.
- `position`: the place of the input in the call, counted from 0, or `null` when no input applies.
- `field`: the name of the input, or an empty text.
- `reason`: a short text that says what is wrong.
- `expected`, `found`, `index`, `expectedValue`, `foundValue`: more facts when the library has them, or `null`.

A call that throws gives no result. A plain call does not change its inputs.

## How to read a result with a standard deviation

A function with the ending `U` takes `Measured` inputs (a value and its standard deviation) and returns `MeasuredOut`: `value`, `stdDev` and `note`. A function with the ending `Propagate` takes the lists `value` and `stdDev`, and an optional matrix `corr` of correlations. It returns `Propagated`: `value`, `stdDev`, `note` and `grad` (the partial derivatives).

Always read `note` after the call. A note of 0 means there is nothing to report. Else `Note::kind($note)` is 1 when the result is near a limit of the model, and 2 when the value and the standard deviation are not available. `Note::position($note)` gives the input that caused it, and `Note::text($note)` gives a short text. A `Measured` input must have a standard deviation that is finite and not negative. Else the call throws `InvalidStdDev`.

## Functions

A `float` input is a PHP `float`. A `uint32` input is a PHP `int` from 0 to 4294967295. A list of numbers is a PHP `array`. The `F32` form of a method works with the single precision form of the library. The `U` form takes measured inputs. The `Propagate` form takes correlated inputs. A matrix is a flat `array` in row order, and the sizes are inputs of the call. A call with a list of results returns a `list`. The table has one line for each function. The plain, `F32` and measured forms share the line.

<!-- generated: functions begin -->
| Function | PHP calls | Inputs | Result |
| --- | --- | --- | --- |
| `fv` | `FiniteMath::fv`, `FiniteMath::fvF32`, `FiniteMath::fvPropagate`, `FiniteMath::fvPropagateF32`, `FiniteMath::fvU`, `FiniteMath::fvF32U` | `rate` (decimal rate per period), `nper` (periods), `pmt` (currency), `pv` (currency), `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `pv` | `FiniteMath::pv`, `FiniteMath::pvF32`, `FiniteMath::pvPropagate`, `FiniteMath::pvPropagateF32`, `FiniteMath::pvU`, `FiniteMath::pvF32U` | `rate` (decimal rate per period), `nper` (periods), `pmt` (currency), `fv` (currency), `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `pmt` | `FiniteMath::pmt`, `FiniteMath::pmtF32`, `FiniteMath::pmtPropagate`, `FiniteMath::pmtPropagateF32`, `FiniteMath::pmtU`, `FiniteMath::pmtF32U` | `rate` (decimal rate per period), `nper` (periods), `pv` (currency), `fv` (currency), `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `nper` | `FiniteMath::nper`, `FiniteMath::nperF32`, `FiniteMath::nperPropagate`, `FiniteMath::nperPropagateF32`, `FiniteMath::nperU`, `FiniteMath::nperF32U` | `rate` (decimal rate per period), `pmt` (currency), `pv` (currency), `fv` (currency), `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `rate` | `FiniteMath::rate`, `FiniteMath::rateF32`, `FiniteMath::ratePropagate`, `FiniteMath::ratePropagateF32`, `FiniteMath::rateU`, `FiniteMath::rateF32U` | `nper` (periods), `pmt` (currency), `pv` (currency), `fv` (currency), `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `ipmt` | `FiniteMath::ipmt`, `FiniteMath::ipmtF32`, `FiniteMath::ipmtPropagate`, `FiniteMath::ipmtPropagateF32`, `FiniteMath::ipmtU`, `FiniteMath::ipmtF32U` | `rate` (decimal rate per period), `per` (period number), `nper` (periods), `pv` (currency), `fv` (currency), `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `ppmt` | `FiniteMath::ppmt`, `FiniteMath::ppmtF32`, `FiniteMath::ppmtPropagate`, `FiniteMath::ppmtPropagateF32`, `FiniteMath::ppmtU`, `FiniteMath::ppmtF32U` | `rate` (decimal rate per period), `per` (period number), `nper` (periods), `pv` (currency), `fv` (currency), `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `simple_interest` | `FiniteMath::simpleInterest`, `FiniteMath::simpleInterestF32`, `FiniteMath::simpleInterestPropagate`, `FiniteMath::simpleInterestPropagateF32`, `FiniteMath::simpleInterestU`, `FiniteMath::simpleInterestF32U` | `principal` (currency), `rate` (decimal rate per period), `time` (years) | number (currency or the unit of the call) |
| `compound_amount` | `FiniteMath::compoundAmount`, `FiniteMath::compoundAmountF32`, `FiniteMath::compoundAmountPropagate`, `FiniteMath::compoundAmountPropagateF32`, `FiniteMath::compoundAmountU`, `FiniteMath::compoundAmountF32U` | `principal` (currency), `annualRate` (decimal rate per year), `periodsPerYear`, `years` (years) | number (currency or the unit of the call) |
| `continuous_amount` | `FiniteMath::continuousAmount`, `FiniteMath::continuousAmountF32`, `FiniteMath::continuousAmountPropagate`, `FiniteMath::continuousAmountPropagateF32`, `FiniteMath::continuousAmountU`, `FiniteMath::continuousAmountF32U` | `principal` (currency), `annualRate` (decimal rate per year), `years` (years) | number (currency or the unit of the call) |
| `effective_rate` | `FiniteMath::effectiveRate`, `FiniteMath::effectiveRateF32`, `FiniteMath::effectiveRatePropagate`, `FiniteMath::effectiveRatePropagateF32`, `FiniteMath::effectiveRateU`, `FiniteMath::effectiveRateF32U` | `nominalRate` (decimal rate per year), `periodsPerYear` | number (currency or the unit of the call) |
| `nominal_rate` | `FiniteMath::nominalRate`, `FiniteMath::nominalRateF32`, `FiniteMath::nominalRatePropagate`, `FiniteMath::nominalRatePropagateF32`, `FiniteMath::nominalRateU`, `FiniteMath::nominalRateF32U` | `effectiveRate` (decimal rate per year), `periodsPerYear` | number (currency or the unit of the call) |
| `time_to_multiple` | `FiniteMath::timeToMultiple`, `FiniteMath::timeToMultipleF32`, `FiniteMath::timeToMultiplePropagate`, `FiniteMath::timeToMultiplePropagateF32`, `FiniteMath::timeToMultipleU`, `FiniteMath::timeToMultipleF32U` | `rate` (decimal rate per period), `multiple` | number (currency or the unit of the call) |
| `annuity_pv` | `FiniteMath::annuityPv`, `FiniteMath::annuityPvF32`, `FiniteMath::annuityPvPropagate`, `FiniteMath::annuityPvPropagateF32`, `FiniteMath::annuityPvU`, `FiniteMath::annuityPvF32U` | `rate` (decimal rate per period), `nper` (periods), `payment` (currency), `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `annuity_fv` | `FiniteMath::annuityFv`, `FiniteMath::annuityFvF32`, `FiniteMath::annuityFvPropagate`, `FiniteMath::annuityFvPropagateF32`, `FiniteMath::annuityFvU`, `FiniteMath::annuityFvF32U` | `rate` (decimal rate per period), `nper` (periods), `payment` (currency), `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `growing_annuity_pv` | `FiniteMath::growingAnnuityPv`, `FiniteMath::growingAnnuityPvF32`, `FiniteMath::growingAnnuityPvPropagate`, `FiniteMath::growingAnnuityPvPropagateF32`, `FiniteMath::growingAnnuityPvU`, `FiniteMath::growingAnnuityPvF32U` | `rate` (decimal rate per period), `growth` (decimal rate per period), `nper` (periods), `payment` (currency) | number (currency or the unit of the call) |
| `perpetuity` | `FiniteMath::perpetuity`, `FiniteMath::perpetuityF32`, `FiniteMath::perpetuityPropagate`, `FiniteMath::perpetuityPropagateF32`, `FiniteMath::perpetuityU`, `FiniteMath::perpetuityF32U` | `rate` (decimal rate per period), `payment` (currency), `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `growing_perpetuity` | `FiniteMath::growingPerpetuity`, `FiniteMath::growingPerpetuityF32`, `FiniteMath::growingPerpetuityPropagate`, `FiniteMath::growingPerpetuityPropagateF32`, `FiniteMath::growingPerpetuityU`, `FiniteMath::growingPerpetuityF32U` | `rate` (decimal rate per period), `growth` (decimal rate per period), `payment` (currency) | number (currency or the unit of the call) |
| `sinking_fund_payment` | `FiniteMath::sinkingFundPayment`, `FiniteMath::sinkingFundPaymentF32`, `FiniteMath::sinkingFundPaymentPropagate`, `FiniteMath::sinkingFundPaymentPropagateF32`, `FiniteMath::sinkingFundPaymentU`, `FiniteMath::sinkingFundPaymentF32U` | `rate` (decimal rate per period), `nper` (periods), `futureValue`, `when` (When::End or When::Begin) | number (currency or the unit of the call) |
| `straight_line` | `FiniteMath::straightLine`, `FiniteMath::straightLineF32`, `FiniteMath::straightLinePropagate`, `FiniteMath::straightLinePropagateF32`, `FiniteMath::straightLineU`, `FiniteMath::straightLineF32U` | `cost` (currency), `salvage` (currency), `life` (periods) | number (currency or the unit of the call) |
| `declining_balance` | `FiniteMath::decliningBalance`, `FiniteMath::decliningBalanceF32`, `FiniteMath::decliningBalancePropagate`, `FiniteMath::decliningBalancePropagateF32`, `FiniteMath::decliningBalanceU`, `FiniteMath::decliningBalanceF32U` | `cost` (currency), `salvage` (currency), `life` (periods), `period` (period number) | number (currency or the unit of the call) |
| `double_declining_balance` | `FiniteMath::doubleDecliningBalance`, `FiniteMath::doubleDecliningBalanceF32`, `FiniteMath::doubleDecliningBalancePropagate`, `FiniteMath::doubleDecliningBalancePropagateF32`, `FiniteMath::doubleDecliningBalanceU`, `FiniteMath::doubleDecliningBalanceF32U` | `cost` (currency), `salvage` (currency), `life` (periods), `period` (period number) | number (currency or the unit of the call) |
| `sum_of_years_digits` | `FiniteMath::sumOfYearsDigits`, `FiniteMath::sumOfYearsDigitsF32`, `FiniteMath::sumOfYearsDigitsPropagate`, `FiniteMath::sumOfYearsDigitsPropagateF32`, `FiniteMath::sumOfYearsDigitsU`, `FiniteMath::sumOfYearsDigitsF32U` | `cost` (currency), `salvage` (currency), `life` (periods), `period` (period number) | number (currency or the unit of the call) |
| `balance_after` | `FiniteMath::balanceAfter`, `FiniteMath::balanceAfterF32`, `FiniteMath::balanceAfterPropagate`, `FiniteMath::balanceAfterPropagateF32`, `FiniteMath::balanceAfterU`, `FiniteMath::balanceAfterF32U` | `rate` (decimal rate per period), `nper` (periods), `principal` (currency), `k` | number (currency or the unit of the call) |
| `total_interest` | `FiniteMath::totalInterest`, `FiniteMath::totalInterestF32`, `FiniteMath::totalInterestPropagate`, `FiniteMath::totalInterestPropagateF32`, `FiniteMath::totalInterestU`, `FiniteMath::totalInterestF32U` | `rate` (decimal rate per period), `nper` (periods), `principal` (currency) | number (currency or the unit of the call) |
| `total_paid` | `FiniteMath::totalPaid`, `FiniteMath::totalPaidF32`, `FiniteMath::totalPaidPropagate`, `FiniteMath::totalPaidPropagateF32`, `FiniteMath::totalPaidU`, `FiniteMath::totalPaidF32U` | `rate` (decimal rate per period), `nper` (periods), `principal` (currency) | number (currency or the unit of the call) |
| `npv` | `FiniteMath::npv`, `FiniteMath::npvF32` | `rate` (decimal rate per period), `values` | number (currency or the unit of the call) |
| `irr` | `FiniteMath::irr`, `FiniteMath::irrF32` | `values` | number (currency or the unit of the call) |
| `mirr` | `FiniteMath::mirr`, `FiniteMath::mirrF32` | `values`, `financeRate` (decimal rate per period), `reinvestRate` (decimal rate per period) | number (currency or the unit of the call) |
| `bond_price` | `FiniteMath::bondPrice`, `FiniteMath::bondPriceF32` | `face` (currency), `couponRate` (decimal rate per period), `frequency`, `periods` (periods), `redemption`, `nextCouponFraction`, `yieldRate` (decimal rate per period) | a result object or a list (see the method) |
| `bond_yield` | `FiniteMath::bondYield`, `FiniteMath::bondYieldF32` | `dirtyPrice`, `face` (currency), `couponRate` (decimal rate per period), `frequency`, `periods` (periods), `redemption`, `nextCouponFraction` | number (currency or the unit of the call) |
| `bond_duration` | `FiniteMath::bondDuration`, `FiniteMath::bondDurationF32` | `face` (currency), `couponRate` (decimal rate per period), `frequency`, `periods` (periods), `redemption`, `nextCouponFraction`, `yieldRate` (decimal rate per period) | a result object or a list (see the method) |
| `zero_coupon_price` | `FiniteMath::zeroCouponPrice`, `FiniteMath::zeroCouponPriceF32` | `face` (currency), `yieldRate` (decimal rate per period), `frequency`, `years` (years) | number (currency or the unit of the call) |
| `zero_coupon_yield` | `FiniteMath::zeroCouponYield`, `FiniteMath::zeroCouponYieldF32` | `price` (currency), `face` (currency), `frequency`, `years` (years) | number (currency or the unit of the call) |
| `day_count_factor` | `FiniteMath::dayCountFactor`, `FiniteMath::dayCountFactorF32` | `startYear`, `startMonth`, `startDay`, `endYear`, `endMonth`, `endDay`, `convention`, `nextYear`, `nextMonth`, `nextDay`, `frequency` | a result object or a list (see the method) |
| `days_between` | `FiniteMath::daysBetween` | `startYear`, `startMonth`, `startDay`, `endYear`, `endMonth`, `endDay` | number (currency or the unit of the call) |
| `is_leap_year` | `FiniteMath::isLeapYear` | `year` | true or false |
| `error_kind` | `Library::kindOf` | `code` | a result object or a list (see the method) |
| `error_kind_name` | `Library::kindName` | `code` | a result object or a list (see the method) |
| `status_name` | `Library::statusName` | `status` | a result object or a list (see the method) |
| `version` | `Library::version` | none | a result object or a list (see the method) |
| `add` | `FiniteMath::add`, `FiniteMath::addF32` | `rows`, `cols`, `a`, `b` | a result object or a list (see the method) |
| `multiply` | `FiniteMath::multiply`, `FiniteMath::multiplyF32` | `m`, `k`, `p`, `a`, `b` | a result object or a list (see the method) |
| `power` | `FiniteMath::power`, `FiniteMath::powerF32` | `n`, `a`, `e` | a result object or a list (see the method) |
| `determinant` | `FiniteMath::determinant`, `FiniteMath::determinantF32` | `n`, `a` | number (currency or the unit of the call) |
| `solve` | `FiniteMath::solve`, `FiniteMath::solveF32` | `n`, `a`, `b` | a result object or a list (see the method) |
| `inverse` | `FiniteMath::inverse`, `FiniteMath::inverseF32` | `n`, `a` | a result object or a list (see the method) |
| `is_row_stochastic` | `FiniteMath::isRowStochastic`, `FiniteMath::isRowStochasticF32` | `n`, `p`, `tol` | true or false |
| `distribution_after` | `FiniteMath::distributionAfter`, `FiniteMath::distributionAfterF32` | `n`, `p`, `start`, `steps` | a result object or a list (see the method) |
| `stationary_distribution` | `FiniteMath::stationaryDistribution`, `FiniteMath::stationaryDistributionF32` | `n`, `p` | a result object or a list (see the method) |
| `fundamental_matrix` | `FiniteMath::fundamentalMatrix`, `FiniteMath::fundamentalMatrixF32` | `t`, `q` | a result object or a list (see the method) |
| `expected_steps` | `FiniteMath::expectedSteps`, `FiniteMath::expectedStepsF32` | `t`, `q` | a result object or a list (see the method) |
| `absorption_probabilities` | `FiniteMath::absorptionProbabilities`, `FiniteMath::absorptionProbabilitiesF32` | `t`, `a`, `q`, `r` | a result object or a list (see the method) |
| `npv_dated` | `FiniteMath::npvDated`, `FiniteMath::npvDatedF32` | `rate` (decimal rate per period), `amounts`, `times` | number (currency or the unit of the call) |
| `irr_dated` | `FiniteMath::irrDated`, `FiniteMath::irrDatedF32` | `amounts`, `times` | number (currency or the unit of the call) |
| `xnpv` | `FiniteMath::xnpv`, `FiniteMath::xnpvU`, `FiniteMath::xnpvF32` | `rate` (decimal rate per period), `amounts`, `dayNumbers` | number (currency or the unit of the call) |
| `xnpv_with` | `FiniteMath::xnpvWith`, `FiniteMath::xnpvWithF32` | `rate` (decimal rate per period), `amounts`, `dayNumbers`, `yearDays` | number (currency or the unit of the call) |
| `xirr` | `FiniteMath::xirr`, `FiniteMath::xirrU`, `FiniteMath::xirrF32` | `amounts`, `dayNumbers`, `guess` | number (currency or the unit of the call) |
| `xirr_all` | `FiniteMath::xirrAll`, `FiniteMath::xirrAllF32` | `amounts`, `dayNumbers`, `low`, `high`, `outLen` | a result object or a list (see the method) |
| `xnpv_u` | `FiniteMath::xnpvUF32` | `rate` (decimal rate per period), `rateStdDev`, `amounts`, `amountStdDevs`, `dayNumbers` | a result object or a list (see the method) |
| `xirr_u` | `FiniteMath::xirrUF32` | `amounts`, `amountStdDevs`, `dayNumbers`, `guess` | a result object or a list (see the method) |
| `schedule` | `FiniteMath::schedule`, `FiniteMath::scheduleF32` | `rate` (decimal rate per period), `nper` (periods), `principal` (currency) | a result object or a list (see the method) |
| `loan_summary` | `FiniteMath::loanSummary` | `principal` (currency), `ratePercentPerYear` (percent per year), `paymentsPerYear`, `payments`, `year`, `month`, `day` | a result object or a list (see the method) |
| `loan_compare` | `FiniteMath::loanCompare` | `a`, `b` | a result object or a list (see the method) |
| `extra_payment_effect` | `FiniteMath::extraPaymentEffect` | `principal` (currency), `ratePercentPerYear` (percent per year), `paymentsPerYear`, `payments`, `extraPayment` | a result object or a list (see the method) |
| `savings_goal` | `FiniteMath::savingsGoal` | `target`, `startBalance`, `ratePercentPerYear` (percent per year), `depositsPerYear`, `deposits`, `when` (When::End or When::Begin) | a result object or a list (see the method) |
| `lp_solve` | `FiniteMath::lpSolve` | `sense`, `n`, `m`, `c`, `a`, `relations`, `b` | a result object or a list (see the method) |
| `lp_solve_exact` | none | - | not in this package: the result is a struct of pointers that the caller owns; use lp_solve |
| `lp_solve_steps` | none | - | not in this package: it needs a C callback for each tableau; PHP has no stable way to give one |
| `balance_after_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `balance_after_i64` | none | - | not in this package: the forms of this language come with its own task |
| `total_interest_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `total_interest_i64` | none | - | not in this package: the forms of this language come with its own task |
| `total_paid_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `total_paid_i64` | none | - | not in this package: the forms of this language come with its own task |
| `annuity_pv_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `annuity_pv_i64` | none | - | not in this package: the forms of this language come with its own task |
| `annuity_fv_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `annuity_fv_i64` | none | - | not in this package: the forms of this language come with its own task |
| `growing_annuity_pv_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `growing_annuity_pv_i64` | none | - | not in this package: the forms of this language come with its own task |
| `perpetuity_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `perpetuity_i64` | none | - | not in this package: the forms of this language come with its own task |
| `growing_perpetuity_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `growing_perpetuity_i64` | none | - | not in this package: the forms of this language come with its own task |
| `sinking_fund_payment_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `sinking_fund_payment_i64` | none | - | not in this package: the forms of this language come with its own task |
| `zero_coupon_price_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `zero_coupon_price_i64` | none | - | not in this package: the forms of this language come with its own task |
| `zero_coupon_yield_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `zero_coupon_yield_i64` | none | - | not in this package: the forms of this language come with its own task |
| `straight_line_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `straight_line_i64` | none | - | not in this package: the forms of this language come with its own task |
| `declining_balance_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `declining_balance_i64` | none | - | not in this package: the forms of this language come with its own task |
| `double_declining_balance_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `double_declining_balance_i64` | none | - | not in this package: the forms of this language come with its own task |
| `sum_of_years_digits_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `sum_of_years_digits_i64` | none | - | not in this package: the forms of this language come with its own task |
| `simple_interest_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `simple_interest_i64` | none | - | not in this package: the forms of this language come with its own task |
| `compound_amount_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `compound_amount_i64` | none | - | not in this package: the forms of this language come with its own task |
| `continuous_amount_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `continuous_amount_i64` | none | - | not in this package: the forms of this language come with its own task |
| `effective_rate_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `effective_rate_i64` | none | - | not in this package: the forms of this language come with its own task |
| `nominal_rate_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `nominal_rate_i64` | none | - | not in this package: the forms of this language come with its own task |
| `time_to_multiple_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `time_to_multiple_i64` | none | - | not in this package: the forms of this language come with its own task |
| `ipmt_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `ipmt_i64` | none | - | not in this package: the forms of this language come with its own task |
| `ppmt_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `ppmt_i64` | none | - | not in this package: the forms of this language come with its own task |
| `nper_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `nper_i64` | none | - | not in this package: the forms of this language come with its own task |
| `rate_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `rate_i64` | none | - | not in this package: the forms of this language come with its own task |
| `fv_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `fv_i64` | none | - | not in this package: the forms of this language come with its own task |
| `pv_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `pv_i64` | none | - | not in this package: the forms of this language come with its own task |
| `pmt_ratio` | none | - | not in this package: the forms of this language come with its own task |
| `pmt_i64` | none | - | not in this package: the forms of this language come with its own task |
| `note_text` | `Note::text` | `note` | a result object or a list (see the method) |

### fv

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

### pv

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

### pmt

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

### nper

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

### rate

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

### ipmt

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

### ppmt

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

### simple_interest

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

### compound_amount

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

### continuous_amount

**In plain words:** Tells you how much money you have when interest is added at every moment.

### effective_rate

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

### nominal_rate

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

### time_to_multiple

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

### annuity_pv

**In plain words:** Tells you what a series of equal payments is worth today.

### annuity_fv

**In plain words:** Tells you how much a series of equal payments grows to by the end.

### growing_annuity_pv

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

### perpetuity

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

### growing_perpetuity

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

### sinking_fund_payment

**In plain words:** Tells you how much to save in each period to reach a target amount.

### straight_line

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

### declining_balance

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

### double_declining_balance

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

### sum_of_years_digits

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

### balance_after

**In plain words:** Tells you how much you still owe on a loan after some payments.

### total_interest

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

### total_paid

**In plain words:** Tells you the total of all payments of a loan.

### npv

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

### irr

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

### mirr

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

### add

**In plain words:** Adds two tables of numbers, cell by cell.

### multiply

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

### power

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

### determinant

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

### solve

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

### inverse

**In plain words:** Finds the table that undoes another table.

### is_row_stochastic

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

### distribution_after

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

### stationary_distribution

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

### fundamental_matrix

**In plain words:** Tells you how often the chain visits each transient state before it stops.

### expected_steps

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

### absorption_probabilities

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

### schedule

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

<!-- generated: functions end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
