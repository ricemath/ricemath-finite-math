package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Carp                       qw(croak);
use Math::RiceMath::FiniteMath qw(balance_after total_interest total_paid growing_annuity_pv
    sinking_fund_payment straight_line declining_balance double_declining_balance
    sum_of_years_digits ipmt ppmt);

sub close_to {
    my ( $got, $want, $tol ) = @_;
    $tol //= 1e-9;
    return abs( $got - $want ) <= $tol * abs($want) + 1e-12;
}

sub m_ {
    my ($v) = @_;
    return { value => $v, std_dev => 0.001 };
}

my $end = Math::RiceMath::FiniteMath::When->new('End');

my %call = (
    growing_annuity_pv => sub {
        my ( $x, $i ) = @_;
        return growing_annuity_pv( map { m_($_) } @{$x}[ 0 .. 3 ] );
    },
    sinking_fund_payment => sub {
        my ( $x, $i ) = @_;
        my $w = Math::RiceMath::FiniteMath::When->new( $i->[0] ? 'Begin' : 'End' );
        return sinking_fund_payment( map( { m_($_) } @{$x}[ 0 .. 2 ] ), $w );
    },
    balance_after => sub {
        my ( $x, $i ) = @_;
        return balance_after( m_( $x->[0] ), $i->[0], m_( $x->[1] ), $i->[1] );
    },
    total_interest =>
        sub { my ( $x, $i ) = @_; return total_interest( m_( $x->[0] ), $i->[0], m_( $x->[1] ) ) },
    total_paid =>
        sub { my ( $x, $i ) = @_; return total_paid( m_( $x->[0] ), $i->[0], m_( $x->[1] ) ) },
    straight_line =>
        sub { my ( $x, $i ) = @_; return straight_line( m_( $x->[0] ), m_( $x->[1] ), $i->[0] ) },
    declining_balance => sub {
        my ( $x, $i ) = @_;
        return declining_balance( m_( $x->[0] ), m_( $x->[1] ), @{$i}[ 0, 1 ] );
    },
    double_declining_balance => sub {
        my ( $x, $i ) = @_;
        return double_declining_balance( m_( $x->[0] ), m_( $x->[1] ), @{$i}[ 0, 1 ] );
    },
);

# Given the reference rows, when each measured call runs, then the gradient agrees with the reference.
my $path = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir,
    qw(tests data uncertain_loans_reference.tsv) );
skip_all(q{repository checkout required}) if !-e $path;
open my $fh, '<', $path or croak "cannot open $path: $!";    ## no critic (InputOutput::RequireBriefOpen) -- the loop reads the whole file
my ( $rows, $head ) = ( 0, 1 );
while ( my $line = <$fh> ) {
    chomp $line;
    if ($head) { $head = 0; next }
    my ( $fn, @c ) = split /\t/msx, $line, -1;
    my $f = $call{$fn} or next;
    my @x = grep {length} @c[ 0 .. 3 ];
    my @i = @c[ 4, 5 ];
    my @g = grep {length} @c[ 6 .. 9 ];
    my $r = $f->( \@x, \@i );

    for my $k ( 0 .. $#g ) {
        ok( close_to( $r->{gradient}[$k], $g[$k], 1e-8 ), "$fn row $rows gradient[$k]" )
            or diag("got $r->{gradient}[$k] want $g[$k]");
    }
    $rows++;
}
close $fh;
ok( $rows >= 14, "replayed $rows rows" );

# Given ipmt, ppmt and sum_of_years_digits, when called with measured inputs, then the gradient
# agrees with a central difference of the plain function.
sub diff {
    my ( $code, $k, @v ) = @_;
    my $h = 1e-6 * ( abs( $v[$k] ) || 1 );
    my @a = @v;
    my @b = @v;
    $a[$k] += $h;
    $b[$k] -= $h;
    return ( $code->(@a) - $code->(@b) ) / ( 2 * $h );
}
for my $when (qw(End Begin)) {
    my $w = Math::RiceMath::FiniteMath::When->new($when);
    for my $pair ( [ 'ipmt', \&ipmt ], [ 'ppmt', \&ppmt ] ) {
        my ( $name, $fn ) = @{$pair};
        my @v = ( 0.05, 12, -1000, 50 );
        my $r = $fn->( m_( $v[0] ), 3, m_( $v[1] ), m_( $v[2] ), m_( $v[3] ), $w );
        is( $r->{value},
            $fn->( $v[0], 3, $v[1], $v[2], $v[3], $w ),
            "$name $when value is the plain value"
        );
        my $plain = sub { return $fn->( $_[0], 3, $_[1], $_[2], $_[3], $w ) };
        for my $k ( 0 .. 3 ) {
            ok( close_to( $r->{gradient}[$k], diff( $plain, $k, @v ), 1e-5 ),
                "$name $when gradient[$k]" )
                or diag("got $r->{gradient}[$k]");
        }
    }
}
my $s = sum_of_years_digits( m_(1000), m_(100), 5, 2 );
is( $s->{value}, sum_of_years_digits( 1000, 100, 5, 2 ), 'sum_of_years_digits value' );
ok( close_to( $s->{gradient}[0], 4 / 15 ),  'sum_of_years_digits cost gradient' );
ok( close_to( $s->{gradient}[1], -4 / 15 ), 'sum_of_years_digits salvage gradient' );

# Given an invalid input, when a measured form is called, then the error is the plain error.
like( dies { balance_after( m_(0.05), 0, m_(100), 0 ) }, qr/nper/,    'balance_after nper' );
like( dies { straight_line( m_(100), m_(200), 5 ) },     qr/salvage/, 'straight_line salvage' );
like( dies { ipmt( m_(0.05), 20, m_(12), m_(100), m_(0), $end ) }, qr/per/, 'ipmt per' );

done_testing;
1;
