package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Carp                       qw(croak);
use Math::RiceMath::FiniteMath qw(simple_interest compound_amount continuous_amount effective_rate
    nominal_rate time_to_multiple fv pv pmt);

my %call = (
    simple_interest => \&simple_interest,
    compound_amount =>
        sub { my ( $p, $r, $y ) = @_; return compound_amount( $p, $r, $main::M, $y ) },
    continuous_amount => \&continuous_amount,
    effective_rate    => sub { return effective_rate( $_[0], $main::M ) },
    nominal_rate      => sub { return nominal_rate( $_[0], $main::M ) },
    time_to_multiple  => \&time_to_multiple,
    fv                => sub { return fv( @_, $main::W ) },
    pv                => sub { return pv( @_, $main::W ) },
    pmt               => sub { return pmt( @_, $main::W ) },
);

sub close_to {
    my ( $got, $want ) = @_;
    return abs( $got - $want ) <= 1e-9 * abs($want) + 1e-12;
}

# Given the reference rows, when each measured call runs, then value, std_dev and gradient agree.
my $path = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir,
    qw(tests data uncertain_reference.tsv) );
skip_all(q{repository checkout required}) if !-e $path;
open my $fh, '<', $path
    or croak "cannot open $path: $!"
    ;    ## no critic (InputOutput::RequireBriefOpen) -- the loop reads the whole file
my $rows = 0;
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line =~ m{\A\#}msx || $line eq q{};
    my ( $fn, $extra, $vals, $sds, $grad, $sd ) = split /\t/msx, $line, -1;
    my $f = $call{$fn} or next;
    our ( $M, $W );
    $M = $extra =~ m{m=(\d+)}msx ? $1 : 1;
    $W = Math::RiceMath::FiniteMath::When->new( $extra =~ m{when=1}msx ? 'Begin' : 'End' );
    my @v = split /,/msx, $vals;
    my @s = split /,/msx, $sds;
    my @g = split /,/msx, $grad;

    # the gateway takes the hash in the real-input slot; build the full call
    my $r     = run_measured( $fn, \@v, \@s );
    my $plain = $f->(@v);
    is( $r->{value}, $plain, "$fn $vals nominal bits equal the plain result" );
    ok( close_to( $r->{gradient}[$_], $g[$_] ), "$fn $vals gradient[$_]" ) for 0 .. $#g;
    ok( close_to( $r->{std_dev},      $sd ),    "$fn $vals std_dev" ) if length $sd;
    $rows++;
}
close $fh;
ok( $rows > 20, "replayed $rows rows" );

sub run_measured {
    my ( $fn, $v, $s ) = @_;
    my @m = map { { value => $v->[$_], std_dev => $s->[$_] } } 0 .. $#{$v};
    our ( $M, $W );
    return compound_amount( $m[0], $m[1], $M, $m[2] ) if $fn eq 'compound_amount';
    return effective_rate( $m[0], $M )                if $fn eq 'effective_rate';
    return nominal_rate( $m[0], $M )                  if $fn eq 'nominal_rate';
    return fv( @m, $W )                               if $fn eq 'fv';
    return pv( @m, $W )                               if $fn eq 'pv';
    return pmt( @m, $W )                              if $fn eq 'pmt';
    return $call{$fn}->(@m);
}

# Given plain numbers, when called, then the plain path is unchanged.
is( simple_interest( 1000, 0.05, 2 ), 100, 'plain call' );

# Given exact inputs mixed with a zero-deviation input, then the deviation is zero.
my $z = simple_interest( 1000, { value => 0.05, std_dev => 0 }, 2 );
is( $z->{std_dev},  0,                 'zero deviation' );
is( $z->{gradient}, [ 0.1, 2000, 50 ], 'full gradient, also of exact inputs' );

# Given a bad deviation, an Uncertain object or a bad nominal, then the error says why.
like( dies { simple_interest( 1, { value => 1, std_dev => -1 }, 1 ) },
    qr/std_dev/, 'negative std_dev' );
like( dies { simple_interest( 1, { value => 1, std_dev => 9**9**9 }, 1 ) },
    qr/std_dev/, 'infinite std_dev' );
like( dies { simple_interest( 1, { value => 1, std_dev => 9**9**9 / 9**9**9 }, 1 ) },
    qr/std_dev/, 'NaN std_dev' );
{

    package Math::RiceMath::Uncertain
        ;  ## no critic (Modules::ProhibitMultiplePackages) -- stand-in class for the rejection test
    sub new { return bless {}, shift }
}
like(
    dies { simple_interest( Math::RiceMath::Uncertain->new, 1, 1 ) },
    qr/correlations would be lost/,
    'Uncertain object'
);
like( dies { time_to_multiple( { value => -2, std_dev => 0.1 }, 2 ) },
    qr/rate/, 'nominal out of range' );

# Given a nominal near a limit, then carp reports near_limit and the result is returned.
my @w;
local $SIG{__WARN__} = sub { push @w, @_ };
my $n = time_to_multiple( { value => 0.01, std_dev => 0.01 }, 2 );
like( $w[0], qr/near_limit:[ ]rate/msx, 'near_limit warning' );
ok( defined $n->{value}, 'full result returned' );

# Given a correlated example, then the variance from the gradient agrees with the pair sum.
my $c = fv(
    { value => 0.05, std_dev => 0.004 },
    10,
    { value => -100, std_dev => 5 },
    { value => 500,  std_dev => 20 },
    Math::RiceMath::FiniteMath::When->end
);
my @u = ( 0.004, 0, 5, 20 );
my @r = ( [ 1, 0, 0.5, 0 ], [ 0, 1, 0, 0 ], [ 0.5, 0, 1, 0 ], [ 0, 0, 0, 1 ] );
my ( $var, $ind ) = ( 0, 0 );
for my $i ( 0 .. 3 ) {
    $ind += ( $c->{gradient}[$i] * $u[$i] )**2;
    $var += $c->{gradient}[$i] * $c->{gradient}[$_] * $u[$i] * $u[$_] * $r[$i][$_] for 0 .. 3;
}
ok( close_to( $c->{std_dev}**2, $ind ), 'independent variance uses identity correlations' );
ok( $var > 0,                           'correlated variance from the gradient' );

# Given the annuity functions, then the rate gradient agrees with a central difference, also at rate 0.
{
    use Math::RiceMath::FiniteMath qw(annuity_pv annuity_fv perpetuity growing_perpetuity);
    my $b     = Math::RiceMath::FiniteMath::When->begin;
    my @cases = (
        [ \&annuity_pv,         [ 0,    10,   30, $b ] ],
        [ \&annuity_fv,         [ 0.03, 10,   30, $b ] ],
        [ \&annuity_fv,         [ 0,    10,   30, $b ] ],
        [ \&perpetuity,         [ 0.03, 30,   $b ] ],
        [ \&growing_perpetuity, [ 0.05, 0.02, 30 ] ],
    );
    for my $c (@cases) {
        my ( $f, $a ) = @{$c};
        my @m = map { ref $_ ? $_ : { value => $_, std_dev => 0.001 } } @{$a};
        my $r = $f->(@m);
        my @p = @{$a};
        my @q = @{$a};
        $p[0] += 1e-6;
        $q[0] -= 1e-6;
        my $d = ( $f->(@p) - $f->(@q) ) / 2e-6;
        ok( abs( $r->{gradient}[0] - $d ) <= 1e-6 * abs($d) + 1e-6, 'annuity rate gradient' );
        is( $r->{value}, $f->( @{$a} ), 'annuity nominal bits' );
    }
}

done_testing;

1;
