package Math::RiceMath::Dimensional::Mass;

use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Dimensional::Flow;

our $VERSION = 'v0.1.1';
our @EXPORT_OK
    = qw(schmidt sherwood lewis mass_peclet damkohler thiele_modulus mass_stanton mass_biot);

# Each number calls the shared scaled evaluator of Flow with the Rust factor order.
sub _eval {
    my ( $rules, $names, $factors, $value ) = @_;
    return Math::RiceMath::Dimensional::Flow::evaluate( $rules, $names, $value, $factors );
}

sub schmidt        { my @v = @_; return _eval( 'PP', 'nu d', [ [0], [1], 0 ], \@v ); }
sub sherwood       { my @v = @_; return _eval( 'NPP', 'hm l d', [ [ 0, 1 ], [2], 0 ], \@v ); }
sub lewis          { my @v = @_; return _eval( 'PP', 'alpha d', [ [0], [1], 0 ], \@v ); }
sub mass_peclet    { my @v = @_; return _eval( 'NPP', 'v l d', [ [ 0, 1 ], [2], 0 ], \@v ); }
sub damkohler      { my @v = @_; return _eval( 'NPP', 'k l v', [ [ 0, 1 ], [2], 0 ], \@v ); }
sub thiele_modulus { my @v = @_; return _eval( 'NNP', 'l k d', [ [ 0, 0, 1 ], [2], 1 ], \@v ); }
sub mass_stanton   { my @v = @_; return _eval( 'NP', 'hm v', [ [0], [1], 0 ], \@v ); }
sub mass_biot      { my @v = @_; return _eval( 'NPP', 'hm l d', [ [ 0, 1 ], [2], 0 ], \@v ); }

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional::Mass - Dimensionless mass transfer numbers

=head1 DESCRIPTION

Coherent units; Rust factor order. P: finite positive; N: finite nonnegative.
Throws C<Error::InvalidInput> for the first invalid argument in signature order,
or C<Error::NoValue> for a nonfinite result.

=over 4

=item schmidt( $nu, $d ): C<(nu) / (d)>. Input rules in order: C<PP>.

=item sherwood( $hm, $l, $d ): C<(hm l) / (d)>. Input rules in order: C<NPP>.

=item lewis( $alpha, $d ): C<(alpha) / (d)>. Input rules in order: C<PP>.

=item mass_peclet( $v, $l, $d ): C<(v l) / (d)>. Input rules in order: C<NPP>.

=item damkohler( $k, $l, $v ): C<(k l) / (v)>. Input rules in order: C<NPP>.

=item thiele_modulus( $l, $k, $d ): C<sqrt((l l k) / (d))>. Input rules in order: C<NNP>.

=item mass_stanton( $hm, $v ): C<(hm) / (v)>. Input rules in order: C<NP>.

=item mass_biot( $hm, $l, $d ): C<(hm l) / (d)>. Input rules in order: C<NPP>.

=back

=head1 SYNOPSIS

 use Math::RiceMath::Dimensional::Mass qw(schmidt);
 print schmidt(2, 4);

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
