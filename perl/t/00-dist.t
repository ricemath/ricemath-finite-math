package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin    qw($Bin);
use File::Find ();
use version ();
use File::Spec ();

my $root = File::Spec->catdir( $Bin, File::Spec->updir );

sub slurp {
    my ($path) = @_;
    open my $sfh, q{<:raw}, $path or croak "$path: $!";
    local $/ = undef;
    my $data = <$sfh>;
    close $sfh or croak "close: $!";
    return $data;
}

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
my $build_files = qr{\A(?:blib/|pm_to_blib\z|Makefile(?:[.]old)?\z)}msx;
my $meta_files  = qr{\A(?:META|MYMETA)[.](?:yml|json)\z}msx;
delete @on_disk{ grep { m{$build_files}msx || m{$meta_files}msx } keys %on_disk };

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
my $cargo_file = File::Spec->catfile( $root, File::Spec->updir, q{Cargo.toml} );
if ( -e $cargo_file ) {
    open my $cfh, q{<}, $cargo_file or croak "Cargo.toml: $!";
    while (<$cfh>) {
        if (m{^version\s*=\s*"([^"]+)"}msx) { $cargo = $1; last }
    }
    close $cfh or croak "close: $!";
}

ok( lives { require Math::RiceMath::FiniteMath },             'the module loads' );
ok( version::is_strict($Math::RiceMath::FiniteMath::VERSION), q{VERSION is strict} );
if ( defined $cargo ) {
    ( my $v = $Math::RiceMath::FiniteMath::VERSION ) =~ s{\Av}{}msx;
    is( $v, $cargo, q{VERSION equals Cargo.toml} );
}

# Given the repository fixtures, when compared, then each bundled copy is byte-equal.
my $repo_fixtures = File::Spec->catdir( $root, File::Spec->updir, q{tests}, q{fixtures} );
if ( -d $repo_fixtures ) {
    my $bundled = File::Spec->catdir( $root, q{t}, q{fixtures} );
    opendir my $dh, $bundled or croak "fixtures: $!";
    my @names = grep { !m{\A[.]}msx } readdir $dh;
    closedir $dh;
    for my $name ( sort @names ) {
        is( slurp( File::Spec->catfile( $bundled,       $name ) ),
            slurp( File::Spec->catfile( $repo_fixtures, $name ) ),
            "fixture $name is byte-equal"
        );
    }
}

done_testing;

1;
