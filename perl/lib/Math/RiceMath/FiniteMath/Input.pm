package Math::RiceMath::FiniteMath::Input;

use strict;
use warnings;
use Math::RiceMath::FiniteMath::Error ();

our $VERSION = '0.1.0';

use Exporter 'import';
our @EXPORT_OK = qw(
    check_finite check_rate check_non_negative check_positive check_count
    check_dim check_len check_values value is_finite
);

my $E = 'Math::RiceMath::FiniteMath::Error';

sub is_finite {
    my ($v) = @_;
    return defined $v && $v == $v && abs($v) != 9**9**9;
}

sub _invalid {
    my ( $name, $reason ) = @_;
    return "${E}::InvalidInput"->throw( name => $name, reason => $reason );
}

# Rule I1: v is finite.
sub check_finite {
    my ( $name, $v ) = @_;
    return 1 if is_finite($v);
    return _invalid( $name, 'must be finite' );
}

# Rule I2: a rate is finite and greater than -1.
sub check_rate {
    my ( $name, $v ) = @_;
    return 1 if is_finite($v) && $v > -1;
    return _invalid( $name, 'must be finite and greater than -1' );
}

# Rule I3: v is finite and at least 0.
sub check_non_negative {
    my ( $name, $v ) = @_;
    return 1 if is_finite($v) && $v >= 0;
    return _invalid( $name, 'must be finite and at least 0' );
}

# Rule I3: v is finite and greater than 0.
sub check_positive {
    my ( $name, $v ) = @_;
    return 1 if is_finite($v) && $v > 0;
    return _invalid( $name, 'must be finite and greater than 0' );
}

# Rule I4: an integer input is in lo..=hi.
sub check_count {
    my ( $name, $v, $lo, $hi ) = @_;
    return 1 if $v >= $lo && $v <= $hi;
    return _invalid( $name, 'is outside its range' );
}

# Rule I4: a dimension is at least 1.
sub check_dim {
    my ( $name, $n ) = @_;
    return 1 if $n >= 1;
    return _invalid( $name, 'must be at least 1' );
}

# Rule I6: an array ref has the length expected.
sub check_len {
    my ( $name, $s, $expected ) = @_;
    return 1 if @{$s} == $expected;
    return "${E}::LengthMismatch"->throw(
        name     => $name,
        expected => $expected,
        found    => scalar @{$s},
    );
}

# Rules I5 and I1: every value is finite and there are at least `least` values.
sub check_values {
    my ( $name, $s, $least ) = @_;
    return _invalid( $name, 'has too few values' ) if @{$s} < $least;
    return 1 if !grep { !is_finite($_) } @{$s};
    return _invalid( $name, 'must hold only finite values' );
}

# Returns v when it is finite, else throws NoValue.
sub value {
    my ($v) = @_;
    return $v if is_finite($v);
    return "${E}::NoValue"->throw( reason => 'the formula gives no finite value for these inputs' );
}

package Math::RiceMath::FiniteMath::When;

our $VERSION = '0.1.0';

my %NAME = ( End => 0, Begin => 1 );

sub new {
    my ( $class, $variant ) = @_;
    $variant = 'End' if !defined $variant;
    die "unknown When: $variant\n" if !exists $NAME{$variant};
    return bless { variant => $variant }, $class;
}

sub end   { return $_[0]->new('End') }
sub begin { return $_[0]->new('Begin') }

sub variant { return $_[0]{variant} }

# 0 for End, 1 for Begin.
sub factor { return $NAME{ $_[0]{variant} } }

1;

__END__

=head1 NAME

Math::RiceMath::FiniteMath::Input - input checks and the C<When> class

=head1 SYNOPSIS

    use Math::RiceMath::FiniteMath::Input qw(check_rate value);
    check_rate( 'rate', 0.05 );

=head1 DESCRIPTION

Port of C<src/input.rs>. Each check returns 1, or throws an error object of
L<Math::RiceMath::FiniteMath::Error>. C<When> is a hash based class with the
C<variant> field and the C<factor> method.

=head1 FUNCTIONS

=head2 is_finite

True when the value is a number that is not NaN and not infinite.

=head2 check_finite

Rule I1.

=head2 check_rate

Rule I2.

=head2 check_non_negative

Rule I3, at least 0.

=head2 check_positive

Rule I3, greater than 0.

=head2 check_count

Rule I4, an integer in a range.

=head2 check_dim

Rule I4, a dimension of at least 1.

=head2 check_len

Rule I6, the length of an array ref.

=head2 check_values

Rules I5 and I1.

=head2 value

The value, or a C<NoValue> error.

=head1 When

C<new>, C<end>, C<begin>, C<variant> and C<factor>.

=cut
