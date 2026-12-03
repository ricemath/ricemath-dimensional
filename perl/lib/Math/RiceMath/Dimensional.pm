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

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(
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

=head1 LICENSE

MIT OR Apache-2.0

=cut
