package Math::RiceMath::Dimensional::Error;

use 5.020;
use strict;
use warnings;
use overload q{""} => \&_text, fallback => 1;

our $VERSION = '0.1.0';

sub new {
    my ( $class, %field ) = @_;
    return bless {%field}, $class;
}

sub throw {
    my ( $class, %field ) = @_;
    die $class->new(%field);    ## no critic (RequireCarping)
}

sub kind    { return $_[0]{kind} }
sub message { return $_[0]{message} }
sub _text   { return $_[0]{message} }

package Math::RiceMath::Dimensional::Error::InvalidInput;

use parent -norequire, 'Math::RiceMath::Dimensional::Error';

sub new {
    my ( $class, %field ) = @_;
    my ( $name, $reason ) = @field{qw(name reason)};
    return $class->SUPER::new(
        kind    => 'InvalidInput',
        name    => $name,
        reason  => $reason,
        message => "invalid input $name: $reason",
    );
}

sub name   { return $_[0]{name} }
sub reason { return $_[0]{reason} }

package Math::RiceMath::Dimensional::Error::NoValue;

use parent -norequire, 'Math::RiceMath::Dimensional::Error';

sub new {
    my ( $class, %field ) = @_;
    my $reason = $field{reason};
    return $class->SUPER::new(
        kind    => 'NoValue',
        reason  => $reason,
        message => "no value: $reason",
    );
}

sub reason { return $_[0]{reason} }

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional::Error - Error classes of the dimensional analysis port

=head1 SYNOPSIS

    Math::RiceMath::Dimensional::Error::NoValue->throw( reason => 'overflow' );

=head1 DESCRIPTION

The base class has the fields C<kind> and C<message>, and the method C<throw>.
An object stringifies to the text of the Rust C<Display> of C<Error>. The class
C<InvalidInput> has the fields C<name> and C<reason>; the class C<NoValue> has
the field C<reason>.

=cut
