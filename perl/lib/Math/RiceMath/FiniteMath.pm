package Math::RiceMath::FiniteMath;

use strict;
use warnings;

our $VERSION = 'v0.1.1';

use Math::RiceMath::FiniteMath::Error        ();
use Math::RiceMath::FiniteMath::Input        ();
use Math::RiceMath::FiniteMath::Amortization ();
use Math::RiceMath::FiniteMath::Annuity      ();
use Math::RiceMath::FiniteMath::CashFlows    ();
use Math::RiceMath::FiniteMath::Depreciation ();
use Math::RiceMath::FiniteMath::Interest     ();
use Math::RiceMath::FiniteMath::Linsys       ();

use Math::RiceMath::FiniteMath::Matrix       ();
use Math::RiceMath::FiniteMath::Markov       ();
use Math::RiceMath::FiniteMath::Absorbing    ();
use Math::RiceMath::FiniteMath::Tvm          ();
use Math::RiceMath::FiniteMath::PeriodsRate  ();
use Math::RiceMath::FiniteMath::PaymentParts ();

use Exporter 'import';
our @EXPORT_OK = qw(
    check_finite check_rate check_non_negative check_positive check_count
    check_dim check_len check_values value is_finite
);

{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- re-export
    for my $name (@EXPORT_OK) {
        *{$name} = \&{"Math::RiceMath::FiniteMath::Input::$name"};
    }
}

Math::RiceMath::FiniteMath::Amortization->import(
    @Math::RiceMath::FiniteMath::Amortization::EXPORT_OK);
push @EXPORT_OK, @Math::RiceMath::FiniteMath::Amortization::EXPORT_OK;
Math::RiceMath::FiniteMath::Annuity->import(@Math::RiceMath::FiniteMath::Annuity::EXPORT_OK);
push @EXPORT_OK, @Math::RiceMath::FiniteMath::Annuity::EXPORT_OK;
Math::RiceMath::FiniteMath::CashFlows->import(@Math::RiceMath::FiniteMath::CashFlows::EXPORT_OK);
push @EXPORT_OK, @Math::RiceMath::FiniteMath::CashFlows::EXPORT_OK;
for my $module (
    qw(Depreciation Interest Linsys Matrix Markov Absorbing
    Tvm PeriodsRate PaymentParts)
    )
{
    my $pkg = "Math::RiceMath::FiniteMath::$module";
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- re-export
    for my $name ( @{"${pkg}::EXPORT_OK"} ) {
        *{$name} = \&{"${pkg}::$name"};
        push @EXPORT_OK, $name;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::FiniteMath - calculations for loans, savings, matrices and Markov chains

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::FiniteMath qw(pmt effective_rate straight_line);
    my $end = Math::RiceMath::FiniteMath::When->end;
    printf "payment: %.2f\n", pmt( 0.05 / 12, 360, 200_000, 0, $end );
    printf "effective_rate: %.6f\n", effective_rate( 0.12, 12 );
    printf "straight_line: %.2f\n", straight_line( 10_000, 1_000, 9 );

This prints a payment of -1073.64, an effective rate of 0.126825,
and depreciation of 1000.00.

=head1 DESCRIPTION

This library calculates loan payments, savings, interest, annuities,
cash flows and depreciation. It also calculates matrix results and
probabilities for finite Markov chains. It is pure Perl.
It has no runtime dependency outside the Perl core.

=head1 INSTALLATION

Use Perl 5.20 or later. Install from CPAN:

    cpanm Math::RiceMath::FiniteMath

=head1 EXPORTS

Nothing is exported by default. Name the functions that you need:

    use Math::RiceMath::FiniteMath qw(pmt npv);

C<@Math::RiceMath::FiniteMath::EXPORT_OK> lists all available exports.
Each export has a section below. The input checks are also available.

=head1 FUNCTIONS

All numeric inputs must be finite unless a helper says otherwise.
Rates are decimal fractions per period: 0.05 means 5 percent.
Cash received is positive. Cash paid is negative in the time value and
cash-flow functions. Annuity, interest and amortization functions use
the textbook sign convention: positive amounts give positive amounts.
Use consistent currency and time units.

C<$when> is a C<Math::RiceMath::FiniteMath::When> object.
Set C<my $end = Math::RiceMath::FiniteMath::When-E<gt>end> for end payments.
Use C<Math::RiceMath::FiniteMath::When-E<gt>begin> for beginning payments.
The examples use C<$end> where timing is required.

Matrices are flat array references in row order. Allocate output and work
arrays to the exact lengths stated below. Their initial entries are ignored.
Functions that write an output array return no value.
Error names below are under C<Math::RiceMath::FiniteMath::Error::>.
C<InvalidInput> reports inputs outside the stated limits.
C<LengthMismatch> reports an incorrect array length.
C<NoValue> reports a non-finite calculation result or a stated undefined value.
See L</ERRORS> for fields and how to catch these objects.

