package Math::RiceMath::Dimensional::Error;

use 5.020;
use strict;
use warnings;
use overload q{""} => sub { my ($self) = @_; return $self->{message} }, fallback => 1;

our $VERSION = '0.1.0';

sub new {
    my ( $class, %field ) = @_;
    return bless {%field}, $class;
}

sub throw {
    my ( $class, %field ) = @_;
    die $class->new(%field);    ## no critic (ErrorHandling::RequireCarping) -- Throw the typed error object intact.
}

sub kind    { my ($self) = @_; return $self->{kind} }
sub message { my ($self) = @_; return $self->{message} }
sub name    { my ($self) = @_; return $self->{name} }
sub reason  { my ($self) = @_; return $self->{reason} }

package Math::RiceMath::Dimensional::Error::InvalidInput;    ## no critic (Modules::ProhibitMultiplePackages) -- Keep the variants in the named error module.

use parent -norequire, 'Math::RiceMath::Dimensional::Error';

sub new {
    my ( $class, %f ) = @_;
    my $text = "invalid input $f{name}: $f{reason}";
    return $class->SUPER::new( %f, kind => 'InvalidInput', message => $text );
}

package Math::RiceMath::Dimensional::Error::NoValue;         ## no critic (Modules::ProhibitMultiplePackages) -- Keep the variants in the named error module.

use parent -norequire, 'Math::RiceMath::Dimensional::Error';

sub new {
    my ( $class, %f ) = @_;
    return $class->SUPER::new( %f, kind => 'NoValue', message => "no value: $f{reason}" );
}

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional::Error - Error classes of the dimensional analysis port

=head1 DESCRIPTION

The base class has C<kind>, C<message> and C<throw>. An object stringifies to
the Rust C<Display> text. C<InvalidInput> adds C<name> and C<reason>; C<NoValue>
adds C<reason>.

=cut
