package Math::RiceMath::FiniteMath::Bonds;
use strict;
use warnings;
use POSIX                             qw(log1p expm1);
use Math::RiceMath::FiniteMath::Error ();
use Math::RiceMath::FiniteMath::Input qw(check_positive check_non_negative is_finite value);
use Exporter 'import';
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(bond_price bond_yield bond_duration);

my $E       = 'Math::RiceMath::FiniteMath::Error';
my $EPSILON = 2.220446049250313e-16;
my @K       = (
    0.083_333_333_333_333_33,    -0.001_388_888_888_888_889,
    3.306_878_306_878_307e-5,    -8.267_195_767_195_768e-7,
    2.087_675_698_786_81e-8,     -5.284_190_138_687_493e-10,
    1.338_253_653_068_467_9e-11, -3.389_680_296_322_582_7e-13,
    8.586_062_056_277_845e-15,   -2.174_868_698_558_062e-16,
);

sub _invalid {
    my ( $name, $reason ) = @_;
    return "${E}::InvalidInput"->throw( name => $name, reason => $reason );
}

# The bond is a list: face, coupon_rate, frequency, periods, redemption, next_coupon_fraction.
sub _check_bond {    ## no critic (Subroutines::ProhibitManyArgs) -- the bond is six values, as in the C signature
    my ( $face, $coupon, $freq, $periods, $redemption, $w ) = @_;
    check_positive( 'face', $face );
    check_non_negative( 'coupon_rate', $coupon );
    check_non_negative( 'redemption',  $redemption );
    _invalid( 'frequency', 'must be at least 1' )
        if !is_finite($freq) || $freq < 1 || $freq != int $freq;
    _invalid( 'periods', 'must be at least 1' )
        if !is_finite($periods) || $periods < 1 || $periods != int $periods;
    _invalid( 'next_coupon_fraction', 'must be in (0, 1]' )
        if !( is_finite($w) && $w > 0 && $w <= 1 );
    return 1;
}

sub _check_yield {
    my ( $freq, $y ) = @_;
    _invalid( 'yield', 'must be finite' ) if !is_finite($y);
    my $i = $y / $freq;
    _invalid( 'yield', 'must be greater than -frequency' ) if $i <= -1;
    return $i;
}

sub _g {
    my ($z) = @_;
    return $z == 0 ? 1 : expm1($z) / $z;
}

sub _hk {
    my ($z) = @_;
    if ( abs($z) < 1 ) {
        my $z2 = $z * $z;
        my $k  = 0;
        $k = $k * $z2 + $_ for reverse @K;
        return ( -0.5 + $z * $k, $k );
    }
    my $h = 1 / expm1($z) - 1 / $z;
    return ( $h, ( $h + 0.5 ) / $z );
}

sub _hp {
    my ($z) = @_;
    my ( $h, $k ) = _hk($z);
    return 0.5 - ( $z + 2 ) * $k - $h * $h;
}

sub _moments {
    my ( $bond, $x ) = @_;
    my ( $face, $c, $f, $n, $red, $w ) = @{$bond};
    my $coupon = $face * $c / $f;
    my $nx     = $n * $x;
    my $s      = exp( -$w * $x ) * $n * _g( -$nx ) / _g( -$x );
    my ($hn)   = _hk($nx);
    my ($h1)   = _hk($x);
    my $m      = $n * $hn - $h1;
    my $mp     = $n * $n * _hp($nx) - _hp($x);
    my $s1     = $s * ( $w - $m );
    my $s2     = $s * ( ( $w - $m ) * ( $w - $m ) + $mp );
    my $tau    = $w + $n - 1;
    my $e      = exp( -$tau * $x );
    return (
        $coupon * $s + $red * $e,
        $coupon * $s1 + $red * $tau * $e,
        $coupon * $s2 + $red * $tau * $tau * $e,
    );
}

sub bond_price {    ## no critic (Subroutines::ProhibitManyArgs) -- matches the C signature
    my ( $face, $coupon, $freq, $periods, $red, $w, $yield ) = @_;
    my @bond = ( $face, $coupon, $freq, $periods, $red, $w );
    _check_bond(@bond);
    my $i       = _check_yield( $freq, $yield );
    my ($p)     = _moments( \@bond, log1p($i) );
    my $dirty   = value($p);
    my $accrued = $face * $coupon / $freq * ( 1 - $w );
    return { dirty => $dirty, accrued => $accrued, clean => $dirty - $accrued };
}

sub bond_yield {    ## no critic (Subroutines::ProhibitManyArgs) -- matches the C signature
    my ( $dirty, $face, $coupon, $freq, $periods, $red, $w ) = @_;
    my @bond = ( $face, $coupon, $freq, $periods, $red, $w );
    _check_bond(@bond);
    check_positive( 'dirty_price', $dirty );
    _invalid( 'redemption', 'a bond with no cash flow has no yield' ) if $coupon == 0 && $red == 0;
    my $price = sub {
        my ($p) = _moments( \@bond, $_[0] );
        "${E}::NoValue"->throw( reason => 'price is not a number' ) if $p != $p;
        return $p;
    };
    my $no_root = sub { return "${E}::NoSolution"->throw( reason => 'no yield gives this price' ) };
    my $lo      = -0.5;
    while ( $price->($lo) <= $dirty ) {
        $lo += $lo;
        $no_root->() if $lo < -80;
    }
    my $hi = 0.5;
    while ( $price->($hi) >= $dirty ) {
        $hi += $hi;
        $no_root->() if $hi > 700;
    }
    my $x = 0.5 * ( $lo + $hi );
    for ( 1 .. 200 ) {
        my ( $p, $q1 ) = _moments( \@bond, $x );
        if    ( $p > $dirty ) { $lo = $x }
        elsif ( $p < $dirty ) { $hi = $x }
        else                  {last}
        my $next = $x + ( $p - $dirty ) / $q1;
        $next = 0.5 * ( $lo + $hi ) if !( $next > $lo && $next < $hi );
        my $step = abs( $next - $x );
        $x = $next;
        last if $step <= 2 * $EPSILON * abs($x) + $EPSILON * $EPSILON;
    }
    return value( $freq * expm1($x) );
}

sub bond_duration {    ## no critic (Subroutines::ProhibitManyArgs) -- matches the C signature
    my ( $face, $coupon, $freq, $periods, $red, $w, $yield ) = @_;
    my @bond = ( $face, $coupon, $freq, $periods, $red, $w );
    _check_bond(@bond);
    my $i = _check_yield( $freq, $yield );
    my ( $p, $q1, $p2 ) = _moments( \@bond, log1p($i) );
    value($p);
    "${E}::NoValue"->throw( reason => 'price is 0' ) if $p == 0;
    my $macaulay = $q1 / ( $freq * $p );
    my $q        = 1 / ( 1 + $i );
    my $modified = $macaulay * $q;
    my $convex   = $q * $q * ( $p2 + $q1 ) / ( $freq * $freq * $p );
    return {
        macaulay         => value($macaulay),
        modified         => value($modified),
        convexity        => value($convex),
        price_change_1bp => value( -$modified * $p * 1e-4 ),
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::FiniteMath::Bonds - price, yield and duration of a bond with coupons

=head1 SYNOPSIS

    use Math::RiceMath::FiniteMath::Bonds qw(bond_price bond_yield bond_duration);
    my $p = bond_price( 100, 0.05, 2, 20, 100, 1, 0.06 );    # { dirty, accrued, clean }
    my $y = bond_yield( $p->{dirty}, 100, 0.05, 2, 20, 100, 1 );
    my $d = bond_duration( 100, 0.05, 2, 20, 100, 1, 0.06 );

=head1 DESCRIPTION

The bond is given as C<face, coupon_rate, frequency, periods, redemption, next_coupon_fraction>.
C<bond_price(..., $yield_rate)> returns a hash reference with C<dirty>, C<accrued> and C<clean>.
C<bond_yield($dirty_price, ...)> returns the yearly yield. C<bond_duration(..., $yield_rate)> returns a
hash reference with C<macaulay>, C<modified>, C<convexity> and C<price_change_1bp>.
A bad input throws C<Math::RiceMath::FiniteMath::Error::InvalidInput>. A price that no yield gives
throws C<NoSolution>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

=cut
