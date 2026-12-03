package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin    qw($Bin);
use File::Find ();
use File::Spec ();

my $root = File::Spec->catdir( $Bin, File::Spec->updir );

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gmsx;
            $on_disk{$rel} = 1;
        },
    },
    $root
);
delete @on_disk{ grep {m{^(?:blib|pm_to_blib|Makefile$|MYMETA)}msx} keys %on_disk };

open my $fh, '<', "$root/MANIFEST" or croak "MANIFEST: $!";
my %listed;
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line eq q{};
    $listed{$line} = 1;
}
close $fh or croak "close: $!";

is( [ grep { !$listed{$_} } sort keys %on_disk ],  [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !-e "$root/$_" } sort keys %listed ], [], 'every MANIFEST line exists' );

my $cargo;
open my $cfh, '<', "$root/../Cargo.toml" or croak "Cargo.toml: $!";
while (<$cfh>) {
    if (m{^version\s*=\s*"([^"]+)"}msx) { $cargo = $1; last }
}
close $cfh or croak "close: $!";

ok( lives { require Math::RiceMath::FiniteMath }, 'the module loads' );
is( $Math::RiceMath::FiniteMath::VERSION, $cargo, 'VERSION equals Cargo.toml' );

done_testing;

1;
