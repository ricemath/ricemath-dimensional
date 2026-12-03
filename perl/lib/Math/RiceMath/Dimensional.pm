package Math::RiceMath::Dimensional;

use 5.020;
use strict;
use warnings;
use Exporter qw(import);

use Math::RiceMath::Dimensional::Error;
use Math::RiceMath::Dimensional::Dimension;
use Math::RiceMath::Dimensional::Rational;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(
    Math::RiceMath::Dimensional::Error
    Math::RiceMath::Dimensional::Dimension
    Math::RiceMath::Dimensional::Rational
);

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional - Pure-Perl dimensional analysis

=head1 SYNOPSIS

    use Math::RiceMath::Dimensional ();

=head1 DESCRIPTION

A pure-Perl port of the dimensional analysis API. This distribution scaffold
exports no functions yet. Runtime dependencies are limited to the Perl core.

=head1 LICENSE

MIT OR Apache-2.0

This software is available under either the MIT license or the Apache License,
Version 2.0, at your option.

=cut
