package main;

use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Carp qw(croak);
use Math::RiceMath::FiniteMath
    qw(is_leap_year days_between day_count_factor zero_coupon_price zero_coupon_yield);

my $EPS = 2**-52;
my $dir = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir, qw(tests fixtures) );
skip_all(q{repository checkout required}) if !-e File::Spec->catfile( $dir, 'daycount.tsv' );

sub rows {
    my ( $file, $kind ) = @_;
    open my $fh, '<', File::Spec->catfile( $dir, $file ) or croak $!;
    my @lines = <$fh>;
    chomp @lines;
    my @out;
    for my $line ( grep {/^\Q$kind\E\t/msx} @lines ) {
        push @out, [ split /\t/msx, $line ];
    }
    close $fh or croak $!;
    shift @{$_} for @out;
    return @out;
}

sub same_fraction {
    my ( $got, $text ) = @_;
    my ( $n, $d ) = split m{/}msx, $text;
    $d //= 1;
    return $got->{numerator} * $d == $n * $got->{denominator};
}

my @names = ( '30/360', '30E/360', 'Actual/360', 'Actual/365', 'Actual/364', 'Actual/Actual ISDA' );

# Given 2000 reference date pairs, when replayed, then days and every convention fraction match.
my @pairs = rows( 'daycount.tsv', 'pair' );
is( scalar @pairs, 2000, 'pair count' );
my $bad = 0;
for my $r (@pairs) {
    my $a = [ @{$r}[ 0 .. 2 ] ];
    my $b = [ @{$r}[ 3 .. 5 ] ];
    $bad++ if days_between( $a, $b ) != $r->[6];
    for my $k ( 0 .. 5 ) {
        $bad++ if !same_fraction( day_count_factor( $a, $b, $names[$k] ), $r->[ 7 + $k ] );
    }
}
is( $bad, 0, 'day count pairs' );

# Given the ICMA rows, when replayed, then the fractions match.
my @icma = rows( 'daycount.tsv', 'icma' );
is( scalar @icma, 300, 'icma count' );
$bad = 0;
for my $r (@icma) {
    my $got = day_count_factor(
        [ @{$r}[ 0 .. 2 ] ],
        [ @{$r}[ 3 .. 5 ] ],
        'Actual/Actual ICMA',
        [ @{$r}[ 6 .. 8 ] ],
        $r->[9]
    );
    $bad++ if !same_fraction( $got, $r->[10] );
}
is( $bad, 0, 'icma' );

is( [ is_leap_year(2000), is_leap_year(2024), is_leap_year(1900) ], [ 1, 1, 0 ], 'leap years' );

# Given the zero-coupon rows, when replayed, then the price is within 16 eps and the yield round-trips.
my @zero = rows( 'bonds.tsv', 'zero' );
ok( @zero > 20, 'zero rows' );
$bad = 0;
for my $r (@zero) {
    my $p = zero_coupon_price( $r->[0], $r->[3], $r->[1], $r->[2] );
    $bad++ if abs( $p - $r->[4] ) / abs( $r->[4] ) / $EPS > 16;
    my $y = zero_coupon_yield( $r->[4], $r->[0], $r->[1], $r->[2] );
    $bad++ if abs( $y - $r->[5] ) > 1e-9 * ( 1 + abs $r->[5] );
}
is( $bad, 0, 'zero coupon' );

# Given invalid input, when called, then the error is InvalidInput.
my $inv = 'Math::RiceMath::FiniteMath::Error::InvalidInput';
isa_ok( dies { days_between( [ 2023, 2, 30 ], [ 2023, 3, 1 ] ) }, [$inv], 'bad day' );
isa_ok( dies { day_count_factor( [ 2023, 1, 1 ], [ 2023, 2, 1 ], 'nope' ) },
    [$inv], 'bad convention' );
isa_ok( dies { day_count_factor( [ 2023, 2, 1 ], [ 2023, 1, 1 ], '30/360' ) },
    [$inv], 'end before start' );
isa_ok( dies { zero_coupon_price( 100, 0.05, 0, 2 ) }, [$inv], 'frequency 0' );
isa_ok( dies { zero_coupon_yield( -1, 100, 1, 2 ) },   [$inv], 'negative price' );
isa_ok( dies { is_leap_year('x') },                    [$inv], 'year' );

done_testing;
1;
