# Perl port

## Status

`Math::RiceMath::Dimensional` 0.1.0 in `perl/` is not on CPAN. All example and test numbers are test numbers, not property data.
The library supplies dimensional analysis and named numbers, with no unit conversions or correlations.

## Why this route

This pure-Perl port needs no compiler or native library. Runtime dependencies are Perl core modules, including `Math::BigInt`.
Unlike the [C](c-api.md) and [Python](python.md) bindings, it evaluates formulas itself using scaled products and Perl's native numeric type.
There are no `_f32` functions. Tests replay both float grids with their tolerances; equal bits across interpreters are not guaranteed.

## Setup

Use Perl 5.20 or later; tests also require `Test2::V0`. From the repository root:

```sh
perl -Iperl/lib perl/examples/example.pl
prove -I perl/lib -r perl/t
```

For a local tarball, copy `perl/` outside the checkout, enter that copy, then run:

```sh
perl Makefile.PL
make distcheck
make dist
```

These commands do not publish. `21-dist.t` checks the temporary build and packaged example and tests.
Run `prove` from a complete checkout: tests use repository fixtures, the Cargo version and this document.
Keep build artifacts outside `perl/`; its inventory must match `MANIFEST` exactly.

## API

Import from submodules: `use Math::RiceMath::Dimensional::Flow qw(reynolds);`. Nothing is exported by default.
The root module's `@EXPORT_OK` lists packages, not functions. Arguments below are in call order; indices are zero based.
`$vars`, `$out`, `$group`, `$values`, `$order`, `$repeating`, `$model`, `$prototype`, `$exponents` and `$buf` are array references.
Preallocate `$out` and `$buf`, e.g. `my @out = (0) x 16`; unused tail slots are unchanged.
Dimensions hold seven i32 exponents in order M, L, T, I, Θ, N, J. Matrices need 1–16 Dimensions with exponents within ±16.
Rationals are reduced, with a positive denominator and signed 64-bit parts.

### Named numbers

All return dimensionless Perl numbers; use coherent units. Input rules: P = finite positive, N = finite nonnegative, F = finite either sign.
See module POD for formulas.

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

Nullspace rows have 16 integers, zero padding and a positive free entry, one primitive row per free column in ascending order.
Pi rows have 16 Rationals, zero padding and free entry one, in nonrepeating column order.
`pi_groups` needs exactly rank independent indices; `is_repeating_set` returns false for short/dependent sets and throws for duplicate/out-of-range indices.
`pi_value` and `prototype_value` need 1–16 Rational exponents (integers or half-integers within ±16) and equally long positive finite value arrays.
The unknown prototype exponent must be ±1; its positive finite placeholder is validated but unused.

Notation accepts `1`, symbols M L T I Θ N J (alias `Theta`), optional `^` and signed i32 powers, separated by space, `*` or `·`.
Formatting uses base order and UTF-8 byte capacity.
Catalog Number hashes hold `symbol`, `name`, `function`, `definition`, `denominator`, `factors` (array reference).
Factor hashes hold `name`, `exponent`, `dimension`; powers are divided by the Number denominator.
`Catalog::Number->new(%fields)` and `Catalog::Factor->new(%fields)` bless the supplied fields; the catalog contains definitions, not property data.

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

The root module loads these packages:

`Math::RiceMath::Dimensional::Dimension`, `Math::RiceMath::Dimensional::Rational`, `Math::RiceMath::Dimensional::Error`
`Math::RiceMath::Dimensional::Catalog`, `Math::RiceMath::Dimensional::Flow`, `Math::RiceMath::Dimensional::Forces`
`Math::RiceMath::Dimensional::Heat`, `Math::RiceMath::Dimensional::Convection`, `Math::RiceMath::Dimensional::Mass`
`Math::RiceMath::Dimensional::Matrix`, `Math::RiceMath::Dimensional::Notation`, `Math::RiceMath::Dimensional::Nullspace`
`Math::RiceMath::Dimensional::Pi`

## Errors

Catch with `eval`, save `$@` immediately and check `ref($error)` before `$error->isa(...)`, as in the example.
Both variants inherit from `Math::RiceMath::Dimensional::Error` and stringify to their message:

- `Math::RiceMath::Dimensional::Error::InvalidInput`: first invalid argument in signature order; `kind` is `InvalidInput`, `name` identifies the argument, `reason` explains it. Zero rational divisors use `divisor`.
- `Math::RiceMath::Dimensional::Error::NoValue`: `kind` is `NoValue`; `reason` explains a nonfinite result or checked integer overflow.

Calls store no error state. Supply documented object/array shapes; constructors do not validate arbitrary Perl types.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its Perl steps are:

1. `perl -Iperl/lib -c` on all Perl files and `podchecker -warnings -warnings` on modules.
2. `perlcritic --profile perl/.perlcriticrc` at severity 3.
3. `perltidy --profile=perl/.perltidyrc -st` compared with each original file.
4. `prove -I perl/lib -r perl/t`: fixtures, checked example (`20-docs.t`), temporary dist builds (`21-dist.t`, skipped with a reason if `make` is missing).

Exceptions must use `## no critic (Policy::Name) -- reason`, naming the policy and reason.
The complete gate must exit successfully with last line `GATE GREEN`.

## Example

[perl/examples/example.pl](../perl/examples/example.pl) is reproduced below.
`20-docs.t` compares the script and source block, then each output line against the marked block, reporting its line number.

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
