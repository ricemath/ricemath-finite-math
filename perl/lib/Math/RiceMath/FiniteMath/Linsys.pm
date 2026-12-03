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
    my ( $n, $a, $k ) = @_;
    my $pivot = $k;
    for my $i ( $k + 1 .. $n - 1 ) {
        $pivot = $i if abs( $a->[ $i * $n + $k ] ) > abs( $a->[ $pivot * $n + $k ] );
    }
    return $pivot;
}

# Subtract multiples of row k from the rows below it, on the matrix and every right-hand side.
sub _clear_below {
    my ( $n, $a, $rhs, $cols, $k, $p ) = @_;
    for my $i ( $k + 1 .. $n - 1 ) {
        my $factor = $a->[ $i * $n + $k ] / $p;
        $a->[ $i * $n + $k ] = 0;
        for my $j ( $k + 1 .. $n - 1 ) {
            $a->[ $i * $n + $j ] = value( $a->[ $i * $n + $j ] - $factor * $a->[ $k * $n + $j ] );
        }
        for my $j ( 0 .. $cols - 1 ) {
            $rhs->[ $i * $cols + $j ]
                = value( $rhs->[ $i * $cols + $j ] - $factor * $rhs->[ $k * $cols + $j ] );
        }
    }
    return;
}

sub _swap_rows {
    my ( $n, $a, $rhs, $cols, $k, $pivot ) = @_;
    for my $j ( 0 .. $n - 1 ) {
        @{$a}[ $k * $n + $j, $pivot * $n + $j ] = @{$a}[ $pivot * $n + $j, $k * $n + $j ];
    }
    for my $j ( 0 .. $cols - 1 ) {
        @{$rhs}[ $k * $cols + $j, $pivot * $cols + $j ]
            = @{$rhs}[ $pivot * $cols + $j, $k * $cols + $j ];
    }
    return;
}

# Applies each row operation to the matrix and to all right-hand sides.
sub _eliminate {
    my ( $n, $a, $rhs, $cols, $singular_check ) = @_;
    my $max = 0;
    for my $v ( @{$a} ) { $max = abs $v if abs $v > $max }
    my $threshold = ( $n * $EPSILON ) * $max;
    my $det       = 1;
    for my $k ( 0 .. $n - 1 ) {
        my $pivot = _pivot_row( $n, $a, $k );
        my $p     = $a->[ $pivot * $n + $k ];
        Math::RiceMath::FiniteMath::Error::Singular->throw if $singular_check && abs $p <= $threshold;
        return 0 if $p == 0;
        if ( $pivot != $k ) {
            _swap_rows( $n, $a, $rhs, $cols, $k, $pivot );
            $det = -$det;
        }
        $det = $det * $p if !$singular_check;
        _clear_below( $n, $a, $rhs, $cols, $k, $p );
    }
    return $det;
}

sub _back_substitute {
    my ( $n, $a, $rhs, $cols ) = @_;
    for my $i ( reverse 0 .. $n - 1 ) {
        for my $j ( 0 .. $cols - 1 ) {
            my $v = $rhs->[ $i * $cols + $j ];
            for my $k ( $i + 1 .. $n - 1 ) {
                $v = $v - $a->[ $i * $n + $k ] * $rhs->[ $k * $cols + $j ];
            }
            $rhs->[ $i * $cols + $j ] = value( $v / $a->[ $i * $n + $i ] );
        }
    }
    return;
}

sub determinant {
    my ( $n, $a, $work ) = @_;
    my $size = _dimension($n);
    check_len( "a",    $a,    $size );
    check_len( "work", $work, $size );
    check_values( "a", $a, $size );
    @{$work} = @{$a};
    return value( _eliminate( $n, $work, [], 0, 0 ) );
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
    _eliminate( $n, $work, $x, 1, 1 );
    _back_substitute( $n, $work, $x, 1 );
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
    @{$out}  = (0) x $size;
    $out->[ $_ * $n + $_ ] = 1 for 0 .. $n - 1;
    _eliminate( $n, $work, $out, $n, 1 );
    _back_substitute( $n, $work, $out, $n );
    return;
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteMath::Linsys - determinant, linear solve and inverse

=head1 FUNCTIONS

Matrices are array refs in row-major order. The caller gives the output and work
array refs with the exact length; they are overwritten. Elimination uses partial
pivoting. Throws C<InvalidInput>, C<LengthMismatch>, C<Singular> or C<NoValue>.

=head2 determinant(n, a, work)

Returns the determinant of the C<n * n> matrix C<a>. C<work> has C<n * n> values.

=head2 solve(n, a, b, x, work)

Solves C<a x = b>; the solution goes into C<x> (C<n> values).

=head2 inverse(n, a, out, work)

Writes the inverse of C<a> into C<out>. A singular matrix throws C<Singular>.

=cut
