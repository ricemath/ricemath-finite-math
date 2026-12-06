# Perl binding: Math::RiceMath::FiniteMath

## Status

The dist in `perl/` is in this repository. It is not on CPAN and is not published. The version is the version of `Cargo.toml`.

## Why this route

The dist is a pure-Perl port of the public functions of the crate. It needs no compiler, no C library and no module outside the Perl core. Tests use `Test2::V0`. The ports replay the fixture rows of the crate.

## Setup

Use the dist from the tree:

```text
perl -Iperl/lib your_script.pl
```

Or build it in a copy of `perl/`:

```text
perl Makefile.PL
make
make test
```

Then load the module and import the names you need:

```text
use Math::RiceMath::FiniteMath qw(pmt npv);
```

The `When` class (`Math::RiceMath::FiniteMath::When`) gives the timing argument: `When->end` or `When->begin`.

## API

Arguments are plain numbers. Matrices are flat array references in row-major order. A result is a number, or a list or an object as the table says. A function that fills an output array reference returns nothing.

| Function | Arguments | Result |
| --- | --- | --- |
| `schedule` | rate, nper, principal | iterator with `next` and `size_hint` |
| `balance_after` | rate, nper, principal, k | number |
| `total_interest` | rate, nper, principal | number |
| `total_paid` | rate, nper, principal | number |
| `annuity_pv` | rate, nper, payment, when | number |
| `annuity_fv` | rate, nper, payment, when | number |
| `growing_annuity_pv` | rate, growth, nper, payment | number |
| `perpetuity` | rate, payment, when | number |
| `growing_perpetuity` | rate, growth, payment | number |
| `sinking_fund_payment` | rate, nper, future_value, when | number |
| `npv` | rate, values (array ref) | number |
| `irr` | values (array ref) | number |
| `mirr` | values (array ref), finance_rate, reinvest_rate | number |
| `straight_line` | cost, salvage, life | number |
| `declining_balance` | cost, salvage, life, period | number |
| `double_declining_balance` | cost, salvage, life, period | number |
| `sum_of_years_digits` | cost, salvage, life, period | number |
| `simple_interest` | principal, rate, time | number |
| `compound_amount` | principal, annual_rate, m, years | number |
| `continuous_amount` | principal, annual_rate, years | number |
| `effective_rate` | nominal, m | number |
| `nominal_rate` | effective, m | number |
| `time_to_multiple` | rate, multiple | number |
| `determinant` | n, a, work | number |
| `solve` | n, a, b, x, work | nothing; fills `x` |
| `inverse` | n, a, out, work | nothing; fills `out` |
| `add` | rows, cols, a, b, out | nothing; fills `out` |
| `multiply` | m, k, p, a, b, out | nothing; fills `out` |
| `power` | n, a, e, out, work | nothing; fills `out` |
| `is_row_stochastic` | n, p, tol | 1 or 0 |
| `distribution_after` | n, p, start, steps, out, work | nothing; fills `out` |
| `stationary_distribution` | n, p, out, work | nothing; fills `out` |
| `fundamental_matrix` | t, q, out, work | nothing; fills `out` |
| `expected_steps` | t, q, out, work | nothing; fills `out` |
| `absorption_probabilities` | t, a, q, r, out, work | nothing; fills `out` |
| `fv` | rate, nper, pmt, pv, when | number |
| `pv` | rate, nper, pmt, fv, when | number |
| `pmt` | rate, nper, pv, fv, when | number |
| `nper` | rate, pmt, pv, fv, when | number |
| `rate` | nper, pmt, pv, fv, when | number |
| `ipmt` | rate, per, nper, pv, fv, when | number |
| `ppmt` | rate, per, nper, pv, fv, when | number |
| `check_finite` | name, v | 1 |
| `check_rate` | name, v | 1 |
| `check_non_negative` | name, v | 1 |
| `check_positive` | name, v | 1 |
| `check_count` | name, v, min, max | 1 |
| `check_dim` | name, v | 1 |
| `check_len` | name, slice, expected | 1 |
| `check_values` | name, values | 1 |
| `value` | v | v, or a `NoValue` error when v is not finite |
| `is_finite` | v | true or false |

## Errors

A failed call dies with an object of `Math::RiceMath::FiniteMath::Error`. The subclasses are `InvalidInput` (`name`, `reason`), `LengthMismatch` (`name`, `expected`, `found`), `Singular`, `NoValue` (`reason`) and `NoSolution` (`reason`). Test the class with `->isa`. `kind` gives the variant name and `message` gives the text; the object gives the same text as a string.

## Lint and tests

`tools/gate.sh` runs these Perl steps:

- `perl -c` on every Perl file and `podchecker` on every module;
- `perlcritic` at severity 3 with `perl/.perlcriticrc`;
- `perltidy` with `perl/.perltidyrc`, which must show no change;
- `prove -I perl/lib -r perl/t`.

Write a lint exception only in this form:

```text
## no critic (Policy::Name) -- reason
```

`perl/t/20-docs.t` runs the example and compares its output with this document. `perl/t/21-dist.t` builds the dist in a temporary copy.

## Example

The script `perl/examples/example.pl`:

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
