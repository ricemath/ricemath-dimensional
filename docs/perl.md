# Math::RiceMath::Dimensional, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

This library helps you compare measurements in a calculation. It finds combinations that give the same answer when you change the units. For example, you can compare flow in a small test pipe with flow in a larger pipe. You supply measurements such as speed, pipe width and the fluid's resistance to flow. The library gives you numbers that help you compare the two flows. Engineers, scientists and students can use it in their own programs.

This module is pure Perl. It defines no unit conversions and no material properties.

## Install

Install the module from CPAN with `cpanm Math::RiceMath::Dimensional`. See the
[MetaCPAN module page](https://metacpan.org/pod/Math::RiceMath::Dimensional).

To use the current source checkout instead, run:

```sh
git clone https://github.com/ricemath/ricemath-dimensional.git
cd ricemath-dimensional
perl -Iperl/lib perl/examples/example.pl
```

- Use Perl 5.20 or later. The module works on every platform that has Perl.
- It needs only Perl core modules, such as `Math::BigInt`.
- Nothing is exported by default. Import each function from its own module. The import line is:

```perl
use Math::RiceMath::Dimensional::Flow qw(reynolds);
```

## Quick start

This program gets results and also shows an error. It is the file `perl/examples/example.pl`.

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

This shorter program shows only an error. A viscosity of 0 is not valid, so `reynolds` throws an error object.

```perl
use Math::RiceMath::Dimensional::Flow qw(reynolds);

my $ok = eval { reynolds( 2, 3, 4, 0 ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Dimensional::Error::InvalidInput') ) {
    print 'kind: ', $error->kind, "\n";
    print 'name: ', $error->name, "\n";
    print 'reason: ', $error->reason, "\n";
}
```

```text
kind: InvalidInput
name: mu
reason: must be finite and greater than 0
```

## Functions

Arguments are in call order. Array indices start at 0. The table is an index. Each name links to its section.

| Group | Functions |
|---|---|
| Flow | [`reynolds`](#reynolds), [`reynolds_kinematic`](#reynolds_kinematic), [`mach`](#mach), [`froude`](#froude), [`euler`](#euler) |
| Forces and motion | [`strouhal`](#strouhal), [`knudsen`](#knudsen), [`weber`](#weber), [`capillary`](#capillary), [`bond`](#bond), [`archimedes`](#archimedes), [`galilei`](#galilei), [`morton`](#morton), [`ohnesorge`](#ohnesorge), [`dean`](#dean), [`rossby`](#rossby), [`ekman`](#ekman), [`cauchy`](#cauchy), [`stokes_number`](#stokes_number), [`hartmann`](#hartmann) |
| Substance transfer and reaction | [`schmidt`](#schmidt), [`sherwood`](#sherwood), [`lewis`](#lewis), [`mass_peclet`](#mass_peclet), [`damkohler`](#damkohler), [`thiele_modulus`](#thiele_modulus), [`mass_stanton`](#mass_stanton), [`mass_biot`](#mass_biot) |
| Heat transfer | [`prandtl`](#prandtl), [`nusselt`](#nusselt), [`biot`](#biot), [`peclet`](#peclet), [`stanton`](#stanton), [`fourier`](#fourier), [`jakob`](#jakob), [`stefan`](#stefan), [`graetz`](#graetz), [`boiling`](#boiling) |
| Motion caused by heating | [`grashof`](#grashof), [`rayleigh`](#rayleigh), [`richardson`](#richardson), [`eckert`](#eckert) |
| Dimensions | [`Dimension->new`](#dimension-new), [`Dimension->is_dimensionless`](#dimension-is_dimensionless), [`Dimension->product`](#dimension-product), [`Dimension->quotient`](#dimension-quotient), [`Dimension->power`](#dimension-power) |
| Exact fractions | [`Rational->from_int`](#rational-from_int), [`Rational->new`](#rational-new), [`Rational->numer`](#rational-numer), [`Rational->denom`](#rational-denom), [`Rational->is_zero`](#rational-is_zero), [`Rational->is_integer`](#rational-is_integer), [`Rational->checked_add`](#rational-checked_add), [`Rational->checked_sub`](#rational-checked_sub), [`Rational->checked_mul`](#rational-checked_mul), [`Rational->checked_div`](#rational-checked_div), [`Rational->checked_neg`](#rational-checked_neg) |
| Matrices and groups | [`Echelon->new`](#echelon-new), [`rank`](#rank), [`Echelon->rank`](#echelon-rank), [`Echelon->variables`](#echelon-variables), [`Echelon->pivots`](#echelon-pivots), [`Echelon->entry`](#echelon-entry), [`product_dimension`](#product_dimension), [`nullspace_basis`](#nullspace_basis), [`default_repeating`](#default_repeating), [`repeating_by_preference`](#repeating_by_preference), [`is_repeating_set`](#is_repeating_set), [`pi_groups`](#pi_groups), [`pi_value`](#pi_value), [`prototype_value`](#prototype_value) |
| Dimension text and definitions | [`format_dimension`](#format_dimension), [`parse_dimension`](#parse_dimension), [`catalog`](#catalog), [`find`](#find) |

### `reynolds`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

- **Call:** `Math::RiceMath::Dimensional::Flow::reynolds(`$rho, $v, $l, $mu`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | kg/m³ | density | finite, greater than 0 |
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `mu` | number | Pa s | dynamic viscosity | finite, greater than 0 |
- **Result:** number. The reynolds value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Flow qw(reynolds);
print reynolds(2.0, 3.0, 4.0, 2.0), "\n";
```

```text
12
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `reynolds_kinematic`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

- **Call:** `Math::RiceMath::Dimensional::Flow::reynolds_kinematic(`$v, $l, $nu`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `nu` | number | m²/s | kinematic viscosity | finite, greater than 0 |
- **Result:** number. The reynolds kinematic value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Flow qw(reynolds_kinematic);
print reynolds_kinematic(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mach`

- **In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

- **Call:** `Math::RiceMath::Dimensional::Flow::mach(`$v, $c`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `c` | number | m/s | speed of sound | finite, greater than 0 |
- **Result:** number. The mach value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Flow qw(mach);
print mach(2.0, 3.0), "\n";
```

```text
0.666666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `froude`

- **In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

- **Call:** `Math::RiceMath::Dimensional::Flow::froude(`$v, $g, $l`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `g` | number | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `l` | number | m | characteristic length | finite, greater than 0 |
- **Result:** number. The froude value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Flow qw(froude);
print froude(2.0, 3.0, 4.0), "\n";
```

```text
0.577350269189626
```

- **Method:** Uses scaled products and a square root.

### `euler`

- **In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

- **Call:** `Math::RiceMath::Dimensional::Flow::euler(`$dp, $rho, $v`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp` | number | Pa | signed pressure difference | finite, any sign |
  | `rho` | number | kg/m³ | density | finite, greater than 0 |
  | `v` | number | m/s | flow speed | finite, greater than 0 |
- **Result:** number. The euler value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Flow qw(euler);
print euler(2.0, 3.0, 4.0), "\n";
```

```text
0.0416666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `strouhal`

- **In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

- **Call:** `Math::RiceMath::Dimensional::Forces::strouhal(`$f, $l, $v`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | number | Hz | frequency | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `v` | number | m/s | flow speed | finite, greater than 0 |
- **Result:** number. The strouhal value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(strouhal);
print strouhal(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `knudsen`

- **In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

- **Call:** `Math::RiceMath::Dimensional::Forces::knudsen(`$lambda, $l`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | number | m | mean distance between molecular collisions | finite, greater than 0 |
  | `l` | number | m | characteristic length | finite, greater than 0 |
- **Result:** number. The knudsen value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(knudsen);
print knudsen(2.0, 3.0), "\n";
```

```text
0.666666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `weber`

- **In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

- **Call:** `Math::RiceMath::Dimensional::Forces::weber(`$rho, $v, $l, $sigma`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | kg/m³ | density | finite, greater than 0 |
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `sigma` | number | N/m | surface tension | finite, greater than 0 |
- **Result:** number. The weber value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(weber);
print weber(2.0, 3.0, 4.0, 2.0), "\n";
```

```text
36
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `capillary`

- **In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

- **Call:** `Math::RiceMath::Dimensional::Forces::capillary(`$mu, $v, $sigma`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mu` | number | Pa s | dynamic viscosity | finite, greater than 0 |
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `sigma` | number | N/m | surface tension | finite, greater than 0 |
- **Result:** number. The capillary value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(capillary);
print capillary(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `bond`

- **In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

- **Call:** `Math::RiceMath::Dimensional::Forces::bond(`$drho, $g, $l, $sigma`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `drho` | number | kg/m³ | signed density difference | finite, any sign |
  | `g` | number | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `sigma` | number | N/m | surface tension | finite, greater than 0 |
- **Result:** number. The bond value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(bond);
print bond(2.0, 3.0, 4.0, 2.0), "\n";
```

```text
48
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `archimedes`

- **In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

- **Call:** `Math::RiceMath::Dimensional::Forces::archimedes(`$rho, $drho, $g, $l, $mu`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | kg/m³ | density | finite, greater than 0 |
  | `drho` | number | kg/m³ | signed density difference | finite, any sign |
  | `g` | number | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `mu` | number | Pa s | dynamic viscosity | finite, greater than 0 |
- **Result:** number. The archimedes value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(archimedes);
print archimedes(2.0, 3.0, 4.0, 2.0, 5.0), "\n";
```

```text
7.68
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `galilei`

- **In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

- **Call:** `Math::RiceMath::Dimensional::Forces::galilei(`$g, $l, $nu`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | number | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `nu` | number | m²/s | kinematic viscosity | finite, greater than 0 |
- **Result:** number. The galilei value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(galilei);
print galilei(2.0, 3.0, 4.0), "\n";
```

```text
3.375
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `morton`

- **In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

- **Call:** `Math::RiceMath::Dimensional::Forces::morton(`$g, $mu, $drho, $rho, $sigma`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | number | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `mu` | number | Pa s | dynamic viscosity | finite, 0 or greater |
  | `drho` | number | kg/m³ | signed density difference | finite, any sign |
  | `rho` | number | kg/m³ | density | finite, greater than 0 |
  | `sigma` | number | N/m | surface tension | finite, greater than 0 |
- **Result:** number. The morton value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(morton);
print morton(2.0, 3.0, 4.0, 2.0, 5.0), "\n";
```

```text
1.296
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `ohnesorge`

- **In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

- **Call:** `Math::RiceMath::Dimensional::Forces::ohnesorge(`$mu, $rho, $sigma, $l`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mu` | number | Pa s | dynamic viscosity | finite, 0 or greater |
  | `rho` | number | kg/m³ | density | finite, greater than 0 |
  | `sigma` | number | N/m | surface tension | finite, greater than 0 |
  | `l` | number | m | characteristic length | finite, greater than 0 |
- **Result:** number. The ohnesorge value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(ohnesorge);
print ohnesorge(2.0, 3.0, 4.0, 2.0), "\n";
```

```text
0.408248290463863
```

- **Method:** Uses scaled products and a square root.

### `dean`

- **In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

- **Call:** `Math::RiceMath::Dimensional::Forces::dean(`$rho, $v, $d, $mu, $dc`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | kg/m³ | density | finite, greater than 0 |
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `d` | number | m | pipe diameter | finite, greater than 0 |
  | `mu` | number | Pa s | dynamic viscosity | finite, greater than 0 |
  | `dc` | number | m | coil diameter | finite, greater than 0 |
- **Result:** number. The dean value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(dean);
print dean(2.0, 3.0, 4.0, 2.0, 5.0), "\n";
```

```text
10.733126291999
```

- **Method:** Uses scaled products and a square root.

### `rossby`

- **In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

- **Call:** `Math::RiceMath::Dimensional::Forces::rossby(`$v, $f, $l`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `f` | number | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
  | `l` | number | m | characteristic length | finite, greater than 0 |
- **Result:** number. The rossby value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(rossby);
print rossby(2.0, 3.0, 4.0), "\n";
```

```text
0.166666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `ekman`

- **In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

- **Call:** `Math::RiceMath::Dimensional::Forces::ekman(`$nu, $f, $l`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | number | m²/s | kinematic viscosity | finite, 0 or greater |
  | `f` | number | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
  | `l` | number | m | characteristic length | finite, greater than 0 |
- **Result:** number. The ekman value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(ekman);
print ekman(2.0, 3.0, 4.0), "\n";
```

```text
0.0416666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `cauchy`

- **In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

- **Call:** `Math::RiceMath::Dimensional::Forces::cauchy(`$rho, $v, $k_bulk`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | kg/m³ | density | finite, greater than 0 |
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `k_bulk` | number | Pa | bulk modulus | finite, greater than 0 |
- **Result:** number. The cauchy value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(cauchy);
print cauchy(2.0, 3.0, 4.0), "\n";
```

```text
4.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stokes_number`

- **In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

- **Call:** `Math::RiceMath::Dimensional::Forces::stokes_number(`$tau, $v, $l`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | number | s | particle relaxation time | finite, 0 or greater |
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
- **Result:** number. The stokes number value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(stokes_number);
print stokes_number(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `hartmann`

- **In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

- **Call:** `Math::RiceMath::Dimensional::Forces::hartmann(`$b, $l, $sigma_e, $mu`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | number | T | magnetic flux density | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `sigma_e` | number | S/m | electrical conductivity | finite, 0 or greater |
  | `mu` | number | Pa s | dynamic viscosity | finite, greater than 0 |
- **Result:** number. The hartmann value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Forces qw(hartmann);
print hartmann(2.0, 3.0, 4.0, 2.0), "\n";
```

```text
8.48528137423857
```

- **Method:** Uses scaled products and a square root.

### `schmidt`

- **In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

- **Call:** `Math::RiceMath::Dimensional::Mass::schmidt(`$nu, $d`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | number | m²/s | kinematic viscosity | finite, greater than 0 |
  | `d` | number | m²/s | mass diffusivity | finite, greater than 0 |
- **Result:** number. The schmidt value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Mass qw(schmidt);
print schmidt(2.0, 3.0), "\n";
```

```text
0.666666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `sherwood`

- **In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

- **Call:** `Math::RiceMath::Dimensional::Mass::sherwood(`$hm, $l, $d`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hm` | number | m/s | mass transfer coefficient | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `d` | number | m²/s | mass diffusivity | finite, greater than 0 |
- **Result:** number. The sherwood value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Mass qw(sherwood);
print sherwood(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `lewis`

- **In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

- **Call:** `Math::RiceMath::Dimensional::Mass::lewis(`$alpha, $d`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | m²/s | thermal diffusivity | finite, greater than 0 |
  | `d` | number | m²/s | mass diffusivity | finite, greater than 0 |
- **Result:** number. The lewis value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Mass qw(lewis);
print lewis(2.0, 3.0), "\n";
```

```text
0.666666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mass_peclet`

- **In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

- **Call:** `Math::RiceMath::Dimensional::Mass::mass_peclet(`$v, $l, $d`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `d` | number | m²/s | mass diffusivity | finite, greater than 0 |
- **Result:** number. The mass peclet value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Mass qw(mass_peclet);
print mass_peclet(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `damkohler`

- **In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

- **Call:** `Math::RiceMath::Dimensional::Mass::damkohler(`$k, $l, $v`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | number | 1/s | first-order reaction rate constant | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `v` | number | m/s | flow speed | finite, greater than 0 |
- **Result:** number. The damkohler value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Mass qw(damkohler);
print damkohler(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `thiele_modulus`

- **In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

- **Call:** `Math::RiceMath::Dimensional::Mass::thiele_modulus(`$l, $k, $d`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | number | m | characteristic length | finite, 0 or greater |
  | `k` | number | 1/s | first-order reaction rate constant | finite, 0 or greater |
  | `d` | number | m²/s | effective diffusivity inside the material | finite, greater than 0 |
- **Result:** number. The thiele modulus value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Mass qw(thiele_modulus);
print thiele_modulus(2.0, 3.0, 4.0), "\n";
```

```text
1.73205080756888
```

- **Method:** Uses scaled products and a square root.

### `mass_stanton`

- **In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

- **Call:** `Math::RiceMath::Dimensional::Mass::mass_stanton(`$hm, $v`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hm` | number | m/s | mass transfer coefficient | finite, 0 or greater |
  | `v` | number | m/s | flow speed | finite, greater than 0 |
- **Result:** number. The mass stanton value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Mass qw(mass_stanton);
print mass_stanton(2.0, 3.0), "\n";
```

```text
0.666666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mass_biot`

- **In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

- **Call:** `Math::RiceMath::Dimensional::Mass::mass_biot(`$hm, $l, $d`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hm` | number | m/s | mass transfer coefficient | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `d` | number | m²/s | diffusivity inside the solid | finite, greater than 0 |
- **Result:** number. The mass biot value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Mass qw(mass_biot);
print mass_biot(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `prandtl`

- **In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

- **Call:** `Math::RiceMath::Dimensional::Heat::prandtl(`$cp, $mu, $k`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cp` | number | J/(kg K) | specific heat capacity | finite, greater than 0 |
  | `mu` | number | Pa s | dynamic viscosity | finite, greater than 0 |
  | `k` | number | W/(m K) | thermal conductivity | finite, greater than 0 |
- **Result:** number. The prandtl value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Heat qw(prandtl);
print prandtl(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `nusselt`

- **In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

- **Call:** `Math::RiceMath::Dimensional::Heat::nusselt(`$h, $l, $k`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | number | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `k` | number | W/(m K) | thermal conductivity of the fluid | finite, greater than 0 |
- **Result:** number. The nusselt value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Heat qw(nusselt);
print nusselt(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `biot`

- **In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

- **Call:** `Math::RiceMath::Dimensional::Heat::biot(`$h, $l, $k`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | number | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `k` | number | W/(m K) | thermal conductivity of the solid | finite, greater than 0 |
- **Result:** number. The biot value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Heat qw(biot);
print biot(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `peclet`

- **In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

- **Call:** `Math::RiceMath::Dimensional::Heat::peclet(`$v, $l, $alpha`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `alpha` | number | m²/s | thermal diffusivity | finite, greater than 0 |
- **Result:** number. The peclet value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Heat qw(peclet);
print peclet(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stanton`

- **In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

- **Call:** `Math::RiceMath::Dimensional::Heat::stanton(`$h, $rho, $v, $cp`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | number | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
  | `rho` | number | kg/m³ | density | finite, greater than 0 |
  | `v` | number | m/s | flow speed | finite, greater than 0 |
  | `cp` | number | J/(kg K) | specific heat capacity | finite, greater than 0 |
- **Result:** number. The stanton value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Heat qw(stanton);
print stanton(2.0, 3.0, 4.0, 2.0), "\n";
```

```text
0.0833333333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `fourier`

- **In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

- **Call:** `Math::RiceMath::Dimensional::Heat::fourier(`$alpha, $t, $l`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | m²/s | thermal diffusivity | finite, greater than 0 |
  | `t` | number | s | elapsed time | finite, 0 or greater |
  | `l` | number | m | characteristic length | finite, greater than 0 |
- **Result:** number. The fourier value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Heat qw(fourier);
print fourier(2.0, 3.0, 4.0), "\n";
```

```text
0.375
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `jakob`

- **In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

- **Call:** `Math::RiceMath::Dimensional::Heat::jakob(`$cp, $dt, $h_fg`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cp` | number | J/(kg K) | specific heat capacity | finite, greater than 0 |
  | `dt` | number | K | wall temperature minus saturation temperature | finite, any sign |
  | `h_fg` | number | J/kg | latent heat of vaporization | finite, greater than 0 |
- **Result:** number. The jakob value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Heat qw(jakob);
print jakob(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stefan`

- **In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

- **Call:** `Math::RiceMath::Dimensional::Heat::stefan(`$cp, $dt, $l_f`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cp` | number | J/(kg K) | specific heat capacity | finite, greater than 0 |
  | `dt` | number | K | signed temperature difference | finite, any sign |
  | `l_f` | number | J/kg | latent heat of melting | finite, greater than 0 |
- **Result:** number. The stefan value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Heat qw(stefan);
print stefan(2.0, 3.0, 4.0), "\n";
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `graetz`

- **In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

- **Call:** `Math::RiceMath::Dimensional::Heat::graetz(`$v, $d, $x, $alpha`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `d` | number | m | pipe diameter | finite, greater than 0 |
  | `x` | number | m | distance from the entrance | finite, greater than 0 |
  | `alpha` | number | m²/s | thermal diffusivity | finite, greater than 0 |
- **Result:** number. The graetz value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Heat qw(graetz);
print graetz(2.0, 3.0, 4.0, 2.0), "\n";
```

```text
2.25
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `boiling`

- **In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

- **Call:** `Math::RiceMath::Dimensional::Heat::boiling(`$q, $mass_flux, $h_fg`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | number | W/m² | heat flux at the surface | finite, 0 or greater |
  | `mass_flux` | number | kg/(m² s) | mass flow per area | finite, greater than 0 |
  | `h_fg` | number | J/kg | latent heat of vaporization | finite, greater than 0 |
- **Result:** number. The boiling value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Heat qw(boiling);
print boiling(2.0, 3.0, 4.0), "\n";
```

```text
0.166666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `grashof`

- **In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

- **Call:** `Math::RiceMath::Dimensional::Convection::grashof(`$g, $beta, $dt, $l, $nu`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | number | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `beta` | number | 1/K | thermal expansion coefficient | finite, any sign |
  | `dt` | number | K | signed temperature difference | finite, any sign |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `nu` | number | m²/s | kinematic viscosity | finite, greater than 0 |
- **Result:** number. The grashof value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Convection qw(grashof);
print grashof(2.0, 3.0, 4.0, 2.0, 5.0), "\n";
```

```text
7.68
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `rayleigh`

- **In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

- **Call:** `Math::RiceMath::Dimensional::Convection::rayleigh(`$g, $beta, $dt, $l, $nu, $alpha`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | number | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `beta` | number | 1/K | thermal expansion coefficient | finite, any sign |
  | `dt` | number | K | signed temperature difference | finite, any sign |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `nu` | number | m²/s | kinematic viscosity | finite, greater than 0 |
  | `alpha` | number | m²/s | thermal diffusivity | finite, greater than 0 |
- **Result:** number. The rayleigh value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Convection qw(rayleigh);
print rayleigh(2.0, 3.0, 4.0, 2.0, 5.0, 6.0), "\n";
```

```text
6.4
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `richardson`

- **In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

- **Call:** `Math::RiceMath::Dimensional::Convection::richardson(`$g, $beta, $dt, $l, $v`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | number | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `beta` | number | 1/K | thermal expansion coefficient | finite, any sign |
  | `dt` | number | K | signed temperature difference | finite, any sign |
  | `l` | number | m | characteristic length | finite, greater than 0 |
  | `v` | number | m/s | flow speed | finite, greater than 0 |
- **Result:** number. The richardson value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Convection qw(richardson);
print richardson(2.0, 3.0, 4.0, 2.0, 5.0), "\n";
```

```text
1.92
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `eckert`

- **In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

- **Call:** `Math::RiceMath::Dimensional::Convection::eckert(`$v, $cp, $dt`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | number | m/s | flow speed | finite, 0 or greater |
  | `cp` | number | J/(kg K) | specific heat capacity | finite, greater than 0 |
  | `dt` | number | K | signed temperature difference | finite, any sign, but not 0 |
- **Result:** number. The eckert value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Single precision:** Perl has no single-precision function. Perl numbers are double precision.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Convection qw(eckert);
print eckert(2.0, 3.0, 4.0), "\n";
```

```text
0.333333333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Dimension->new`

- **In plain words:** Records which kinds of measurement a quantity contains. Use it to describe a quantity before you combine it with others.

- **Call:** `Math::RiceMath::Dimensional::Dimension->new(seven integer exponents)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m`, `l`, `t`, `i`, `theta`, `n`, `j` | number | unit 1 | powers of mass, length, time, current, temperature, amount of substance and luminous intensity | each accepts every `i32` value |
- **Result:** Dimension. A dimension with these seven powers.
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $d = Math::RiceMath::Dimensional::Dimension->new( 1, -1, -2, 0, 0, 0, 0 );
print join( q{ }, @{ $d->{exponents} } ), "\n";
```

```text
1 -1 -2 0 0 0 0
```

- **Method:** Stores the seven integer exponents in order.

### `Dimension->is_dimensionless`

- **In plain words:** Checks whether all measurement kinds cancel. Use it to check the dimension of a ratio or product.

- **Call:** `$object->is_dimensionless(none)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any dimension, with every `i32` exponent allowed | none stated |
- **Result:** boolean. True if every exponent is zero; false otherwise.
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
print $speed->is_dimensionless ? 'yes' : 'no', "\n";
```

```text
no
```

- **Method:** Tests each exponent for zero.

### `Dimension->product`

- **In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

- **Call:** `$object->product(other Dimension)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self`, `other` | number | unit 1 | dimensions | each exponent accepts every `i32` value |
- **Result:** Dimension. The resulting dimension.
- **Errors:** An output exponent is outside the `i32` range.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
sub show { return join q{ }, @{ $_[0]{exponents} } }
print show( $length->product($time) ), "\n";
```

```text
0 1 1 0 0 0 0
```

- **Method:** It adds corresponding exponents with checked integer arithmetic.

### `Dimension->quotient`

- **In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

- **Call:** `$object->quotient(other Dimension)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self`, `other` | number | unit 1 | dimensions | each exponent accepts every `i32` value |
- **Result:** Dimension. The resulting dimension.
- **Errors:** An output exponent is outside the `i32` range.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
sub show { return join q{ }, @{ $_[0]{exponents} } }
print show( $length->quotient($time) ), "\n";
```

```text
0 1 -1 0 0 0 0
```

- **Method:** It subtracts corresponding exponents with checked integer arithmetic.

### `Dimension->power`

- **In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

- **Call:** `$object->power(integer exponent)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any dimension | none stated |
  | `k` | number | unit 1 | the power | every `i32` value is allowed |
- **Result:** Dimension. The resulting dimension.
- **Errors:** An output exponent is outside the `i32` range.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
sub show { return join q{ }, @{ $_[0]{exponents} } }
print show( $length->power(2) ), "\n";
```

```text
0 2 0 0 0 0 0
```

- **Method:** Multiplies each exponent by the given integer with checked arithmetic.

### `Rational->from_int`

- **In plain words:** Stores a whole number as an exact fraction. Use it when a later calculation needs fractions.

- **Call:** `Math::RiceMath::Dimensional::Rational->from_int(i64 integer)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number | unit 1 | every `i64` value | none stated |
- **Result:** Rational. The fraction with numerator `n` and denominator 1.
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $R->from_int(3)->to_string, "\n";
```

```text
3
```

- **Method:** Stores the integer over one.

### `Rational->new`

- **In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

- **Call:** `Math::RiceMath::Dimensional::Rational->new(numerator, denominator)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `num` | number | unit 1 | numerator | every `i64` value |
  | `den` | number | unit 1 | denominator | every nonzero `i64` value |
- **Result:** reduced Rational. A reduced fraction with a positive denominator.
- **Errors:** The denominator is zero, or a reduced numerator or positive denominator does not fit in `i64`.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $R->new( 6, 4 )->to_string, "\n";
```

```text
3/2
```

- **Method:** Divides by the greatest common divisor and makes the denominator positive.

### `Rational->numer`

- **In plain words:** Reads the top number of an exact fraction. Use it to inspect or print the fraction.

- **Call:** `$object->numer(none)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
- **Result:** integer part. The signed numerator (`i64`, unit 1).
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $R->new( 6, 4 )->numer, "\n";
```

```text
3
```

- **Method:** Reads or tests the stored reduced numerator or denominator.

### `Rational->denom`

- **In plain words:** Reads the bottom number of an exact fraction. Use it to inspect or print the fraction.

- **Call:** `$object->denom(none)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
- **Result:** integer part. The positive denominator (`i64`, unit 1).
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $R->new( 6, 4 )->denom, "\n";
```

```text
2
```

- **Method:** Reads or tests the stored reduced numerator or denominator.

### `Rational->is_zero`

- **In plain words:** Checks whether an exact fraction is zero. Use it before division or when testing a result.

- **Call:** `$object->is_zero(none)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
- **Result:** boolean. True if the numerator is zero; false otherwise.
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $R->new( 6, 4 )->is_zero ? 'yes' : 'no', "\n";
```

```text
no
```

- **Method:** Reads or tests the stored reduced numerator or denominator.

### `Rational->is_integer`

- **In plain words:** Checks whether an exact fraction is a whole number. Use it before treating a fraction as an integer.

- **Call:** `$object->is_integer(none)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
- **Result:** boolean. True if the denominator is one; false otherwise.
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $R->new( 6, 4 )->is_integer ? 'yes' : 'no', "\n";
```

```text
no
```

- **Method:** Reads or tests the stored reduced numerator or denominator.

### `Rational->checked_add`

- **In plain words:** Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `$object->checked_add(other Rational)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
  | `other` | Dimension object | unit 1 | any `Rational` value | none stated |
- **Result:** Rational. The exact sum of `self` and `other` (unit 1).
- **Errors:** the reduced result does not fit in `i64`.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $a->checked_add($b)->to_string, "\n";
```

```text
5/6
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `Rational->checked_sub`

- **In plain words:** Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `$object->checked_sub(other Rational)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
  | `other` | Dimension object | unit 1 | any `Rational` value | none stated |
- **Result:** Rational. The exact difference, `self` minus `other` (unit 1).
- **Errors:** the reduced result does not fit in `i64`.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $a->checked_sub($b)->to_string, "\n";
```

```text
1/6
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `Rational->checked_mul`

- **In plain words:** Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `$object->checked_mul(other Rational)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
  | `other` | Dimension object | unit 1 | any `Rational` value | none stated |
- **Result:** Rational. The exact product of `self` and `other` (unit 1).
- **Errors:** the reduced result does not fit in `i64`.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $a->checked_mul($b)->to_string, "\n";
```

```text
1/6
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `Rational->checked_div`

- **In plain words:** Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `$object->checked_div(other Rational)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
  | `other` | Dimension object | unit 1 | any `Rational` value | must be nonzero |
- **Result:** Rational. The exact quotient, `self` divided by `other` (unit 1).
- **Errors:** The divisor is zero, or the reduced result does not fit in `i64`.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $a->checked_div($b)->to_string, "\n";
```

```text
3/2
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `Rational->checked_neg`

- **In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

- **Call:** `$object->checked_neg(none)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
- **Result:** Rational. The fraction with the opposite sign (unit 1).
- **Errors:** The numerator is `i64::MIN`.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my $a = $R->new( 1, 2 );
my $b = $R->new( 1, 3 );
print $a->checked_neg->to_string, "\n";
```

```text
-1/2
```

- **Method:** Negates the numerator in wider integer arithmetic and reduces the result.

### `Echelon->new`

- **In plain words:** Builds a reduced table of measurement kinds. Use it to inspect which measurements add independent information.

- **Call:** `Math::RiceMath::Dimensional::Matrix::Echelon->new(`$vars`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | array reference | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
- **Result:** exact reduced echelon object. An exact reduced matrix with seven rows.
- **Errors:** The variable list breaks its listed limits.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Matrix;
my $e = Math::RiceMath::Dimensional::Matrix::Echelon->new( \@vars );
print $e->rank, "\n";
```

```text
2
```

- **Method:** Uses exact rational row reduction.

### `rank`

- **In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

- **Call:** `Math::RiceMath::Dimensional::Matrix::rank(`$vars`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | array reference | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
- **Result:** rank integer. The rank (unit 1), from 0 to 7; the group count is the variable count minus rank.
- **Errors:** The variable list breaks its listed limits.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Matrix qw(rank);
print rank( \@vars ), "\n";
```

```text
2
```

- **Method:** Uses exact rational row reduction.

### `Echelon->rank`

- **In plain words:** Counts the independent columns in a reduced table. Use it after you have built the table.

- **Call:** `$object->rank(none)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any matrix made by `Echelon::new` | none stated |
- **Result:** integer count. The rank (unit 1), from 0 to 7.
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Matrix;
my $e = Math::RiceMath::Dimensional::Matrix::Echelon->new( \@vars );
print $e->rank, "\n";
```

```text
2
```

- **Method:** Reads the stored matrix metadata.

### `Echelon->variables`

- **In plain words:** Counts all input measurements in a reduced table. Use it to know how many columns you can read.

- **Call:** `$object->variables(none)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any matrix made by `Echelon::new` | none stated |
- **Result:** integer count. The column count (unit 1), from 1 to 16.
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Matrix;
my $e = Math::RiceMath::Dimensional::Matrix::Echelon->new( \@vars );
print $e->variables, "\n";
```

```text
3
```

- **Method:** Reads the stored matrix metadata.

### `Echelon->pivots`

- **In plain words:** Shows which input measurements supply independent information. Use their positions to choose repeating variables.

- **Call:** `$object->pivots(none)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any matrix made by `Echelon::new` | none stated |
- **Result:** array reference of pivot column indices. A borrowed list of rank column indices (unit 1), in increasing order.
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Matrix;
my $e = Math::RiceMath::Dimensional::Matrix::Echelon->new( \@vars );
print join( q{,}, @{ $e->pivots } ), "\n";
```

```text
0,1
```

- **Method:** Reads the stored matrix metadata.

### `Echelon->entry`

- **In plain words:** Reads one exact value from a reduced table. Use it to inspect a relationship between measurements.

- **Call:** `$object->entry(row, column)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | number | unit 1 | any reduced matrix | none stated |
  | `row`, `column` | number | unit 1 | any `usize` indices | active rows are 0 to 6 and active columns are 0 to the variable count minus 1 |
- **Result:** Rational; zero outside the matrix. The exact fraction at that position (unit 1); zero outside the stored table of 7 rows and 16 columns.
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Matrix;
my $e = Math::RiceMath::Dimensional::Matrix::Echelon->new( \@vars );
print $e->entry( 0, 2 )->to_string, "\n";
```

```text
1
```

- **Method:** Reads the stored entry with bounds checks.

### `product_dimension`

- **In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

- **Call:** `Math::RiceMath::Dimensional::Matrix::product_dimension(`$vars, $exponents`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | array reference | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `exponents` | array reference | unit 1 | one `i64` power for each variable | every `i64` value is allowed |
- **Result:** Dimension; one integer exponent per variable. The dimension of the product.
- **Errors:** The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
sub show { return join q{ }, @{ $_[0]{exponents} } }
use Math::RiceMath::Dimensional::Matrix qw(product_dimension);
print show( product_dimension( \@vars, [ 1, -1, 1 ] ) ), "\n";
```

```text
0 2 -2 0 0 0 0
```

- **Method:** Sums the weighted dimension exponents in wider integer arithmetic.

### `nullspace_basis`

- **In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

- **Call:** `Math::RiceMath::Dimensional::Nullspace::nullspace_basis(`$vars, $out`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | array reference | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `out` | array reference | unit 1 | output rows of 16 `i64` entries | at least variable count minus rank rows |
- **Result:** count of primitive integer rows written; capacity ≥ n − rank. The number of rows written; each row holds integer powers, with unused entries zero and the rows after them unchanged.
- **Errors:** The variables are invalid, output space is short, or an exact result exceeds its integer range.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Nullspace qw(nullspace_basis);
my @out = (0) x 16;
my $n = nullspace_basis( \@vars, \@out );
print "$n ", join( q{,}, @{ $out[0] }[ 0 .. 2 ] ), "\n";
```

```text
1 -1,1,1
```

- **Method:** Reduces the matrix and makes each free-column vector a primitive integer vector.

### `default_repeating`

- **In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

- **Call:** `Math::RiceMath::Dimensional::Pi::default_repeating(`$vars, $out`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | array reference | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `out` | array reference | unit 1 | an index buffer with at least rank entries | none stated |
- **Result:** rank; writes pivot indices; capacity ≥ rank. The count written; the first independent variable indices, in input order; later entries are unchanged.
- **Errors:** The variables are invalid or output space is short.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Pi qw(default_repeating);
my @out = (0) x 16;
my $n = default_repeating( \@vars, \@out );
print "$n ", join( q{,}, @out[ 0 .. $n - 1 ] ), "\n";
```

```text
2 0,1
```

- **Method:** Uses exact rational row reduction.

### `repeating_by_preference`

- **In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

- **Call:** `Math::RiceMath::Dimensional::Pi::repeating_by_preference(`$vars, $order, $out`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | array reference | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `order` | array reference | unit 1 | every variable index exactly once, in preference order | none stated |
  | `out` | array reference | unit 1 | an index buffer with at least rank entries | none stated |
- **Result:** rank; writes original indices in preference order; order is a permutation. The count written; independent variable indices in preference order, with later entries unchanged.
- **Errors:** The variables are invalid, order is not a permutation, or output space is short.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Pi qw(repeating_by_preference);
my @out = (0) x 16;
my $n = repeating_by_preference( \@vars, [ 2, 1, 0 ], \@out );
print "$n ", join( q{,}, @out[ 0 .. $n - 1 ] ), "\n";
```

```text
2 2,1
```

- **Method:** Uses exact rational row reduction.

### `is_repeating_set`

- **In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

- **Call:** `Math::RiceMath::Dimensional::Pi::is_repeating_set(`$vars, $repeating`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | array reference | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `repeating` | array reference | unit 1 | distinct indices, each less than the variable count | none stated |
- **Result:** boolean: whether the distinct in-range indices form a basis. True for an independent set of rank variables; false for dependent sets or a wrong count.
- **Errors:** The variables are invalid or an index is repeated or outside the variable list.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Pi qw(is_repeating_set);
print is_repeating_set( \@vars, [ 0, 1 ] ) ? 'yes' : 'no', "\n";
```

```text
yes
```

- **Method:** Uses exact rational row reduction.

### `pi_groups`

- **In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

- **Call:** `Math::RiceMath::Dimensional::Pi::pi_groups(`$vars, $repeating, $out`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | array reference | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `repeating` | array reference | unit 1 | rank distinct valid variable indices | their dimensions must be independent |
  | `out` | array reference | unit 1 | rows of 16 rational powers | at least variable count minus rank rows |
- **Result:** count of Rational rows written; capacity ≥ n − rank. The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and the rows after them unchanged.
- **Errors:** The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Pi qw(pi_groups);
my @out = (0) x 16;
my $n = pi_groups( \@vars, [ 0, 1 ], \@out );
print "$n ", join( q{,}, map { $_->to_string } @{ $out[0] }[ 0 .. 2 ] ), "\n";
```

```text
1 -1,1,1
```

- **Method:** Uses exact rational row reduction.

### `pi_value`

- **In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

- **Call:** `Math::RiceMath::Dimensional::Pi::pi_value(`$group, $values`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `group` | array reference | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
  | `values` | array reference | coherent units matching the group | one finite, positive value for each power | none stated |
- **Result:** scaled product of powers. The group value (unit 1 for powers that cancel the input dimensions).
- **Errors:** The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my @group = map { $R->from_int($_) } ( 1, -1, -1 );
use Math::RiceMath::Dimensional::Pi qw(pi_value);
print pi_value( \@group, [ 8, 2, 4 ] ), "\n";
```

```text
1
```

- **Method:** Uses scaled products and a square root for half-integer powers.

### `prototype_value`

- **In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

- **Call:** `Math::RiceMath::Dimensional::Pi::prototype_value(`$group, $model, $prototype, $unknown`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `group` | array reference | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
  | `model` | array reference | coherent units | one finite, positive measurement per power | none stated |
  | `prototype` | array reference | same coherent units | one finite, positive measurement per power, including a positive placeholder at the unknown position | none stated |
  | `unknown` | number | unit 1 | a valid group index whose power is 1 or -1 | none stated |
- **Result:** prototype value at index `$unknown` that preserves the model group. The unknown prototype measurement, in the same unit as that model entry.
- **Errors:** The group, model, prototype or unknown breaks its listed rules, or the result overflows.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Rational;
my $R = 'Math::RiceMath::Dimensional::Rational';
my @group = map { $R->from_int($_) } ( 1, -1, -1 );
use Math::RiceMath::Dimensional::Pi qw(prototype_value);
print prototype_value( \@group, [ 8, 2, 4 ], [ 8, 1, 8 ], 1 ), "\n";
```

```text
1
```

- **Method:** Solves the equal group values with scaled products and a square root.

### `format_dimension`

- **In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

- **Call:** `Math::RiceMath::Dimensional::Notation::format_dimension(`$dimension, $buf`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | Dimension object | unit 1 | any dimension with `i32` exponents | none stated |
  | `buf` | array reference | bytes | a writable buffer large enough for the complete UTF-8 text | none stated |
- **Result:** text; also writes UTF-8 byte integers into `$buf`. Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units.
- **Errors:** The buffer is too short.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Dimension;
my $D = 'Math::RiceMath::Dimensional::Dimension';
my $length = $D->new( 0, 1, 0, 0, 0, 0, 0 );
my $time = $D->new( 0, 0, 1, 0, 0, 0, 0 );
my $speed = $D->new( 0, 1, -1, 0, 0, 0, 0 );
my @vars = ( $length, $time, $speed );
use Math::RiceMath::Dimensional::Notation qw(format_dimension);
my @buf = (0) x 64;
print format_dimension( $speed, \@buf ), "\n";
```

```text
L T^-1
```

- **Method:** Writes nonzero powers in base-quantity order.

### `parse_dimension`

- **In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

- **Call:** `Math::RiceMath::Dimensional::Notation::parse_dimension(`$text`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | string | no physical units | `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^` | `Theta` also means `Θ`; separators are spaces, `*` or `·` |
- **Result:** `Math::RiceMath::Dimensional::Dimension`. The parsed dimension; repeated symbols have their powers added.
- **Errors:** The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Notation qw(parse_dimension);
my $d = parse_dimension('M L^-1 T^-2');
print join( q{ }, @{ $d->{exponents} } ), "\n";
```

```text
1 -1 -2 0 0 0 0
```

- **Method:** Splits symbols and powers, then adds matching exponents with checked arithmetic.

### `catalog`

- **In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

- **Call:** `Math::RiceMath::Dimensional::Catalog::catalog(none)`
- **Inputs:**

  None.
- **Result:** list of Number objects (count in scalar context). A borrowed list of 23 named definitions, including factor dimensions and powers; Reynolds has two calculation forms.
- **Errors:** None. This function never throws.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Catalog qw(catalog);
my @numbers = catalog();
print scalar(@numbers), q{ }, $numbers[0]{symbol}, "\n";
```

```text
23 Re
```

- **Method:** Returns a fixed table of definitions.

### `find`

- **In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

- **Call:** `Math::RiceMath::Dimensional::Catalog::find(`$symbol`)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `symbol` | string | text, no physical units | an exact catalog symbol such as `Re` | case and spaces matter |
- **Result:** Number object; case-sensitive lookup. A borrowed definition with its name, calculation function and factors.
- **Errors:** The symbol is not in the catalog.
  - `Math::RiceMath::Dimensional::Error::InvalidInput` when an input breaks its rule. Its `name` field names the argument to correct.
  - `Math::RiceMath::Dimensional::Error::NoValue` when the inputs are valid but the result is not finite or an integer overflows. Use smaller values.
- **Example:**

```perl
use Math::RiceMath::Dimensional::Catalog qw(find);
print find('Re')->{name}, "\n";
```

```text
Reynolds number
```

- **Method:** Searches the fixed table for an exact symbol match.

Not in this language: Float::to_f64, Float::abs, Float::sqrt, Float::frexp, Float::ldexp, Float::is_finite, reynolds_u, reynolds_propagate, reynolds_kinematic_u, reynolds_kinematic_propagate, mach_u, mach_propagate, froude_u, froude_propagate, euler_u, euler_propagate, strouhal_u, strouhal_propagate, knudsen_u, knudsen_propagate, weber_u, weber_propagate, capillary_u, capillary_propagate, bond_u, bond_propagate, grashof_u, grashof_propagate, rayleigh_u, rayleigh_propagate, richardson_u, richardson_propagate, eckert_u, eckert_propagate, archimedes_u, archimedes_propagate, galilei_u, galilei_propagate, morton_u, morton_propagate, ohnesorge_u, ohnesorge_propagate, dean_u, dean_propagate, rossby_u, rossby_propagate, ekman_u, ekman_propagate, cauchy_u, cauchy_propagate, stokes_number_u, stokes_number_propagate, hartmann_u, hartmann_propagate, prandtl_u, prandtl_propagate, nusselt_u, nusselt_propagate, biot_u, biot_propagate, peclet_u, peclet_propagate, stanton_u, stanton_propagate, fourier_u, fourier_propagate, jakob_u, jakob_propagate, stefan_u, stefan_propagate, graetz_u, graetz_propagate, boiling_u, boiling_propagate, schmidt_u, schmidt_propagate, sherwood_u, sherwood_propagate, lewis_u, lewis_propagate, mass_peclet_u, mass_peclet_propagate, damkohler_u, damkohler_propagate, thiele_modulus_u, thiele_modulus_propagate, mass_stanton_u, mass_stanton_propagate, mass_biot_u, mass_biot_propagate

## Errors

A function that can fail throws an error object. Catch it with `eval`. Save `$@` at once. Check `ref($error)`, then use `->isa`. Both variants inherit from `Math::RiceMath::Dimensional::Error`. Each variant gives its message when you print it.

- `Math::RiceMath::Dimensional::Error::InvalidInput`: the first invalid argument in signature order (call order). `kind` is `InvalidInput`. `name` names the argument. `reason` tells why it is not valid. A zero divisor of a fraction uses the name `divisor`.
- `Math::RiceMath::Dimensional::Error::NoValue`: `kind` is `NoValue`. `reason` tells that a result is not finite or that an integer overflowed. `name` is undefined.

The second quick start program shows how to catch an error.

## Number types

- Numbers are Perl numbers. All number functions return a dimensionless number. Use coherent units, such as SI.
- A `Math::RiceMath::Dimensional::Dimension` object holds seven integer powers in the key `exponents`: mass, length, time, current, temperature, amount of substance and luminous intensity.
- A `Math::RiceMath::Dimensional::Rational` object is an exact fraction with integer parts. It is always reduced. `to_string` gives `p/q`, or the integer when the denominator is 1.
- A `Math::RiceMath::Dimensional::Matrix::Echelon` object is an exact reduced row echelon form.
- A catalog `Number` is a hash with the keys `symbol`, `name`, `function`, `definition`, `denominator` and `factors`. `factors` is an array reference of hashes with the keys `name`, `exponent` and `dimension`.

## Measured inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/numbers-with-an-uncertainty.md) has one worked example, warnings, unavailable outputs and correlated inputs.

The number functions of Flow, Forces, Convection, Heat and Mass also take `{ value => ..., std_dev => ... }` records in place of numbers. The argument order is the same, and plain numbers can be mixed with records:

```perl
use Math::RiceMath::Dimensional::Flow qw(mach);

print mach( 6, 2 ), "\n";
my $r = mach( { value => 6, std_dev => 0.3 }, { value => 2, std_dev => 0.1 } );
print "$r->{value} $r->{std_dev} @{ $r->{gradient} }\n";
```

Plain calls do not change: their signatures, types, errors, result bits and speed stay as they are, and a plain call never looks at a record.

The inputs are independent: the variance is the sum of the squared gradient entries times the squared deviations. A deviation of 0 means an exact input, and a temperature deviation is a difference. For correlated inputs, take `gradient` from the result and apply your own covariance matrix. The result is a hash reference with `value`, `std_dev`, `gradient`, `warning` and `unavailable`. A deviation that is negative, infinite or NaN dies with `Math::RiceMath::Dimensional::Error::BadStdDev`, and an object that already holds correlations dies with `Math::RiceMath::Dimensional::Error::BadCorrelation`. Other errors are the errors of the plain call. When two deviations from a value reach the edge of its range, `carp` writes `near_limit: <input>` and the result still comes back in full. When a slope does not exist, only that gradient entry and the `std_dev` are `undef`, and `unavailable` gives the reason.

## Accuracy

The tests compare every function with reference values from independent calculations. A result must be inside the allowed error of its reference row. Exact fraction and dimension results must be equal. The largest difference that the Rust validation report shows is 0.894 for `float64` and 1.02 for `float32`. These numbers are in units of the machine epsilon times the size of the reference value, plus the smallest normal value of the type. These tests cover the reference rows only. They do not set a bound for every input. Perl uses its own number type. Equal bits across Perl builds are not guaranteed. The tests replay the same reference rows as the other languages.

## Release notes

Newest first. This page lists only what a Perl user can see.

- **v0.1.2:** The Perl module `Math::RiceMath::Dimensional` 0.1.2 is on CPAN. Install it with `cpanm Math::RiceMath::Dimensional`, or build it from a checkout, as the Install section shows.
  - It has the named flow, force, heat transfer, mass transfer and convection numbers, with `catalog` and `find`.
  - It has `rank`, `product_dimension`, `nullspace_basis`, `format_dimension` and `parse_dimension`.
  - It has `default_repeating`, `repeating_by_preference`, `is_repeating_set`, `pi_groups`, `pi_value` and `prototype_value`.
  - The function reference of this page explains each function in plain words and gives its input limits.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-dimensional/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-dimensional/issues).

## Technical notes

### Status

`Math::RiceMath::Dimensional` 0.1.2 is on CPAN. Install it with `cpanm Math::RiceMath::Dimensional`, or build it from `perl/` in a checkout. All example and test numbers are test numbers, not property data. No unit conversions or correlations are supplied.

### Why this route

This pure-Perl port needs no compiler or native library. Runtime dependencies are Perl core modules, including `Math::BigInt`.
Unlike the [C](c-api.md) and [Python](python.md) bindings, it evaluates formulas itself using scaled products and Perl's native numeric type.
There are no `_f32` functions. Tests replay both float grids with their tolerances; equal bits across interpreters are not guaranteed.

### Setup

Use Perl 5.20 or later; tests also require `Test2::V0`. From the repository root:

```sh
perl -Iperl/lib perl/examples/example.pl
prove -I perl/lib -r perl/t
```

For a local tarball, copy `perl/` outside the checkout, enter it, then run `perl Makefile.PL`, `make distcheck`, `make dist`.

`21-dist.t` checks these commands in a temporary copy without publishing.
Run `prove` from a complete checkout: tests use repository fixtures, the Cargo version and this document.

### API

Arguments are in call order; indices are zero based. Import from submodules: `use Math::RiceMath::Dimensional::Flow qw(reynolds);`. Nothing is exported by default.
`$vars`, `$out`, `$group`, `$values`, `$order`, `$repeating`, `$model`, `$prototype`, `$exponents` and `$buf` are array references.
Preallocate `$out` and `$buf`, e.g. `my @out = (0) x 16`; unused tail slots are unchanged.
Dimensions hold seven i32 exponents in order M, L, T, I, Θ, N, J. Matrices need 1–16 Dimensions with exponents within ±16.

All return dimensionless Perl numbers; use coherent units. Input rules: P = finite positive, N = finite nonnegative, F = finite either sign.

| Module | Function | Arguments | Result | Rules |
|---|---|---|---|---|
| `Math::RiceMath::Dimensional::Flow` | `reynolds` | `$rho, $v, $l, $mu` | number | PNPP |
| `Flow` | `reynolds_kinematic` | `$v, $l, $nu` | number | NPP |
| `Flow` | `mach` | `$v, $c` | number | NP |
| `Flow` | `froude` | `$v, $g, $l` | number | NPP |
| `Flow` | `euler` | `$dp, $rho, $v` | number | FPP |
| `Math::RiceMath::Dimensional::Forces` | `strouhal` | `$f, $l, $v` | number | NPP |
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
| `Math::RiceMath::Dimensional::Heat` | `prandtl` | `$cp, $mu, $k` | number | PPP |
| `Heat` | `nusselt`, `biot` | `$h, $l, $k` | number | NPP |
| `Heat` | `peclet` | `$v, $l, $alpha` | number | NPP |
| `Heat` | `stanton` | `$h, $rho, $v, $cp` | number | NPPP |
| `Heat` | `fourier` | `$alpha, $t, $l` | number | PNP |
| `Heat` | `jakob` | `$cp, $dt, $h_fg` | number | PFP |
| `Heat` | `stefan` | `$cp, $dt, $l_f` | number | PFP |
| `Heat` | `graetz` | `$v, $d, $x, $alpha` | number | NPPP |
| `Heat` | `boiling` | `$q, $mass_flux, $h_fg` | number | NPP |
| `Math::RiceMath::Dimensional::Convection` | `grashof` | `$g, $beta, $dt, $l, $nu` | number | PFFPP |
| `Convection` | `rayleigh` | `$g, $beta, $dt, $l, $nu, $alpha` | number | PFFPPP |
| `Convection` | `richardson` | `$g, $beta, $dt, $l, $v` | number | PFFPP |
| `Convection` | `eckert` | `$v, $cp, $dt` | number | NPF |
| `Math::RiceMath::Dimensional::Mass` | `schmidt` | `$nu, $d` | number | PP |
| `Mass` | `sherwood`, `mass_biot` | `$hm, $l, $d` | number | NPP |
| `Mass` | `lewis` | `$alpha, $d` | number | PP |
| `Mass` | `mass_peclet` | `$v, $l, $d` | number | NPP |
| `Mass` | `damkohler` | `$k, $l, $v` | number | NPP |
| `Mass` | `thiele_modulus` | `$l, $k, $d` | number | NNP |
| `Mass` | `mass_stanton` | `$hm, $v` | number | NP |

`eckert` also requires nonzero `$dt`.

| Module | Function | Arguments | Result |
|---|---|---|---|
| `Math::RiceMath::Dimensional::Matrix` | `rank` | `$vars` | rank integer |
| Matrix | `product_dimension` | `$vars, $exponents` | Dimension; one integer exponent per variable |
| `Math::RiceMath::Dimensional::Nullspace` | `nullspace_basis` | `$vars, $out` | count of primitive integer rows written; capacity ≥ n − rank |
| `Math::RiceMath::Dimensional::Pi` | `default_repeating` | `$vars, $out` | rank; writes pivot indices; capacity ≥ rank |
| Pi | `repeating_by_preference` | `$vars, $order, $out` | rank; writes original indices in preference order; order is a permutation |
| Pi | `is_repeating_set` | `$vars, $repeating` | boolean: whether the distinct in-range indices form a basis |
| Pi | `pi_groups` | `$vars, $repeating, $out` | count of Rational rows written; capacity ≥ n − rank |
| Pi | `pi_value` | `$group, $values` | scaled product of powers |
| Pi | `prototype_value` | `$group, $model, $prototype, $unknown` | prototype value at index `$unknown` that preserves the model group |
| `Math::RiceMath::Dimensional::Notation` | `format_dimension` | `$dimension, $buf` | text; also writes UTF-8 byte integers into `$buf` |
| Notation | `parse_dimension` | `$text` | `Math::RiceMath::Dimensional::Dimension` |
| `Math::RiceMath::Dimensional::Catalog` | `catalog` | none | list of Number objects (count in scalar context) |
| Catalog | `find` | `$symbol` | Number object; case-sensitive lookup |

Nullspace rows are primitive integer vectors with positive free entries; Pi rows are Rational vectors with free entry one. Both have 16 entries, zero padding and ascending free-column order.
`pi_groups` needs exactly rank independent indices; `is_repeating_set` returns false for short/dependent sets and throws for duplicate/out-of-range indices.
`pi_value` and `prototype_value` need 1–16 Rational exponents (integers or half-integers within ±16) and equally long positive finite value arrays.
The unknown prototype exponent must be ±1; its positive finite placeholder is validated but unused.

Notation accepts `1`, symbols M L T I Θ N J (alias `Theta`), optional `^` and signed i32 powers, separated by space, `*` or `·`.
Catalog Number hashes hold `symbol`, `name`, `function`, `definition`, `denominator`, `factors` (array reference); Factor hashes hold `name`, `exponent`, `dimension`. Powers are divided by the Number denominator.
`Catalog::Number->new(%fields)` and `Catalog::Factor->new(%fields)` bless the supplied fields; the catalog contains definitions, not property data.

Methods include a class or object invocant. Rationals are reduced with positive denominator and i64 parts; formatted dimensions use base order and UTF-8 byte capacity.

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
| `Math::RiceMath::Dimensional::Rational` | `new` | numerator, denominator | reduced Rational |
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
| `Math::RiceMath::Dimensional::Error` and variants | `new` | named fields | error object |
| Error and variants | `throw` | named fields | throws the error object |
| Error object | `kind`, `message`, `name`, `reason` | none | corresponding field; `name` is undefined for NoValue |

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its Perl steps are:

1. `perl -Iperl/lib -c` on all Perl files and `podchecker -warnings -warnings` on modules.
2. `perlcritic --profile perl/.perlcriticrc` at severity 3.
3. `perltidy --profile=perl/.perltidyrc -st` compared with each original file.
4. `prove -I perl/lib -r perl/t`: fixtures, checked example (`20-docs.t`), temporary dist builds (`21-dist.t`, skipped with a reason if `make` is missing).

Exceptions must use `## no critic (Policy::Name) -- reason`. The gate must exit successfully with last line `GATE GREEN`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
