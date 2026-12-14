package Math::RiceMath::Dimensional::Heat;

use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Dimensional::Flow;

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(prandtl nusselt biot peclet stanton fourier jakob stefan graetz boiling);

# Each number calls the shared scaled evaluator of Flow with the Rust factor order.
sub _eval {
    my ( $rules, $names, $factors, $value ) = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate( $rules, $names, $value, $factors );
}

sub prandtl { my @v = @_; return _eval( 'PPP', 'cp mu k', [ [ 0, 1 ], [2], 0 ], \@v ); }
sub nusselt { my @v = @_; return _eval( 'NPP', 'h l k', [ [ 0, 1 ], [2], 0 ], \@v ); }
sub biot    { my @v = @_; return _eval( 'NPP', 'h l k', [ [ 0, 1 ], [2], 0 ], \@v ); }
sub peclet  { my @v = @_; return _eval( 'NPP', 'v l alpha', [ [ 0, 1 ], [2], 0 ], \@v ); }
sub stanton { my @v = @_; return _eval( 'NPPP', 'h rho v cp', [ [0], [ 1, 2, 3 ], 0 ], \@v ); }
sub fourier { my @v = @_; return _eval( 'PNP', 'alpha t l', [ [ 0, 1 ], [ 2, 2 ], 0 ], \@v ); }
sub jakob   { my @v = @_; return _eval( 'PFP', 'cp dt h_fg', [ [ 0, 1 ], [2], 0 ], \@v ); }
sub stefan  { my @v = @_; return _eval( 'PFP', 'cp dt l_f', [ [ 0, 1 ], [2], 0 ], \@v ); }
sub graetz { my @v = @_; return _eval( 'NPPP', 'v d x alpha', [ [ 0, 1, 1 ], [ 2, 3 ], 0 ], \@v ); }
sub boiling { my @v = @_; return _eval( 'NPP', 'q mass_flux h_fg', [ [0], [ 1, 2 ], 0 ], \@v ); }

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional::Heat - Dimensionless heat transfer numbers

=head1 DESCRIPTION

Coherent units; Rust factor order. P: finite positive; N: finite nonnegative; F: finite.
Throws C<Error::InvalidInput> for the first invalid argument in signature order,
or C<Error::NoValue> for a nonfinite result.

=over 4

=item prandtl( $cp, $mu, $k ): C<(cp mu) / (k)>. Input rules in order: C<PPP>.

=item nusselt( $h, $l, $k ): C<(h l) / (k)>. Input rules in order: C<NPP>.

=item biot( $h, $l, $k ): C<(h l) / (k)>. Input rules in order: C<NPP>.

=item peclet( $v, $l, $alpha ): C<(v l) / (alpha)>. Input rules in order: C<NPP>.

=item stanton( $h, $rho, $v, $cp ): C<(h) / (rho v cp)>. Input rules in order: C<NPPP>.

=item fourier( $alpha, $t, $l ): C<(alpha t) / (l l)>. Input rules in order: C<PNP>.

=item jakob( $cp, $dt, $h_fg ): C<(cp dt) / (h_fg)>. Input rules in order: C<PFP>.

=item stefan( $cp, $dt, $l_f ): C<(cp dt) / (l_f)>. Input rules in order: C<PFP>.

=item graetz( $v, $d, $x, $alpha ): C<(v d d) / (x alpha)>. Input rules in order: C<NPPP>.

=item boiling( $q, $mass_flux, $h_fg ): C<(q) / (mass_flux h_fg)>. Input rules in order: C<NPP>.

=back

=head1 SYNOPSIS

 use Math::RiceMath::Dimensional::Heat qw(prandtl);
 print prandtl(2, 3, 4);

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
