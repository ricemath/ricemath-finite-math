package main;    ## no critic (Modules::ProhibitExcessMainComplexity) -- one flat table-driven test script
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Carp                       qw(croak);
use Math::BigRat               ();
use Math::RiceMath::FiniteMath qw(lp_solve_exact lp_solve_steps);

my $path = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir,
    qw(tests data simplex_cases.tsv) );
skip_all(q{repository checkout required}) if !-e $path;

open my $fh, '<', $path or croak "cannot open $path: $!";    ## no critic (InputOutput::RequireBriefOpen) -- the loop reads the whole file
my @cases;
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line =~ /\A\#/msx || $line eq q{};
    push @cases, [ split /\t/msx, $line ];
}
close $fh;
ok( @cases > 100, 'reference cases' );

# Given the reference cases, when lp_solve_exact is called, then the status and the objective agree exactly.
my ( $bad, $rows_bad, $steps_bad ) = ( 0, 0, 0 );
for my $v (@cases) {
    my ( $kind, $sense, $n, $m, $c, $a, $rel, $b, $obj ) = @{$v};
    my @c    = split /\ /msx, $c;
    my @a    = split /\ /msx, $a;
    my @r    = split /\ /msx, $rel;
    my @b    = split /\ /msx, $b;
    my $r    = lp_solve_exact( $sense, \@c, \@a, \@r, \@b );
    my $want = $kind eq 'opt' ? 'optimal' : $kind eq 'infeasible' ? 'infeasible' : 'unbounded';
    if ( $r->{status} ne $want ) { $bad++; next }
    next   if $kind ne 'opt';
    $bad++ if $r->{objective} != Math::BigRat->new($obj);

    for my $i ( 0 .. $m - 1 ) {
        my $ax = Math::BigRat->bzero;
        $ax += Math::BigRat->new( $a[ $i * $n + $_ ] ) * $r->{x}[$_] for 0 .. $n - 1;
        my $bi = Math::BigRat->new( $b[$i] );
        my $ok = $r[$i] eq '<=' ? $ax <= $bi : $r[$i] eq '>=' ? $ax >= $bi : $ax == $bi;
        $rows_bad++ if !$ok;
    }
    my $dual = Math::BigRat->bzero;
    $dual += Math::BigRat->new( $b[$_] ) * $r->{dual}[$_] for 0 .. $m - 1;
    $bad++ if $dual != $r->{objective};
    my $calls = 0;
    my $s     = lp_solve_steps( $sense, \@c, \@a, \@r, \@b, sub { $calls++ } );
    $steps_bad++ if $s->{status} ne 'optimal' || $calls < 1 || $s->{pivots} != $r->{pivots};
}
is( $bad,       0, 'status, objective and strong duality agree exactly' );
is( $rows_bad,  0, 'each solution fits each row exactly' );
is( $steps_bad, 0, 'the step form agrees with the plain form' );

# Given the textbook case, when the steps are called, then the callback gets the tableaus and the last has no pivot.
my @seen;
my $r = lp_solve_steps(
    'max',
    [ 3,    5 ],
    [ 1,    0,    0, 2, 3, 2 ],
    [ '<=', '<=', '<=' ],
    [ 4,    12,   18 ],
    sub { push @seen, $_[0] }
);
is( $r->{status},                'optimal',    'steps status' );
is( "$r->{objective}",           '36',         'objective 36' );
is( [ map {"$_"} @{ $r->{x} } ], [ '2', '6' ], 'x' );
is( $seen[-1]{entering},         undef,        'the last tableau has no entering column' );
is( scalar @{ $seen[0]{cells} }, 4,            'rows + 1 rows' );

# Given an invalid input, when a function is called, then it throws the error of the module.
like( dies { lp_solve_exact( 'up',  [1], [1],      ['<='], [1] ) }, qr/sense/,     'sense' );
like( dies { lp_solve_exact( 'max', [],  [],       ['<='], [1] ) }, qr/c:/msx,     'no variables' );
like( dies { lp_solve_exact( 'max', [1], [ 1, 2 ], ['<='], [1] ) }, qr/slice a/,   'length of a' );
like( dies { lp_solve_exact( 'max', [1], [1],      ['<'],  [1] ) }, qr/relations/, 'relation' );
like( dies { lp_solve_exact( 'max', ['x'], [1],    ['<='], [1] ) }, qr/finite/,    'not a number' );
like( dies { lp_solve_steps( 'max', [1], [1], ['<='], [1], 'no' ) }, qr/on_tableau/, 'callback' );

done_testing;
1;
