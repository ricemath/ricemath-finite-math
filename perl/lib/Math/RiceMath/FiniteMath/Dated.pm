package Math::RiceMath::FiniteMath::Dated;
use strict;
use warnings;
use POSIX qw(log1p expm1);
use Math::RiceMath::FiniteMath::Input
    qw(check_finite check_rate check_len check_values value is_finite);
use Math::RiceMath::FiniteMath::Error ();
use Exporter "import";
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(npv_dated irr_dated xnpv xnpv_with xnpv_dates xirr xirr_all xnpv_u xirr_u);

my $E        = 'Math::RiceMath::FiniteMath::Error';
my $RATE_MIN = -0.999_999;
my $RATE_MAX = 1.0e6;
my $STEPS    = 2000;
my $SCAN     = 0.01;
my $EPS      = 2**-52;

sub _invalid { my ( $n, $r ) = @_; return "${E}::InvalidInput"->throw( name => $n, reason => $r ) }
sub _no_rate { return "${E}::NoSolution"->throw( reason => 'no rate found' ) }

sub _check_times {
    my ( $amounts, $times ) = @_;
    check_values( 'amounts', $amounts, 1 );
    check_len( 'times', $times, scalar @{$amounts} );
    for my $t ( @{$times} ) {
        _invalid( 'times', 'must be finite and at least 0' ) if !is_finite($t) || $t < 0;
    }
    return 1;
}

# A day number, or a date: [year, month, day], or an object with ymd (Time::Piece, DateTime).
# A time of day is cut to its day. The day number counts days from 0001-01-01 as day 1.
sub _day {
    my ($d) = @_;
    if ( ref $d eq 'ARRAY' ) {
        my ( $y, $m, $dd ) = @{$d};
        return _civil( $y, $m, $dd );
    }
    if ( ref $d && eval { $d->can('year') && $d->can('mon') && $d->can('mday') } ) {
        return _civil( $d->year, $d->mon, $d->mday );
    }
    if ( ref $d && eval { $d->can('year') && $d->can('month') && $d->can('day') } ) {
        return _civil( $d->year, $d->month, $d->day );
    }
    _invalid( 'day_numbers', 'must be whole numbers' ) if !is_finite($d) || $d != int $d;
    return int $d;
}

sub _civil {
    my ( $y, $m, $d ) = @_;
    _invalid( 'dates', 'month or day out of range' )
        if $m < 1 || $m > 12 || $d < 1 || $d > 31;
    $y -= $m <= 2 ? 1 : 0;
    my $era = int( ( $y >= 0 ? $y : $y - 399 ) / 400 );
    my $yoe = $y - $era * 400;
    my $doy = int( ( 153 * ( $m + ( $m > 2 ? -3 : 9 ) ) + 2 ) / 5 ) + $d - 1;
    my $doe = $yoe * 365 + int( $yoe / 4 ) - int( $yoe / 100 ) + $doy;
    return $era * 146097 + $doe - 719468 + 719163;
}

sub _day_times {
    my ( $amounts, $days, $year_days ) = @_;
    check_values( 'amounts', $amounts, 1 );
    check_len( 'day_numbers', $days, scalar @{$amounts} );
    check_finite( 'year_days', $year_days );
    _invalid( 'year_days', 'must be greater than 0' ) if $year_days <= 0;
    my @d = map { _day($_) } @{$days};
    for my $x (@d) {
        _invalid( 'day_numbers', 'a day before the first day' ) if $x < $d[0];
    }
    return [ map { ( $_ - $d[0] ) / $year_days } @d ];
}

sub _sum_u {
    my ( $amounts, $times, $u ) = @_;
    my $s = 0;
    for my $i ( 0 .. $#{$amounts} ) {
        $s += $amounts->[$i] * exp( -$times->[$i] * $u );
    }
    return $s;
}

sub _sum_x {
    my ( $amounts, $times, $x ) = @_;
    return _sum_u( $amounts, $times, log($x) );
}

sub npv_dated {
    my ( $rate, $amounts, $times ) = @_;
    check_rate( 'rate', $rate );
    _check_times( $amounts, $times );
    return value( _sum_u( $amounts, $times, log1p($rate) ) );
}

sub xnpv_with {
    my ( $rate, $amounts, $days, $year_days ) = @_;
    check_rate( 'rate', $rate );
    return npv_dated( $rate, $amounts, _day_times( $amounts, $days, $year_days ) );
}

sub xnpv {
    my ( $rate, $amounts, $days ) = @_;
    return xnpv_with( $rate, $amounts, $days, 365 );
}

sub xnpv_dates { my ( $rate, $amounts, $dates ) = @_; return xnpv( $rate, $amounts, $dates ) }

sub _both_signs {
    my ($a) = @_;
    return ( grep { $_ > 0 } @{$a} ) && ( grep { $_ < 0 } @{$a} );
}

sub _refine_x
{    ## no critic (Subroutines::ProhibitManyArgs) -- the six values of one bracket refinement
    my ( $amounts, $times, $u_lo, $u_hi, $f_lo, $f_hi ) = @_;
    my ( $lo, $hi, $fa, $fb )                           = ( exp($u_lo), exp($u_hi), $f_lo, $f_hi );
    my ( $side, $width )                                = ( 0, $hi - $lo );
    for my $step ( 1 .. 4000 ) {
        my $mag = abs($lo) > abs($hi) ? abs($lo) : abs($hi);
        last if $hi - $lo <= 4 * $EPS * $mag;
        my $mid = $lo + ( $hi - $lo ) * 0.5;
        last if $mid <= $lo || $mid >= $hi;
        my $sec = ( $lo * $fb - $hi * $fa ) / ( $fb - $fa );
        my $x   = $sec > $lo && $sec < $hi ? $sec : $mid;
        if ( $step % 3 == 0 ) {
            $x     = $mid if $hi - $lo > $width * 0.5;
            $width = $hi - $lo;
        }
        my $fx = _sum_x( $amounts, $times, $x );
        return $x - 1 if $fx == 0 || $fx != $fx;
        if ( ( $fx < 0 ) == ( $fa < 0 ) ) {
            ( $lo, $fa ) = ( $x, $fx );
            $fb *= 0.5 if $side == -1;
            $side = -1;
        }
        else {
            ( $hi, $fb ) = ( $x, $fx );
            $fa *= 0.5 if $side == 1;
            $side = 1;
        }
    }
    return ( abs($fa) <= abs($fb) ? $lo : $hi ) - 1;
}

sub _changed {
    my ( $f, $g ) = @_;
    return is_finite($f) && is_finite($g) && ( $f < 0 ) != ( $g < 0 );
}

sub _nearest {
    my ( $amounts, $times, $u0 ) = @_;
    my $f0 = _sum_u( $amounts, $times, $u0 );
    return expm1($u0) if $f0 == 0;
    my $u_hi = log1p($RATE_MAX);
    my $u_lo = log1p($RATE_MIN);
    my ( $up, $f_up, $dn, $f_dn ) = ( $u0, $f0, $u0, $f0 );
    my ( $up_done, $dn_done ) = ( 0, 0 );
    while ( !( $up_done && $dn_done ) ) {
        if ( !$up_done ) {
            my $next = $up + $SCAN;
            if ( $next >= $u_hi ) { $next = $u_hi; $up_done = 1 }
            my $f = _sum_u( $amounts, $times, $next );
            return expm1($next)                                         if $f == 0;
            return _refine_x( $amounts, $times, $up, $next, $f_up, $f ) if _changed( $f, $f_up );
            ( $up, $f_up ) = ( $next, $f );
        }
        if ( !$dn_done ) {
            my $next = $dn - $SCAN;
            if ( $next <= $u_lo ) { $next = $u_lo; $dn_done = 1 }
            my $f = _sum_u( $amounts, $times, $next );
            return expm1($next)                                         if $f == 0;
            return _refine_x( $amounts, $times, $next, $dn, $f, $f_dn ) if _changed( $f, $f_dn );
            ( $dn, $f_dn ) = ( $next, $f );
        }
    }
    return _no_rate();
}

sub _rate_search {
    my ( $amounts, $times, $guess ) = @_;
    check_rate( 'guess', $guess );
    _invalid( 'amounts', 'needs one flow above 0 and one below 0' ) if !_both_signs($amounts);
    my $first = $times->[0];
    _no_rate() if !grep { $_ != $first } @{$times};
    return value( _nearest( $amounts, $times, log1p($guess) ) );
}

sub irr_dated {
    my ( $amounts, $times ) = @_;
    _check_times( $amounts, $times );
    return _rate_search( $amounts, $times, 0 );
}

sub xirr {
    my ( $amounts, $days, $guess ) = @_;
    $guess = 0.1 if !defined $guess;
    return _rate_search( $amounts, _day_times( $amounts, $days, 365 ), $guess );
}

sub xirr_all {
    my ( $amounts, $days, $low, $high ) = @_;
    my $times = _day_times( $amounts, $days, 365 );
    check_finite( 'low',  $low );
    check_finite( 'high', $high );
    _invalid( 'low', 'limits must satisfy -0.999999 <= low < high <= 1e6' )
        if $low < $RATE_MIN || $low >= $high || $high > $RATE_MAX;
    _invalid( 'amounts', 'needs one flow above 0 and one below 0' ) if !_both_signs($amounts);
    my $first = $times->[0];
    return [] if !grep { $_ != $first } @{$times};
    my ( $u0, $u1 ) = ( log1p($low), log1p($high) );
    my $h = ( $u1 - $u0 ) / $STEPS;
    my ( $pu, $pf ) = ( $u0, _sum_u( $amounts, $times, $u0 ) );
    my @roots;
    push @roots, expm1($pu) if $pf == 0;

    for my $k ( 1 .. $STEPS ) {
        my $u = $k == $STEPS ? $u1 : $u0 + $h * $k;
        my $f = _sum_u( $amounts, $times, $u );
        if    ( $f == 0 ) { push @roots, expm1($u) }
        elsif ( $pf != 0 && _changed( $f, $pf ) ) {
            push @roots, _refine_x( $amounts, $times, $pu, $u, $pf, $f );
        }
        ( $pu, $pf ) = ( $u, $f );
    }
    return \@roots;
}

sub _check_sds {
    my ( $amounts, $sds ) = @_;
    check_len( 'amount_std_devs', $sds, scalar @{$amounts} );
    for my $s ( @{$sds} ) {
        _invalid( 'amount_std_devs', 'must be finite and at least 0' ) if !is_finite($s) || $s < 0;
    }
    return 1;
}

sub _root_sd {
    my ( $grad, $sds ) = @_;
    my $s = 0;
    $s += ( $grad->[$_] * $sds->[$_] )**2 for 0 .. $#{$grad};
    return value( sqrt $s );
}

sub xnpv_u {
    my ( $rate, $rate_sd, $amounts, $sds, $days ) = @_;
    my $v = xnpv( $rate, $amounts, $days );
    _check_sds( $amounts, $sds );
    _invalid( 'rate_std_dev', 'must be finite and at least 0' )
        if !is_finite($rate_sd) || $rate_sd < 0;
    my $t  = _day_times( $amounts, $days, 365 );
    my $lx = log1p($rate);
    my $d  = 0;
    my @g;

    for my $i ( 0 .. $#{$amounts} ) {
        my $disc = exp( -$t->[$i] * $lx );
        push @g, $disc;
        $d -= $amounts->[$i] * $t->[$i] * $disc / ( 1 + $rate );
    }
    unshift @g, $d;
    return { value => $v, std_dev => _root_sd( \@g, [ $rate_sd, @{$sds} ] ), gradient => \@g };
}

sub xirr_u {
    my ( $amounts, $sds, $days, $guess ) = @_;
    my $r = xirr( $amounts, $days, $guess );
    _check_sds( $amounts, $sds );
    my $t     = _day_times( $amounts, $days, 365 );
    my $lx    = log1p($r);
    my $slope = 0;
    $slope -= $amounts->[$_] * $t->[$_] * exp( -$t->[$_] * $lx ) / ( 1 + $r ) for 0 .. $#{$amounts};
    if ( $slope == 0 || !is_finite($slope) ) {
        "${E}::NoValue"->throw( reason => 'the slope of the present value at the root is 0' );
    }
    my @g = map { -exp( -$_ * $lx ) / $slope } @{$t};
    return { value => $r, std_dev => _root_sd( \@g, $sds ), gradient => \@g };
}

1;
__END__

=head1 NAME

Math::RiceMath::FiniteMath::Dated - present value and rate of return for cash flows on dates

=head1 SYNOPSIS

    use Math::RiceMath::FiniteMath::Dated qw(xnpv xirr);

=head1 DESCRIPTION

XNPV and XIRR and their relatives. See L<Math::RiceMath::FiniteMath/FUNCTIONS> for call forms. A date is a day number, an array ref C<[year, month, day]>, or an object with C<year>, C<mon>, C<mday> (L<Time::Piece>) or C<year>, C<month>, C<day> (L<DateTime>). A time of day is cut to its day.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

=cut
