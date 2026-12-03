package Math::RiceMath::FiniteMath::Absorbing;
use strict;
use warnings;
use Math::RiceMath::FiniteMath::Input  qw(check_dim check_len check_values value);
use Math::RiceMath::FiniteMath::Matrix ();
use Math::RiceMath::FiniteMath::Linsys qw(inverse solve);
use Exporter 'import';
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(fundamental_matrix expected_steps absorption_probabilities);

sub _dimensions {
    my ( $t, $factor, $extra ) = @_;
    check_dim( 't', $t );
    my $n = Math::RiceMath::FiniteMath::Matrix::matrix_length( 't', $t, $t );
    return ( $n, Math::RiceMath::FiniteMath::Matrix::matrix_length( 't', $factor, $n, $extra ) );
}

sub _identity_minus {
    my ( $t, $q ) = @_;
    return [ map { value( ( int( $_ / $t ) == $_ % $t ? 1 : 0 ) - $q->[$_] ) } 0 .. $t * $t - 1 ];
}

sub fundamental_matrix {
    my ( $t, $q, $out, $work ) = @_;
    my ( $n, $wl ) = _dimensions( $t, 2, 0 );
    check_len( @{$_} ) for [ 'q', $q, $n ], [ 'out', $out, $n ], [ 'work', $work, $wl ];
    check_values( 'q', $q, $n );
    my $matrix  = _identity_minus( $t, $q );
    my @scratch = (0) x $n;
    inverse( $t, $matrix, $out, \@scratch );
    @{$work} = ( @{$matrix}, @scratch );
    return;
}

sub expected_steps {
    my ( $t, $q, $out, $work ) = @_;
    my ( $n, $wl ) = _dimensions( $t, 2, $t );
    check_len( @{$_} ) for [ 'q', $q, $n ], [ 'out', $out, $t ], [ 'work', $work, $wl ];
    check_values( 'q', $q, $n );
    my $matrix  = _identity_minus( $t, $q );
    my @scratch = (0) x $n;
    my @ones    = (1) x $t;
    solve( $t, $matrix, \@ones, $out, \@scratch );
    @{$work} = ( @{$matrix}, @scratch, @ones );
    return;
}

sub absorption_probabilities {    ## no critic (Subroutines::ProhibitManyArgs) -- matches the Rust matrix signature
    my ( $t, $a, $q, $r, $out, $work ) = @_;
    check_dim( 't', $t );
    check_dim( 'a', $a );
    my ( $n, $wl ) = _dimensions( $t, 3, 0 );
    my $ol = Math::RiceMath::FiniteMath::Matrix::matrix_length( 'a', $t, $a );
    check_len( @{$_} )
        for [ 'q', $q, $n ], [ 'r', $r, $ol ], [ 'out', $out, $ol ], [ 'work', $work, $wl ];
    check_values( 'q', $q, $n );
    check_values( 'r', $r, $ol );
    my @inv     = (0) x $n;
    my @scratch = (0) x ( 2 * $n );
    fundamental_matrix( $t, $q, \@inv, \@scratch );
    Math::RiceMath::FiniteMath::Matrix::matrix_product( $t, $t, $a, \@inv, $r, $out );
    @{$work} = ( @inv, @scratch );
    return;
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteMath::Absorbing - absorbing Markov chains

=head1 FUNCTIONS

C<fundamental_matrix(t, q, out, work)> writes C<(I-Q)^-1>; C<q> and C<out> have C<t*t> entries,
scratch C<2*t*t>. C<expected_steps(t, q, out, work)> solves C<(I-Q)x=1>; output has C<t> entries,
scratch C<2*t*t+t>. C<absorption_probabilities(t, a, q, r, out, work)> writes C<(I-Q)^-1 R>; C<r>
and C<out> have C<t*a> entries, scratch C<3*t*t>. State counts are positive. All buffers are row-
major array refs with exact lengths; inputs must be finite. The caller supplies valid transient
blocks; stochasticity is not checked. Output and scratch contents are ignored. Throws
C<InvalidInput>, C<LengthMismatch>, C<Singular> or C<NoValue>.

=cut
