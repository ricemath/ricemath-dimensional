package Math::RiceMath::Dimensional;

use 5.020;
use strict;
use warnings;
use Exporter qw(import);

use Math::RiceMath::Dimensional::Error;
use Math::RiceMath::Dimensional::Dimension;
use Math::RiceMath::Dimensional::Rational;
use Math::RiceMath::Dimensional::Catalog;
use Math::RiceMath::Dimensional::Convection;
use Math::RiceMath::Dimensional::Flow;
use Math::RiceMath::Dimensional::Forces;
use Math::RiceMath::Dimensional::Heat;
use Math::RiceMath::Dimensional::Mass;

use Math::RiceMath::Dimensional::Matrix;
use Math::RiceMath::Dimensional::Notation;
use Math::RiceMath::Dimensional::Nullspace;
use Math::RiceMath::Dimensional::Pi;
our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(
    Math::RiceMath::Dimensional::Pi
    Math::RiceMath::Dimensional::Nullspace
    Math::RiceMath::Dimensional::Notation
    Math::RiceMath::Dimensional::Matrix
    Math::RiceMath::Dimensional::Error
    Math::RiceMath::Dimensional::Dimension
    Math::RiceMath::Dimensional::Rational
    Math::RiceMath::Dimensional::Catalog
    Math::RiceMath::Dimensional::Convection
    Math::RiceMath::Dimensional::Flow
    Math::RiceMath::Dimensional::Forces
    Math::RiceMath::Dimensional::Heat
    Math::RiceMath::Dimensional::Mass
);

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional - Pure-Perl dimensional analysis

=head1 DESCRIPTION

A pure-Perl port of the dimensional analysis API. It needs only the Perl core.

=head1 EXACT MATRIX AND NOTATION

C<Matrix>: C<rank>, C<product_dimension>, C<Matrix::Echelon>. C<Notation>:
C<format_dimension>, C<parse_dimension>. C<Nullspace>: C<nullspace_basis>.

=head1 PI GROUPS AND SIMILARITY

C<Pi>: C<default_repeating>, C<repeating_by_preference>, C<is_repeating_set>,
C<pi_groups>, C<pi_value>, C<prototype_value>. See L<Math::RiceMath::Dimensional::Pi>
for arguments and validation rules.

=head1 LICENSE

MIT OR Apache-2.0

=cut
