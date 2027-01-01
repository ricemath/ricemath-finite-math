# Math::RiceMath::FiniteMath

This module calculates finite mathematics: annuities, loan payments,
amortization schedules, depreciation, interest rates and absorbing Markov chains.
It is pure Perl and has no runtime dependency outside the Perl core.

## Install

    cpanm Math::RiceMath::FiniteMath

## Example

    use Math::RiceMath::FiniteMath qw(pmt);
    my $end     = Math::RiceMath::FiniteMath::When->end;
    my $payment = pmt( 0.05 / 12, 360, 200_000, 0, $end );
    printf "payment: %.2f\n", $payment;

## C API coverage

Errors are typed exception objects. Call `$error->kind` for the variant name;
the package does not use the packed error codes or numeric statuses of the C ABI.
Thus `finite_error_kind`, `finite_error_kind_name` and `finite_status_name` have
no numeric-code counterpart here.

`loan_summary`, `loan_compare`, `extra_payment_effect` and `savings_goal` combine
several results in a record. This package exposes the individual calculations
instead, as documented on the Perl page. For linear programming, use
`lp_solve_exact` with decimal text and exact `Math::BigRat` fractions; the float
wrapper `lp_solve` is not offered.

The reasons for all eight differences are registered in
[the language coverage table](../docs/language-coverage.md) and checked by
`t/26-coverage.t`. The exact LP solver replays `tests/data/simplex_cases.tsv`
in `t/29-simplex.t` when run in a repository checkout.

## Documents

See <https://github.com/ricemath/ricemath-finite-math/blob/HEAD/docs/perl.md>.

## Licence

MIT or Apache-2.0, at your choice.
