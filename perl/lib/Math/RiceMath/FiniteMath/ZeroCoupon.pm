package Math::RiceMath::FiniteMath::ZeroCoupon;
use strict;
use warnings;
use POSIX                             qw(log1p expm1);
use Math::RiceMath::FiniteMath::Input qw(check_positive check_non_negative is_finite value);
use Exporter 'import';
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(zero_coupon_price zero_coupon_yield);

my $E = 'Math::RiceMath::FiniteMath::Error';

sub _frequency {
    my ($f) = @_;
    return "${E}::InvalidInput"->throw( name => 'frequency', reason => 'must be at least 1' )
        if !defined $f || $f < 1 || $f != int $f;
    return $f;
}

sub zero_coupon_price {
    my ( $face, $yield_rate, $frequency, $years ) = @_;
    check_positive( 'face', $face );
    check_non_negative( 'years', $years );
    my $f = _frequency($frequency);
    return "${E}::InvalidInput"->throw(
        name   => 'yield_rate',
        reason => 'must be finite and greater than -frequency'
    ) if !is_finite($yield_rate) || $yield_rate / $f <= -1;
    return value( $face * exp( -$f * $years * log1p( $yield_rate / $f ) ) );
}

sub zero_coupon_yield {
    my ( $price, $face, $frequency, $years ) = @_;
    check_positive( 'price', $price );
    check_positive( 'face',  $face );
    check_positive( 'years', $years );
    my $f = _frequency($frequency);
    return value( $f * expm1( log( $face / $price ) / ( $f * $years ) ) );
}

1;

__END__

=head1 NAME

Math::RiceMath::FiniteMath::ZeroCoupon - price and yield of a zero-coupon bond

=head1 SYNOPSIS

    use Math::RiceMath::FiniteMath::ZeroCoupon qw(zero_coupon_price zero_coupon_yield);
    my $p = zero_coupon_price( 1000, 0.05, 2, 10 );
    my $y = zero_coupon_yield( $p, 1000, 2, 10 );

=head1 DESCRIPTION

C<zero_coupon_price($face, $yield_rate, $frequency, $years)> gives the price. C<zero_coupon_yield($price,
$face, $frequency, $years)> gives the yield. The frequency is a whole number of at least 1.
A bad input throws C<Math::RiceMath::FiniteMath::Error::InvalidInput>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

=cut
