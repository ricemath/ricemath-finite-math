package Math::RiceMath::FiniteMath::Simplex;
use strict;
use warnings;
use Math::BigRat ();
use Exporter 'import';
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(lp_solve_exact lp_solve_steps);

my $E           = 'Math::RiceMath::FiniteMath::Error';
my $MAX_DIM     = 64;
my $PIVOT_LIMIT = 200_000;

sub _bad {
    my ( $name, $reason ) = @_;
    return "${E}::InvalidInput"->throw( name => $name, reason => $reason );
}

sub _frac {
    my ( $name, $v ) = @_;
    return _bad( $name, 'must be a number or a text p/q' )
        if !defined $v || ref $v && !eval { $v->isa('Math::BigRat') };
    my $f = ref $v ? $v->copy : Math::BigRat->new("$v");
    return _bad( $name, 'must be a finite number' ) if $f->is_nan || $f->is_inf;
    return $f;
}

sub _check {
    my ( $sense, $c, $a, $rel, $b ) = @_;
    return _bad( 'sense', 'use "max" or "min"' )
        if !defined $sense || $sense ne 'max' && $sense ne 'min';
    return _bad( 'c',         'needs a list' ) if ref $c ne 'ARRAY';
    return _bad( 'b',         'needs a list' ) if ref $b ne 'ARRAY';
    return _bad( 'a',         'needs a list' ) if ref $a ne 'ARRAY';
    return _bad( 'relations', 'needs a list' ) if ref $rel ne 'ARRAY';
    my ( $n, $m ) = ( scalar @{$c}, scalar @{$b} );
    return _bad( 'c', 'needs 1 to 64 variables' ) if $n < 1 || $n > $MAX_DIM;
    return _bad( 'b', 'needs 1 to 64 rows' )      if $m < 1 || $m > $MAX_DIM;
    return "${E}::LengthMismatch"->throw( name => 'a', expected => $m * $n, found => scalar @{$a} )
        if @{$a} != $m * $n;
    return "${E}::LengthMismatch"->throw(
        name     => 'relations',
        expected => $m,
        found    => scalar @{$rel}
    ) if @{$rel} != $m;

    for my $r ( @{$rel} ) {
        return _bad( 'relations', 'use "<=", "=" or ">="' )
            if !defined $r || $r ne '<=' && $r ne '=' && $r ne '>=';
    }
    return (
        $n, $m,
        [ map { _frac( 'c', $_ ) } @{$c} ],
        [ map { _frac( 'a', $_ ) } @{$a} ],
        [ map { _frac( 'b', $_ ) } @{$b} ]
    );
}

sub _pivot {
    my ( $t, $bas, $cols, $r, $col ) = @_;
    my $p = $t->[$r][$col]->copy;
    for my $j ( 0 .. $cols ) {
        $t->[$r][$j] = $t->[$r][$j]->copy->bdiv($p) if !$t->[$r][$j]->is_zero;
    }
    for my $i ( 0 .. $#{$t} ) {
        my $f = $t->[$i][$col]->copy;
        next if $i == $r || $f->is_zero;
        for my $j ( 0 .. $cols ) {
            next if $t->[$r][$j]->is_zero;
            $t->[$i][$j] = $t->[$i][$j]->copy->bsub( $f->copy->bmul( $t->[$r][$j] ) );
        }
    }
    $bas->[$r] = $col;
    return;
}

sub _set_costs {
    my ( $t, $bas, $m, $cols, $cost ) = @_;
    for my $j ( 0 .. $cols - 1 ) { $t->[$m][$j] = $cost->($j)->copy }
    $t->[$m][$cols] = Math::BigRat->bzero;
    for my $i ( 0 .. $m - 1 ) {
        my $cb = $cost->( $bas->[$i] );
        next if $cb->is_zero;
        for my $j ( 0 .. $cols ) {
            $t->[$m][$j] = $t->[$m][$j]->copy->bsub( $cb->copy->bmul( $t->[$i][$j] ) );
        }
    }
    return;
}

sub _iterate {
    my ( $st, $allowed, $phase, $on )   = @_;
    my ( $t,  $bas,     $m,     $cols ) = @{$st}{qw(t bas m cols)};
    while (1) {
        my ($enter) = grep { $t->[$m][$_]->is_neg } 0 .. $allowed - 1;
        if ( !defined $enter ) { $on->( $st, $phase, undef, undef ); return 1 }
        my ( $leave, $best );
        for my $i ( 0 .. $m - 1 ) {
            next if !$t->[$i][$enter]->is_pos;
            my $ratio = $t->[$i][$cols]->copy->bdiv( $t->[$i][$enter] );
            if (   !defined $leave
                || $ratio < $best
                || $ratio == $best && $bas->[$i] < $bas->[$leave] )
            {
                ( $leave, $best ) = ( $i, $ratio );
            }
        }
        if ( !defined $leave ) { $on->( $st, $phase, $enter, undef ); return 0 }
        $on->( $st, $phase, $enter, $leave );
        return "${E}::NoValue"->throw( reason => 'pivot limit reached' )
            if $st->{pivots} >= $PIVOT_LIMIT;
        $st->{pivots}++;
        _pivot( $t, $bas, $cols, $leave, $enter );
    }
    return;
}

sub _zeros {
    my ($k) = @_;
    return [ map { Math::BigRat->bzero } 1 .. $k ];
}

sub _solve {    ## no critic (Subroutines::ProhibitExcessComplexity, Subroutines::ProhibitManyArgs) -- one simplex loop, as in the Rust solver
    my ( $sense, $c,    $a,  $rel, $b, $on ) = @_;
    my ( $n,     $m,    $cf, $af,  $bf ) = _check( $sense, $c, $a, $rel, $b );
    my ( @flip,  @nrel, @init );
    my ( $ns,    $na ) = ( 0, 0 );
    for my $i ( 0 .. $m - 1 ) {
        $flip[$i] = $bf->[$i]->is_neg ? 1 : 0;
        my $r = $rel->[$i];
        $r = $r eq '<=' ? '>=' : '<=' if $flip[$i] && $r ne '=';
        $nrel[$i] = $r;
        $ns++ if $r ne '=';
        $na++ if $r ne '<=';
    }
    my $art0 = $n + $ns;
    my $cols = $art0 + $na;
    my ( $si, $ai ) = ( $n, $art0 );
    for my $i ( 0 .. $m - 1 ) {
        $init[$i] = $nrel[$i] eq '<=' ? $si++ : $nrel[$i] eq '>=' ? do { $si++; $ai++ } : $ai++;
    }
    my @t = map { _zeros( $cols + 1 ) } 0 .. $m;
    my @bas;
    $si = $n;
    for my $i ( 0 .. $m - 1 ) {
        for my $j ( 0 .. $n - 1 ) {
            my $v = $af->[ $i * $n + $j ]->copy;
            $t[$i][$j] = $flip[$i] ? $v->bneg : $v;
        }
        $t[$i][$cols] = $flip[$i] ? $bf->[$i]->copy->bneg : $bf->[$i]->copy;
        my $col = $init[$i];
        if ( $nrel[$i] eq '=' ) { $t[$i][$col] = Math::BigRat->bone }
        else {
            $t[$i][$si] = $col == $si ? Math::BigRat->bone : Math::BigRat->bone->bneg;
            $si++;
            $t[$i][$col] = Math::BigRat->bone if $col != $si - 1;
        }
        $bas[$i] = $col;
    }
    my $st     = { t => \@t, bas => \@bas, m => $m, cols => $cols, pivots => 0 };
    my $status = sub {
        my ($s) = @_;
        return { status => $s, pivots => $st->{pivots}, alternative_optima => 0 };
    };
    if ( $cols > $art0 ) {
        _set_costs( \@t, \@bas, $m, $cols,
            sub { $_[0] >= $art0 ? Math::BigRat->bone : Math::BigRat->bzero } );
        _iterate( $st, $cols, 1, $on );
        return $status->('infeasible') if !$t[$m][$cols]->is_zero;
        for my $i ( 0 .. $m - 1 ) {
            next if $bas[$i] < $art0;
            for my $j ( 0 .. $art0 - 1 ) {
                next if $t[$i][$j]->is_zero;
                $on->( $st, 1, $j, $i );
                $st->{pivots}++;
                _pivot( \@t, \@bas, $cols, $i, $j );
                last;
            }
        }
    }
    my $maxi = $sense eq 'max';
    _set_costs(
        \@t,
        \@bas,
        $m, $cols,
        sub {
            $_[0] >= $n ? Math::BigRat->bzero : $maxi ? $cf->[ $_[0] ]->copy->bneg : $cf->[ $_[0] ];
        }
    );
    return $status->('unbounded') if !_iterate( $st, $art0, 2, $on );
    return _finish( $st, $sense, $n, $cf, $af, $bf, \@init, \@flip, $art0 );
}

sub _finish {    ## no critic (Subroutines::ProhibitManyArgs) -- the solver state is passed as values
    my ( $st, $sense, $n, $c, $a, $b, $init, $flip, $art0 ) = @_;
    my ( $t, $bas, $m, $cols ) = @{$st}{qw(t bas m cols)};
    my $maxi = $sense eq 'max' ? 1 : 0;
    my $x    = _zeros($n);
    for my $i ( 0 .. $m - 1 ) { $x->[ $bas->[$i] ] = $t->[$i][$cols]->copy if $bas->[$i] < $n }
    my $obj = Math::BigRat->bzero;
    $obj->badd( $c->[$_]->copy->bmul( $x->[$_] ) ) for 0 .. $n - 1;
    my ( @slack, @dual, @red );

    for my $i ( 0 .. $m - 1 ) {
        my $ax = Math::BigRat->bzero;
        $ax->badd( $a->[ $i * $n + $_ ]->copy->bmul( $x->[$_] ) ) for 0 .. $n - 1;
        push @slack, $b->[$i]->copy->bsub($ax);
        my $y = $t->[$m][ $init->[$i] ]->copy->bneg;
        push @dual, ( $flip->[$i] ? 1 : 0 ) == $maxi ? $y : $y->bneg;
    }
    for my $j ( 0 .. $n - 1 ) {
        my $s = Math::BigRat->bzero;
        $s->badd( $dual[$_]->copy->bmul( $a->[ $_ * $n + $j ] ) ) for 0 .. $m - 1;
        push @red, $c->[$j]->copy->bsub($s);
    }
    my %basic = map         { $_ => 1 } @{$bas}[ 0 .. $m - 1 ];
    my $alt   = scalar grep { !$basic{$_} && $t->[$m][$_]->is_zero } 0 .. $art0 - 1;
    return {
        status             => 'optimal',
        pivots             => $st->{pivots},
        alternative_optima => $alt ? 1 : 0,
        objective          => $obj,
        x                  => $x,
        slack              => \@slack,
        dual               => \@dual,
        reduced_cost       => \@red,
        basis              => [ @{$bas}[ 0 .. $m - 1 ] ],
    };
}

sub lp_solve_exact {
    my ( $sense, $c, $a, $rel, $b ) = @_;
    return _solve( $sense, $c, $a, $rel, $b, sub {return} );
}

sub lp_solve_steps {    ## no critic (Subroutines::ProhibitManyArgs) -- matches the C signature
    my ( $sense, $c, $a, $rel, $b, $callback ) = @_;
    return _bad( 'on_tableau', 'must be a code reference' ) if ref $callback ne 'CODE';
    my $on = sub {
        my ( $st, $phase, $enter, $leave ) = @_;
        my @cells = map {
            [ map { $_->copy } @{$_} ]
        } @{ $st->{t} };
        $callback->(
            {   phase    => $phase,
                entering => $enter,
                leaving  => $leave,
                rows     => $st->{m},
                cols     => $st->{cols},
                cells    => \@cells
            }
        );
        return;
    };
    return _solve( $sense, $c, $a, $rel, $b, $on );
}

1;

__END__

=head1 NAME

Math::RiceMath::FiniteMath::Simplex - exact linear programming with fractions

=head1 SYNOPSIS

    use Math::RiceMath::FiniteMath::Simplex qw(lp_solve_exact lp_solve_steps);
    my $r = lp_solve_exact( 'max', [ 3, 5 ], [ 1, 0, 0, 2, 3, 2 ], [ '<=', '<=', '<=' ], [ 4, 12, 18 ] );
    print "$r->{objective}\n";    # 36

=head1 DESCRIPTION

C<lp_solve_exact($sense, \@c, \@a, \@relations, \@b)> solves a linear program with C<x E<gt>= 0>. C<$sense> is
C<"max"> or C<"min">. C<@a> is row-major, C<m * n> values. A relation is C<"E<lt>=">, C<"="> or C<"E<gt>=">. Each value is a
number or a text such as C<"1/3">; give a decimal number as text (C<"0.1"> is exactly one tenth). The result is a hash
reference with C<status> (C<optimal>, C<infeasible> or C<unbounded>), C<pivots> and C<alternative_optima>;
when the status is C<optimal> it also has C<objective>, C<x>, C<slack>, C<dual>, C<reduced_cost> and C<basis>.
The fractions are C<Math::BigRat> objects, so no value is rounded.

C<lp_solve_steps(..., $callback)> does the same and calls C<$callback> with a hash reference
C<{ phase, entering, leaving, rows, cols, cells }> before each pivot and at the end (C<entering> and C<leaving> are C<undef>
when there is none). C<cells> has C<rows + 1> rows of C<cols + 1> fractions; the last row is the cost row.

A bad input throws C<Math::RiceMath::FiniteMath::Error::InvalidInput> or C<LengthMismatch>. More than 200000 pivots
throws C<NoValue>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

=cut
