# Math::RiceMath::Dimensional

This pure Perl module calculates dimensionless numbers and Buckingham pi groups.
It uses exact rational arithmetic for dimension matrices.
It requires Perl 5.20 or later and only core modules at runtime.
Tests require Test2::V0.

Install from CPAN:

```sh
cpanm Math::RiceMath::Dimensional
```

Calculate a Reynolds number with test numbers:

```perl
use strict;
use warnings;
use Math::RiceMath::Dimensional::Flow qw(reynolds);

print reynolds(2, 3, 4, 2), "\n"; # Prints 12.
```

The following C header functions use existing Perl methods or list context.
`Dimension`, `Rational` and `Matrix::Echelon` below are in the
`Math::RiceMath::Dimensional` namespace. Instance methods use an existing object.

| C header function | Perl call |
| --- | --- |
| `catalog_len` | `scalar Math::RiceMath::Dimensional::Catalog::catalog()` |
| `dimension_power` | `$dimension->power($exponent)` |
| `dimension_product` | `$dimension->product($other)` |
| `dimension_quotient` | `$dimension->quotient($other)` |
| `echelon_form` | `Math::RiceMath::Dimensional::Matrix::Echelon->new(\@variables)` |
| `rational_checked_add` | `$rational->checked_add($other)` |
| `rational_checked_div` | `$rational->checked_div($other)` |
| `rational_checked_mul` | `$rational->checked_mul($other)` |
| `rational_checked_neg` | `$rational->checked_neg` |
| `rational_checked_sub` | `$rational->checked_sub($other)` |
| `rational_new` | `Math::RiceMath::Dimensional::Rational->new($numerator, $denominator)` |

`catalog()` returns its number records in list context and their count in scalar
context. `Matrix::Echelon->new` returns the reduced matrix; use `rank`, `variables`,
`pivots` and `entry($row, $column)` to read it. Dimension operations throw `NoValue`
when an exponent overflows. Rational operations throw `NoValue` when a reduced
result does not fit in signed 64-bit parts, or `InvalidInput` for a zero divisor.

Existing tests in `t/12-dimension.t` cover dimension and rational operations,
including overflow and zero divisors. `t/13-catalog.t` replays catalog records and
checks their count. `t/16-matrix.t` replays exact matrix fixtures and checks the
reduced form, pivots and fractional entries.

Read the [Perl guide](https://github.com/ricemath/ricemath-dimensional/blob/HEAD/docs/perl.md).

Use this software under the MIT or Apache-2.0 license.
See LICENSE for both licenses and the notice.
