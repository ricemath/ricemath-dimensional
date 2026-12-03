package Math::RiceMath::Dimensional::Dimension;

use 5.020;
use strict;
use warnings;
use utf8;
use Math::RiceMath::Dimensional::Error;

our $VERSION = '0.1.0';

use constant BASE_COUNT   => 7;
use constant BASE_SYMBOLS => qw(M L T I Θ N J);
use constant I32_MIN      => -2_147_483_648;
use constant I32_MAX      => 2_147_483_647;

my %NAMED = (
    DIMENSIONLESS             => [ 0, 0,  0,  0, 0,  0, 0 ],
    MASS                      => [ 1, 0,  0,  0, 0,  0, 0 ],
    LENGTH                    => [ 0, 1,  0,  0, 0,  0, 0 ],
    TIME                      => [ 0, 0,  1,  0, 0,  0, 0 ],
    CURRENT                   => [ 0, 0,  0,  1, 0,  0, 0 ],
    TEMPERATURE               => [ 0, 0,  0,  0, 1,  0, 0 ],
    AMOUNT                    => [ 0, 0,  0,  0, 0,  1, 0 ],
    LUMINOUS_INTENSITY        => [ 0, 0,  0,  0, 0,  0, 1 ],
    AREA                      => [ 0, 2,  0,  0, 0,  0, 0 ],
    VOLUME                    => [ 0, 3,  0,  0, 0,  0, 0 ],
    FREQUENCY                 => [ 0, 0,  -1, 0, 0,  0, 0 ],
    SPEED                     => [ 0, 1,  -1, 0, 0,  0, 0 ],
    ACCELERATION              => [ 0, 1,  -2, 0, 0,  0, 0 ],
    FORCE                     => [ 1, 1,  -2, 0, 0,  0, 0 ],
    PRESSURE                  => [ 1, -1, -2, 0, 0,  0, 0 ],
    ENERGY                    => [ 1, 2,  -2, 0, 0,  0, 0 ],
    POWER                     => [ 1, 2,  -3, 0, 0,  0, 0 ],
    DENSITY                   => [ 1, -3, 0,  0, 0,  0, 0 ],
    DYNAMIC_VISCOSITY         => [ 1, -1, -1, 0, 0,  0, 0 ],
    DIFFUSIVITY               => [ 0, 2,  -1, 0, 0,  0, 0 ],
    SURFACE_TENSION           => [ 1, 0,  -2, 0, 0,  0, 0 ],
    SPECIFIC_HEAT             => [ 0, 2,  -2, 0, -1, 0, 0 ],
    THERMAL_CONDUCTIVITY      => [ 1, 1,  -3, 0, -1, 0, 0 ],
    HEAT_TRANSFER_COEFFICIENT => [ 1, 0,  -3, 0, -1, 0, 0 ],
    EXPANSION_COEFFICIENT     => [ 0, 0,  0,  0, -1, 0, 0 ],
);

sub new {
    my ( $class, @exponents ) = @_;
    return bless { exponents => [ @exponents[ 0 .. BASE_COUNT - 1 ] ] }, $class;
}

sub named {
    my ( $class, $name ) = @_;
    return $class->new( @{ $NAMED{$name} } );
}

sub names { return sort keys %NAMED }

sub is_dimensionless {
    my ($self) = @_;
    return !grep { $_ != 0 } @{ $self->{exponents} };
}

sub _zip_with {
    my ( $self, $other, $op ) = @_;
    my @out;
    for my $at ( 0 .. BASE_COUNT - 1 ) {
        my $v = $op->( $self->{exponents}[$at], $other->{exponents}[$at] );
        if ( $v < I32_MIN || $v > I32_MAX ) {
            Math::RiceMath::Dimensional::Error::NoValue->throw(
                reason => 'an exact result does not fit in its integer type' );
        }
        push @out, $v;
    }
    return ref($self)->new(@out);
}

sub product  { return $_[0]->_zip_with( $_[1], sub { $_[0] + $_[1] } ) }
sub quotient { return $_[0]->_zip_with( $_[1], sub { $_[0] - $_[1] } ) }

sub power {
    my ( $self, $k ) = @_;
    return $self->_zip_with( $self, sub { $_[0] * $k } );
}

sub equals {
    my ( $self, $other ) = @_;
    return "@{ $self->{exponents} }" eq "@{ $other->{exponents} }";
}

1;

__END__

=encoding utf8

=head1 NAME

Math::RiceMath::Dimensional::Dimension - Exponents of the seven SI base quantities

=head1 SYNOPSIS

    my $force = Math::RiceMath::Dimensional::Dimension->named('FORCE');
    my $pressure = $force->quotient( Math::RiceMath::Dimensional::Dimension->named('AREA') );

=head1 DESCRIPTION

The order of the exponents is M, L, T, I, Θ, N, J. The exponents are 32-bit
integers. C<product>, C<quotient> and C<power> throw a C<NoValue> error when an
exponent leaves that range. C<named> gives the constants of the Rust type.

=cut
