package Math::RiceMath::FiniteMath::DayCount;
use strict;
use warnings;
use Scalar::Util                      qw(looks_like_number);
use Math::RiceMath::FiniteMath::Input ();
use Exporter 'import';
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(is_leap_year days_between day_count_factor);

my $E          = 'Math::RiceMath::FiniteMath::Error';
my @BEFORE     = ( 0, 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334 );
my %CONVENTION = (
    '30/360'             => 0,
    '30E/360'            => 1,
    'Actual/360'         => 2,
    'Actual/365'         => 3,
    'Actual/364'         => 4,
    'Actual/Actual ISDA' => 5,
    'Actual/Actual ICMA' => 6,
);

sub _invalid {
    my ( $name, $reason ) = @_;
    return "${E}::InvalidInput"->throw( name => $name, reason => $reason );
}

sub is_leap_year {
    my ($year) = @_;
    _invalid( 'year', 'must be a whole number' ) if !looks_like_number($year) || $year != int $year;
    return ( ( $year % 4 == 0 && $year % 100 != 0 ) || $year % 400 == 0 ) ? 1 : 0;
}

sub _month_length {
    my ( $y, $m ) = @_;
    return 29 if $m == 2 && is_leap_year($y);
    return 28 if $m == 2;
    return 30 if $m == 4 || $m == 6 || $m == 9 || $m == 11;
    return 31;
}

sub _check_date {
    my ( $name, $d ) = @_;
    _invalid( $name, 'a date is [year, month, day]' )
        if ref $d ne 'ARRAY' || @{$d} != 3;
    my ( $y, $m, $day ) = @{$d};
    for my $v ( $y, $m, $day ) {
        _invalid( $name, 'must be whole numbers' ) if !looks_like_number($v) || $v != int $v;
    }
    _invalid( $name, 'year must be in 1..=9999' ) if $y < 1   || $y > 9999;
    _invalid( $name, 'month must be in 1..=12' )  if $m < 1   || $m > 12;
    _invalid( $name, 'day is not in the month' )  if $day < 1 || $day > _month_length( $y, $m );
    return 1;
}

sub _ordinal {
    my ( $y, $m, $day ) = @_;
    my $p = $y - 1;
    my $n = 365 * $p + int( $p / 4 ) - int( $p / 100 ) + int( $p / 400 ) + $BEFORE[$m] + $day;
    $n += 1 if $m > 2 && is_leap_year($y);
    return $n;
}

sub days_between {
    my ( $start, $end ) = @_;
    _check_date( 'start', $start );
    _check_date( 'end',   $end );
    return _ordinal( @{$end} ) - _ordinal( @{$start} );
}

sub _thirty {
    my ( $s,  $e,  $european ) = @_;
    my ( $y1, $m1, $d1 )       = @{$s};
    my ( $y2, $m2, $d2 )       = @{$e};
    $d1 = 30 if $d1 > 30;
    $d2 = 30 if ( $european || $d1 > 29 ) && $d2 > 30;
    return ( 360 * ( $y2 - $y1 ) + 30 * ( $m2 - $m1 ) + ( $d2 - $d1 ), 360 );
}

sub _isda {
    my ( $s,      $e )    = @_;
    my ( $common, $leap ) = ( 0, 0 );
    for my $y ( $s->[0] .. $e->[0] ) {
        my $from = $y == $s->[0] ? _ordinal( @{$s} ) : _ordinal( $y,     1, 1 );
        my $to   = $y == $e->[0] ? _ordinal( @{$e} ) : _ordinal( $y + 1, 1, 1 );
        if   ( is_leap_year($y) ) { $leap   += $to - $from }
        else                      { $common += $to - $from }
    }
    return ( $common * 366 + $leap * 365, 365 * 366 );
}

# Call: day_count_factor( $start, $end, $convention [, $next_coupon, $frequency] ).
# Returns a hash reference with numerator, denominator and factor.
sub day_count_factor {
    my ( $start, $end, $convention, $next, $frequency ) = @_;
    my $days = days_between( $start, $end );
    _invalid( 'end', 'must not be before start' ) if $days < 0;
    my $k = defined $convention ? $CONVENTION{$convention} : undef;
    _invalid( 'convention', 'unknown convention' ) if !defined $k;
    my ( $num, $den );
    if    ( $k == 0 ) { ( $num, $den ) = _thirty( $start, $end, 0 ) }    ## no critic (ControlStructures::ProhibitCascadingIfElse) -- one branch per convention, as in the Rust match
    elsif ( $k == 1 ) { ( $num, $den ) = _thirty( $start, $end, 1 ) }
    elsif ( $k == 2 ) { ( $num, $den ) = ( $days, 360 ) }
    elsif ( $k == 3 ) { ( $num, $den ) = ( $days, 365 ) }
    elsif ( $k == 4 ) { ( $num, $den ) = ( $days, 364 ) }
    elsif ( $k == 5 ) { ( $num, $den ) = _isda( $start, $end ) }
    else {
        _check_date( 'next_coupon', $next );
        _invalid( 'frequency', 'must be at least 1' ) if !defined $frequency || $frequency < 1;
        my $period = days_between( $start, $next );
        _invalid( 'next_coupon', 'must be after start and not before end' )
            if $period <= 0 || $days > $period;
        ( $num, $den ) = ( $days, $frequency * $period );
    }
    return { numerator => $num, denominator => $den, factor => $num / $den };
}

1;

__END__

=head1 NAME

Math::RiceMath::FiniteMath::DayCount - day counts between dates

=head1 SYNOPSIS

    use Math::RiceMath::FiniteMath::DayCount qw(days_between day_count_factor is_leap_year);
    my $n = days_between( [ 2024, 1, 31 ], [ 2024, 3, 1 ] );
    my $f = day_count_factor( [ 2024, 1, 31 ], [ 2024, 3, 1 ], 'Actual/360' );

=head1 DESCRIPTION

A date is an array ref C<[year, month, day]> of the Gregorian calendar, with the year 1 to 9999.
C<is_leap_year($year)> gives 1 or 0. C<days_between($start, $end)> gives the number of days.
C<day_count_factor($start, $end, $convention, $next_coupon, $frequency)> gives a hash ref with
C<numerator>, C<denominator> and C<factor>. The convention is one of C<30/360>, C<30E/360>,
C<Actual/360>, C<Actual/365>, C<Actual/364>, C<Actual/Actual ISDA> and C<Actual/Actual ICMA>;
only the last one uses C<$next_coupon> and C<$frequency>. A bad input throws
C<Math::RiceMath::FiniteMath::Error::InvalidInput>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

=cut
