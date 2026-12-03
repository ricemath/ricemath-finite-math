package Math::RiceMath::FiniteMath::Error;

use strict;
use warnings;
use Carp ();

our $VERSION = '0.1.0';

use overload
    q{""}    => sub { $_[0]->message },
    fallback => 1;

# The field names of each subclass, in the order of the Rust variant.
my %FIELDS = (
    InvalidInput   => [qw(name reason)],
    LengthMismatch => [qw(name expected found)],
    Singular       => [],
    NoValue        => [qw(reason)],
    NoSolution     => [qw(reason)],
);

sub new {
    my ( $class, %args ) = @_;
    my $self = bless {%args}, $class;
    return $self;
}

sub throw {
    my ( $class, %args ) = @_;
    my $self = ref $class ? $class : $class->new(%args);
    die $self;
}

sub kind {
    my ($self) = @_;
    my $class = ref $self || $self;
    $class =~ s{\A.*::}{}msx;
    return $class;
}

sub message {
    my ($self) = @_;
    my $kind = $self->kind;
    if ( $kind eq 'InvalidInput' ) {
        return "invalid input $self->{name}: $self->{reason}";
    }
    if ( $kind eq 'LengthMismatch' ) {
        return "slice $self->{name} has length $self->{found}, "
            . "the dimensions need $self->{expected}";
    }
    return 'the matrix is singular' if $kind eq 'Singular';
    return "no value: $self->{reason}"    if $kind eq 'NoValue';
    return "no solution: $self->{reason}" if $kind eq 'NoSolution';
    return 'error';
}

# The fixture tag of an error: InvalidInput:<name>, LengthMismatch:<name>, Singular, ...
sub tag {
    my ($self) = @_;
    my $kind = $self->kind;
    return $kind if !@{ $FIELDS{$kind} || [] } || $FIELDS{$kind}[0] ne 'name';
    return "$kind:$self->{name}";
}

for my $sub ( sort keys %FIELDS ) {
    my $pkg = "Math::RiceMath::FiniteMath::Error::$sub";
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- builds the subclasses
    @{"${pkg}::ISA"} = ('Math::RiceMath::FiniteMath::Error');
    *{"${pkg}::VERSION"} = \$VERSION;
}

1;

__END__

=head1 NAME

Math::RiceMath::FiniteMath::Error - the error classes of the finite-math port

=head1 SYNOPSIS

    use Math::RiceMath::FiniteMath::Error ();
    eval { Math::RiceMath::FiniteMath::Error::NoValue->throw( reason => 'x' ) };
    print "$@\n";    # no value: x

=head1 DESCRIPTION

The base class holds C<kind>, C<message> and C<tag>. Each variant of the Rust
C<Error> has one subclass: C<InvalidInput> (C<name>, C<reason>), C<LengthMismatch>
(C<name>, C<expected>, C<found>), C<Singular>, C<NoValue> and C<NoSolution>
(C<reason>). An object stringifies to the text of the Rust C<Display>.

=head1 METHODS

=head2 new

Builds an error object from field pairs.

=head2 throw

Builds the object and dies with it.

=head2 kind

The name of the variant.

=head2 message

The C<Display> text.

=head2 tag

The fixture tag of the error.

=cut
