package Math::RiceMath::FiniteMath::Interest;
use strict;
use warnings;
use POSIX                             qw(log1p expm1);
use Math::RiceMath::FiniteMath::Error ();
use Math::RiceMath::FiniteMath::Input
    qw(check_count check_finite check_non_negative check_positive check_rate value);
use Math::RiceMath::FiniteMath::Uncertain ();
use Exporter "import";
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(simple_interest compound_amount continuous_amount
    effective_rate nominal_rate time_to_multiple);

my $MAX_M = 4_294_967_295;

sub simple_interest {    ## no critic (Subroutines::RequireArgUnpacking) -- the gateway test reads @_ before the plain path unpacks it
    return Math::RiceMath::FiniteMath::Uncertain::run( \&simple_interest,
        Math::RiceMath::FiniteMath::Uncertain::spec(q{simple_interest}), @_ )
        if Math::RiceMath::FiniteMath::Uncertain::is_gateway(@_);
    my ( $principal, $rate, $time ) = @_;
    check_finite( @{$_} ) for [ "principal", $principal ], [ "rate", $rate ];
    check_non_negative( "time", $time );
    return value( $principal * $rate * $time );
}

sub compound_amount {    ## no critic (Subroutines::RequireArgUnpacking) -- the gateway test reads @_ before the plain path unpacks it
    return Math::RiceMath::FiniteMath::Uncertain::run( \&compound_amount,
        Math::RiceMath::FiniteMath::Uncertain::spec(q{compound_amount}), @_ )
        if Math::RiceMath::FiniteMath::Uncertain::is_gateway(@_);
    my ( $principal, $annual_rate, $m, $years ) = @_;
    check_finite( @{$_} ) for [ "principal", $principal ], [ "annual_rate", $annual_rate ];
    check_count( "periods_per_year", $m, 1, $MAX_M );
    check_non_negative( "years", $years );
    check_rate( "annual_rate", $annual_rate / $m );
    return value( $principal * exp( $m * $years * log1p( $annual_rate / $m ) ) );
}

sub continuous_amount {    ## no critic (Subroutines::RequireArgUnpacking) -- the gateway test reads @_ before the plain path unpacks it
    return Math::RiceMath::FiniteMath::Uncertain::run( \&continuous_amount,
        Math::RiceMath::FiniteMath::Uncertain::spec(q{continuous_amount}), @_ )
        if Math::RiceMath::FiniteMath::Uncertain::is_gateway(@_);
    my ( $principal, $annual_rate, $years ) = @_;
    check_finite( @{$_} ) for [ "principal", $principal ], [ "annual_rate", $annual_rate ];
    check_non_negative( "years", $years );
    return value( $principal * exp( $annual_rate * $years ) );
}

sub effective_rate {    ## no critic (Subroutines::RequireArgUnpacking) -- the gateway test reads @_ before the plain path unpacks it
    return Math::RiceMath::FiniteMath::Uncertain::run( \&effective_rate,
        Math::RiceMath::FiniteMath::Uncertain::spec(q{effective_rate}), @_ )
        if Math::RiceMath::FiniteMath::Uncertain::is_gateway(@_);
    my ( $nominal, $m ) = @_;
    check_finite( "nominal_rate", $nominal );
    check_count( "periods_per_year", $m, 1, $MAX_M );
    check_rate( "nominal_rate", $nominal / $m );
    return value( expm1( $m * log1p( $nominal / $m ) ) );
}

sub nominal_rate {    ## no critic (Subroutines::RequireArgUnpacking) -- the gateway test reads @_ before the plain path unpacks it
    return Math::RiceMath::FiniteMath::Uncertain::run( \&nominal_rate,
        Math::RiceMath::FiniteMath::Uncertain::spec(q{nominal_rate}), @_ )
        if Math::RiceMath::FiniteMath::Uncertain::is_gateway(@_);
    my ( $effective, $m ) = @_;
    check_rate( "effective_rate", $effective );
    check_count( "periods_per_year", $m, 1, $MAX_M );
    return value( $m * expm1( log1p($effective) / $m ) );
}

sub time_to_multiple {    ## no critic (Subroutines::RequireArgUnpacking) -- the gateway test reads @_ before the plain path unpacks it
    return Math::RiceMath::FiniteMath::Uncertain::run( \&time_to_multiple,
        Math::RiceMath::FiniteMath::Uncertain::spec(q{time_to_multiple}), @_ )
        if Math::RiceMath::FiniteMath::Uncertain::is_gateway(@_);
    my ( $rate, $multiple ) = @_;
    check_rate( "rate", $rate );
    check_positive( "multiple", $multiple );
    my $divisor = log1p($rate);
    Math::RiceMath::FiniteMath::Error::NoValue->throw(
        reason => "the formula gives no finite value for these inputs" )
        if $divisor == 0;
    return value( log($multiple) / $divisor );
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteMath::Interest - simple, compound and continuous interest

=head1 SYNOPSIS

    use Math::RiceMath::FiniteMath::Interest ();

=head1 DESCRIPTION

Simple, compound and continuous interest and annual rate conversions. See L<Math::RiceMath::FiniteMath/FUNCTIONS> for call forms, input limits, results and examples. See L<Math::RiceMath::FiniteMath/ERRORS> for error classes, fields and methods.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

=cut
