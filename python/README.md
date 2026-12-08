# pyrmathdimensional

`pyrmathdimensional` does dimensional analysis in Python for engineers and scientists.
It calculates named dimensionless numbers, for example Reynolds, Prandtl and Nusselt.
It finds Buckingham pi (π) groups with exact rational Gauss-Jordan elimination.

## Install

```sh
pip install pyrmathdimensional
```

The package needs Python 3.11 or later.
Wheels are built for these platforms:

- Linux x86_64 (manylinux 2.28)
- Linux aarch64 (manylinux 2.28)
- macOS x86_64 (11.0 or later)
- macOS arm64 (11.0 or later)
- Windows AMD64

A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/python-notes.md).

## Example

This example calculates a Reynolds number and one pi group.
The numbers are test numbers, not material property data.

```python
import pyrmathdimensional as dim

# Density (kg/m^3), speed (m/s), length (m), viscosity (Pa s).
print(dim.reynolds(2.0, 3.0, 4.0, 2.0))

# Exponents of M, L, T, I, Θ, N, J for the same four variables.
variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]
repeating = dim.default_repeating(variables, 3)
group = dim.pi_groups(variables, repeating, 1)[0]
print([str(exponent) for exponent in group])

try:
    dim.reynolds(2.0, 3.0, 4.0, 0.0)
except dim.InvalidInputError as error:
    print(error.name, error.reason)
```

Output:

```text
12.0
['-1', '-1', '-1', '1']
mu must be finite and greater than 0
```

## What you can calculate

Each numeric function also has an `f32` form with the suffix `_f32`, for example `reynolds_f32`.
The package does not convert units. Use one coherent unit system, for example SI.
It does not supply property data or correlations.

**Flow and fluid forces:** `reynolds`, `reynolds_kinematic`, `mach`, `froude`, `euler`, `strouhal`,
`knudsen`, `weber`, `capillary`, `bond`, `archimedes`, `galilei`, `morton`, `ohnesorge`, `dean`,
`rossby`, `ekman`, `cauchy`, `stokes_number`, `hartmann`.

**Heat transfer and convection:** `prandtl`, `nusselt`, `biot`, `peclet`, `stanton`, `fourier`,
`grashof`, `rayleigh`, `richardson`, `eckert`, `jakob`, `stefan`, `graetz`, `boiling`.

**Mass transfer and reaction:** `schmidt`, `sherwood`, `lewis`, `mass_peclet`, `mass_stanton`,
`mass_biot`, `damkohler`, `thiele_modulus`.

**Dimensions and matrices:** `rank`, `product_dimension`, `nullspace_basis`, `parse_dimension`,
`format_dimension`.

**Pi groups:** `default_repeating`, `repeating_by_preference`, `is_repeating_set`, `pi_groups`,
`pi_value`, `prototype_value`.

**Catalog of named numbers:** `catalog`, `find`.

## Errors and number types

Calculation errors are subclasses of `DimensionalError`:

- `InvalidInputError` is also a `ValueError`. NaN and infinity are invalid inputs.
- `NoValueError` is also an `ArithmeticError`. The result does not fit the number type.
- `NullPointerError`, `PanicError` and `UnknownError` report the other error kinds of the library.

Each exception has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`position` can be `None`. The argument name is in `name`.
`ErrorKind` is an `IntEnum` of the kinds.
`LibraryNotFoundError` tells that the package found no native library.

Numeric arguments accept real numbers, for example `int`, `float`, `Fraction` and `Decimal`.
A numeric result is a `float`. The `_f32` functions calculate in single precision.
Text is not a number: a numeric function raises `TypeError`.
`pi_groups` gives rows of `fractions.Fraction`.
Matrix functions accept 1 to 16 variables.
Each base exponent has a magnitude of at most 16.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/validation-report.json) records the measured errors of the Rust core.
It covers a part of the numeric functions, not all of them.
The largest reported error is 0.8936 for `f64` and 1.022 for `f32`.
The error unit is `eps * |oracle| + tiny`.
These are measured errors on test rows, not general relative error guarantees.
Exact results compare without rounding.
See the [Python document](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/python.md) for more data.

## Rust core

The package calls the Rust crate [`ricemath-dimensional`](https://crates.io/crates/ricemath-dimensional).

## Licence

`MIT OR Apache-2.0`
