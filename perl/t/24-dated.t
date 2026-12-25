package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Carp                       qw(croak);
use Math::RiceMath::FiniteMath qw(xnpv xirr xirr_all npv_dated irr_dated xnpv_dates xnpv_u xirr_u);

my $EPS  = 2**-52;
my $path = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir,
    qw(tests fixtures dated.tsv) );
skip_all(q{repository checkout required}) if !-e $path;
open my $fh, '<', $path
    or croak "cannot open $path: $!"
    ;    ## no critic (InputOutput::RequireBriefOpen) -- the loop reads the whole file
my ( $nx, $ni ) = ( 0, 0 );

# Given the reference rows, when replayed, then values are within 64 eps of the scale.
while ( my $line = <$fh> ) {
    chomp $line;
    my ( $kind, @v ) = split /\t/msx, $line;
    next if !defined $kind;
    if ( $kind eq 'xnpv' ) {
        my $k = $v[1];
        my @a = @v[ 2 .. 1 + $k ];
        my @d = @v[ 2 + $k .. 1 + 2 * $k ];
        my ( $want, $scale ) = @v[ 2 + 2 * $k, 3 + 2 * $k ];
        ok( abs( xnpv( $v[0], \@a, \@d ) - $want ) <= 64 * $EPS * $scale, "xnpv row $nx" );
        my @t = map { $_ / 365 } map { $_ - $d[0] } @d;
        ok( abs( npv_dated( $v[0], \@a, \@t ) - $want ) <= 64 * $EPS * $scale,
            "npv_dated row $nx" );
        $nx++;
    }
    elsif ( $kind eq 'xirr' ) {
        my $k = $v[0];
        my @a = @v[ 1 .. $k ];
        my @d = @v[ 1 + $k .. 2 * $k ];
        my ( $root, $scale, $slope ) = @v[ 1 + 2 * $k .. 3 + 2 * $k ];
        my $x       = 1 + $root;
        my $allowed = $EPS * $scale / abs($slope) * $x;
        $allowed = $EPS * $x if $allowed < $EPS * $x;
        ok( abs( xirr( \@a, \@d, 0.1 ) - $root ) <= 64 * $allowed, "xirr row $ni" );
        $ni++;
    }
}
close $fh;
ok( $nx >= 21 && $ni >= 18, "replayed $nx and $ni rows" );

# Given the Microsoft example, when valued, then the dates and day numbers agree.
my @a = ( -10000, 2750, 4250, 3250, 2750 );
my $n = xnpv( 0.09, \@a, [ 0, 60, 303, 411, 456 ] );
ok( abs( $n - 2086.6476020315 ) < 1e-9, 'xnpv example' );
is( xnpv_dates(
        0.09, \@a,
        [ [ 2008, 1, 1 ], [ 2008, 3, 1 ], [ 2008, 10, 30 ], [ 2009, 2, 15 ], [ 2009, 4, 1 ] ]
    ),
    xnpv( 0.09, \@a, [ 0, 60, 303, 411, 456 ] ),
    'dates equal day numbers'
);
ok( abs( xirr( \@a, [ 0, 60, 303, 411, 456 ], 0.1 ) - 0.3733625335 ) < 1e-8, 'xirr example' );
my $roots = xirr_all( [ -1000, 2300, -1320 ], [ 0, 365, 730 ], -0.5, 5 );
is( scalar @{$roots}, 2, 'two roots' );
ok( abs( $roots->[0] - 0.1 ) < 1e-12 && abs( $roots->[1] - 0.2 ) < 1e-12, 'root values' );
ok( abs( irr_dated( [ -100, 110 ], [ 0, 1 ] ) - 0.1 ) < 1e-13,            'irr_dated' );
my $u = xnpv_u( 0.1, 0.01, [ -100, 110 ], [ 0, 0 ], [ 0, 365 ] );
ok( abs( $u->{std_dev} - 0.01 * 110 / 1.21 ) < 1e-12, 'xnpv_u' );
$u = xirr_u( [ -100, 110 ], [ 1, 0 ], [ 0, 365 ], 0.1 );
ok( abs( $u->{value} - 0.1 ) < 1e-12 && $u->{std_dev} > 0, 'xirr_u' );

# Given a day before the first day, when valued, then InvalidInput is thrown.
my $err = dies { xnpv( 0.1, [ -1, 2 ], [ 5, 4 ] ) };
isa_ok( $err, ['Math::RiceMath::FiniteMath::Error::InvalidInput'], 'invalid day' );
done_testing;

1;
