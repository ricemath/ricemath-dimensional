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

=encoding utf8

=head1 NAME

Math::RiceMath::Dimensional - Dimensionless numbers and exact dimensional analysis

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

 use strict;
 use warnings;
 use Math::RiceMath::Dimensional ();
 use Math::RiceMath::Dimensional::Flow qw(reynolds);
 use Math::RiceMath::Dimensional::Heat qw(prandtl);

 # Test numbers only. These are not material property data.
 printf "Re: %.6g\n", reynolds(2, 3, 4, 2);
 printf "Pr: %.6g\n", prandtl(2, 3, 4);

This prints C<Re: 12> and C<Pr: 1.5> on separate lines.

=head1 DESCRIPTION

This library calculates named dimensionless numbers. It also finds exact matrix ranks, integer nullspace vectors and Buckingham pi groups. It can read and write dimension text and match a model measurement to a prototype measurement. It is  <<cut 62 chars by kit>>

Use one coherent unit system, such as SI. The library supplies no unit conversion factors, material properties or correlations.

=head1 INSTALLATION

Use Perl 5.20 or later. Install from CPAN with:

 cpanm Math::RiceMath::Dimensional

=head1 EXPORTS

Nothing is exported by default. Import functions from their own submodules:

 use Math::RiceMath::Dimensional::Flow qw(reynolds mach);

Each function module lists its optional imports in C<@EXPORT_OK>. The root C<@EXPORT_OK> lists the submodule names documented below. It does not provide function aliases. Load the root with an empty import list, as the SYNOPSIS shows. Use c <<cut 48 chars by kit>>

=head1 FUNCTIONS

All array arguments are array references. Indices start at zero. Import each function from its section's module. Call forms below use these imports. C<InvalidInput> and C<NoValue> mean the full error classes in L</ERRORS>. Each float functi <<cut 336 chars by kit>>

For matrix examples, use this shared setup:

 my $D = 'Math::RiceMath::Dimensional::Dimension';
 my @vars = map { $D->named($_) } qw(LENGTH TIME SPEED);
 my @out = (0) x 16;
 my $R = 'Math::RiceMath::Dimensional::Rational';
 my @group = map { $R->from_int($_) } (1, -1, -1);

=head2 Math::RiceMath::Dimensional::Pi

Build exact pi groups and evaluate similarity calculations. See L<Math::RiceMath::Dimensional::Pi>. Chooses measurements that can cancel the units of the others. Call C<default_repeating($vars, $out)>. Matrix limits are as for rank. The out <<cut 2766 chars by kit>>

=head2 Math::RiceMath::Dimensional::Nullspace

Build primitive integer vectors whose dimensions cancel. See L<Math::RiceMath::Dimensional::Nullspace>. Finds independent ways to combine measurements so their units cancel. Call C<nullspace_basis($vars, $out)>. Matrix limits are as for ran <<cut 379 chars by kit>>

=head2 Math::RiceMath::Dimensional::Notation

Read and write dimension text. See L<Math::RiceMath::Dimensional::Notation>. Writes the kind of measurement as short text. Call C<format_dimension($dimension, $buf)>. Supply a Dimension with i32 powers and an array with enough space for the <<cut 728 chars by kit>>

=head2 Math::RiceMath::Dimensional::Matrix

Calculate exact rank, product dimensions and reduced echelon forms. See L<Math::RiceMath::Dimensional::Matrix>. Counts the independent measurement kinds in a list. Call C<rank($vars)>. 1 to 16 Dimension objects, each base power within +/-16 <<cut 485 chars by kit>>

=head2 Math::RiceMath::Dimensional::Error

Catch typed errors. The methods are described in L</ERRORS>. See L<Math::RiceMath::Dimensional::Error>.

=head2 Math::RiceMath::Dimensional::Dimension

Store seven integer base powers in M, L, T, I, temperature, amount and luminous intensity order. Call C<< $D->new(0,1,0,0,0,0,0) >> to make a length. Use seven i32 powers. C<product>, C<quotient> and C<power> return Dimension objects and th <<cut 168 chars by kit>>

=head2 Math::RiceMath::Dimensional::Rational

Store reduced exact fractions with positive denominators and i64 parts. Call C<< $R->new(1,2) >> to make one half. C<from_int> accepts an i64 integer. C<zero> and C<one> construct constants. C<numer> and C<denom> return integer parts. C<is_ <<cut 443 chars by kit>>

=head2 Math::RiceMath::Dimensional::Catalog

Look up definitions and factor dimensions. Number hashes have C<symbol>, C<name>, C<function>, C<definition>, C<denominator> and C<factors>. Factor hashes have C<name>, C<exponent> and C<dimension>. Divide factor powers by the Number denomi <<cut 631 chars by kit>>

=head2 Math::RiceMath::Dimensional::Convection

Calculate dimensionless numbers for motion caused by heating. See L<Math::RiceMath::Dimensional::Convection>. Compares motion caused by a temperature-related density change with resistance to flow. Call C<grashof($g, $beta, $dt, $l, $nu)>.  <<cut 807 chars by kit>>

=head2 Math::RiceMath::Dimensional::Flow

Calculate dimensionless numbers for fluid motion. See L<Math::RiceMath::Dimensional::Flow>. Compares the tendency of a flow to keep moving with its resistance to flow. Call C<reynolds($rho, $v, $l, $mu)>. Inputs: C<rho> P; C<v> N; C<l> P; C <<cut 765 chars by kit>>

=head2 Math::RiceMath::Dimensional::Forces

Calculate dimensionless numbers for forces and motion. See L<Math::RiceMath::Dimensional::Forces>. Compares the rate of a repeated motion with the time for flow to pass a length. Call C<strouhal($f, $l, $v)>. Inputs: C<f> N; C<l> P; C<v> P. <<cut 2920 chars by kit>>

=head2 Math::RiceMath::Dimensional::Heat

Calculate dimensionless numbers for heat transfer. See L<Math::RiceMath::Dimensional::Heat>. Compares how fast motion spreads with how fast heat spreads. Call C<prandtl($cp, $mu, $k)>. Inputs: C<cp> P; C<mu> P; C<k> P. Example: C<< print pr <<cut 1813 chars by kit>>

=head2 Math::RiceMath::Dimensional::Mass

Calculate dimensionless numbers for substance transfer and reaction. See L<Math::RiceMath::Dimensional::Mass>. Compares how fast motion spreads with how fast a substance spreads. Call C<schmidt($nu, $d)>. Inputs: C<nu> P; C<d> P. Example: C <<cut 1358 chars by kit>>

=head1 ERRORS

Fallible functions throw objects. Catch them with C<eval>. Save C<$@> at once. Check C<ref($error)> before C<< $error->isa(...) >>. Both variants inherit from L<Math::RiceMath::Dimensional::Error>. String conversion gives the message.

C<Math::RiceMath::Dimensional::Error::InvalidInput> reports the first invalid argument in call order. C<kind> returns C<InvalidInput>. C<name> names the argument. C<reason> explains its rule. A zero rational divisor uses C<divisor>.

C<Math::RiceMath::Dimensional::Error::NoValue> reports a nonfinite result or an integer overflow. C<kind> returns C<NoValue>. C<reason> explains the failure. C<name> is undefined.

Both classes provide C<message>, C<kind>, C<name> and C<reason> accessors. Their fields have the same names. C<new(%fields)> constructs an error object. C<throw(%fields)> throws it. The variants set their own kind and message.

 my $ok = eval { reynolds(2, 3, 4, 0); 1 };
 my $error = $@;
 if (!$ok && ref($error) &&
     $error->isa('Math::RiceMath::Dimensional::Error::InvalidInput')) {
     print $error->name, ": ", $error->reason, "\n";
 }

=head1 NUMBER TYPES AND ACCURACY

Numeric functions use Perl numbers, with double precision and no separate single-precision API. Use coherent units. Dimension objects store seven integer powers, not measured quantities. Rational objects store exact reduced fractions with p <<cut 230 chars by kit>>

C<to_string> returns an integer string or C<p/q>. Dimension text uses base order. C<format_dimension> returns text and writes UTF-8 byte integers into its buffer. C<parse_dimension> accepts a Perl string.

Tests compare numeric results with independent reference values at each row's allowed error. Exact fraction and dimension results must be equal. The Rust validation report is not a Perl accuracy bound. No same-bit result across Perl platfor <<cut 121 chars by kit>>

=head1 SEE ALSO

L<Math::RiceMath::Dimensional::Dimension>, L<Math::RiceMath::Dimensional::Rational>, L<Math::RiceMath::Dimensional::Matrix>, L<Math::RiceMath::Dimensional::Nullspace>, L<Math::RiceMath::Dimensional::Pi>, L<Math::RiceMath::Dimensional::Notat <<cut 443 chars by kit>>

=head1 SUPPORT

Report issues at L<GitHub|https://github.com/ricemath/ricemath-dimensional/issues>. Read the published module at L<MetaCPAN|https://metacpan.org/pod/Math::RiceMath::Dimensional>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0. See the distribution's LICENSE file. L<justanyone.com|https://justanyone.com> is the author's home page.

=cut

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 14051 bytes)