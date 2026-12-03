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

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(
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

C<Matrix> provides C<rank>, C<product_dimension> and the C<Matrix::Echelon> type.
C<Notation> provides C<format_dimension> and C<parse_dimension>.
C<Nullspace> provides C<nullspace_basis> for primitive integer groups.

=head1 LICENSE

MIT OR Apache-2.0

=cut
