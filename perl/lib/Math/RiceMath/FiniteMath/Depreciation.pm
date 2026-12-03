package Math::RiceMath::FiniteMath::Depreciation;
use strict;
use warnings;
use POSIX qw(log1p expm1);
use Math::RiceMath::FiniteMath::Error ();
use Math::RiceMath::FiniteMath::Input qw(check_count check_non_negative check_positive value);
use Exporter "import";
our $VERSION   = "0.1.0";
our @EXPORT_OK = qw(straight_line declining_balance double_declining_balance sum_of_years_digits);

sub _check_asset {
    my ( $cost, $salvage, $life ) = @_;
    check_positive( "cost",         $cost );
    check_non_negative( "salvage", $salvage );
    Math::RiceMath::FiniteMath::Error::InvalidInput->throw(
        name   => "salvage",
        reason => "must not exceed cost"
    ) if $salvage > $cost;
    return check_count( "life", $life, 1, 4_294_967_295 );
}

sub straight_line {
    my ( $cost, $salvage, $life ) = @_;
    _check_asset( $cost, $salvage, $life );
    return value( ( $cost - $salvage ) / $life );
}

sub declining_balance {
    my ( $cost, $salvage, $life, $period ) = @_;
    _check_asset( $cost, $salvage, $life );
    check_count( "period", $period, 1, $life );
    return value( $period == 1 ? $cost : 0 ) if $salvage == 0;
    my $ratio = $salvage / $cost;
    my $log_ratio
        = $salvage > $cost / 2 ? log1p( ( $salvage - $cost ) / $cost )
        : $ratio == 0          ? log($salvage) - log($cost)
        :                        log($ratio);
    my $x = $log_ratio / $life;
    return value( $cost * exp( ( $period - 1 ) * $x ) * -expm1($x) );
}

sub double_declining_balance {
    my ( $cost, $salvage, $life, $period ) = @_;
    _check_asset( $cost, $salvage, $life );
    check_count( "period", $period, 1, $life );
    my $rate = 2 / $life;
    my ( $book, $depreciation ) = ( $cost, 0 );
    for ( 1 .. $period ) {
        my $remaining = $book - $salvage;
        return value(0) if $remaining <= 0;
        if ( $rate >= 1 ) {
            $depreciation = $remaining;
        }
        else {
            my $candidate = $book * $rate;
            $depreciation = $candidate < $remaining ? $candidate : $remaining;
        }
        $book = $book - $depreciation;
    }
    return value($depreciation);
}

sub sum_of_years_digits {
    my ( $cost, $salvage, $life, $period ) = @_;
    _check_asset( $cost, $salvage, $life );
    check_count( "period", $period, 1, $life );
    my $weight = ( ( $life - $period + 1 ) / $life ) * ( 2 / ( $life + 1 ) );
    return value( ( $cost - $salvage ) * $weight );
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteMath::Depreciation - depreciation without currency rounding

=head1 FUNCTIONS

Finite C<cost E<gt> 0>, C<0 E<lt>= salvage E<lt>= cost>, integer C<life E<gt>= 1>
and, where given, integer C<period> in C<1..life>. Throws C<InvalidInput> or C<NoValue>.

=head2 straight_line(cost, salvage, life)

Equal expense per period: C<(cost - salvage) / life>.

=head2 declining_balance(cost, salvage, life, period)

Expense at a fixed declining rate that reaches salvage at the end of life.

=head2 double_declining_balance(cost, salvage, life, period)

Expense at rate C<2 / life>, capped at the remaining depreciable amount.

=head2 sum_of_years_digits(cost, salvage, life, period)

Expense weighted by the remaining life.

=cut
