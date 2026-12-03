package Math::RiceMath::Dimensional::Forces;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Dimensional::Error;
use Math::RiceMath::Dimensional::Flow;
our $VERSION = '0.1.0';
our @EXPORT_OK
    = qw(strouhal knudsen weber capillary bond archimedes galilei morton ohnesorge dean rossby ekman cauchy stokes_number hartmann);

sub strouhal {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate( 'NPP', 'f l v', \@value, [ 0, 1 ], [2], 0 );
}

sub knudsen {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate( 'PP', 'lambda l', \@value, [0], [1], 0 );
}

sub weber {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate(
        'PNPP',  'rho v l sigma',
        \@value, [ 0, 1, 1, 2 ],
        [3],     0
    );
}

sub capillary {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate( 'PNP', 'mu v sigma', \@value, [ 0, 1 ],
        [2], 0 );
}

sub bond {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate(
        'FPPP',  'drho g l sigma',
        \@value, [ 0, 1, 2, 2 ],
        [3],     0
    );
}

sub archimedes {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate(
        'PFPPP', 'rho drho g l mu',
        \@value,
        [ 0, 1, 2, 3, 3, 3 ],
        [ 4, 4 ], 0
    );
}

sub galilei {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate(
        'PPP', 'g l nu', \@value,
        [ 0, 1, 1, 1 ],
        [ 2, 2 ], 0
    );
}

sub morton {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate(
        'PNFPP', 'g mu drho rho sigma',
        \@value,
        [ 0, 1, 1, 1, 1, 2 ],
        [ 3, 3, 4, 4, 4 ], 0
    );
}

sub ohnesorge {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate(
        'NPPP', 'mu rho sigma l',
        \@value,
        [ 0, 0 ],
        [ 1, 2, 3 ], 1
    );
}

sub dean {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate(
        'PNPPP', 'rho v d mu dc',
        \@value,
        [ 0, 0, 1, 1, 2, 2, 2 ],
        [ 3, 3, 4 ], 1
    );
}

sub rossby {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate( 'NPP', 'v f l', \@value, [0], [ 1, 2 ], 0 );
}

sub ekman {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate( 'NPP', 'nu f l', \@value, [0], [ 1, 2, 2 ],
        0 );
}

sub cauchy {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate( 'PNP', 'rho v k_bulk', \@value, [ 0, 1, 1 ],
        [2], 0 );
}

sub stokes_number {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate( 'NNP', 'tau v l', \@value, [ 0, 1 ], [2],
        0 );
}

sub hartmann {
    my @value = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate(
        'NPNP',  'b l sigma_e mu',
        \@value, [ 0, 0, 1, 1, 2 ],
        [3],     1
    );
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
