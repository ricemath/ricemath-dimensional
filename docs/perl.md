# Perl port

## Status

`Math::RiceMath::Dimensional` version 0.1.0 in `perl/` is not on CPAN.
Nothing has been uploaded. All numbers in the example and tests are test numbers,
not material or fluid property data. The library defines dimensional analysis and
named dimensionless numbers; it supplies no unit conversions or correlations.

## Why this route

This is a pure-Perl port, with no compiler or native library to build. Its runtime
uses only the Perl core, including `Math::BigInt` for checked exact arithmetic.
Unlike the [C binding](c-api.md) and [Python package](python.md), it evaluates the
formulas in Perl. Float functions use the scaled product method and Perl's native
numeric type; there are no separate `_f32` functions. Fixture tests replay both
float grids with the corresponding tolerances; this is not a promise of equal
bits across interpreters or platforms.

## Setup

Use Perl 5.20 or later. From the repository root, no installation is needed:

```sh
perl -Iperl/lib perl/examples/example.pl
prove -I perl/lib -r perl/t
```

Tests require `Test2::V0`; the library has no non-core runtime dependency.
To prepare a local tarball, copy `perl/` into a temporary directory outside the
checkout, enter that copy, and run:

```sh
perl Makefile.PL
make distcheck
make dist
```

These commands do not publish it. `21-dist.t` performs this check in a temporary
copy and confirms that the example and new tests are packaged. The full test
suite refers to repository fixtures, the Cargo version and this document; run
`prove` from a complete checkout. Keep build artifacts outside `perl/`, whose
inventory test requires its files to match `MANIFEST` exactly.

## API

Import functions from their submodule, for example
`use Math::RiceMath::Dimensional::Flow qw(reynolds);`. Nothing is exported by
default. The root module loads the packages below; its `@EXPORT_OK` lists package
names, rather than the individual functions. Use the submodule imports shown in
the example. Arguments below are in call order. `$vars`, `$out`, `$group`,
`$values`, `$order`, `$repeating`, `$model`, `$prototype`, `$exponents` and `$buf`
are array references. Indices are zero based. `$out` and `$buf` must already have
enough slots, for example `my @out = (0) x 16`; unused tail slots are unchanged.

Dimensions hold seven signed 32-bit exponents in order M, L, T, I, Θ, N, J.
Matrix operations require 1 to 16 Dimension objects, each exponent within ±16.
Rationals are reduced with a positive denominator and signed 64-bit parts.

### Named numbers

Each function returns a dimensionless Perl number. Use one coherent unit system.
Rules in argument order: P means finite and positive; N means finite and
nonnegative; F means finite with either sign. See each module's POD for formulas.

| Module | Function | Arguments | Result | Rules |
|---|---|---|---|---|
| `Flow` | `reynolds` | `$rho, $v, $l, $mu` | number | PNPP |
| `Flow` | `reynolds_kinematic` | `$v, $l, $nu` | number | NPP |
| `Flow` | `mach` | `$v, $c` | number | NP |
| `Flow` | `froude` | `$v, $g, $l` | number | NPP |
| `Flow` | `euler` | `$dp, $rho, $v` | number | FPP |
| `Forces` | `strouhal` | `$f, $l, $v` | number | NPP |
| `Forces` | `knudsen` | `$lambda, $l` | number | PP |
| `Forces` | `weber` | `$rho, $v, $l, $sigma` | number | PNPP |
| `Forces` | `capillary` | `$mu, $v, $sigma` | number | PNP |
| `Forces` | `bond` | `$drho, $g, $l, $sigma` | number | FPPP |
| `Forces` | `archimedes` | `$rho, $drho, $g, $l, $mu` | number | PFPPP |
| `Forces` | `galilei` | `$g, $l, $nu` | number | PPP |
| `Forces` | `morton` | `$g, $mu, $drho, $rho, $sigma` | number | PNFPP |
| `Forces` | `ohnesorge` | `$mu, $rho, $sigma, $l` | number | NPPP |
| `Forces` | `dean` | `$rho, $v, $d, $mu, $dc` | number | PNPPP |
| `Forces` | `rossby` | `$v, $f, $l` | number | NPP |
| `Forces` | `ekman` | `$nu, $f, $l` | number | NPP |
| `Forces` | `cauchy` | `$rho, $v, $k_bulk` | number | PNP |
| `Forces` | `stokes_number` | `$tau, $v, $l` | number | NNP |
| `Forces` | `hartmann` | `$b, $l, $sigma_e, $mu` | number | NPNP |
| `Heat` | `prandtl` | `$cp, $mu, $k` | number | PPP |
| `Heat` | `nusselt` | `$h, $l, $k` | number | NPP |
| `Heat` | `biot` | `$h, $l, $k` | number | NPP |
| `Heat` | `peclet` | `$v, $l, $alpha` | number | NPP |
| `Heat` | `stanton` | `$h, $rho, $v, $cp` | number | NPPP |
| `Heat` | `fourier` | `$alpha, $t, $l` | number | PNP |
| `Heat` | `jakob` | `$cp, $dt, $h_fg` | number | PFP |
| `Heat` | `stefan` | `$cp, $dt, $l_f` | number | PFP |
| `Heat` | `graetz` | `$v, $d, $x, $alpha` | number | NPPP |
| `Heat` | `boiling` | `$q, $mass_flux, $h_fg` | number | NPP |
| `Convection` | `grashof` | `$g, $beta, $dt, $l, $nu` | number | PFFPP |
| `Convection` | `rayleigh` | `$g, $beta, $dt, $l, $nu, $alpha` | number | PFFPPP |
| `Convection` | `richardson` | `$g, $beta, $dt, $l, $v` | number | PFFPP |
| `Convection` | `eckert` | `$v, $cp, $dt` | number | NPF |
| `Mass` | `schmidt` | `$nu, $d` | number | PP |
| `Mass` | `sherwood` | `$hm, $l, $d` | number | NPP |
| `Mass` | `lewis` | `$alpha, $d` | number | PP |
| `Mass` | `mass_peclet` | `$v, $l, $d` | number | NPP |
| `Mass` | `damkohler` | `$k, $l, $v` | number | NPP |
| `Mass` | `thiele_modulus` | `$l, $k, $d` | number | NNP |
| `Mass` | `mass_stanton` | `$hm, $v` | number | NP |
| `Mass` | `mass_biot` | `$hm, $l, $d` | number | NPP |

`eckert` also requires nonzero `$dt`.

### Exact analysis, notation and catalog

| Module | Function | Arguments | Result |
|---|---|---|---|
| Matrix | `rank` | `$vars` | rank integer |
| Matrix | `product_dimension` | `$vars, $exponents` | Dimension; one integer exponent per variable |
| Nullspace | `nullspace_basis` | `$vars, $out` | count of primitive integer rows written; capacity ≥ n − rank |
| Pi | `default_repeating` | `$vars, $out` | rank; writes pivot indices; capacity ≥ rank |
| Pi | `repeating_by_preference` | `$vars, $order, $out` | rank; writes original indices in preference order; order is a permutation |
| Pi | `is_repeating_set` | `$vars, $repeating` | boolean: whether the distinct in-range indices form a basis |
| Pi | `pi_groups` | `$vars, $repeating, $out` | count of Rational rows written; capacity ≥ n − rank |
| Pi | `pi_value` | `$group, $values` | scaled product of powers |
| Pi | `prototype_value` | `$group, $model, $prototype, $unknown` | prototype value at index `$unknown` that preserves the model group |
| Notation | `format_dimension` | `$dimension, $buf` | text; also writes UTF-8 byte integers into `$buf` |
| Notation | `parse_dimension` | `$text` | Dimension |
| Catalog | `catalog` | none | list of Number objects (count in scalar context) |
| Catalog | `find` | `$symbol` | Number object; case-sensitive lookup |

Nullspace rows have 16 integer entries, padded with zero, one per free column in
ascending order. Each is primitive with a positive free entry. Pi rows have 16
Rational entries with zero padding and free entry one, in nonrepeating column
order. A repeating set for `pi_groups` must contain exactly rank independent
indices. `is_repeating_set` returns false for a short or dependent set, but throws
for duplicate or out-of-range indices.

`pi_value` and `prototype_value` require 1 to 16 Rational exponents, integers or
half-integers within ±16, and equally long arrays of positive finite values.
The unknown prototype exponent must be 1 or −1. The positive finite placeholder
at that index is validated but not used in the calculation.

Notation accepts `1` for dimensionless, symbols M L T I Θ N J (or `Theta`),
optional `^` and signed decimal i32 powers, with space, `*` or `·` separators.
Formatting uses base order; `$buf` capacity is measured in UTF-8 bytes.

Catalog Number objects are blessed hashes with fields `symbol`, `name`,
`function`, `definition`, `denominator` and `factors` (an array reference).
Factor objects have `name`, `exponent` and `dimension` fields. Each exponent is
divided by the Number's denominator. The catalog contains definitions, not
property data. The constructors `Catalog::Number->new(%fields)` and
`Catalog::Factor->new(%fields)` return objects with the supplied fields.

### Objects and constants

Methods below use the indicated class or object invocant in addition to the arguments.

| Class | Method/function | Arguments | Result |
|---|---|---|---|
| Dimension | `new` | seven integer exponents | Dimension |
| Dimension | `named` | name such as `PRESSURE` | Dimension; use a name returned by `names` |
| Dimension | `names` | none | sorted list of supported names |
| Dimension | `BASE_COUNT` | none | 7 |
| Dimension | `BASE_SYMBOLS` | none | list M L T I Θ N J |
| Dimension | `I32_MIN`, `I32_MAX` | none | integer limits |
| Dimension object | `is_dimensionless` | none | boolean |
| Dimension object | `product`, `quotient` | other Dimension | Dimension |
| Dimension object | `power` | integer exponent | Dimension |
| Dimension object | `equals` | other Dimension | boolean |
| Rational | `new` | numerator, denominator | reduced Rational |
| Rational | `from_int` | i64 integer | Rational |
| Rational | `zero`, `one` | none | Rational |
| Rational object | `numer`, `denom` | none | integer part |
| Rational object | `is_zero`, `is_integer` | none | boolean |
| Rational object | `checked_add`, `checked_sub`, `checked_mul`, `checked_div` | other Rational | Rational |
| Rational object | `checked_neg` | none | Rational |
| Rational object | `sub_mul` | factor Rational, pivot Rational | self − factor × pivot as Rational, checked i128 intermediates |
| Rational object | `equals` | other Rational | boolean |
| Rational object | `to_string` | none | integer text or `p/q` |
| Matrix::Echelon | `new` | `$vars` | exact reduced echelon object |
| Matrix::Echelon object | `rank`, `variables` | none | integer count |
| Matrix::Echelon object | `pivots` | none | array reference of pivot column indices |
| Matrix::Echelon object | `entry` | row, column | Rational; zero outside the matrix |
| Error and variants | `new` | named fields | error object |
| Error and variants | `throw` | named fields | throws the error object |
| Error object | `kind`, `message`, `name`, `reason` | none | corresponding field; `name` is undefined for NoValue |

Fully qualified packages loaded by the root module:

- `Math::RiceMath::Dimensional::Dimension`
- `Math::RiceMath::Dimensional::Rational`
- `Math::RiceMath::Dimensional::Error`
- `Math::RiceMath::Dimensional::Catalog`
- `Math::RiceMath::Dimensional::Flow`
- `Math::RiceMath::Dimensional::Forces`
- `Math::RiceMath::Dimensional::Heat`
- `Math::RiceMath::Dimensional::Convection`
- `Math::RiceMath::Dimensional::Mass`
- `Math::RiceMath::Dimensional::Matrix`
- `Math::RiceMath::Dimensional::Notation`
- `Math::RiceMath::Dimensional::Nullspace`
- `Math::RiceMath::Dimensional::Pi`

## Errors

Catch errors with `eval`, save `$@` immediately, and check `ref($error)` before
calling `$error->isa(...)`, as the example does. Both variants inherit from
`Math::RiceMath::Dimensional::Error` and stringify to their message.

`Math::RiceMath::Dimensional::Error::InvalidInput` reports the first invalid
argument in signature order. Its `kind` is `InvalidInput`; `name` identifies the
argument and `reason` explains the rule. A zero rational divisor is named `divisor`.
`Math::RiceMath::Dimensional::Error::NoValue` has kind `NoValue` and a `reason`:
a result is not finite, or checked integer arithmetic cannot represent it.
There is no error status stored between calls. Supply the documented object
and array shapes; constructors do not validate arbitrary Perl types.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its Perl steps are:

1. `perl -Iperl/lib -c` on all Perl files and `podchecker -warnings -warnings` on modules.
2. `perlcritic --profile perl/.perlcriticrc` at severity 3.
3. `perltidy --profile=perl/.perltidyrc -st` compared with each original file.
4. `prove -I perl/lib -r perl/t`, including fixture replay, this checked example
   (`20-docs.t`) and temporary distribution builds (`21-dist.t`). The distribution
   check skips with a reason if `make` is unavailable.

A lint exception must name its policy and explain why:
`## no critic (Policy::Name) -- reason`. Do not use an unrestricted exception.
The complete gate must exit successfully with its last line `GATE GREEN`.

## Example

The complete script is [perl/examples/example.pl](../perl/examples/example.pl).
`perl/t/20-docs.t` checks this source block against the script, runs it, and
compares each output line with the marked block below, reporting the line number.

```perl
package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Math::RiceMath::Dimensional::Flow     qw(reynolds);
use Math::RiceMath::Dimensional::Heat     qw(prandtl);
use Math::RiceMath::Dimensional::Matrix   qw(rank);
use Math::RiceMath::Dimensional::Notation qw(format_dimension);
use Math::RiceMath::Dimensional::Catalog  qw(find);

# Test numbers only; these are not material property data.
my $dimension = 'Math::RiceMath::Dimensional::Dimension';
printf "Re: %.6g\n", reynolds( 2, 3, 4, 2 ) or croak 'Cannot print Reynolds number';
printf "Pr: %.6g\n", prandtl( 2, 3, 4 )     or croak 'Cannot print Prandtl number';
my @variables = map { $dimension->named($_) } qw(AREA LENGTH TIME);
printf "rank: %d\n", rank( \@variables ) or croak 'Cannot print rank';
my @buffer = (0) x 64;
printf "pressure: %s\n", format_dimension( $dimension->named('PRESSURE'), \@buffer )
    or croak 'Cannot print dimension';
printf "catalog: %s\n", find('Re')->{name} or croak 'Cannot print catalog entry';
my $success = eval { reynolds( 2, 3, 4, 0 ); 1 };
my $error   = $@;

if ( !$success ) {
    croak $error
        if !ref($error) || !$error->isa('Math::RiceMath::Dimensional::Error::InvalidInput');
    printf "error: %s; field %s\n", $error->kind, $error->name or croak 'Cannot print error';
}
else {
    croak 'Expected an invalid viscosity error';
}
1;
```

<!-- expected output of perl/examples/example.pl -->
```text
Re: 12
Pr: 1.5
rank: 2
pressure: M L^-1 T^-2
catalog: Reynolds number
error: InvalidInput; field mu
```
