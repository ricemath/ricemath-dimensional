# pyrmathdimensional

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

This library helps you compare measurements in a calculation.
It finds combinations that give the same answer when you change the units.
For example, you can compare flow in a small test pipe with flow in a larger pipe.
You supply measurements such as speed, pipe width and the fluid's resistance to flow.
The library gives you numbers that help you compare the two flows.
Engineers, scientists and students can use it in their own programs.

`pyrmathdimensional` is the Python package of the library.
It calculates named dimensionless numbers, for example Reynolds, Prandtl and Nusselt.
A dimensionless number has no unit, so it stays the same when you change the unit system.
It also finds Buckingham pi (π) groups.
A pi group is a combination of measurements whose units cancel.
You need no knowledge of Rust.

## Install

```sh
pip install pyrmathdimensional
```

Import the package with this line:

```python
import pyrmathdimensional as dim
```

The package needs Python 3.11 or later.
A wheel (a ready-to-install package file) has no runtime dependency.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux 2.28)
- macOS x86_64 and arm64 (11.0 or later)
- Windows AMD64

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (listed above) | wheel | on PyPI |
| Any other platform with Rust (FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheel for 3.14t | built on request, not on PyPI yet |

To build the package from a checkout, read the [Python document](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/python.md).

[Try it in a notebook](https://colab.research.google.com/github/ricemath/ricemath-dimensional/blob/main/notebooks/first_steps.ipynb).

## Quick start

This program gets a Reynolds number and one pi group.
The numbers are test numbers, not material property data.
The library does not convert units, so use one coherent unit system, for example SI.

```python
import pyrmathdimensional as dim

# Density (kg/m^3), speed (m/s), length (m), viscosity (Pa s).
print(dim.reynolds(2.0, 3.0, 4.0, 2.0))

# Exponents of M, L, T, I, Θ, N, J for the same four variables.
variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]
repeating = dim.default_repeating(variables, 3)
group = dim.pi_groups(variables, repeating, 1)[0]
print([str(exponent) for exponent in group])
```

Output:

```text
12.0
['-1', '-1', '-1', '1']
```

This program shows an error.
The viscosity must be greater than 0, so the call raises `InvalidInputError`.

```python
import pyrmathdimensional as dim

try:
    dim.reynolds(2.0, 3.0, 4.0, 0.0)
except dim.InvalidInputError as error:
    print(error.name, error.reason)
```

Output:

```text
mu must be finite and greater than 0
```

Use `reynolds_batch`, `mach_batch`, `prandtl_batch` and `nusselt_batch` for a table
of double buffers in one C call; use the plain name for one number.
They return `(values, failure)`, where values is an `array('d')` and failure is
`None` or the first `(index, error)`. Invalid rows get NaN; other rows are still evaluated.
All columns must have the same length. See [the example](https://github.com/ricemath/ricemath-dimensional/blob/main/python/examples/batch.py).

## Functions

Each function has a section below.
Each scalar numeric function also has a form with the suffix `_f32`, for example `reynolds_f32`.
The `_f32` form has the same inputs and calculates in single precision.
The package does not supply property data or correlations.

- **Batch tables:** [`reynolds_batch`](#reynolds_batch), [`mach_batch`](#mach_batch), [`prandtl_batch`](#prandtl_batch), [`nusselt_batch`](#nusselt_batch)
- **Flow:** [`reynolds`](#reynolds), [`reynolds_kinematic`](#reynolds_kinematic), [`mach`](#mach), [`froude`](#froude), [`euler`](#euler)
- **Forces and motion:** [`strouhal`](#strouhal), [`knudsen`](#knudsen), [`weber`](#weber), [`capillary`](#capillary), [`bond`](#bond), [`archimedes`](#archimedes), [`galilei`](#galilei), [`morton`](#morton), [`ohnesorge`](#ohnesorge), [`dean`](#dean), [`rossby`](#rossby), [`ekman`](#ekman), [`cauchy`](#cauchy), [`stokes_number`](#stokes_number), [`hartmann`](#hartmann)
- **Substance transfer and reaction:** [`schmidt`](#schmidt), [`sherwood`](#sherwood), [`lewis`](#lewis), [`mass_peclet`](#mass_peclet), [`damkohler`](#damkohler), [`thiele_modulus`](#thiele_modulus), [`mass_stanton`](#mass_stanton), [`mass_biot`](#mass_biot)
- **Heat transfer:** [`prandtl`](#prandtl), [`nusselt`](#nusselt), [`biot`](#biot), [`peclet`](#peclet), [`stanton`](#stanton), [`fourier`](#fourier), [`jakob`](#jakob), [`stefan`](#stefan), [`graetz`](#graetz), [`boiling`](#boiling)
- **Motion caused by heating:** [`grashof`](#grashof), [`rayleigh`](#rayleigh), [`richardson`](#richardson), [`eckert`](#eckert)
- **Matrices and groups:** [`rank`](#rank), [`product_dimension`](#product_dimension), [`nullspace_basis`](#nullspace_basis), [`default_repeating`](#default_repeating), [`repeating_by_preference`](#repeating_by_preference), [`is_repeating_set`](#is_repeating_set), [`pi_groups`](#pi_groups), [`pi_value`](#pi_value), [`prototype_value`](#prototype_value)
- **Dimension text and definitions:** [`format_dimension`](#format_dimension), [`parse_dimension`](#parse_dimension), [`catalog`](#catalog), [`find`](#find)

### `reynolds`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

- **Call:** `reynolds(rho: float, v: float, l: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `float` | kg/m³ | density | finite, greater than 0 |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `mu` | `float` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `float`: The reynolds value (unit 1). `reynolds_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.reynolds(2.0, 3.0, 4.0, 2.0))
print(dim.reynolds_f32(2.0, 3.0, 4.0, 2.0))
```

Output:

```text
12.0
12.0
```

- **Method:** Calculates `rho v l / mu` for the Reynolds number, with scaled products that avoid overflow in the middle of the calculation.

### `reynolds_kinematic`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

- **Call:** `reynolds_kinematic(v: float, l: float, nu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `nu` | `float` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `float`: The reynolds kinematic value (unit 1). `reynolds_kinematic_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.reynolds_kinematic(2.0, 3.0, 4.0))
print(dim.reynolds_kinematic_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mach`

- **In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

- **Call:** `mach(v: float, c: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `c` | `float` | m/s | speed of sound | finite, greater than 0 |

- **Result:** `float`: The mach value (unit 1). `mach_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.mach(2.0, 3.0))
print(dim.mach_f32(2.0, 3.0))
```

Output:

```text
0.6666666666666666
0.6666666865348816
```

- **Method:** Calculates `v / c` for the Mach number, with scaled products that avoid overflow in the middle of the calculation.

### `froude`

- **In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

- **Call:** `froude(v: float, g: float, l: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `g` | `float` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `float` | m | characteristic length | finite, greater than 0 |

- **Result:** `float`: The froude value (unit 1). `froude_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.froude(2.0, 3.0, 4.0))
print(dim.froude_f32(2.0, 3.0, 4.0))
```

Output:

```text
0.5773502691896257
0.5773502588272095
```

- **Method:** Calculates `v / sqrt(g l)` for the Froude number, with scaled products that avoid overflow in the middle of the calculation.

### `euler`

- **In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

- **Call:** `euler(dp: float, rho: float, v: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dp` | `float` | Pa | signed pressure difference | finite, any sign |
| `rho` | `float` | kg/m³ | density | finite, greater than 0 |
| `v` | `float` | m/s | flow speed | finite, greater than 0 |

- **Result:** `float`: The euler value (unit 1). `euler_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.euler(2.0, 3.0, 4.0))
print(dim.euler_f32(2.0, 3.0, 4.0))
```

Output:

```text
0.041666666666666664
0.0416666679084301
```

- **Method:** Calculates `dp / (rho v^2)` for the Euler number, with scaled products that avoid overflow in the middle of the calculation.

### `strouhal`

- **In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

- **Call:** `strouhal(f: float, l: float, v: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `float` | Hz | frequency | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `v` | `float` | m/s | flow speed | finite, greater than 0 |

- **Result:** `float`: The strouhal value (unit 1). `strouhal_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.strouhal(2.0, 3.0, 4.0))
print(dim.strouhal_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Calculates `f l / v` for the Strouhal number, with scaled products that avoid overflow in the middle of the calculation.

### `knudsen`

- **In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

- **Call:** `knudsen(lambda_: float, l: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda_` | `float` | m | mean distance between molecular collisions | finite, greater than 0 |
| `l` | `float` | m | characteristic length | finite, greater than 0 |

- **Result:** `float`: The knudsen value (unit 1). `knudsen_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.knudsen(2.0, 3.0))
print(dim.knudsen_f32(2.0, 3.0))
```

Output:

```text
0.6666666666666666
0.6666666865348816
```

- **Method:** Calculates `lambda / l` for the Knudsen number, with scaled products that avoid overflow in the middle of the calculation.

### `weber`

- **In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

- **Call:** `weber(rho: float, v: float, l: float, sigma: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `float` | kg/m³ | density | finite, greater than 0 |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `sigma` | `float` | N/m | surface tension | finite, greater than 0 |

- **Result:** `float`: The weber value (unit 1). `weber_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.weber(2.0, 3.0, 4.0, 2.0))
print(dim.weber_f32(2.0, 3.0, 4.0, 2.0))
```

Output:

```text
36.0
36.0
```

- **Method:** Calculates `rho v^2 l / sigma` for the Weber number, with scaled products that avoid overflow in the middle of the calculation.

### `capillary`

- **In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

- **Call:** `capillary(mu: float, v: float, sigma: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `float` | Pa s | dynamic viscosity | finite, greater than 0 |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `sigma` | `float` | N/m | surface tension | finite, greater than 0 |

- **Result:** `float`: The capillary value (unit 1). `capillary_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.capillary(2.0, 3.0, 4.0))
print(dim.capillary_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Calculates `mu v / sigma` for the capillary number, with scaled products that avoid overflow in the middle of the calculation.

### `bond`

- **In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

- **Call:** `bond(drho: float, g: float, l: float, sigma: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `drho` | `float` | kg/m³ | signed density difference | finite, any sign |
| `g` | `float` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `sigma` | `float` | N/m | surface tension | finite, greater than 0 |

- **Result:** `float`: The bond value (unit 1). `bond_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.bond(2.0, 3.0, 4.0, 2.0))
print(dim.bond_f32(2.0, 3.0, 4.0, 2.0))
```

Output:

```text
48.0
48.0
```

- **Method:** Calculates `drho g l^2 / sigma` for the Bond number, with scaled products that avoid overflow in the middle of the calculation.

### `archimedes`

- **In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

- **Call:** `archimedes(rho: float, drho: float, g: float, l: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `float` | kg/m³ | density | finite, greater than 0 |
| `drho` | `float` | kg/m³ | signed density difference | finite, any sign |
| `g` | `float` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `mu` | `float` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `float`: The archimedes value (unit 1). `archimedes_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.archimedes(2.0, 3.0, 4.0, 2.0, 5.0))
print(dim.archimedes_f32(2.0, 3.0, 4.0, 2.0, 5.0))
```

Output:

```text
7.68
7.680000305175781
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `galilei`

- **In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

- **Call:** `galilei(g: float, l: float, nu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `float` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `nu` | `float` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `float`: The galilei value (unit 1). `galilei_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.galilei(2.0, 3.0, 4.0))
print(dim.galilei_f32(2.0, 3.0, 4.0))
```

Output:

```text
3.375
3.375
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `morton`

- **In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

- **Call:** `morton(g: float, mu: float, drho: float, rho: float, sigma: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `float` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `mu` | `float` | Pa s | dynamic viscosity | finite, 0 or greater |
| `drho` | `float` | kg/m³ | signed density difference | finite, any sign |
| `rho` | `float` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `float` | N/m | surface tension | finite, greater than 0 |

- **Result:** `float`: The morton value (unit 1). `morton_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.morton(2.0, 3.0, 4.0, 2.0, 5.0))
print(dim.morton_f32(2.0, 3.0, 4.0, 2.0, 5.0))
```

Output:

```text
1.2959999999999998
1.2960001230239868
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `ohnesorge`

- **In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

- **Call:** `ohnesorge(mu: float, rho: float, sigma: float, l: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `float` | Pa s | dynamic viscosity | finite, 0 or greater |
| `rho` | `float` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `float` | N/m | surface tension | finite, greater than 0 |
| `l` | `float` | m | characteristic length | finite, greater than 0 |

- **Result:** `float`: The ohnesorge value (unit 1). `ohnesorge_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.ohnesorge(2.0, 3.0, 4.0, 2.0))
print(dim.ohnesorge_f32(2.0, 3.0, 4.0, 2.0))
```

Output:

```text
0.408248290463863
0.40824830532073975
```

- **Method:** Uses scaled products and a square root.

### `dean`

- **In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

- **Call:** `dean(rho: float, v: float, d: float, mu: float, dc: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `float` | kg/m³ | density | finite, greater than 0 |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `d` | `float` | m | pipe diameter | finite, greater than 0 |
| `mu` | `float` | Pa s | dynamic viscosity | finite, greater than 0 |
| `dc` | `float` | m | coil diameter | finite, greater than 0 |

- **Result:** `float`: The dean value (unit 1). `dean_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.dean(2.0, 3.0, 4.0, 2.0, 5.0))
print(dim.dean_f32(2.0, 3.0, 4.0, 2.0, 5.0))
```

Output:

```text
10.73312629199899
10.733125686645508
```

- **Method:** Uses scaled products and a square root.

### `rossby`

- **In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

- **Call:** `rossby(v: float, f: float, l: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `f` | `float` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `float` | m | characteristic length | finite, greater than 0 |

- **Result:** `float`: The rossby value (unit 1). `rossby_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.rossby(2.0, 3.0, 4.0))
print(dim.rossby_f32(2.0, 3.0, 4.0))
```

Output:

```text
0.16666666666666666
0.1666666716337204
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `ekman`

- **In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

- **Call:** `ekman(nu: float, f: float, l: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nu` | `float` | m²/s | kinematic viscosity | finite, 0 or greater |
| `f` | `float` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `float` | m | characteristic length | finite, greater than 0 |

- **Result:** `float`: The ekman value (unit 1). `ekman_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.ekman(2.0, 3.0, 4.0))
print(dim.ekman_f32(2.0, 3.0, 4.0))
```

Output:

```text
0.041666666666666664
0.0416666679084301
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `cauchy`

- **In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

- **Call:** `cauchy(rho: float, v: float, k_bulk: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `float` | kg/m³ | density | finite, greater than 0 |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `k_bulk` | `float` | Pa | bulk modulus | finite, greater than 0 |

- **Result:** `float`: The cauchy value (unit 1). `cauchy_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.cauchy(2.0, 3.0, 4.0))
print(dim.cauchy_f32(2.0, 3.0, 4.0))
```

Output:

```text
4.5
4.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stokes_number`

- **In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

- **Call:** `stokes_number(tau: float, v: float, l: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tau` | `float` | s | particle relaxation time | finite, 0 or greater |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |

- **Result:** `float`: The stokes number value (unit 1). `stokes_number_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.stokes_number(2.0, 3.0, 4.0))
print(dim.stokes_number_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `hartmann`

- **In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

- **Call:** `hartmann(b: float, l: float, sigma_e: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `float` | T | magnetic flux density | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `sigma_e` | `float` | S/m | electrical conductivity | finite, 0 or greater |
| `mu` | `float` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `float`: The hartmann value (unit 1). `hartmann_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.hartmann(2.0, 3.0, 4.0, 2.0))
print(dim.hartmann_f32(2.0, 3.0, 4.0, 2.0))
```

Output:

```text
8.48528137423857
8.485280990600586
```

- **Method:** Uses scaled products and a square root.

### `schmidt`

- **In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

- **Call:** `schmidt(nu: float, d: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nu` | `float` | m²/s | kinematic viscosity | finite, greater than 0 |
| `d` | `float` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `float`: The schmidt value (unit 1). `schmidt_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.schmidt(2.0, 3.0))
print(dim.schmidt_f32(2.0, 3.0))
```

Output:

```text
0.6666666666666666
0.6666666865348816
```

- **Method:** Calculates `nu / d` for the Schmidt number, with scaled products that avoid overflow in the middle of the calculation.

### `sherwood`

- **In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

- **Call:** `sherwood(hm: float, l: float, d: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `float` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `d` | `float` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `float`: The sherwood value (unit 1). `sherwood_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.sherwood(2.0, 3.0, 4.0))
print(dim.sherwood_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Calculates `hm l / d` for the Sherwood number, with scaled products that avoid overflow in the middle of the calculation.

### `lewis`

- **In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

- **Call:** `lewis(alpha: float, d: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `float` | m²/s | thermal diffusivity | finite, greater than 0 |
| `d` | `float` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `float`: The lewis value (unit 1). `lewis_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.lewis(2.0, 3.0))
print(dim.lewis_f32(2.0, 3.0))
```

Output:

```text
0.6666666666666666
0.6666666865348816
```

- **Method:** Calculates `alpha / d` for the Lewis number, with scaled products that avoid overflow in the middle of the calculation.

### `mass_peclet`

- **In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

- **Call:** `mass_peclet(v: float, l: float, d: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `d` | `float` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `float`: The mass peclet value (unit 1). `mass_peclet_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.mass_peclet(2.0, 3.0, 4.0))
print(dim.mass_peclet_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Calculates `v l / d` for the mass transfer Peclet number, with scaled products that avoid overflow in the middle of the calculation.

### `damkohler`

- **In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

- **Call:** `damkohler(k: float, l: float, v: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `float` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `v` | `float` | m/s | flow speed | finite, greater than 0 |

- **Result:** `float`: The damkohler value (unit 1). `damkohler_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.damkohler(2.0, 3.0, 4.0))
print(dim.damkohler_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `thiele_modulus`

- **In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

- **Call:** `thiele_modulus(l: float, k: float, d: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | `float` | m | characteristic length | finite, 0 or greater |
| `k` | `float` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `d` | `float` | m²/s | effective diffusivity inside the material | finite, greater than 0 |

- **Result:** `float`: The thiele modulus value (unit 1). `thiele_modulus_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.thiele_modulus(2.0, 3.0, 4.0))
print(dim.thiele_modulus_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.7320508075688772
1.7320507764816284
```

- **Method:** Uses scaled products and a square root.

### `mass_stanton`

- **In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

- **Call:** `mass_stanton(hm: float, v: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `float` | m/s | mass transfer coefficient | finite, 0 or greater |
| `v` | `float` | m/s | flow speed | finite, greater than 0 |

- **Result:** `float`: The mass stanton value (unit 1). `mass_stanton_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.mass_stanton(2.0, 3.0))
print(dim.mass_stanton_f32(2.0, 3.0))
```

Output:

```text
0.6666666666666666
0.6666666865348816
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mass_biot`

- **In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

- **Call:** `mass_biot(hm: float, l: float, d: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `float` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `d` | `float` | m²/s | diffusivity inside the solid | finite, greater than 0 |

- **Result:** `float`: The mass biot value (unit 1). `mass_biot_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.mass_biot(2.0, 3.0, 4.0))
print(dim.mass_biot_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `prandtl`

- **In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

- **Call:** `prandtl(cp: float, mu: float, k: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `float` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `mu` | `float` | Pa s | dynamic viscosity | finite, greater than 0 |
| `k` | `float` | W/(m K) | thermal conductivity | finite, greater than 0 |

- **Result:** `float`: The prandtl value (unit 1). `prandtl_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.prandtl(2.0, 3.0, 4.0))
print(dim.prandtl_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Calculates `cp mu / k` for the Prandtl number, with scaled products that avoid overflow in the middle of the calculation.

### `nusselt`

- **In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

- **Call:** `nusselt(h: float, l: float, k: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `float` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `k` | `float` | W/(m K) | thermal conductivity of the fluid | finite, greater than 0 |

- **Result:** `float`: The nusselt value (unit 1). `nusselt_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.nusselt(2.0, 3.0, 4.0))
print(dim.nusselt_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Calculates `h l / k` for the Nusselt number, with scaled products that avoid overflow in the middle of the calculation.

### `biot`

- **In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

- **Call:** `biot(h: float, l: float, k: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `float` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `k` | `float` | W/(m K) | thermal conductivity of the solid | finite, greater than 0 |

- **Result:** `float`: The biot value (unit 1). `biot_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.biot(2.0, 3.0, 4.0))
print(dim.biot_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Calculates `h l / k` for the Biot number, with scaled products that avoid overflow in the middle of the calculation.

### `peclet`

- **In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

- **Call:** `peclet(v: float, l: float, alpha: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `alpha` | `float` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `float`: The peclet value (unit 1). `peclet_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.peclet(2.0, 3.0, 4.0))
print(dim.peclet_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Calculates `v l / alpha` for the heat transfer Peclet number, with scaled products that avoid overflow in the middle of the calculation.

### `stanton`

- **In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

- **Call:** `stanton(h: float, rho: float, v: float, cp: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `float` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `rho` | `float` | kg/m³ | density | finite, greater than 0 |
| `v` | `float` | m/s | flow speed | finite, greater than 0 |
| `cp` | `float` | J/(kg K) | specific heat capacity | finite, greater than 0 |

- **Result:** `float`: The stanton value (unit 1). `stanton_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.stanton(2.0, 3.0, 4.0, 2.0))
print(dim.stanton_f32(2.0, 3.0, 4.0, 2.0))
```

Output:

```text
0.08333333333333333
0.0833333358168602
```

- **Method:** Calculates `h / (rho v cp)` for the Stanton number, with scaled products that avoid overflow in the middle of the calculation.

### `fourier`

- **In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

- **Call:** `fourier(alpha: float, t: float, l: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `float` | m²/s | thermal diffusivity | finite, greater than 0 |
| `t` | `float` | s | elapsed time | finite, 0 or greater |
| `l` | `float` | m | characteristic length | finite, greater than 0 |

- **Result:** `float`: The fourier value (unit 1). `fourier_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.fourier(2.0, 3.0, 4.0))
print(dim.fourier_f32(2.0, 3.0, 4.0))
```

Output:

```text
0.375
0.375
```

- **Method:** Calculates `alpha t / l^2` for the Fourier number, with scaled products that avoid overflow in the middle of the calculation.

### `jakob`

- **In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

- **Call:** `jakob(cp: float, dt: float, h_fg: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `float` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | `float` | K | wall temperature minus saturation temperature | finite, any sign |
| `h_fg` | `float` | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** `float`: The jakob value (unit 1). `jakob_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.jakob(2.0, 3.0, 4.0))
print(dim.jakob_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stefan`

- **In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

- **Call:** `stefan(cp: float, dt: float, l_f: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `float` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | `float` | K | signed temperature difference | finite, any sign |
| `l_f` | `float` | J/kg | latent heat of melting | finite, greater than 0 |

- **Result:** `float`: The stefan value (unit 1). `stefan_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.stefan(2.0, 3.0, 4.0))
print(dim.stefan_f32(2.0, 3.0, 4.0))
```

Output:

```text
1.5
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `graetz`

- **In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

- **Call:** `graetz(v: float, d: float, x: float, alpha: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `d` | `float` | m | pipe diameter | finite, greater than 0 |
| `x` | `float` | m | distance from the entrance | finite, greater than 0 |
| `alpha` | `float` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `float`: The graetz value (unit 1). `graetz_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.graetz(2.0, 3.0, 4.0, 2.0))
print(dim.graetz_f32(2.0, 3.0, 4.0, 2.0))
```

Output:

```text
2.25
2.25
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `boiling`

- **In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

- **Call:** `boiling(q: float, mass_flux: float, h_fg: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `float` | W/m² | heat flux at the surface | finite, 0 or greater |
| `mass_flux` | `float` | kg/(m² s) | mass flow per area | finite, greater than 0 |
| `h_fg` | `float` | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** `float`: The boiling value (unit 1). `boiling_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.boiling(2.0, 3.0, 4.0))
print(dim.boiling_f32(2.0, 3.0, 4.0))
```

Output:

```text
0.16666666666666666
0.1666666716337204
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `grashof`

- **In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

- **Call:** `grashof(g: float, beta: float, dt: float, l: float, nu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `float` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `float` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `float` | K | signed temperature difference | finite, any sign |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `nu` | `float` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `float`: The grashof value (unit 1). `grashof_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.grashof(2.0, 3.0, 4.0, 2.0, 5.0))
print(dim.grashof_f32(2.0, 3.0, 4.0, 2.0, 5.0))
```

Output:

```text
7.68
7.680000305175781
```

- **Method:** Calculates `g beta dt l^3 / nu^2` for the Grashof number, with scaled products that avoid overflow in the middle of the calculation.

### `rayleigh`

- **In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

- **Call:** `rayleigh(g: float, beta: float, dt: float, l: float, nu: float, alpha: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `float` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `float` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `float` | K | signed temperature difference | finite, any sign |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `nu` | `float` | m²/s | kinematic viscosity | finite, greater than 0 |
| `alpha` | `float` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `float`: The rayleigh value (unit 1). `rayleigh_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.rayleigh(2.0, 3.0, 4.0, 2.0, 5.0, 6.0))
print(dim.rayleigh_f32(2.0, 3.0, 4.0, 2.0, 5.0, 6.0))
```

Output:

```text
6.3999999999999995
6.400000095367432
```

- **Method:** Calculates `g beta dt l^3 / (nu alpha)` for the Rayleigh number, with scaled products that avoid overflow in the middle of the calculation.

### `richardson`

- **In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

- **Call:** `richardson(g: float, beta: float, dt: float, l: float, v: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `float` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `float` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `float` | K | signed temperature difference | finite, any sign |
| `l` | `float` | m | characteristic length | finite, greater than 0 |
| `v` | `float` | m/s | flow speed | finite, greater than 0 |

- **Result:** `float`: The richardson value (unit 1). `richardson_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.richardson(2.0, 3.0, 4.0, 2.0, 5.0))
print(dim.richardson_f32(2.0, 3.0, 4.0, 2.0, 5.0))
```

Output:

```text
1.92
1.9200000762939453
```

- **Method:** Calculates `g beta dt l / v^2` for the Richardson number, with scaled products that avoid overflow in the middle of the calculation.

### `eckert`

- **In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

- **Call:** `eckert(v: float, cp: float, dt: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `float` | m/s | flow speed | finite, 0 or greater |
| `cp` | `float` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | `float` | K | signed temperature difference | finite, any sign, but not 0 |

- **Result:** `float`: The eckert value (unit 1). `eckert_f32` calculates in single precision and also returns a `float`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position. Correct it: Give a value inside the limits.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.eckert(2.0, 3.0, 4.0))
print(dim.eckert_f32(2.0, 3.0, 4.0))
```

Output:

```text
0.3333333333333333
0.3333333432674408
```

- **Method:** Calculates `v^2 / (cp dt)` for the Eckert number, with scaled products that avoid overflow in the middle of the calculation.

### `rank`

- **In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

- **Call:** `rank(vars_: _Dims) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars_` | `Sequence[Sequence[int]]` | exponents of M, L, T, I, Θ, N, J | one dimension for each variable; each dimension has 7 integer exponents | 1 to 16 variables; each exponent from -16 to 16 |

- **Result:** `int`: the number of independent variable dimensions.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `vars_` has no variable, has more than 16, or has an exponent outside -16 to 16 (`error.name` is `vars`). Correct it: Give 1 to 16 dimensions with exponents from -16 to 16.
- **Example:**

```python
import pyrmathdimensional as dim

variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]
print(dim.rank(variables))
```

Output:

```text
3
```

- **Method:** Counts the independent rows with exact rational row reduction (Gauss-Jordan elimination).

### `product_dimension`

- **In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

- **Call:** `product_dimension(vars_: _Dims, exponents: Sequence[int]) -> tuple[int, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars_` | `Sequence[Sequence[int]]` | exponents of M, L, T, I, Θ, N, J | one dimension for each variable; each dimension has 7 integer exponents | 1 to 16 variables; each exponent from -16 to 16 |
| `exponents` | `Sequence[int]` | none | one integer power for each variable | same length as `vars_` |

- **Result:** `tuple[int, ...]`: the 7 exponents of the product dimension.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `vars_` has no variable, has more than 16, or has an exponent outside -16 to 16 (`error.name` is `vars`). Correct it: Give 1 to 16 dimensions with exponents from -16 to 16.
  - `InvalidInputError` (also `ValueError`): The lists have different lengths, or a resulting exponent does not fit in a 32-bit integer. Correct it: Give one power for each variable, and smaller powers.
- **Example:**

```python
import pyrmathdimensional as dim

variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]
print(dim.product_dimension(variables, [1, 1, 1, -1]))
```

Output:

```text
(0, 0, 0, 0, 0, 0, 0)
```

- **Method:** Adds the dimension exponents, each multiplied by its power.

### `nullspace_basis`

- **In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

- **Call:** `nullspace_basis(vars_: _Dims, out: int) -> tuple[tuple[int, ...], ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars_` | `Sequence[Sequence[int]]` | exponents of M, L, T, I, Θ, N, J | one dimension for each variable; each dimension has 7 integer exponents | 1 to 16 variables; each exponent from -16 to 16 |
| `out` | `int` | rows | the most rows to return | at least the number of variables minus the rank |

- **Result:** `tuple[tuple[int, ...], ...]`: one row for each independent combination. Each row has one integer power for each variable.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `vars_` has no variable, has more than 16, or has an exponent outside -16 to 16 (`error.name` is `vars`). Correct it: Give 1 to 16 dimensions with exponents from -16 to 16.
  - `InvalidInputError` (also `ValueError`): `out` is too small (`error.name` is `out`), or an exact result is too large for the integer type. Correct it: Raise `out`, or use smaller exponents.
- **Example:**

```python
import pyrmathdimensional as dim

variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]
print(dim.nullspace_basis(variables, 3))
```

Output:

```text
((-1, -1, -1, 1),)
```

- **Method:** Reduces the matrix with exact fractions, then turns each free-column vector into whole numbers.

### `default_repeating`

- **In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

- **Call:** `default_repeating(vars_: _Dims, out: int) -> tuple[int, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars_` | `Sequence[Sequence[int]]` | exponents of M, L, T, I, Θ, N, J | one dimension for each variable; each dimension has 7 integer exponents | 1 to 16 variables; each exponent from -16 to 16 |
| `out` | `int` | indices | the most indices to return | at least the rank of the variables |

- **Result:** `tuple[int, ...]`: the positions (counting from 0) of the first independent variables, in input order.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `vars_` has no variable, has more than 16, or has an exponent outside -16 to 16 (`error.name` is `vars`). Correct it: Give 1 to 16 dimensions with exponents from -16 to 16.
  - `InvalidInputError` (also `ValueError`): `out` is smaller than the rank. Correct it: Raise `out` to at least the rank.
- **Example:**

```python
import pyrmathdimensional as dim

variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]
print(dim.default_repeating(variables, 3))
```

Output:

```text
(0, 1, 2)
```

- **Method:** Picks the first independent variables with exact rational row reduction.

### `repeating_by_preference`

- **In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

- **Call:** `repeating_by_preference(vars_: _Dims, order: Sequence[int], out: int) -> tuple[int, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars_` | `Sequence[Sequence[int]]` | exponents of M, L, T, I, Θ, N, J | one dimension for each variable; each dimension has 7 integer exponents | 1 to 16 variables; each exponent from -16 to 16 |
| `order` | `Sequence[int]` | none | every variable position exactly once, most preferred first | a permutation of 0 to n-1 |
| `out` | `int` | indices | the most indices to return | at least the rank of the variables |

- **Result:** `tuple[int, ...]`: positions (counting from 0) of independent variables, in your order of preference.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `vars_` has no variable, has more than 16, or has an exponent outside -16 to 16 (`error.name` is `vars`). Correct it: Give 1 to 16 dimensions with exponents from -16 to 16.
  - `InvalidInputError` (also `ValueError`): `order` is not a permutation of the variable positions, or `out` is smaller than the rank. Correct it: Give each position once, and raise `out`.
- **Example:**

```python
import pyrmathdimensional as dim

variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]
print(dim.repeating_by_preference(variables, [3, 2, 1, 0], 3))
```

Output:

```text
(3, 2, 1)
```

- **Method:** Picks independent variables in your order with exact rational row reduction.

### `is_repeating_set`

- **In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

- **Call:** `is_repeating_set(vars_: _Dims, repeating: Sequence[int]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars_` | `Sequence[Sequence[int]]` | exponents of M, L, T, I, Θ, N, J | one dimension for each variable; each dimension has 7 integer exponents | 1 to 16 variables; each exponent from -16 to 16 |
| `repeating` | `Sequence[int]` | none | positions of the chosen variables (counting from 0) | distinct; each less than the number of variables |

- **Result:** `bool`: `True` when the chosen variables are independent and their count equals the rank. `False` otherwise.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `vars_` has no variable, has more than 16, or has an exponent outside -16 to 16 (`error.name` is `vars`). Correct it: Give 1 to 16 dimensions with exponents from -16 to 16.
  - `InvalidInputError` (also `ValueError`): A position occurs twice or is outside the variable list. Correct it: Give distinct positions inside the list.
- **Example:**

```python
import pyrmathdimensional as dim

variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]
print(dim.is_repeating_set(variables, [0, 1, 2]))
```

Output:

```text
True
```

- **Method:** Checks the rank of the chosen variables with exact rational row reduction.

### `pi_groups`

- **In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

- **Call:** `pi_groups(vars_: _Dims, repeating: Sequence[int], out: int) -> tuple[tuple[Fraction, ...], ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars_` | `Sequence[Sequence[int]]` | exponents of M, L, T, I, Θ, N, J | one dimension for each variable; each dimension has 7 integer exponents | 1 to 16 variables; each exponent from -16 to 16 |
| `repeating` | `Sequence[int]` | none | positions of the repeating variables (counting from 0) | as many as the rank; distinct; independent |
| `out` | `int` | rows | the most rows to return | at least the number of variables minus the rank |

- **Result:** `tuple[tuple[Fraction, ...], ...]`: one row for each non-repeating variable. Each row has one `fractions.Fraction` power for each variable.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `vars_` has no variable, has more than 16, or has an exponent outside -16 to 16 (`error.name` is `vars`). Correct it: Give 1 to 16 dimensions with exponents from -16 to 16.
  - `InvalidInputError` (also `ValueError`): The repeating set is wrong or dependent, `out` is too small, or an exact result is out of range. Correct it: Check the set with `is_repeating_set`, and raise `out`.
- **Example:**

```python
import pyrmathdimensional as dim

variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]
repeating = dim.default_repeating(variables, 3)
print(dim.pi_groups(variables, repeating, 1))
```

Output:

```text
((Fraction(-1, 1), Fraction(-1, 1), Fraction(-1, 1), Fraction(1, 1)),)
```

- **Method:** Solves for each group with exact rational row reduction.

### `pi_value`

- **In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

- **Call:** `pi_value(group: _Group, values: _Values) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `group` | `Sequence[Fraction | int]` | none | one power for each value | 1 to 16 powers; denominators 1 or 2; each from -16 to 16 |
| `values` | `Sequence[float]` | the units the group expects | one measured value for each power | finite, greater than 0 |

- **Result:** `float`: the value of the group (unit 1 when the powers cancel the units). `pi_value_f32` calculates in single precision.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The powers break their limits, `values` has another length than `group`, or a value is not finite and positive. Correct it: Fix the powers and the values.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

from fractions import Fraction

print(dim.pi_value([1, Fraction(1, 2), -1], [8.0, 2.0, 4.0]))
print(dim.pi_value_f32([1, Fraction(1, 2), -1], [8.0, 2.0, 4.0]))
```

Output:

```text
2.8284271247461903
2.8284270763397217
```

- **Method:** Multiplies the values raised to their powers, with a square root for half powers.

### `prototype_value`

- **In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

- **Call:** `prototype_value(group: _Group, model: _Values, prototype: _Values, unknown: int) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `group` | `Sequence[Fraction | int]` | none | one power for each measurement | 1 to 16 powers; denominators 1 or 2; each from -16 to 16 |
| `model` | `Sequence[float]` | one coherent unit system | the measurements of the model | finite, greater than 0 |
| `prototype` | `Sequence[float]` | same units as `model` | the measurements of the full-size system, with any positive placeholder at the unknown position | finite, greater than 0 |
| `unknown` | `int` | none | position of the unknown measurement (counting from 0) | a valid position whose power is 1 or -1 |

- **Result:** `float`: the unknown measurement of the full-size system, in the unit of that model entry. `prototype_value_f32` calculates in single precision.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The group, model, prototype or `unknown` break their limits. Correct it: Fix the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): The result does not fit the number type. Correct it: Use smaller or larger values, or a different unit system.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.prototype_value([1, -1], [1.0, 2.0], [3.0, 1.0], 0))
print(dim.prototype_value_f32([1, -1], [1.0, 2.0], [3.0, 1.0], 0))
```

Output:

```text
0.5
0.5
```

- **Method:** Sets the group value of the model equal to that of the prototype and solves for the unknown.

### `format_dimension`

- **In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

- **Call:** `format_dimension(d: Sequence[int], buf: int) -> str`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `Sequence[int]` | exponents of M, L, T, I, Θ, N, J | the dimension to write | 7 integers |
| `buf` | `int` | bytes | the room for the text | large enough for the complete text |

- **Result:** `str`: text such as `M L^-1 T^-2`. The text `1` means no units.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `buf` is too small for the text (`error.name` is `buf`). Correct it: Raise `buf`.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.format_dimension((1, -1, -2, 0, 0, 0, 0), 32))
```

Output:

```text
M L^-1 T^-2
```

- **Method:** Writes the nonzero powers in the order M, L, T, I, Θ, N, J.

### `parse_dimension`

- **In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

- **Call:** `parse_dimension(text: str) -> tuple[int, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | `str` | none | the dimension as text | `1` alone, or the symbols `M L T I Θ N J` with optional powers after `^`; `Theta` also means `Θ`; spaces, `*` or `·` separate symbols |

- **Result:** `tuple[int, ...]`: the 7 exponents. A symbol that occurs twice has its powers added.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The text breaks the notation, or a power does not fit in a 32-bit integer. Correct it: Write the text as the Inputs table says.
- **Example:**

```python
import pyrmathdimensional as dim

print(dim.parse_dimension("M L^-1 T^-2"))
```

Output:

```text
(1, -1, -2, 0, 0, 0, 0)
```

- **Method:** Splits the text into symbols and powers, then adds the powers of equal symbols.

### `catalog`

- **In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

- **Call:** `catalog() -> tuple[Number, ...]`
- **Inputs:** none.
- **Result:** `tuple[Number, ...]`: 23 `Number` objects, one for each named number. A `Number` is a frozen dataclass with these fields:
  - `symbol` (`str`): the short symbol, for example `Re`.
  - `name` (`str`): the full name.
  - `function` (`str`): the name of the function that calculates it.
  - `definition` (`str`): the formula, for example `rho v l / mu`.
  - `denominator` (`int`): the common denominator of the factor powers.
  - `factors` (`tuple[Factor, ...]`): the quantities in the formula.
  A `Factor` is a frozen dataclass with these fields:
  - `dimension` (`tuple[int, ...]`): the 7 exponents of the factor.
  - `exponent` (`int`): the power of the factor.
  - `name` (`str`): the argument name, for example `rho`.
- **Errors:**
  - None. This function raises no `DimensionalError`.
- **Example:**

```python
import pyrmathdimensional as dim

numbers = dim.catalog()
print(len(numbers))
print(numbers[0].symbol, numbers[0].name)
```

Output:

```text
23
Re Reynolds number
```

- **Method:** Returns a fixed table of definitions.

### `find`

- **In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

- **Call:** `find(symbol: str) -> Number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `symbol` | `str` | none | the symbol of a named number, such as `Re` | an exact catalog symbol; case and spaces count |

- **Result:** `Number`: the definition of that named number. The fields of `Number` and `Factor` are in [`catalog`](#catalog).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The symbol is not in the catalog (`error.name` is `symbol`). Correct it: Use a symbol from `catalog()`.
- **Example:**

```python
import pyrmathdimensional as dim

number = dim.find("Re")
print(number.function, number.definition)
print(number.factors[0])
```

Output:

```text
reynolds rho v l / mu
Factor(dimension=(1, -3, 0, 0, 0, 0, 0), exponent=1, name='rho')
```

- **Method:** Looks the symbol up in the fixed table of definitions.

### `reynolds_batch`

- **In plain words:** Calculates a table of Reynolds numbers with one native call. Use `reynolds` for one number.
- **Call:** `reynolds_batch(rho, v, length, mu) -> (values, failure)`
- **Inputs:** `rho, v, length, mu` are one-dimensional buffers of native doubles of equal length. Read-only and strided buffers are accepted. Each element uses the units and limits of [`reynolds`](#reynolds); `length` is the scalar input `l`. Empty buffers are accepted.
- **Result:** `(values, failure)`, where `values` is an owned `array('d')` with the scalar result bits for each valid row. Invalid rows contain NaN. `failure` is `None` on success, otherwise `(index, error)` for the first invalid row, with a zero-based index and the scalar error. Later rows are still evaluated.
- **Errors:** Unequal lengths raise `InvalidInputError`. An unsupported buffer type or format raises `TypeError` or `ValueError`. Invalid elements return their scalar error through `failure`.
- **Example:**

```python
from array import array
import pyrmathdimensional as dim

values, failure = dim.reynolds_batch(
    array("d", [2.0]), array("d", [3.0]), array("d", [4.0]), array("d", [2.0])
)
print(list(values), failure)
```

Output:

```text
[12.0] None
```

- **Method:** Applies [`reynolds`](#reynolds) independently to each row, preserving its calculation and validation rules.

### `mach_batch`

- **In plain words:** Calculates a table of Mach numbers with one native call. Use `mach` for one number.
- **Call:** `mach_batch(v, c) -> (values, failure)`
- **Inputs:** `v, c` are one-dimensional buffers of native doubles of equal length. Read-only and strided buffers are accepted. Each element uses the units and limits of [`mach`](#mach). Empty buffers are accepted.
- **Result:** `(values, failure)`, where `values` is an owned `array('d')` with the scalar result bits for each valid row. Invalid rows contain NaN. `failure` is `None` on success, otherwise `(index, error)` for the first invalid row, with a zero-based index and the scalar error. Later rows are still evaluated.
- **Errors:** Unequal lengths raise `InvalidInputError`. An unsupported buffer type or format raises `TypeError` or `ValueError`. Invalid elements return their scalar error through `failure`.
- **Example:**

```python
from array import array
import pyrmathdimensional as dim

values, failure = dim.mach_batch(array("d", [2.0]), array("d", [4.0]))
print(list(values), failure)
```

Output:

```text
[0.5] None
```

- **Method:** Applies [`mach`](#mach) independently to each row, preserving its calculation and validation rules.

### `prandtl_batch`

- **In plain words:** Calculates a table of Prandtl numbers with one native call. Use `prandtl` for one number.
- **Call:** `prandtl_batch(cp, mu, k) -> (values, failure)`
- **Inputs:** `cp, mu, k` are one-dimensional buffers of native doubles of equal length. Read-only and strided buffers are accepted. Each element uses the units and limits of [`prandtl`](#prandtl). Empty buffers are accepted.
- **Result:** `(values, failure)`, where `values` is an owned `array('d')` with the scalar result bits for each valid row. Invalid rows contain NaN. `failure` is `None` on success, otherwise `(index, error)` for the first invalid row, with a zero-based index and the scalar error. Later rows are still evaluated.
- **Errors:** Unequal lengths raise `InvalidInputError`. An unsupported buffer type or format raises `TypeError` or `ValueError`. Invalid elements return their scalar error through `failure`.
- **Example:**

```python
from array import array
import pyrmathdimensional as dim

values, failure = dim.prandtl_batch(array("d", [2.0]), array("d", [3.0]), array("d", [4.0]))
print(list(values), failure)
```

Output:

```text
[1.5] None
```

- **Method:** Applies [`prandtl`](#prandtl) independently to each row, preserving its calculation and validation rules.

### `nusselt_batch`

- **In plain words:** Calculates a table of Nusselt numbers with one native call. Use `nusselt` for one number.
- **Call:** `nusselt_batch(h, length, k) -> (values, failure)`
- **Inputs:** `h, length, k` are one-dimensional buffers of native doubles of equal length. Read-only and strided buffers are accepted. Each element uses the units and limits of [`nusselt`](#nusselt); `length` is the scalar input `l`. Empty buffers are accepted.
- **Result:** `(values, failure)`, where `values` is an owned `array('d')` with the scalar result bits for each valid row. Invalid rows contain NaN. `failure` is `None` on success, otherwise `(index, error)` for the first invalid row, with a zero-based index and the scalar error. Later rows are still evaluated.
- **Errors:** Unequal lengths raise `InvalidInputError`. An unsupported buffer type or format raises `TypeError` or `ValueError`. Invalid elements return their scalar error through `failure`.
- **Example:**

```python
from array import array
import pyrmathdimensional as dim

values, failure = dim.nusselt_batch(array("d", [2.0]), array("d", [3.0]), array("d", [4.0]))
print(list(values), failure)
```

Output:

```text
[1.5] None
```

- **Method:** Applies [`nusselt`](#nusselt) independently to each row, preserving its calculation and validation rules.

## Errors

Calculation errors are subclasses of `DimensionalError`:

- `InvalidInputError` is also a `ValueError`. An input breaks its limits. NaN and infinity are invalid inputs.
- `NoValueError` is also an `ArithmeticError`. The result does not fit the number type.
- `NullPointerError`, `PanicError` and `UnknownError` report the other error kinds of the library. You do not expect them in normal use.
- `LibraryNotFoundError` tells that the package found no native library. Reinstall the package.

Catch `DimensionalError` to handle every calculation error.
Each exception has these attributes:

- `status`: the numeric status code.
- `kind`: the kind, an `ErrorKind` value. `ErrorKind` is an `IntEnum`.
- `kind_name`: the name of the kind, as text.
- `name`: the name of the argument that caused the error.
- `reason`: a sentence that tells the cause.
- `position`: the position of the argument, counting from 0. It can be `None`.

```python
import pyrmathdimensional as dim

try:
    dim.reynolds(2.0, 3.0, 4.0, 0.0)
except dim.DimensionalError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.status, error.kind, error.kind_name)
    print(error.name, error.reason, error.position)
```

Output:

```text
InvalidInputError True
1025 1 invalid_input
mu must be finite and greater than 0 3
```

## Number types

- Each function has one name. The name looks at the types of the real arguments and picks a form.
- Only `float`: the plain form. The result is the same `float` as always.
- A `float` with an `int` or a `fractions.Fraction`: the plain form. Each `int` is checked, and an
  `int` that a float cannot hold exactly is a `ValueError`. For example, `2**53 + 1`
  fails, while `2**54` is exact.
- Only `int` and `Fraction`: the ratio form. An exact result is a `fractions.Fraction`. A function
  with a rounded ratio form (`froude`, `ohnesorge`, `dean`, `hartmann`, `thiele_modulus`) gives a `float`, and an
  integer above 2**53 is an `InvalidInputError`.
- `numpy.float32` in all arguments: the `f32` form. The package does not import numpy.
- A `bool` is refused with a `TypeError`.
- `name_ratio` and `name_i64` call the ratio form and the 64-bit integer form directly. The ratio
  form also takes `(numerator, denominator)` pairs; a denominator of 0 is an `InvalidInputError`.
  A value that does not fit in 64 bits is an `OverflowError`. The `_i64` form accepts
  only Python `int` values, and refuses a `Fraction`, pair or `bool`.
- Text is not a number. A numeric function does not accept it.
- `pi_groups` gives rows of `fractions.Fraction`.
- Matrix functions accept 1 to 16 variables.
- Each base exponent has a magnitude of at most 16.

```python
import pyrmathdimensional as dim
from fractions import Fraction

print(dim.reynolds(998.2, 1.5, 0.05, 1.002e-3))
print(dim.reynolds(2, 3, 5, 7))
print(dim.reynolds_i64(2, 3, 5, 7))
print(dim.reynolds_ratio(Fraction(1, 2), 3, 5, 7))
print(dim.reynolds(2.0, 3, 5, 7))
print(dim.reynolds_f32(2.0, 3.0, 5.0, 7.0))
```

Output:

```text
74715.56886227545
30/7
30/7
15/14
4.285714285714286
4.285714149475098
```

With numpy, `dim.reynolds(*map(numpy.float32, (2, 3, 5, 7)))` gives `np.float32(4.285714)`.

These functions have no ratio or integer form in Python:

- `knudsen`: the generator formula parser treats the parameter `lambda` as a keyword.
- `pi_value` and `prototype_value`: they take lists; the ratio form needs a list of ratios that
  the present binding cannot carry without an allocation by the library.
- `catalog`, `find`, `rank`, `product_dimension`, `format_dimension`, `parse_dimension`,
  `nullspace_basis`, `default_repeating`, `repeating_by_preference`, `is_repeating_set` and
  `pi_groups`: no real number.

## Uncertain inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/numbers-with-an-uncertainty.md) has one worked example, warnings, unavailable outputs and correlated inputs.

A measured number is any object that has the attributes `nominal` and `std_dev`.
The package imports no library for it.
This pair of calls uses the same function with a plain number and with a measured number:

```python
import pyrmathdimensional as dim


class Speed:
    """A measured speed: the attributes `nominal` and `std_dev` and the operators the package uses."""

    nominal = 3.0
    std_dev = 0.1

    def __sub__(self, other):
        return self.nominal - other


speed = Speed()
plain = dim.reynolds(2.0, 3.0, 4.0, 2.0)  # a float
measured = dim.reynolds(2.0, speed, 4.0, 2.0)  # speed has nominal 3.0 and a std_dev
```

The first call is a plain call. The second call is a measured call.
The result of a measured call is an `UncertainResult` with the fields `value` and `std_dev`.
Plain calls do not change: a call with plain numbers has the same type and the same bits as before.
If one measured number is used in two calls, the library keeps the link, so the difference of the results has the deviation of the combined derivative.
A call near a corner or an input limit gives the result with a `NearLimitWarning`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/validation-report.json) compares the results of the library with reference values that were calculated in a different way.
It covers a part of the numeric functions, not all of them.
The largest reported error is 0.8936 for `f64` and 1.022 for `f32`.
The error unit is `eps * |reference| + tiny`. Here `eps` is the smallest relative step of the number type.
These are measured errors on test rows, not general guarantees of relative error.
Exact results compare without rounding.
Read the [Python document](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/python.md) for more data.

Not in this language: reynolds_u, reynolds_propagate, reynolds_kinematic_u, reynolds_kinematic_propagate, mach_u, mach_propagate, froude_u, froude_propagate, euler_u, euler_propagate, strouhal_u, strouhal_propagate, knudsen_u, knudsen_propagate, weber_u, weber_propagate, capillary_u, capillary_propagate, bond_u, bond_propagate, grashof_u, grashof_propagate, rayleigh_u, rayleigh_propagate, richardson_u, richardson_propagate, eckert_u, eckert_propagate, archimedes_u, archimedes_propagate, galilei_u, galilei_propagate, morton_u, morton_propagate, ohnesorge_u, ohnesorge_propagate, dean_u, dean_propagate, rossby_u, rossby_propagate, ekman_u, ekman_propagate, cauchy_u, cauchy_propagate, stokes_number_u, stokes_number_propagate, hartmann_u, hartmann_propagate, prandtl_u, prandtl_propagate, nusselt_u, nusselt_propagate, biot_u, biot_propagate, peclet_u, peclet_propagate, stanton_u, stanton_propagate, fourier_u, fourier_propagate, jakob_u, jakob_propagate, stefan_u, stefan_propagate, graetz_u, graetz_propagate, boiling_u, boiling_propagate, schmidt_u, schmidt_propagate, sherwood_u, sherwood_propagate, lewis_u, lewis_propagate, mass_peclet_u, mass_peclet_propagate, damkohler_u, damkohler_propagate, thiele_modulus_u, thiele_modulus_propagate, mass_stanton_u, mass_stanton_propagate, mass_biot_u, mass_biot_propagate

## Release notes

**0.1.2** (2026-12-14, PyPI)

- More functions compare reaction with transport, curved-pipe flow, rotation, magnetic effects, boiling and melting.
- You can choose repeating variables by preference, check a chosen set, calculate a pi group value and match a measurement between a model and a prototype.
- This page explains each function in plain words and gives its input limits.

**0.1.1** (2026-12-11, PyPI)

- The PyPI package `pyrmathdimensional` makes the library available to Python.
- The package reports invalid inputs with typed errors.

Read the [full change log](https://github.com/ricemath/ricemath-dimensional/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-dimensional/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
