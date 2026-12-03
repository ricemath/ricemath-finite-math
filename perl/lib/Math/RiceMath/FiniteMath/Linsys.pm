package Math::RiceMath::FiniteMath::Linsys;
use strict;
use warnings;
use Math::RiceMath::FiniteMath::Error ();
use Math::RiceMath::FiniteMath::Input qw(check_dim check_len check_values value);
use Exporter "import";
our $VERSION   = "0.1.0";
our @EXPORT_OK = qw(determinant solve inverse);

my $EPSILON = 2**-52;

# Returns n*n; n*n must fit in the 64-bit usize of the Rust code.
sub _dimension {
    my ($n) = @_;
    check_dim( "n", $n );
    Math::RiceMath::FiniteMath::Error::InvalidInput->throw(
        name   => "n",
        reason => "matrix size overflows usize"
    ) if $n >= 2**32;
    return $n * $n;
}

sub _pivot_row {
    my ( $n, $w, $m, $k ) = @_;
    my $pivot = $k;
    for my $i ( $k + 1 .. $n - 1 ) {
        $pivot = $i if abs( $m->[ $i * $w + $k ] ) > abs( $m->[ $pivot * $w + $k ] );
    }
    return $pivot;
}

# Row operations act on the augmented rows [matrix | right-hand sides] of width w.
sub _eliminate {
    my ( $n, $w, $m, $singular_check ) = @_;
    my $max = 0;
    for my $i ( 0 .. $n - 1 ) {
        for my $v ( @{$m}[ $i * $w .. $i * $w + $n - 1 ] ) { $max = abs $v if abs $v > $max }
    }
    my $threshold = ( $n * $EPSILON ) * $max;
    my $det       = 1;
    for my $k ( 0 .. $n - 1 ) {
        my $pivot = _pivot_row( $n, $w, $m, $k );
        my $p     = $m->[ $pivot * $w + $k ];
        Math::RiceMath::FiniteMath::Error::Singular->throw if $singular_check && abs $p <= $threshold;
        return 0 if $p == 0;
        if ( $pivot != $k ) {
            @{$m}[ $k * $w .. $k * $w + $w - 1, $pivot * $w .. $pivot * $w + $w - 1 ]
                = @{$m}[ $pivot * $w .. $pivot * $w + $w - 1, $k * $w .. $k * $w + $w - 1 ];
            $det = -$det;
        }
        $det = $det * $p if !$singular_check;
        for my $i ( $k + 1 .. $n - 1 ) {
            my $factor = $m->[ $i * $w + $k ] / $p;
            $m->[ $i * $w + $k ] = 0;
            for my $j ( $k + 1 .. $w - 1 ) {
                $m->[ $i * $w + $j ] = value( $m->[ $i * $w + $j ] - $factor * $m->[ $k * $w + $j ] );
            }
        }
    }
    return $det;
}

# Solves in place for the right-hand sides (columns n..w-1) and copies them to $out.
sub _back_substitute {
    my ( $n, $w, $m, $out ) = @_;
    my $cols = $w - $n;
    for my $i ( reverse 0 .. $n - 1 ) {
        for my $j ( $n .. $w - 1 ) {
            my $v = $m->[ $i * $w + $j ];
            for my $k ( $i + 1 .. $n - 1 ) { $v = $v - $m->[ $i * $w + $k ] * $m->[ $k * $w + $j ] }
            $m->[ $i * $w + $j ] = value( $v / $m->[ $i * $w + $i ] );
            $out->[ $i * $cols + $j - $n ] = $m->[ $i * $w + $j ];
        }
    }
    return;
}

# Builds the augmented rows from matrix a and the row-major right-hand sides rhs.
sub _augment {
    my ( $n, $a, $rhs ) = @_;
    my $cols = $n ? @{$rhs} / $n : 0;
    return [ map { ( @{$a}[ $_ * $n .. $_ * $n + $n - 1 ], @{$rhs}[ $_ * $cols .. $_ * $cols + $cols - 1 ] ) }
            0 .. $n - 1 ];
}

sub determinant {
    my ( $n, $a, $work ) = @_;
    my $size = _dimension($n);
    check_len( "a",    $a,    $size );
    check_len( "work", $work, $size );
    check_values( "a", $a, $size );
    @{$work} = @{$a};
    return value( _eliminate( $n, $n, $work, 0 ) );
}

sub solve {
    my ( $n, $a, $b, $x, $work ) = @_;
    my $size = _dimension($n);
    check_len( "a",    $a,    $size );
    check_len( "work", $work, $size );
    check_len( "b",    $b,    $n );
    check_len( "x",    $x,    $n );
    check_values( "a", $a, $size );
    check_values( "b", $b, $n );
    @{$work} = @{$a};
    @{$x}    = @{$b};
    my $m = _augment( $n, $a, $b );
    _eliminate( $n, $n + 1, $m, 1 );
    _back_substitute( $n, $n + 1, $m, $x );
    return;
}

sub inverse {
    my ( $n, $a, $out, $work ) = @_;
    my $size = _dimension($n);
    check_len( "a",    $a,    $size );
    check_len( "out",  $out,  $size );
    check_len( "work", $work, $size );
    check_values( "a", $a, $size );
    @{$work} = @{$a};
    my @id = (0) x $size;
    $id[ $_ * $n + $_ ] = 1 for 0 .. $n - 1;
    my $m = _augment( $n, $a, \@id );
    _eliminate( $n, 2 * $n, $m, 1 );
    _back_substitute( $n, 2 * $n, $m, $out );
    return;
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteMath::Linsys - determinant, linear solve and inverse

=head1 FUNCTIONS

Matrices are row-major array refs; output and work refs have the exact length and
are overwritten. Throws C<InvalidInput>, C<LengthMismatch>, C<Singular> or C<NoValue>.
C<determinant(n, a, work)> returns the determinant, C<solve(n, a, b, x, work)> puts
the solution of C<a x = b> into C<x>, and C<inverse(n, a, out, work)> writes the inverse.

=cut
