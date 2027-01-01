package main;

use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Carp                       qw(croak);
use Math::RiceMath::FiniteMath ();

my $header = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir,
    qw(capi include ricemath_finite_math.h) );
skip_all(q{repository checkout required}) if !-e $header;

# Functions of the C header that the Perl module does not have, each with the reason; docs/perl.md names them.
my %MISSING = (
    (   map {
            $_ =>
                'It gives a record of several results; the single functions that it joins are in this language.'
        } qw(loan_summary loan_compare extra_payment_effect savings_goal)
    ),
    lp_solve =>
        'the float form is not offered; lp_solve_exact takes decimal text and gives exact Math::BigRat fractions, which has no rounding',
);
my $code_reason
    = 'Pure Perl calls return values or throw typed exception objects; there are no packed C error codes or numeric ABI statuses to decode.';
@MISSING{qw(error_kind error_kind_name status_name)} = ($code_reason) x 3;
my %SKIP = map { $_ => 1 } qw(version);

# Given the eight assigned gaps, when coverage is documented, then each has its Perl reason.
my $coverage = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir,
    qw(docs language-coverage.md) );
open my $coverage_fh, '<', $coverage or croak $!;
my %documented;
while ( my $line = <$coverage_fh> ) {
    my ( $name, $reason ) = $line =~ /\A\|\ perl\ \|\ (\w+)\ \|\ (.*?)\ \|\s*\z/msx;
    $documented{$name} = $reason if defined $name;
}
close $coverage_fh or croak $!;
for my $name ( sort keys %MISSING ) {
    is( $documented{"finite_$name"}, $MISSING{$name}, "$name has its documented reason" );
}
ok( Math::RiceMath::FiniteMath::Error->can('kind'), 'exceptions expose the variant name' );

open my $fh, '<', $header or croak $!;
my @names;
while ( my $line = <$fh> ) {
    my ($name) = $line =~ /^(?:int32_t\ |const\ char\ \*)rm_finite_(\w+)\(/msx;
    next if !defined $name;

    # The forms of this language for _ratio and _i64 come with its own task.
    next
        if $name =~ /_f32\z/msx
        || $name =~ /_(?:ratio|i64)\z/msx
        || $name =~ /_u\z/msx
        || $name =~ /_propagate/msx
        || $SKIP{$name};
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
1;
