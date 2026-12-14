package Math::RiceMath::Dimensional::Forces;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Dimensional::Flow;
sub _evaluate { my @v = @_; return Math::RiceMath::Dimensional::Flow::evaluate(@v); }

our $VERSION = 'v0.1.1';
our @EXPORT_OK
    = qw(strouhal knudsen weber capillary bond archimedes galilei morton ohnesorge dean rossby ekman cauchy stokes_number hartmann);
sub strouhal { my @v = @_; return _evaluate( 'NPP', 'f l v', \@v, [ [ 0, 1 ], [2], 0 ] ); }
sub knudsen { my @v = @_; return _evaluate( 'PP', 'lambda l', \@v, [ [0], [1], 0 ] ); }

sub weber {
    my @v = @_;
    return _evaluate( 'PNPP', 'rho v l sigma', \@v, [ [ 0, 1, 1, 2 ], [3], 0 ] );
}
sub capillary { my @v = @_; return _evaluate( 'PNP', 'mu v sigma', \@v, [ [ 0, 1 ], [2], 0 ] ); }

sub bond {
    my @v = @_;
    return _evaluate( 'FPPP', 'drho g l sigma', \@v, [ [ 0, 1, 2, 2 ], [3], 0 ] );
}

sub archimedes {
    my @v = @_;
    return _evaluate( 'PFPPP', 'rho drho g l mu', \@v, [ [ 0, 1, 2, 3, 3, 3 ], [ 4, 4 ], 0 ] );
}

sub galilei {
    my @v = @_;
    return _evaluate( 'PPP', 'g l nu', \@v, [ [ 0, 1, 1, 1 ], [ 2, 2 ], 0 ] );
}

sub morton {
    my @v = @_;
    return _evaluate( 'PNFPP', 'g mu drho rho sigma',
        \@v, [ [ 0, 1, 1, 1, 1, 2 ], [ 3, 3, 4, 4, 4 ], 0 ] );
}

sub ohnesorge {
    my @v = @_;
    return _evaluate( 'NPPP', 'mu rho sigma l', \@v, [ [ 0, 0 ], [ 1, 2, 3 ], 1 ] );
}

sub dean {
    my @v = @_;
    return _evaluate( 'PNPPP', 'rho v d mu dc', \@v, [ [ 0, 0, 1, 1, 2, 2, 2 ], [ 3, 3, 4 ], 1 ] );
}
sub rossby { my @v = @_; return _evaluate( 'NPP', 'v f l', \@v, [ [0], [ 1, 2 ], 0 ] ); }
sub ekman  { my @v = @_; return _evaluate( 'NPP', 'nu f l', \@v, [ [0], [ 1, 2, 2 ], 0 ] ); }
sub cauchy { my @v = @_; return _evaluate( 'PNP', 'rho v k_bulk', \@v, [ [ 0, 1, 1 ], [2], 0 ] ); }
sub stokes_number { my @v = @_; return _evaluate( 'NNP', 'tau v l', \@v, [ [ 0, 1 ], [2], 0 ] ); }

sub hartmann {
    my @v = @_;
    return _evaluate( 'NPNP', 'b l sigma_e mu', \@v, [ [ 0, 0, 1, 1, 2 ], [3], 1 ] );
}

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional::Forces - Dimensionless forces numbers

=head1 DESCRIPTION

Coherent units; Rust factor order. P: finite positive; N: finite nonnegative; F: finite.
Throws C<Error::InvalidInput> for the first invalid argument in signature order,
or C<Error::NoValue> for a nonfinite result.

=over 4

=item strouhal( $f, $l, $v ): C<(f l) / (v)>. Input rules in order: C<NPP>.

=item knudsen( $lambda, $l ): C<(lambda) / (l)>. Input rules in order: C<PP>.

=item weber( $rho, $v, $l, $sigma ): C<(rho v v l) / (sigma)>. Input rules in order: C<PNPP>.

=item capillary( $mu, $v, $sigma ): C<(mu v) / (sigma)>. Input rules in order: C<PNP>.

=item bond( $drho, $g, $l, $sigma ): C<(drho g l l) / (sigma)>. Input rules in order: C<FPPP>.

=item archimedes( $rho, $drho, $g, $l, $mu ): C<(rho drho g l l l) / (mu mu)>. Input rules in order: C<PFPPP>.

=item galilei( $g, $l, $nu ): C<(g l l l) / (nu nu)>. Input rules in order: C<PPP>.

=item morton( $g, $mu, $drho, $rho, $sigma ): C<(g mu mu mu mu drho) / (rho rho sigma sigma sigma)>. Input rules in order: C<PNFPP>.

=item ohnesorge( $mu, $rho, $sigma, $l ): C<sqrt((mu mu) / (rho sigma l))>. Input rules in order: C<NPPP>.

=item dean( $rho, $v, $d, $mu, $dc ): C<sqrt((rho rho v v d d d) / (mu mu dc))>. Input rules in order: C<PNPPP>.

=item rossby( $v, $f, $l ): C<(v) / (f l)>. Input rules in order: C<NPP>.

=item ekman( $nu, $f, $l ): C<(nu) / (f l l)>. Input rules in order: C<NPP>.

=item cauchy( $rho, $v, $k_bulk ): C<(rho v v) / (k_bulk)>. Input rules in order: C<PNP>.

=item stokes_number( $tau, $v, $l ): C<(tau v) / (l)>. Input rules in order: C<NNP>.

=item hartmann( $b, $l, $sigma_e, $mu ): C<sqrt((b b l l sigma_e) / (mu))>. Input rules in order: C<NPNP>.

=back

=head1 SYNOPSIS

 use Math::RiceMath::Dimensional::Forces qw(weber);
 print weber(2, 3, 4, 2);

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
