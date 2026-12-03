package Math::RiceMath::FiniteMath::Interest;
use strict;
use warnings;
use POSIX qw(log1p expm1);
use Math::RiceMath::FiniteMath::Error ();
use Math::RiceMath::FiniteMath::Input
    qw(check_count check_finite check_non_negative check_positive check_rate value);
use Exporter "import";
our $VERSION   = "0.1.0";
our @EXPORT_OK = qw(simple_interest compound_amount continuous_amount
    effective_rate nominal_rate time_to_multiple);

my $MAX_M = 4_294_967_295;

sub simple_interest {
    my ( $principal, $rate, $time ) = @_;
    check_finite( "principal", $principal );
    check_finite( "rate",      $rate );
    check_non_negative( "time", $time );
    return value( $principal * $rate * $time );
}

sub compound_amount {
    my ( $principal, $annual_rate, $m, $years ) = @_;
    check_finite( "principal",   $principal );
    check_finite( "annual_rate", $annual_rate );
    check_count( "periods_per_year", $m, 1, $MAX_M );
    check_non_negative( "years", $years );
    check_rate( "annual_rate", $annual_rate / $m );
    return value( $principal * exp( $m * $years * log1p( $annual_rate / $m ) ) );
}

sub continuous_amount {
    my ( $principal, $annual_rate, $years ) = @_;
    check_finite( "principal",   $principal );
    check_finite( "annual_rate", $annual_rate );
    check_non_negative( "years", $years );
    return value( $principal * exp( $annual_rate * $years ) );
}

sub effective_rate {
    my ( $nominal, $m ) = @_;
    check_finite( "nominal_rate", $nominal );
    check_count( "periods_per_year", $m, 1, $MAX_M );
    check_rate( "nominal_rate", $nominal / $m );
    return value( expm1( $m * log1p( $nominal / $m ) ) );
}

sub nominal_rate {
    my ( $effective, $m ) = @_;
    check_rate( "effective_rate", $effective );
    check_count( "periods_per_year", $m, 1, $MAX_M );
    return value( $m * expm1( log1p($effective) / $m ) );
}

sub time_to_multiple {
    my ( $rate, $multiple ) = @_;
    check_rate( "rate", $rate );
    check_positive( "multiple", $multiple );
    my $divisor = log1p($rate);
    Math::RiceMath::FiniteMath::Error::NoValue->throw(
        reason => "the formula gives no finite value for these inputs" )
        if $divisor == 0;
    return value( log($multiple) / $divisor );
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteMath::Interest - simple, compound and continuous interest

=head1 FUNCTIONS

Float inputs are finite. C<periods_per_year> is an integer C<E<gt>= 1>.
Throws C<InvalidInput> or C<NoValue>.

=head2 simple_interest(principal, rate, time)

Interest alone: C<principal * rate * time>, with C<time E<gt>= 0>.

=head2 compound_amount(principal, annual_rate, periods_per_year, years)

Balance after periodic compounding; C<annual_rate / periods_per_year E<gt> -1>.

=head2 continuous_amount(principal, annual_rate, years)

Balance after continuous compounding.

=head2 effective_rate(nominal_rate, periods_per_year)

Effective annual rate of a nominal annual rate.

=head2 nominal_rate(effective_rate, periods_per_year)

Nominal annual rate of an effective annual rate.

=head2 time_to_multiple(rate, multiple)

Periods to reach a multiple. A zero rate throws C<NoValue>.

=cut
