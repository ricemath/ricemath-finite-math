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

Math::RiceMath::FiniteMath - pure-Perl port of the finite-math library

=head1 SYNOPSIS

    use Math::RiceMath::FiniteMath ();
    print $Math::RiceMath::FiniteMath::VERSION, "\n";

=head1 DESCRIPTION

This distribution is a pure-Perl port of the public functions of the
finite-math crate. It needs no compiler and no module outside the Perl core.
Functions are added in later releases and are exported on request.

=head1 AMORTIZATION

C<schedule(rate, nper, principal)> returns an iterator of payment periods.
C<balance_after(rate, nper, principal, k)> returns the balance after C<k> payments.
C<total_interest(rate, nper, principal)> returns the lifetime interest.
C<total_paid(rate, nper, principal)> returns the lifetime payment sum.
See L<Math::RiceMath::FiniteMath::Amortization> for fields and errors.

=head1 ANNUITIES AND CASH FLOWS

C<annuity_pv>, C<annuity_fv>, C<growing_annuity_pv>, C<perpetuity>,
C<growing_perpetuity> and C<sinking_fund_payment> use positive-payment signs.
See L<Math::RiceMath::FiniteMath::Annuity> for signatures and input rules.
C<npv>, C<irr>, C<mirr>: see L<Math::RiceMath::FiniteMath::CashFlows> for timing and signs.

=head1 DEPRECIATION, INTEREST AND LINEAR SYSTEMS

See L<Math::RiceMath::FiniteMath::Depreciation>, L<Math::RiceMath::FiniteMath::Interest>
and L<Math::RiceMath::FiniteMath::Linsys>.

=head1 MATRICES AND MARKOV CHAINS

C<add>, C<multiply>, C<power>: L<Math::RiceMath::FiniteMath::Matrix>.
C<is_row_stochastic>, C<distribution_after>, C<stationary_distribution>:
L<Math::RiceMath::FiniteMath::Markov>. C<fundamental_matrix>, C<expected_steps>,
C<absorption_probabilities>: L<Math::RiceMath::FiniteMath::Absorbing>.

C<fv>, C<pv>, C<pmt>: L<Math::RiceMath::FiniteMath::Tvm>.
C<nper>, C<rate>: L<Math::RiceMath::FiniteMath::PeriodsRate>.
C<ipmt>, C<ppmt>: L<Math::RiceMath::FiniteMath::PaymentParts>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
