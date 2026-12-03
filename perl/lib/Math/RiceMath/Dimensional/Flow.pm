package Math::RiceMath::Dimensional::Flow;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Dimensional::Convection;
use POSIX qw(frexp ldexp isfinite);
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(reynolds reynolds_kinematic mach froude euler);

# Preserve the Rust mantissa/exponent operations before taking the square root.
sub _sqrt_ratio {
    my ( $num, $den ) = @_;
    my ( $m,   $e )   = ( 1, 0 );
    for my $x ( @{$num} ) {
        my ( $fx, $ex ) = frexp($x);
        my ( $mm, $em ) = frexp( $m * $fx );
        ( $m, $e ) = ( $mm, $e + $ex + $em );
    }
    for my $x ( @{$den} ) {
        my ( $fx, $ex ) = frexp($x);
        my ( $mm, $em ) = frexp( $m / $fx );
        ( $m, $e ) = ( $mm, $e + $em - $ex );
    }
    if ( $e % 2 != 0 ) { $m *= 2; $e -= 1; }
    my $value = ldexp( sqrt($m), $e / 2 );
    Math::RiceMath::Dimensional::Error::NoValue->throw( reason => 'the result is not finite' )
        if !isfinite($value);
    return $value;
}

sub reynolds {
    my ( $rho, $v, $l, $mu )
        = Math::RiceMath::Dimensional::Convection::_args( 'PNPP', 'rho v l mu', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $rho, $v, $l ], [$mu] );
}

sub reynolds_kinematic {
    my ( $v, $l, $nu ) = Math::RiceMath::Dimensional::Convection::_args( 'NPP', 'v l nu', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $v, $l ], [$nu] );
}

sub mach {
    my ( $v, $c ) = Math::RiceMath::Dimensional::Convection::_args( 'NP', 'v c', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [$v], [$c] );
}

sub froude {
    my ( $v, $g, $l ) = Math::RiceMath::Dimensional::Convection::_args( 'NPP', 'v g l', @_ );
    return Math::RiceMath::Dimensional::Flow::_sqrt_ratio( [ $v, $v ], [ $g, $l ] );
}

sub euler {
    my ( $dp, $rho, $v ) = Math::RiceMath::Dimensional::Convection::_args( 'FPP', 'dp rho v', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [$dp], [ $rho, $v, $v ] );
}

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional::Flow - Dimensionless flow numbers

=head1 DESCRIPTION

Uses coherent units and Rust factor order. P means finite and positive; N means
finite and nonnegative; F means finite with either sign. Checks all arguments
in signature order before computing. Throws C<Error::InvalidInput> for the first
invalid argument and C<Error::NoValue> if the result is not finite.

=head2 reynolds( $rho, $v, $l, $mu )

C<(rho v l) / (mu)>. Input rules in order: C<PNPP>.

=head2 reynolds_kinematic( $v, $l, $nu )

C<(v l) / (nu)>. Input rules in order: C<NPP>.

=head2 mach( $v, $c )

C<(v) / (c)>. Input rules in order: C<NP>.

=head2 froude( $v, $g, $l )

C<sqrt((v v) / (g l))>. Input rules in order: C<NPP>.

=head2 euler( $dp, $rho, $v )

C<(dp) / (rho v v)>. Input rules in order: C<FPP>.

=cut
