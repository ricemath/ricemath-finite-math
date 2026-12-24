package Math::RiceMath::FiniteMath::Uncertain;
use strict;
use warnings;
use Carp ();
use POSIX        qw(log1p expm1);
use Scalar::Util qw(blessed);
use Math::RiceMath::FiniteMath::Error ();
use Exporter "import";
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(is_gateway run dlog1p dexpm1 dexp dlog);

my $E   = 'Math::RiceMath::FiniteMath::Error';
my $INF = 9**9**9;

# ---- forward-mode dual numbers: [value, gradient...] -----------------------------------------
package Math::RiceMath::FiniteMath::Uncertain::Dual;    ## no critic (Modules::ProhibitMultiplePackages) -- private helper class
use overload
    '+'    => \&_add,
    '-'    => \&_sub,
    '*'    => \&_mul,
    '/'    => \&_div,
    'neg'  => sub { _new( -$_[0][0], map { -$_ } @{ $_[0] }[ 1 .. $#{ $_[0] } ] ) },
    '0+'   => sub { $_[0][0] },
    'bool' => sub { 1 },
    '""'   => sub { $_[0][0] };

sub _new { my @v = @_; return bless [@v], __PACKAGE__ }

sub lift {
    my ( $v, $n, $i ) = @_;
    my @g = (0) x $n;
    $g[$i] = 1 if defined $i;
    return _new( $v, @g );
}

sub _pair {
    my ( $x, $y ) = @_;
    my $like = ref $x ? $x : $y;
    my $z    = [ 0, (0) x ( @{$like} - 1 ) ];
    $x = bless [ $x, @{$z}[ 1 .. $#{$z} ] ], __PACKAGE__ unless ref $x;
    $y = bless [ $y, @{$z}[ 1 .. $#{$z} ] ], __PACKAGE__ unless ref $y;
    return ( $x, $y );
}

sub _add {
    my ( $a, $b ) = _pair( @_[ 0, 1 ] );
    return _new( map { $a->[$_] + $b->[$_] } 0 .. $#{$a} );
}

sub _sub {
    my ( $x, $y, $swap ) = @_;
    ( $x, $y ) = ( $y, $x ) if $swap;
    my ( $a, $b ) = _pair( $x, $y );
    return _new( map { $a->[$_] - $b->[$_] } 0 .. $#{$a} );
}

sub _mul {
    my ( $a, $b ) = _pair( @_[ 0, 1 ] );
    return _new( $a->[0] * $b->[0], map { $a->[0] * $b->[$_] + $a->[$_] * $b->[0] } 1 .. $#{$a} );
}

sub _div {
    my ( $x, $y, $swap ) = @_;
    ( $x, $y ) = ( $y, $x ) if $swap;
    my ( $a, $b ) = _pair( $x, $y );
    my $q = $a->[0] / $b->[0];
    return _new( $q, map { ( $a->[$_] - $q * $b->[$_] ) / $b->[0] } 1 .. $#{$a} );
}

sub chain {    # f(x) with value fv and derivative fd
    my ( $x, $fv, $fd ) = @_;
    return _new( $fv, map { $fd * $x->[$_] } 1 .. $#{$x} );
}

package Math::RiceMath::FiniteMath::Uncertain;    ## no critic (Modules::ProhibitMultiplePackages)

sub dexp {
    my ($x) = @_;
    return exp($x) unless ref $x;
    my $e = exp( $x->[0] );
    return Math::RiceMath::FiniteMath::Uncertain::Dual::chain( $x, $e, $e );
}

sub dlog {
    my ($x) = @_;
    return log($x) unless ref $x;
    return Math::RiceMath::FiniteMath::Uncertain::Dual::chain( $x, log( $x->[0] ), 1 / $x->[0] );
}

sub dlog1p {
    my ($x) = @_;
    return log1p($x) unless ref $x;
    return Math::RiceMath::FiniteMath::Uncertain::Dual::chain( $x, log1p( $x->[0] ), 1 / ( 1 + $x->[0] ) );
}

sub dexpm1 {
    my ($x) = @_;
    return expm1($x) unless ref $x;
    return Math::RiceMath::FiniteMath::Uncertain::Dual::chain( $x, expm1( $x->[0] ), exp( $x->[0] ) );
}

# True when an argument is a measured hash or a RiceMath Uncertain object. A When selector is not.
sub is_gateway {
    for my $a (@_) {
        next unless ref $a;
        return 1 if ref $a eq 'HASH';
        return 1 if blessed($a) && ref($a) =~ m{Uncertain}msx;
    }
    return 0;
}

sub _bad {
    my ( $name, $reason ) = @_;
    return "${E}::InvalidInput"->throw( name => $name, reason => $reason );
}

# spec: names (real inputs), pos (argument index of each), limits (code: raw args -> {name => [at, strict]}),
#       poles ({name => value}), formula (code: dual real inputs, raw args -> dual).
sub run {
    my ( $plain, $spec, @args ) = @_;
    my ( @x, @u );
    my $n = @{ $spec->{names} };
    for my $k ( 0 .. $n - 1 ) {
        my ( $name, $i ) = ( $spec->{names}[$k], $spec->{pos}[$k] );
        my $a = $args[$i];
        if ( blessed($a) && ref($a) =~ m{Uncertain}msx ) {
            _bad( $name,
                'a RiceMath Uncertain object is not accepted because its correlations would be lost; pass { value => ..., std_dev => ... } and use the returned gradient' );
        }
        if ( ref $a eq 'HASH' ) {
            my %extra = %{$a};
            delete @extra{qw(value std_dev)};
            _bad( $name, 'a measured input has only the keys value and std_dev' ) if %extra;
            _bad( $name, 'a measured input needs a value' ) unless defined $a->{value};
            my $s = $a->{std_dev};
            _bad( "std_dev of $name", 'std_dev is negative, infinite or NaN' )
                if !defined $s || ref $s || $s != $s || $s < 0 || $s == $INF;
            ( $x[$k], $u[$k], $args[$i] ) = ( $a->{value}, $s, $a->{value} );
        }
        else {
            ( $x[$k], $u[$k] ) = ( $a, 0 );
        }
    }
    my $value = $plain->(@args);    # the core checks and the plain bits
    my @d     = map { Math::RiceMath::FiniteMath::Uncertain::Dual::lift( $x[$_], $n, $_ ) } 0 .. $n - 1;
    my $out   = $spec->{formula}->( \@d, \@args );
    my @g     = map { $out->[ $_ + 1 ] } 0 .. $n - 1;
    my $var   = 0;
    for my $k ( 0 .. $n - 1 ) {
        next if $u[$k] <= 0;
        if ( $g[$k] != $g[$k] || abs( $g[$k] ) == $INF ) {
            return "${E}::NoValue"->throw( reason => "unavailable: gradient of $spec->{names}[$k] is not finite" );
        }
        $var += ( $g[$k] * $u[$k] )**2;
    }
    my $warning;
    my $lim = $spec->{limits} ? $spec->{limits}->(@args) : {};
    for my $k ( 0 .. $n - 1 ) {
        next if $u[$k] <= 0;
        my $name = $spec->{names}[$k];
        my $lo   = $x[$k] - 2 * $u[$k];
        my $l    = $lim->{$name};
        if ( $l && ( $lo < $l->[0] || ( $l->[1] && $lo <= $l->[0] ) ) ) { $warning = $name; last }
        my $p = $spec->{poles} && $spec->{poles}{$name};
        if ( defined $p && abs( $x[$k] - $p ) <= 2 * $u[$k] ) { $warning = $name; last }
    }
    Carp::carp("near_limit: $warning") if defined $warning;
    return {
        value    => $value,
        std_dev  => sqrt($var),
        gradient => \@g,
        ( defined $warning ? ( warning => "near_limit: $warning" ) : () ),
    };
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteMath::Uncertain - measured inputs for the plain functions

=head1 DESCRIPTION

Internal gateway. A plain function calls it only when an argument is a hash reference
C<< { value => ..., std_dev => ... } >>. See L<Math::RiceMath::FiniteMath/MEASURED INPUTS>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.
