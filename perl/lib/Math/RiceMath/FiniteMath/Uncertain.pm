package Math::RiceMath::FiniteMath::Uncertain;
use strict;
use warnings;
use Carp                              ();
use POSIX                             qw(log1p expm1);
use Scalar::Util                      qw(blessed);
use Math::RiceMath::FiniteMath::Error ();
use Exporter "import";
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(is_gateway run dlog1p dexpm1 dexp dlog);

my $E   = 'Math::RiceMath::FiniteMath::Error';
my $INF = 9**9**9;

# ---- forward-mode dual numbers: [value, gradient...] -----------------------------------------
package Math::RiceMath::FiniteMath::Uncertain::Dual;    ## no critic (Modules::ProhibitMultiplePackages) -- private helper class
use overload
    '+'   => \&_add,
    '-'   => \&_sub,
    '*'   => \&_mul,
    '/'   => \&_div,
    'neg' => sub {
    _new( -$_[0][0], map { -$_ } @{ $_[0] }[ 1 .. $#{ $_[0] } ] );
    },
    '0+'   => sub { $_[0][0] },
    'bool' => sub {1},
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

sub _add {    ## no critic (Subroutines::RequireArgUnpacking) -- operator callback reads its slots by index
    my ( $a, $b ) = _pair( @_[ 0, 1 ] );
    return _new( map { $a->[$_] + $b->[$_] } 0 .. $#{$a} );
}

sub _sub {
    my ( $x, $y, $swap ) = @_;
    ( $x, $y ) = ( $y, $x ) if $swap;
    my ( $a, $b ) = _pair( $x, $y );
    return _new( map { $a->[$_] - $b->[$_] } 0 .. $#{$a} );
}

sub _mul {    ## no critic (Subroutines::RequireArgUnpacking) -- operator callback reads its slots by index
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

package Math::RiceMath::FiniteMath::Uncertain;    ## no critic (Modules::ProhibitMultiplePackages) -- second class shares the file with its dual helper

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
    return Math::RiceMath::FiniteMath::Uncertain::Dual::chain(
        $x,
        log1p( $x->[0] ),
        1 / ( 1 + $x->[0] )
    );
}

sub dexpm1 {
    my ($x) = @_;
    return expm1($x) unless ref $x;
    return Math::RiceMath::FiniteMath::Uncertain::Dual::chain( $x, expm1( $x->[0] ),
        exp( $x->[0] ) );
}

# True when an argument is a measured hash or a RiceMath Uncertain object. A When selector is not.
sub is_gateway {    ## no critic (Subroutines::RequireArgUnpacking) -- scans the raw call arguments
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
sub run {    ## no critic (Subroutines::ProhibitExcessComplexity) -- one linear pass over the owner rules
    my ( $plain, $spec, @args ) = @_;
    my ( @x, @u );
    my $n = @{ $spec->{names} };
    for my $k ( 0 .. $n - 1 ) {
        my ( $name, $i ) = ( $spec->{names}[$k], $spec->{pos}[$k] );
        my $a = $args[$i];
        if ( blessed($a) && ref($a) =~ m{Uncertain}msx ) {
            _bad( $name,
                'a RiceMath Uncertain object is not accepted because its correlations would be lost; pass { value => ..., std_dev => ... } and use the returned gradient'
            );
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
    my @d = map { Math::RiceMath::FiniteMath::Uncertain::Dual::lift( $x[$_], $n, $_ ) } 0 .. $n - 1;
    my $out = $spec->{formula}->( \@d, \@args );
    my @g   = map { $out->[ $_ + 1 ] } 0 .. $n - 1;
    my $var = 0;
    for my $k ( 0 .. $n - 1 ) {
        next if $u[$k] <= 0;
        if ( $g[$k] != $g[$k] || abs( $g[$k] ) == $INF ) {
            return
                "${E}::NoValue"
                ->throw( reason => "unavailable: gradient of $spec->{names}[$k] is not finite" );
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

# ---- the in-scope functions of Interest and Tvm ------------------------------------------------
# At rate 0 the formulas of Tvm change branch; the gradient there is the one-sided limit.
my %SPEC;

# Dual helpers of the loan forms.
sub _loan_spec {
    my ($minus) = @_;
    return (
        names   => [qw(rate principal)],
        pos     => [ 0, 2 ],
        limits  => sub { return { rate => [ -1, 1 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my ( $r, $p ) = @{$d};
            my $n = $a->[1];
            my $out;
            if ( $r->[0] == 0 ) {
                $out = $p * 1;
                $out->[1] = $p->[0] * ( $n + 1 ) / 2;
            }
            else {
                $out = $n * $p * $r / -dexpm1( -$n * dlog1p($r) );
            }
            return $minus ? $out - $p : $out;
        },
    );
}

sub _ipmt_dual {
    my ( $d, $per, $when ) = @_;
    my ( $r, $n, $pv, $fv ) = @{$d};
    my $begin = $when->variant eq 'Begin';
    return $r * 0 if $per == 1 && $begin;
    if ( $r->[0] == 0 ) {
        my $out = $r * 0;
        $out->[1] = $fv->[0] * ( $per - 1 ) / $n->[0] - $pv->[0] * ( $n->[0] - $per + 1 ) / $n->[0];
        return $out;
    }
    my $l       = dlog1p($r);
    my $x       = $n * $l;
    my $s       = ( $per - 1 ) * $l;
    my $den     = -dexpm1( -$x );
    my $e       = ( $per - 1 - $n ) * $l;
    my $present = -dexpm1($e) / $den;
    my $future  = dexp($e) * -dexpm1( -$s ) / $den;
    my $i       = $r * ( $fv * $future - $pv * $present );
    return $begin ? $i / ( 1 + $r ) : $i;
}

sub _ppmt_dual {
    my ( $d, $per, $when ) = @_;
    my ( $r, $n, $pv, $fv ) = @{$d};
    my $begin = $when->variant eq 'Begin';
    if ( $r->[0] == 0 || ( $begin && $per == 1 ) ) {
        return $SPEC{pmt}{formula}->( [ $r, $n, $pv, $fv ], [ 0, 0, 0, 0, $when ] );
    }
    my $l      = dlog1p($r);
    my $factor = $r * dexp( ( $per - 1 - $n ) * $l ) / -dexpm1( -( $n * $l ) );
    my $p      = -$pv * $factor - $fv * $factor;
    return $begin ? $p / ( 1 + $r ) : $p;
}

%SPEC = (
    simple_interest => {
        names   => [qw(principal rate time)],
        pos     => [ 0, 1, 2 ],
        limits  => sub { return { time => [ 0, 0 ] } },
        formula => sub { my ($d) = @_; return $d->[0] * $d->[1] * $d->[2] },
    },
    compound_amount => {
        names   => [qw(principal annual_rate years)],
        pos     => [ 0, 1, 3 ],
        limits  => sub { return { annual_rate => [ -$_[2], 1 ], years => [ 0, 0 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my $m = $a->[2];
            return $d->[0] * dexp( $m * $d->[2] * dlog1p( $d->[1] / $m ) );
        },
    },
    continuous_amount => {
        names   => [qw(principal annual_rate years)],
        pos     => [ 0, 1, 2 ],
        limits  => sub { return { years => [ 0, 0 ] } },
        formula => sub { my ($d) = @_; return $d->[0] * dexp( $d->[1] * $d->[2] ) },
    },
    effective_rate => {
        names   => ['nominal_rate'],
        pos     => [0],
        limits  => sub { return { nominal_rate => [ -$_[1], 1 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my $m = $a->[1];
            return dexpm1( $m * dlog1p( $d->[0] / $m ) );
        },
    },
    nominal_rate => {
        names   => ['effective_rate'],
        pos     => [0],
        limits  => sub { return { effective_rate => [ -1, 1 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my $m = $a->[1];
            return $m * dexpm1( dlog1p( $d->[0] ) / $m );
        },
    },
    time_to_multiple => {
        names   => [qw(rate multiple)],
        pos     => [ 0, 1 ],
        limits  => sub { return { rate => [ -1, 1 ], multiple => [ 0, 1 ] } },
        poles   => { rate => 0 },
        formula => sub { my ($d) = @_; return dlog( $d->[1] ) / dlog1p( $d->[0] ) },
    },
    fv => {
        names   => [qw(rate nper pmt pv)],
        pos     => [ 0, 1, 2, 3 ],
        limits  => sub { return { rate => [ -1, 1 ], nper => [ 0, 0 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my ( $r, $n, $p, $v ) = @{$d};
            my $w = $a->[4]->factor;
            if ( $r->[0] == 0 ) {
                my $out = -( $v + $p * $n );
                $out->[1] = -( $v->[0] * $n->[0]
                        + $p->[0] * ( $w * $n->[0] + $n->[0] * ( $n->[0] - 1 ) / 2 ) );
                return $out;
            }
            my $c = 1 + $r * $w;
            my $x = $n * dlog1p($r);
            return -( $v * dexp($x) + $p * $c * ( dexpm1($x) / $r ) );
        },
    },
    pv => {
        names   => [qw(rate nper pmt fv)],
        pos     => [ 0, 1, 2, 3 ],
        limits  => sub { return { rate => [ -1, 1 ], nper => [ 0, 0 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my ( $r, $n, $p, $f ) = @{$d};
            my $w = $a->[4]->factor;
            if ( $r->[0] == 0 ) {
                my $out = -( $f + $p * $n );
                $out->[1] = $n->[0] * $f->[0]
                    + $p->[0] * ( $n->[0] * ( $n->[0] + 1 ) / 2 - $w * $n->[0] );
                return $out;
            }
            my $c = 1 + $r * $w;
            my $x = $n * dlog1p($r);
            return -( $f * dexp( -$x ) ) + $p * $c * ( dexpm1( -$x ) / $r );
        },
    },
    pmt => {
        names   => [qw(rate nper pv fv)],
        pos     => [ 0, 1, 2, 3 ],
        limits  => sub { return { rate => [ -1, 1 ], nper => [ 0, 1 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my ( $r, $n, $v, $f ) = @{$d};
            my $w = $a->[4]->factor;
            if ( $r->[0] == 0 ) {
                my $out = -( $f + $v ) / $n;
                $out->[1]
                    = -$v->[0] + ( $f->[0] + $v->[0] ) * ( $w + ( $n->[0] - 1 ) / 2 ) / $n->[0];
                return $out;
            }
            my $c = 1 + $r * $w;
            my $x = $n * dlog1p($r);
            return -( $f * dexp( -$x ) + $v ) * $r / ( $c * -dexpm1( -$x ) );
        },
    },
    annuity_pv => {
        names   => [qw(rate nper payment)],
        pos     => [ 0, 1, 2 ],
        limits  => sub { return { rate => [ -1, 1 ], nper => [ 0, 0 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my ( $r, $n, $p ) = @{$d};
            my $w = $a->[3]->factor;
            if ( $r->[0] == 0 ) {
                my $out = $p * $n;
                $out->[1] = $p->[0] * ( $n->[0] * $w - $n->[0] * ( $n->[0] + 1 ) / 2 );
                return $out;
            }
            my $c = 1 + $r * $w;
            return $p * $c * ( -dexpm1( -$n * dlog1p($r) ) / $r );
        },
    },
    annuity_fv => {
        names   => [qw(rate nper payment)],
        pos     => [ 0, 1, 2 ],
        limits  => sub { return { rate => [ -1, 1 ], nper => [ 0, 0 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my ( $r, $n, $p ) = @{$d};
            my $w = $a->[3]->factor;
            if ( $r->[0] == 0 ) {
                my $out = $p * $n;
                $out->[1] = $p->[0] * ( $n->[0] * $w + $n->[0] * ( $n->[0] - 1 ) / 2 );
                return $out;
            }
            my $c = 1 + $r * $w;
            return $p * $c * ( dexpm1( $n * dlog1p($r) ) / $r );
        },
    },
    perpetuity => {
        names   => [qw(rate payment)],
        pos     => [ 0, 1 ],
        limits  => sub { return { rate => [ 0, 1 ] } },
        formula =>
            sub { my ( $d, $a ) = @_; return $d->[1] * ( 1 + $d->[0] * $a->[2]->factor ) / $d->[0] }
        ,
    },
    growing_perpetuity => {
        names   => [qw(rate growth payment)],
        pos     => [ 0, 1, 2 ],
        limits  => sub { return { rate => [ -1, 1 ], growth => [ -1, 1 ] } },
        formula => sub { my ($d) = @_; return $d->[2] / ( $d->[0] - $d->[1] ) },
    },

    # ---- loans, annuities, depreciation and payment parts (added) ----------------------------
    balance_after => {
        names   => [qw(rate principal)],
        pos     => [ 0, 2 ],
        limits  => sub { return { rate => [ -1, 1 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my ( $r, $p ) = @{$d};
            my ( $n, $k ) = ( $a->[1], $a->[3] );
            return $p * 0 if $k == $n;
            return $p * 1 if $k == 0;
            if ( $r->[0] == 0 ) {
                my $out = $p * ( ( $n - $k ) / $n );
                $out->[1] = $p->[0] * $k * ( $n - $k ) / ( 2 * $n );
                return $out;
            }
            my $l = dlog1p($r);
            return $p * ( 1 - dexpm1( $k * $l ) / dexpm1( $n * $l ) );
        },
    },
    total_paid         => +{ _loan_spec(0) },
    total_interest     => +{ _loan_spec(1) },
    growing_annuity_pv => {
        names   => [qw(rate growth nper payment)],
        pos     => [ 0, 1, 2, 3 ],
        limits  => sub { return { rate => [ -1, 1 ], growth => [ -1, 1 ], nper => [ 0, 0 ] } },
        formula => sub {
            my ($d) = @_;
            my ( $r, $g, $n, $p ) = @{$d};
            if ( $r->[0] == $g->[0] ) {
                my ( $rv, $nv, $pv ) = ( $r->[0], $n->[0], $p->[0] );
                my $q = ( 1 + $rv )**2;
                return Math::RiceMath::FiniteMath::Uncertain::Dual::_new(    ## no critic (Subroutines::ProtectPrivateSubs) -- the constructor is internal to this file
                    $pv * $nv / ( 1 + $rv ),
                    -$pv * $nv * ( $nv + 1 ) / ( 2 * $q ),
                    $pv * $nv * ( $nv - 1 ) / ( 2 * $q ),
                    $pv / ( 1 + $rv ),
                    $nv / ( 1 + $rv ),
                );
            }
            my $e = dlog1p( ( $g - $r ) / ( 1 + $r ) );
            return $p * -dexpm1( $n * $e ) / ( $r - $g );
        },
    },
    sinking_fund_payment => {
        names   => [qw(rate nper future_value)],
        pos     => [ 0, 1, 2 ],
        limits  => sub { return { rate => [ -1, 1 ], nper => [ 0, 1 ] } },
        formula => sub {
            my ( $d, $a ) = @_;
            my ( $r, $n, $f ) = @{$d};
            my $w = $a->[3]->factor;
            if ( $r->[0] == 0 ) {
                my $out = $f / $n;
                $out->[1] = $f->[0] / $n->[0] * ( ( $n->[0] + 1 ) / 2 - $w );
                return $out;
            }
            my $c = 1 + $r * $w;
            return $f * $r / ( $c * dexpm1( $n * dlog1p($r) ) );
        },
    },
    straight_line => {
        names   => [qw(cost salvage)],
        pos     => [ 0, 1 ],
        limits  => sub { return {} },
        formula => sub { my ( $d, $a ) = @_; return ( $d->[0] - $d->[1] ) / $a->[2] },
    },
    declining_balance => {
        names   => [qw(cost salvage)],
        pos     => [ 0, 1 ],
        limits  => sub { return {} },
        formula => sub {
            my ( $d, $a ) = @_;
            my ( $c, $s, $life, $period ) = ( @{$d}, @{$a}[ 2, 3 ] );
            return $c * ( $period == 1 ? 1 : 0 ) if $s->[0] == 0;
            my $x = ( dlog($s) - dlog($c) ) / $life;
            return $c * dexp( ( $period - 1 ) * $x ) * -dexpm1($x);
        },
    },
    double_declining_balance => {
        names   => [qw(cost salvage)],
        pos     => [ 0, 1 ],
        limits  => sub { return {} },
        formula => sub {
            my ( $d, $a ) = @_;
            my ( $cost, $salvage, $life, $period ) = ( @{$d}, @{$a}[ 2, 3 ] );
            my $rate = 2 / $life;
            my ( $book, $dep ) = ( $cost * 1, $cost * 0 );
            for ( 1 .. $period ) {
                my $remaining = $book - $salvage;
                return $cost * 0 if $remaining->[0] <= 0;
                my $cand = $book * $rate;
                $dep  = ( $rate >= 1 || $cand->[0] >= $remaining->[0] ) ? $remaining : $cand;
                $book = $book - $dep;
            }
            return $dep;
        },
    },
    sum_of_years_digits => {
        names   => [qw(cost salvage)],
        pos     => [ 0, 1 ],
        limits  => sub { return {} },
        formula => sub {
            my ( $d,    $a )      = @_;
            my ( $life, $period ) = @{$a}[ 2, 3 ];
            my $weight = ( ( $life - $period + 1 ) / $life ) * ( 2 / ( $life + 1 ) );
            return ( $d->[0] - $d->[1] ) * $weight;
        },
    },
    ipmt => {
        names   => [qw(rate nper pv fv)],
        pos     => [ 0, 2, 3, 4 ],
        limits  => sub { return { rate => [ -1, 1 ], nper => [ 0, 1 ] } },
        formula => sub { my ( $d, $a ) = @_; return _ipmt_dual( $d, $a->[1], $a->[5] ) },
    },
    ppmt => {
        names   => [qw(rate nper pv fv)],
        pos     => [ 0, 2, 3, 4 ],
        limits  => sub { return { rate => [ -1, 1 ], nper => [ 0, 1 ] } },
        formula => sub { my ( $d, $a ) = @_; return _ppmt_dual( $d, $a->[1], $a->[5] ) },
    },
);

sub spec {    ## no critic (Subroutines::RequireArgUnpacking) -- single lookup
    return $SPEC{ $_[0] };
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteMath::Uncertain - measured inputs for the plain functions

=head1 SYNOPSIS

    use Math::RiceMath::FiniteMath qw(simple_interest);
    my $r = simple_interest( 1000, { value => 0.05, std_dev => 0.01 }, 2 );

=head1 DESCRIPTION

Internal gateway. A plain function calls it only when an argument is a hash reference
C<< { value => ..., std_dev => ... } >>. See L<Math::RiceMath::FiniteMath/MEASURED INPUTS>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
