package main;

use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Carp                       qw(croak);
use Math::RiceMath::FiniteMath ();

my $header = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir, qw(capi include ricemath_finite_math.h) );
skip_all(q{repository checkout required}) if !-e $header;

# Functions of the C header that the Perl module does not have, each with the reason; docs/perl.md names them.
my %MISSING = (
    bond_price     => 'needs a port of the pricing sum of src/bonds.rs',
    bond_yield     => 'needs a port of the yield solver of src/bonds.rs',
    bond_duration  => 'needs a port of the moments of src/bonds.rs',
    lp_solve       => 'exact simplex needs 128-bit fractions; no Perl form yet',
    lp_solve_exact => 'exact simplex needs 128-bit fractions; no Perl form yet',
    lp_solve_steps => 'exact simplex needs 128-bit fractions; no Perl form yet',
);
my %SKIP = map { $_ => 1 } qw(error_kind error_kind_name version);

open my $fh, '<', $header or croak $!;
my @names;
while ( my $line = <$fh> ) {
    next if $line !~ /^int32_t\ rm_finite_(\w+)\(/msx;
    my $name = $1;
    next if $name =~ /_f32\z/msx || $name =~ /_u\z/msx || $name =~ /_propagate/msx || $SKIP{$name};
    push @names, $name;
}
close $fh or croak $!;
ok( @names > 50, 'the header has functions' );

# Given each function of the header, when the module is read, then the function is there or is named with a reason.
my @absent = grep { !Math::RiceMath::FiniteMath->can($_) && !exists $MISSING{$_} } @names;
is( \@absent, [], 'no function of the C header is missing without a reason' );

# Given a listed exception, when the module has the function, then the list is out of date.
my @stale = grep { Math::RiceMath::FiniteMath->can($_) } sort keys %MISSING;
is( \@stale, [], 'no listed exception is in the module' );

done_testing;
