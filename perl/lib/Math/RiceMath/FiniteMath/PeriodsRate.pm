package Math::RiceMath::FiniteMath::PeriodsRate;
use strict;
use warnings;
use POSIX                             qw(log1p expm1);
use Math::RiceMath::FiniteMath::Input qw(check_rate check_positive check_finite value);
use Math::RiceMath::FiniteMath::Tvm   ();
use Exporter "import";
our $VERSION   = "0.1.0";
our @EXPORT_OK = qw(nper rate);

my $E = "Math::RiceMath::FiniteMath::Error";

sub nper {
    my ( $rate, $pmt, $pv, $fv, $when ) = @_;
    check_rate( "rate", $rate );
    check_finite( "pmt", $pmt );
    check_finite( "pv",  $pv );
    check_finite( "fv",  $fv );
    return value( Math::RiceMath::FiniteMath::Tvm::div_ieee( -( $fv + $pv ), $pmt ) ) if $rate == 0;
    my $den = $pmt * ( 1 + $rate * $when->factor ) + $pv * $rate;
    "${E}::NoValue"->throw( reason => "the period formula has a zero denominator" )
        if $den == 0;
    my $arg = -$rate * ( $fv + $pv ) / $den;
    "${E}::NoValue"->throw( reason => "the period formula has no real logarithm" )
        if $arg <= -1;
    return value( log1p($arg) / log1p($rate) );
}

sub _same_sign {
    my ( $p, $q ) = @_;
    return ( $p < 0 ) == ( $q < 0 );
}

sub _refine {    ## no critic (Subroutines::ProhibitManyArgs) -- same arguments as the Rust solver
    my ( $f, $lo, $hi, $f_lo, $f_hi ) = @_;
    my ( $p, $q, $fa, $fb )           = ( $lo, $hi, $f_lo, $f_hi );
    my ( $side, $prev_gap )           = ( 0, $q - $p );
    for my $step ( 1 .. 4000 ) {
        my $big = abs($p) > abs($q) ? abs($p) : abs($q);
        last if ( $q - $p ) <= 4 * 2**-52 * $big;
        my $mid = $p + ( $q - $p ) * 0.5;
        last if $mid <= $p || $mid >= $q;
        my $secant = ( $p * $fb - $q * $fa ) / ( $fb - $fa );
        my $x      = $secant > $p && $secant < $q ? $secant : $mid;
        if ( $step % 3 == 0 ) {
            $x        = $mid if ( $q - $p ) > $prev_gap * 0.5;
            $prev_gap = $q - $p;
        }
        my $fx = $f->($x);
        return $x if $fx == 0 || $fx != $fx;
        if ( _same_sign( $fx, $fa ) ) {
            ( $p, $fa ) = ( $x, $fx );
            $fb *= 0.5 if $side == -1;
            $side = -1;
        }
        else {
            ( $q, $fb ) = ( $x, $fx );
            $fa *= 0.5 if $side == 1;
            $side = 1;
        }
    }
    return abs($fa) <= abs($fb) ? $p : $q;
}

sub _fin {
    my ($v) = @_;
    return Math::RiceMath::FiniteMath::Input::is_finite($v);
}

sub _scan {
    my ( $f, $f0, $sign ) = @_;
    my $limit = $sign > 0 ? 14.0 : 40.0;
    my ( $r_prev, $f_prev, $u ) = ( 0, $f0, 1e-3 );
    while ( $u <= $limit * 1.25 ) {
        my $r = expm1( $sign * ( $u < $limit ? $u : $limit ) );
        last if $r <= -1;
        my $fr = $f->($r);
        return $r if $fr == 0;
        if ( _fin($fr) && _fin($f_prev) && !_same_sign( $fr, $f_prev ) ) {
            return $r_prev < $r
                ? _refine( $f, $r_prev, $r,      $f_prev, $fr )
                : _refine( $f, $r,      $r_prev, $fr,     $f_prev );
        }
        last if $u >= $limit;
        ( $r_prev, $f_prev ) = ( $r, $fr );
        $u *= 1.25;
    }
    return;
}

sub rate {
    my ( $nper, $pmt, $pv, $fv, $when ) = @_;
    check_positive( "nper", $nper );
    check_finite( "pmt", $pmt );
    check_finite( "pv",  $pv );
    check_finite( "fv",  $fv );
    my $f = sub {
        my ($r) = @_;
        my $x   = $nper * log1p($r);
        my $ann = $r == 0 ? $nper : expm1($x) / $r;
        return $fv + $pv * exp($x) + $pmt * ( 1 + $r * $when->factor ) * $ann;
    };
    my $f0 = $f->(0);
    return value(0) if $f0 == 0;
    my $best;
    for my $sign ( 1, -1 ) {
        my $r = _scan( $f, $f0, $sign );
        $best = $r if defined $r && ( !defined $best || abs($r) < abs($best) );
    }
    "${E}::NoSolution"->throw( reason => "the equation has no sign change on the search grid" )
        if !defined $best;
    return value($best);
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteMath::PeriodsRate - number of periods and rate

=head1 FUNCTIONS

Inputs are finite and C<when> is a C<Math::RiceMath::FiniteMath::When>.
Throws C<InvalidInput>, C<NoValue> or C<NoSolution>.

=head2 nper(rate, pmt, pv, fv, when)

Number of periods; the rate is greater than -1.

=head2 rate(nper, pmt, pv, fv, when)

Rate of smallest magnitude that balances the equation, with finite C<nper E<gt> 0>.

=cut
