package Math::RiceMath::FiniteMath;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Math::RiceMath::FiniteMath::Error        ();
use Math::RiceMath::FiniteMath::Input        ();
use Math::RiceMath::FiniteMath::Amortization ();
use Math::RiceMath::FiniteMath::Annuity      ();
use Math::RiceMath::FiniteMath::CashFlows    ();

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
C<npv>, C<irr> and C<mirr> use cash-flow signs and time-zero first entries.
See L<Math::RiceMath::FiniteMath::CashFlows> for signatures and input rules.

=head1 LICENSE

MIT OR Apache-2.0

=cut
