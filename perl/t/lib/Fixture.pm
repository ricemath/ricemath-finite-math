package Fixture;

use strict;
use warnings;
use Carp qw(croak);

our $VERSION = '0.1.0';

use Exporter 'import';
our @EXPORT_OK = qw(read_fixture parse_num parse_list within_o within_x);

# A number of a fixture field: nan and inf parse; '-' is undef.
sub parse_num {
    my ($f) = @_;
    return if !defined $f || $f eq q{-};
    return 9**9**9      if $f =~ m{\A\+?inf(?:inity)?\z}imsx;
    return -9**9**9     if $f =~ m{\A-inf(?:inity)?\z}imsx;
    return 9**9**9 / 9**9**9 if $f =~ m{\A[+-]?nan\z}imsx;
    croak "bad number '$f'" if $f !~ m{\A[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?\z}imsx;
    return 0 + $f;
}

sub parse_list {
    my ($f) = @_;
    return if !defined $f || $f eq q{-};
    return [ map { parse_num($_) } split /,/msx, $f ];
}

# Reads a fixture file; gives the rows as hash refs (fields by column name).
sub read_fixture {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my ( @columns, @rows );
    while ( my $line = <$fh> ) {
        chomp $line;
        next if $line =~ m{\A\#}msx || $line eq q{};
        my @f = split /\t/msx, $line, -1;
        if ( !@columns ) { @columns = @f; next }
        my %row;
        @row{@columns} = map { $_ eq q{-} ? undef : $_ } @f;
        push @rows, \%row;
    }
    close $fh or croak "close: $!";
    return \@rows;
}

# The route O check: |y - o| <= k * eps * scale.
sub within_o {
    my ( $y, $o, $k, $eps, $scale ) = @_;
    return abs( $y - $o ) <= $k * $eps * $scale;
}

# The route X check: |y - x| <= k * eps * scale + |x - o|.
sub within_x {
    my ( $y, $o, $x, $k, $eps, $scale ) = @_;
    return abs( $y - $x ) <= $k * $eps * $scale + abs( $x - $o );
}

1;

__END__

=head1 NAME

Fixture - reader of the fixture files and the tolerance checks of the tests

=head1 SYNOPSIS

    use Fixture qw(read_fixture within_o);
    my $rows = read_fixture('tests/fixtures/finite.tsv');

=head1 DESCRIPTION

Skips C<#> lines, takes the first other line as the column names, splits
tab fields and gives each row as a hash ref. A C<-> field is undef.

=head1 FUNCTIONS

=head2 read_fixture

Reads a file and gives an array ref of rows.

=head2 parse_num

Parses one number; C<nan> and C<inf> parse.

=head2 parse_list

Parses a comma list into an array ref.

=head2 within_o

The route O check.

=head2 within_x

The route X check.

=cut
