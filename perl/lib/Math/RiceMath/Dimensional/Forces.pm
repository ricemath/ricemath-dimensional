package Math::RiceMath::Dimensional::Forces;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Dimensional::Convection;
use Math::RiceMath::Dimensional::Flow;
our $VERSION = '0.1.0';
our @EXPORT_OK
    = qw(strouhal knudsen weber capillary bond archimedes galilei morton ohnesorge dean rossby ekman cauchy stokes_number hartmann);

sub strouhal {
    my ( $f, $l, $v ) = Math::RiceMath::Dimensional::Convection::_args( 'NPP', 'f l v', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $f, $l ], [$v] );
}

sub knudsen {
    my ( $lambda, $l ) = Math::RiceMath::Dimensional::Convection::_args( 'PP', 'lambda l', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [$lambda], [$l] );
}

sub weber {
    my ( $rho, $v, $l, $sigma )
        = Math::RiceMath::Dimensional::Convection::_args( 'PNPP', 'rho v l sigma', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $rho, $v, $v, $l ], [$sigma] );
}

sub capillary {
    my ( $mu, $v, $sigma )
        = Math::RiceMath::Dimensional::Convection::_args( 'PNP', 'mu v sigma', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $mu, $v ], [$sigma] );
}

sub bond {
    my ( $drho, $g, $l, $sigma )
        = Math::RiceMath::Dimensional::Convection::_args( 'FPPP', 'drho g l sigma', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $drho, $g, $l, $l ], [$sigma] );
}

sub archimedes {
    my ( $rho, $drho, $g, $l, $mu )
        = Math::RiceMath::Dimensional::Convection::_args( 'PFPPP', 'rho drho g l mu', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $rho, $drho, $g, $l, $l, $l ],
        [ $mu, $mu ] );
}

sub galilei {
    my ( $g, $l, $nu ) = Math::RiceMath::Dimensional::Convection::_args( 'PPP', 'g l nu', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $g, $l, $l, $l ], [ $nu, $nu ] );
}

sub morton {
    my ( $g, $mu, $drho, $rho, $sigma )
        = Math::RiceMath::Dimensional::Convection::_args( 'PNFPP', 'g mu drho rho sigma', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $g, $mu, $mu, $mu, $mu, $drho ],
        [ $rho, $rho, $sigma, $sigma, $sigma ] );
}

sub ohnesorge {
    my ( $mu, $rho, $sigma, $l )
        = Math::RiceMath::Dimensional::Convection::_args( 'NPPP', 'mu rho sigma l', @_ );
    return Math::RiceMath::Dimensional::Flow::_sqrt_ratio( [ $mu, $mu ], [ $rho, $sigma, $l ] );
}

sub dean {
    my ( $rho, $v, $d, $mu, $dc )
        = Math::RiceMath::Dimensional::Convection::_args( 'PNPPP', 'rho v d mu dc', @_ );
    return Math::RiceMath::Dimensional::Flow::_sqrt_ratio( [ $rho, $rho, $v, $v, $d, $d, $d ],
        [ $mu, $mu, $dc ] );
}

sub rossby {
    my ( $v, $f, $l ) = Math::RiceMath::Dimensional::Convection::_args( 'NPP', 'v f l', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [$v], [ $f, $l ] );
}

sub ekman {
    my ( $nu, $f, $l ) = Math::RiceMath::Dimensional::Convection::_args( 'NPP', 'nu f l', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [$nu], [ $f, $l, $l ] );
}

sub cauchy {
    my ( $rho, $v, $k_bulk )
        = Math::RiceMath::Dimensional::Convection::_args( 'PNP', 'rho v k_bulk', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $rho, $v, $v ], [$k_bulk] );
}

sub stokes_number {
    my ( $tau, $v, $l ) = Math::RiceMath::Dimensional::Convection::_args( 'NNP', 'tau v l', @_ );
    return Math::RiceMath::Dimensional::Convection::_ratio( [ $tau, $v ], [$l] );
}

sub hartmann {
    my ( $b, $l, $sigma_e, $mu )
        = Math::RiceMath::Dimensional::Convection::_args( 'NPNP', 'b l sigma_e mu', @_ );
    return Math::RiceMath::Dimensional::Flow::_sqrt_ratio( [ $b, $b, $l, $l, $sigma_e ], [$mu] );
}

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional::Forces - Dimensionless forces numbers

=head1 DESCRIPTION

Uses coherent units and Rust factor order. P means finite and positive; N means
finite and nonnegative; F means finite with either sign. Checks all arguments
in signature order before computing. Throws C<Error::InvalidInput> for the first
invalid argument and C<Error::NoValue> if the result is not finite.

=head2 strouhal( $f, $l, $v )

C<(f l) / (v)>. Input rules in order: C<NPP>.

=head2 knudsen( $lambda, $l )

C<(lambda) / (l)>. Input rules in order: C<PP>.

=head2 weber( $rho, $v, $l, $sigma )

C<(rho v v l) / (sigma)>. Input rules in order: C<PNPP>.

=head2 capillary( $mu, $v, $sigma )

C<(mu v) / (sigma)>. Input rules in order: C<PNP>.

=head2 bond( $drho, $g, $l, $sigma )

C<(drho g l l) / (sigma)>. Input rules in order: C<FPPP>.

=head2 archimedes( $rho, $drho, $g, $l, $mu )

C<(rho drho g l l l) / (mu mu)>. Input rules in order: C<PFPPP>.

=head2 galilei( $g, $l, $nu )

C<(g l l l) / (nu nu)>. Input rules in order: C<PPP>.

=head2 morton( $g, $mu, $drho, $rho, $sigma )

C<(g mu mu mu mu drho) / (rho rho sigma sigma sigma)>. Input rules in order: C<PNFPP>.

=head2 ohnesorge( $mu, $rho, $sigma, $l )

C<sqrt((mu mu) / (rho sigma l))>. Input rules in order: C<NPPP>.

=head2 dean( $rho, $v, $d, $mu, $dc )

C<sqrt((rho rho v v d d d) / (mu mu dc))>. Input rules in order: C<PNPPP>.

=head2 rossby( $v, $f, $l )

C<(v) / (f l)>. Input rules in order: C<NPP>.

=head2 ekman( $nu, $f, $l )

C<(nu) / (f l l)>. Input rules in order: C<NPP>.

=head2 cauchy( $rho, $v, $k_bulk )

C<(rho v v) / (k_bulk)>. Input rules in order: C<PNP>.

=head2 stokes_number( $tau, $v, $l )

C<(tau v) / (l)>. Input rules in order: C<NNP>.

=head2 hartmann( $b, $l, $sigma_e, $mu )

C<sqrt((b b l l sigma_e) / (mu))>. Input rules in order: C<NPNP>.

=cut
