package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Carp                       qw(croak);
use Math::RiceMath::FiniteMath qw(bond_price bond_yield bond_duration);

my $path = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir,
    qw(tests fixtures bonds.tsv) );
skip_all(q{repository checkout required}) if !-e $path;

my $eps = 2**-52;

sub rel {
    my ( $y, $o ) = @_;
    return abs( $y - $o ) / ( abs($o) > 1e-300 ? abs($o) : 1e-300 ) / $eps;
}

open my $fh, '<', $path or croak "cannot open $path: $!";    ## no critic (InputOutput::RequireBriefOpen) -- the loop reads the whole file
my ( @price, @yield );
while ( my $line = <$fh> ) {
    chomp $line;
    my ( $kind, @v ) = split /\t/msx, $line;
    next if !defined $kind;
    push @price, \@v if $kind eq 'price';
    push @yield, \@v if $kind eq 'yield';
}
close $fh;
ok( @price > 150, 'price rows' );

# Given the reference rows, when price and duration are called, then they agree within the Rust tolerance.
my ( $worst_p, $worst_d ) = ( 0, 0 );
for my $v (@price) {
    my $p = bond_price( @{$v}[ 0 .. 6 ] );
    my $d = bond_duration( @{$v}[ 0 .. 6 ] );
    for my $e ( [ $p->{dirty}, $v->[7] ], [ $p->{accrued}, $v->[8] ], [ $p->{clean}, $v->[9] ] ) {
        my $r = $e->[1] == 0 ? abs( $e->[0] ) / $eps : rel( @{$e} );
        $worst_p = $r if $r > $worst_p;
    }
    for my $e (
        [ $d->{macaulay},         $v->[10] ],
        [ $d->{modified},         $v->[11] ],
        [ $d->{convexity},        $v->[12] ],
        [ $d->{price_change_1bp}, $v->[13] ]
        )
    {
        my $r = rel( @{$e} );
        $worst_d = $r if $r > $worst_d;
    }
}
cmp_ok( $worst_p, '<=', 16,  'price error in eps' );
cmp_ok( $worst_d, '<=', 256, 'duration error in eps' );

# Given the yield rows, when bond_yield is called, then the yield agrees.
my $worst_y = 0;
for my $v (@yield) {
    my $y  = bond_yield( $v->[6], @{$v}[ 0 .. 5 ] );
    my $md = bond_duration( @{$v}[ 0 .. 5 ], $v->[7] )->{modified};
    my $r  = abs( $y - $v->[7] ) / ( $eps * ( abs( $v->[7] ) + 1 / $md ) );
    $worst_y = $r if $r > $worst_y;
}
cmp_ok( $worst_y, '<=', 16, 'yield error in eps' );

# Given an invalid input, when a bond function is called, then the error names the input.
like( dies { bond_price( -1, 0.05, 1, 2, 100, 1, 0.05 ) },  qr/face/,                 'face' );
like( dies { bond_price( 100, 0.05, 0, 2, 100, 1, 0.05 ) }, qr/frequency/,            'frequency' );
like( dies { bond_price( 100, 0.05, 1, 2, 100, 0, 0.05 ) }, qr/next_coupon_fraction/, 'fraction' );
like( dies { bond_yield( 100, 100, 0, 1, 2, 0, 1 ) },        qr/redemption/, 'no cash flow' );
like( dies { bond_duration( 100, 0.05, 1, 2, 100, 1, -1 ) }, qr/yield/,      'yield' );

done_testing;
1;
