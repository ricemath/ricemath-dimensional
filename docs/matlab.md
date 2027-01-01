# ricemath.dimensional, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

This library helps you compare measurements in a calculation.
It finds combinations that give the same answer when you change the units.
For example, you can compare flow in a small test pipe with flow in a larger pipe.
You supply measurements such as speed, pipe width and the fluid's resistance to flow.
The library gives you numbers that help you compare the two flows.
Engineers, scientists and students can use it in their own programs.

This page is for MATLAB and Octave. It gives the call, the inputs, the result, the errors and an example for every function.
Every number in an example is a test number, not property data.

## Argument errors

For numeric domain errors, the first invalid argument in signature order is reported,
even when a numerator is zero. All arguments must pass validation before evaluation.

## Install

Install the Octave package with `pkg install -forge ricemath-dimensional`.
If the registry does not have this version, build it from the source. It needs Octave 8 or later (or MATLAB with a C compiler), Cargo and, for the Octave package index, Python 3.
The MEX file (a compiled MATLAB extension) is specific to its host platform and Octave version.
After the build, use the `ricemath.dimensional` namespace directly. No import line is needed. Add the folders to the path:

```octave
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), fullfile(pwd(), 'target/matlab'));
```

### Build with Octave


Use Octave 8 or later, `mkoctfile`, Cargo and Python 3 (for the package index). From the checkout root, build the static C library and the MEX as follows:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-dimensional-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_dimensional_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_dimensional_mex.mex
```

In Octave, from the same directory, set the paths and run the example:

```octave
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'), fullfile(pwd(), 'matlab/pkg'));
run('matlab/examples/example.m');
archive = build_pkg(tempname(), which('ricemath_dimensional_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-dimensional');
```

`build_pkg(out_dir, mex_file)` returns the absolute path of `ricemath-dimensional-0.1.2.tar.gz`. Choose an output directory outside the checkout. The builder stages `matlab/src`, the generated `+ricemath` namespace, the supplied MEX,
DESCRIPTION, an INDEX from `tools/matlab/gen_mex.py --list`, and both licences under that directory. COPYING carries the MIT licence; LICENSE-MIT and LICENSE-APACHE preserve both licence choices. The staging folder is removed on return.
Installation requires no compilation or network access. Use `pkg unload ricemath-dimensional` and `pkg uninstall
-local ricemath-dimensional` to remove it. The package test uses a temporary prefix and package list and restores the session on cleanup.


### Build with MATLAB


A MATLAB installation with a configured C compiler is required. Build the static library with the Cargo command above. On a Linux host, from MATLAB at the checkout root:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_dimensional_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_dimensional_mex');
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
```

Use the linker flags and static library filename appropriate to other hosts. The Octave package manager is for Octave
only.


### MATLAB and Octave differ

- MATLAB builds the MEX file with `mex`. Octave builds it with `mkoctfile --mex`.
- Octave can install the result as a package (`pkg install -local`). MATLAB uses the path only.
- The tests run in Octave. MATLAB use is not tested here.
- Both use the same C library and the same `ricemath.dimensional.*` calls and error identifiers.

## Quick start

The first program gets results and then shows an error. Its output follows it. The complete script is [matlab/examples/example.m](https://github.com/ricemath/ricemath-dimensional/blob/main/matlab/examples/example.m).

```matlab
% Checked MATLAB/Octave example. All numbers are test numbers, not property data.
% Copyright (c) 2026 Kevin J. Rice
fprintf('Re: %.12g\n', ricemath.dimensional.reynolds(2, 3, 4, 2));
fprintf('Pr single: %.12g\n', ricemath.dimensional.prandtl(single(2), 3, 4));
fprintf('Sc: %.12g\n', ricemath.dimensional.schmidt(6, 2));
fprintf('Gr: %.12g\n', ricemath.dimensional.grashof(2, 1, 3, 2, 2));
rational = ricemath.dimensional.rational_new(int64(6), int64(4));
fprintf('rational: %.12g/%.12g\n', rational.num, rational.den);
[value, err] = ricemath.dimensional.mach(1, 0);
fprintf('error: %.12g; %s; field %s; empty %.12g\n', ...
        err.status, err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
Re: 12
Pr single: 1.5
Sc: 3
Gr: 12
rational: 3/2
error: 513; invalid_input; field c; empty 1
```

The second program catches the error with `try` and `catch`:

<!-- checked example -->
```matlab
try
  ricemath.dimensional.mach(1, 0);
catch e
  disp(e.identifier);
end
```

```text
ricemath:dimensional:invalid_input
```

## Measured inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/numbers-with-an-uncertainty.md) has one worked example, warnings, unavailable outputs and correlated inputs.

The number functions of Flow, Forces, Convection, Heat and Mass also take a scalar struct with the fields `value` and `std_dev` in place of a number. The argument order is the same, and plain numbers can be mixed with structs. The two calls side by side:

```matlab
plain = ricemath.dimensional.mach(6, 2)
measured = ricemath.dimensional.mach(struct('value', 6, 'std_dev', 0.3), ...
                                     struct('value', 2, 'std_dev', 0.1))
```

The result of the second call is a struct with `value`, `std_dev`, `gradient` (one partial derivative for each input, in argument order) and `unavailable` (text; empty when the result is complete).

Plain calls do not change: their signatures, types, errors, result bits and speed stay as they are, and a plain call never looks at a struct. A struct array is an error.

The inputs are independent: the variance is the sum of the squared gradient entries times the squared deviations (the full covariance formula with an identity correlation). A `std_dev` of 0 means an exact input, and a temperature deviation is a difference. For correlated inputs, use the `gradient` output and your own covariance matrix: the variance is `g * C * g'`.

Errors of the plain call keep their reason. A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`. When the two-deviation interval of an input leaves its range, the call returns the full result and `warning` raises the identifier `ricemath:dimensional:near_limit`. When a slope is not available, `std_dev` is NaN and `unavailable` holds the reason.

RiceMath Uncertain handles are indistinguishable from ordinary doubles in MATLAB: a handle that is passed as a number is read as its plain value and carries no deviation. Pass a struct to give a deviation.

## Functions

Each function has its own section below. The index links to each section.

| Function | What it does |
|---|---|
| [`ricemath.dimensional.reynolds`](#reynolds) | Compares the tendency of a flow to keep moving with its resistance to flow. |
| [`ricemath.dimensional.reynolds_kinematic`](#reynolds_kinematic) | Compares the tendency of a flow to keep moving with its resistance to flow. |
| [`ricemath.dimensional.mach`](#mach) | Compares the speed of a flow with the speed of sound. |
| [`ricemath.dimensional.froude`](#froude) | Compares flow motion with the effect of gravity. |
| [`ricemath.dimensional.euler`](#euler) | Compares a pressure difference with the effect of flow motion. |
| [`ricemath.dimensional.strouhal`](#strouhal) | Compares the rate of a repeated motion with the time for flow to pass a length. |
| [`ricemath.dimensional.knudsen`](#knudsen) | Compares the distance a molecule travels between collisions with the size of a passage. |
| [`ricemath.dimensional.weber`](#weber) | Compares flow motion with the force that holds a liquid surface together. |
| [`ricemath.dimensional.capillary`](#capillary) | Compares resistance to flow with the force that holds a liquid surface together. |
| [`ricemath.dimensional.bond`](#bond) | Compares the effect of gravity with the force that holds a liquid surface together. |
| [`ricemath.dimensional.prandtl`](#prandtl) | Compares how fast motion spreads with how fast heat spreads. |
| [`ricemath.dimensional.nusselt`](#nusselt) | Compares heat transfer at a surface with conduction through the fluid. |
| [`ricemath.dimensional.biot`](#biot) | Compares heat transfer at a surface with conduction inside a solid. |
| [`ricemath.dimensional.peclet`](#peclet) | Compares heat carried by moving fluid with heat spreading by diffusion. |
| [`ricemath.dimensional.stanton`](#stanton) | Compares heat transfer at a surface with the heat carried by a flow. |
| [`ricemath.dimensional.fourier`](#fourier) | Compares elapsed time with the time for heat to spread across a length. |
| [`ricemath.dimensional.schmidt`](#schmidt) | Compares how fast motion spreads with how fast a substance spreads. |
| [`ricemath.dimensional.sherwood`](#sherwood) | Compares substance transfer at a boundary with spreading by diffusion. |
| [`ricemath.dimensional.lewis`](#lewis) | Compares how fast heat spreads with how fast a substance spreads. |
| [`ricemath.dimensional.mass_peclet`](#mass_peclet) | Compares transport by moving fluid with spreading of a substance by diffusion. |
| [`ricemath.dimensional.grashof`](#grashof) | Compares motion caused by a temperature-related density change with resistance to flow. |
| [`ricemath.dimensional.rayleigh`](#rayleigh) | Compares motion caused by heating with the spreading of both heat and motion. |
| [`ricemath.dimensional.richardson`](#richardson) | Compares motion caused by heating with motion supplied by a flow. |
| [`ricemath.dimensional.eckert`](#eckert) | Compares energy of flow motion with heat from a temperature difference. |
| [`ricemath.dimensional.echelon_form`](#echelon_form) | Builds a reduced table of measurement kinds. |
| [`ricemath.dimensional.rank`](#rank) | Counts the independent measurement kinds in a list. |
| [`ricemath.dimensional.product_dimension`](#product_dimension) | Finds which units remain in a product of powered quantities. |
| [`ricemath.dimensional.nullspace_basis`](#nullspace_basis) | Finds independent ways to combine measurements so their units cancel. |
| [`ricemath.dimensional.default_repeating`](#default_repeating) | Chooses measurements that can cancel the units of the others. |
| [`ricemath.dimensional.pi_groups`](#pi_groups) | Builds combinations of measurements whose units cancel. |
| [`ricemath.dimensional.dimension_product`](#dimension_product) | Finds the kind of measurement you get when you multiply two quantities. |
| [`ricemath.dimensional.dimension_quotient`](#dimension_quotient) | Finds the kind of measurement you get when you divide two quantities. |
| [`ricemath.dimensional.dimension_power`](#dimension_power) | Finds the kind of measurement you get when you raise a quantity to a whole-number power. |
| [`ricemath.dimensional.rational_new`](#rational_new) | Makes an exact fraction from two whole numbers. |
| [`ricemath.dimensional.rational_checked_add`](#rational_checked_add) | Lets you add exact fractions without rounding. |
| [`ricemath.dimensional.rational_checked_sub`](#rational_checked_sub) | Lets you subtract exact fractions without rounding. |
| [`ricemath.dimensional.rational_checked_mul`](#rational_checked_mul) | Lets you multiply exact fractions without rounding. |
| [`ricemath.dimensional.rational_checked_div`](#rational_checked_div) | Lets you divide exact fractions without rounding. |
| [`ricemath.dimensional.rational_checked_neg`](#rational_checked_neg) | Reverses the sign of an exact fraction. |
| [`ricemath.dimensional.format_dimension`](#format_dimension) | Writes the kind of measurement as short text. |
| [`ricemath.dimensional.parse_dimension`](#parse_dimension) | Reads a kind of measurement from short text. |
| [`ricemath.dimensional.find`](#find) | Looks up the meaning of a named comparison number. |
| [`ricemath.dimensional.catalog`](#catalog) | Lists the named comparison numbers that have stored definitions. |
| [`ricemath.dimensional.archimedes`](#archimedes) | Compares the force from a density difference with resistance to flow. |
| [`ricemath.dimensional.galilei`](#galilei) | Compares the effect of gravity with resistance to flow. |
| [`ricemath.dimensional.morton`](#morton) | Combines the effects of gravity, resistance to flow and liquid surface forces. |
| [`ricemath.dimensional.ohnesorge`](#ohnesorge) | Compares resistance to flow with motion and liquid surface forces. |
| [`ricemath.dimensional.dean`](#dean) | Measures the effect of a bend on flow in a curved pipe. |
| [`ricemath.dimensional.rossby`](#rossby) | Compares flow motion with the turning effect of rotation. |
| [`ricemath.dimensional.ekman`](#ekman) | Compares resistance to flow with the turning effect of rotation. |
| [`ricemath.dimensional.cauchy`](#cauchy) | Compares flow motion with resistance to compression. |
| [`ricemath.dimensional.stokes_number`](#stokes_number) | Compares the time a particle needs to adjust its speed with the time for flow to pass an object. |
| [`ricemath.dimensional.hartmann`](#hartmann) | Compares magnetic effects with resistance to flow. |
| [`ricemath.dimensional.jakob`](#jakob) | Compares heat from a temperature change with heat needed for vaporization. |
| [`ricemath.dimensional.stefan`](#stefan) | Compares heat from a temperature change with heat needed for melting. |
| [`ricemath.dimensional.graetz`](#graetz) | Compares heat carried along a passage with heat spreading across it. |
| [`ricemath.dimensional.boiling`](#boiling) | Compares heat supplied at a surface with heat needed to vaporize the flowing mass. |
| [`ricemath.dimensional.damkohler`](#damkohler) | Compares the rate of a first-order reaction with transport by moving fluid. |
| [`ricemath.dimensional.thiele_modulus`](#thiele_modulus) | Compares a first-order reaction with spreading inside a material. |
| [`ricemath.dimensional.mass_stanton`](#mass_stanton) | Compares substance transfer at a boundary with transport by moving fluid. |
| [`ricemath.dimensional.mass_biot`](#mass_biot) | Compares substance transfer at a boundary with spreading inside a solid. |
| [`ricemath.dimensional.repeating_by_preference`](#repeating_by_preference) | Chooses measurements that can cancel the units of the others in your preferred order. |
| [`ricemath.dimensional.is_repeating_set`](#is_repeating_set) | Checks whether your chosen measurements can cancel all the other units. |
| [`ricemath.dimensional.pi_value`](#pi_value) | Calculates the value of a combination whose units cancel. |
| [`ricemath.dimensional.prototype_value`](#prototype_value) | Finds a measurement for a full-size system that keeps the same comparison number as a model. |
| [`ricemath.dimensional.version`](#version) | Gives the version text of the library. |

### `reynolds`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

- **Call:** `out = ricemath.dimensional.reynolds(rho, v, l, mu)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | double or single array | kg/m³ | density | finite, greater than 0 |
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `mu` | double or single array | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The reynolds value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.reynolds(2, 3, 4, 5));
```

```text
4.8
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `reynolds_kinematic`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

- **Call:** `out = ricemath.dimensional.reynolds_kinematic(v, l, nu)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `nu` | double or single array | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The reynolds kinematic value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.reynolds_kinematic(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mach`

- **In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

- **Call:** `out = ricemath.dimensional.mach(v, c)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `c` | double or single array | m/s | speed of sound | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The mach value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.mach(2, 3));
```

```text
0.666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `froude`

- **In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

- **Call:** `out = ricemath.dimensional.froude(v, g, l)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `g` | double or single array | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The froude value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.froude(2, 3, 4));
```

```text
0.57735026919
```

- **Method:** Uses scaled products and a square root.

### `euler`

- **In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

- **Call:** `out = ricemath.dimensional.euler(dp, rho, v)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | double or single array | Pa | signed pressure difference | finite, any sign |
| `rho` | double or single array | kg/m³ | density | finite, greater than 0 |
| `v` | double or single array | m/s | flow speed | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The euler value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.euler(2, 3, 4));
```

```text
0.0416666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `strouhal`

- **In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

- **Call:** `out = ricemath.dimensional.strouhal(f, l, v)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | double or single array | Hz | frequency | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `v` | double or single array | m/s | flow speed | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The strouhal value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.strouhal(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `knudsen`

- **In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

- **Call:** `out = ricemath.dimensional.knudsen(lambda, l)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | double or single array | m | mean distance between molecular collisions | finite, greater than 0 |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The knudsen value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.knudsen(2, 3));
```

```text
0.666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `weber`

- **In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

- **Call:** `out = ricemath.dimensional.weber(rho, v, l, sigma)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | double or single array | kg/m³ | density | finite, greater than 0 |
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `sigma` | double or single array | N/m | surface tension | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The weber value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.weber(2, 3, 4, 5));
```

```text
14.4
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `capillary`

- **In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

- **Call:** `out = ricemath.dimensional.capillary(mu, v, sigma)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | double or single array | Pa s | dynamic viscosity | finite, greater than 0 |
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `sigma` | double or single array | N/m | surface tension | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The capillary value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.capillary(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `bond`

- **In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

- **Call:** `out = ricemath.dimensional.bond(drho, g, l, sigma)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `drho` | double or single array | kg/m³ | signed density difference | finite, any sign |
| `g` | double or single array | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `sigma` | double or single array | N/m | surface tension | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The bond value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.bond(2, 3, 4, 5));
```

```text
19.2
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `prandtl`

- **In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

- **Call:** `out = ricemath.dimensional.prandtl(cp, mu, k)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cp` | double or single array | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `mu` | double or single array | Pa s | dynamic viscosity | finite, greater than 0 |
| `k` | double or single array | W/(m K) | thermal conductivity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The prandtl value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.prandtl(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `nusselt`

- **In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

- **Call:** `out = ricemath.dimensional.nusselt(h, l, k)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | double or single array | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `k` | double or single array | W/(m K) | thermal conductivity of the fluid | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The nusselt value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.nusselt(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `biot`

- **In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

- **Call:** `out = ricemath.dimensional.biot(h, l, k)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | double or single array | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `k` | double or single array | W/(m K) | thermal conductivity of the solid | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The biot value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.biot(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `peclet`

- **In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

- **Call:** `out = ricemath.dimensional.peclet(v, l, alpha)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `alpha` | double or single array | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The peclet value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.peclet(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stanton`

- **In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

- **Call:** `out = ricemath.dimensional.stanton(h, rho, v, cp)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | double or single array | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `rho` | double or single array | kg/m³ | density | finite, greater than 0 |
| `v` | double or single array | m/s | flow speed | finite, greater than 0 |
| `cp` | double or single array | J/(kg K) | specific heat capacity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The stanton value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.stanton(2, 3, 4, 5));
```

```text
0.0333333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `fourier`

- **In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

- **Call:** `out = ricemath.dimensional.fourier(alpha, t, l)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | double or single array | m²/s | thermal diffusivity | finite, greater than 0 |
| `t` | double or single array | s | elapsed time | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The fourier value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.fourier(2, 3, 4));
```

```text
0.375
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `schmidt`

- **In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

- **Call:** `out = ricemath.dimensional.schmidt(nu, d)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | double or single array | m²/s | kinematic viscosity | finite, greater than 0 |
| `d` | double or single array | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The schmidt value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.schmidt(2, 3));
```

```text
0.666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `sherwood`

- **In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

- **Call:** `out = ricemath.dimensional.sherwood(hm, l, d)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hm` | double or single array | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `d` | double or single array | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The sherwood value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.sherwood(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `lewis`

- **In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

- **Call:** `out = ricemath.dimensional.lewis(alpha, d)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | double or single array | m²/s | thermal diffusivity | finite, greater than 0 |
| `d` | double or single array | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The lewis value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.lewis(2, 3));
```

```text
0.666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mass_peclet`

- **In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

- **Call:** `out = ricemath.dimensional.mass_peclet(v, l, d)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `d` | double or single array | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The mass peclet value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.mass_peclet(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `grashof`

- **In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

- **Call:** `out = ricemath.dimensional.grashof(g, beta, dt, l, nu)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | double or single array | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | double or single array | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | double or single array | K | signed temperature difference | finite, any sign |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `nu` | double or single array | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The grashof value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.grashof(2, 3, 4, 5, 6));
```

```text
83.3333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `rayleigh`

- **In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

- **Call:** `out = ricemath.dimensional.rayleigh(g, beta, dt, l, nu, alpha)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | double or single array | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | double or single array | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | double or single array | K | signed temperature difference | finite, any sign |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `nu` | double or single array | m²/s | kinematic viscosity | finite, greater than 0 |
| `alpha` | double or single array | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The rayleigh value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.rayleigh(2, 3, 4, 5, 6, 7));
```

```text
71.4285714286
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `richardson`

- **In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

- **Call:** `out = ricemath.dimensional.richardson(g, beta, dt, l, v)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | double or single array | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | double or single array | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | double or single array | K | signed temperature difference | finite, any sign |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `v` | double or single array | m/s | flow speed | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The richardson value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.richardson(2, 3, 4, 5, 6));
```

```text
3.33333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `eckert`

- **In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

- **Call:** `out = ricemath.dimensional.eckert(v, cp, dt)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `cp` | double or single array | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | double or single array | K | signed temperature difference | finite, any sign, but not 0 |

- **Result:** `double` or `single` array, as the inputs. The eckert value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.eckert(2, 3, 4));
```

```text
0.333333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `echelon_form`

- **In plain words:** Builds a reduced table of measurement kinds. Use it to inspect which measurements add independent information.

- **Call:** `out = ricemath.dimensional.echelon_form(vars)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | struct row or column vector (each a dimension struct) | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |

- **Result:** echelon struct: `entries` (7-by-1 cells, each a 16-by-1 rational struct), `pivots` (7-by-1 `int32`), `rank` and `variables` (`int32`). Only the first `rank` pivots are used.

- **Errors:** The variable list breaks its listed limits. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
mk = @(m, l, t) struct('exponents', int32([m l t 0 0 0 0]));
vars = [mk(1,-3,0), mk(0,1,-1), mk(0,1,0), mk(1,-1,-1)];
e = ricemath.dimensional.echelon_form(vars);
fprintf('%d %d\n', e.rank, e.variables);
```

```text
3 4
```

- **Method:** Uses exact rational row reduction.

### `rank`

- **In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

- **Call:** `out = ricemath.dimensional.rank(vars)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | struct row or column vector (each a dimension struct) | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |

- **Result:** `uint64` scalar, unit 1: the rank, from 0 to 7.

- **Errors:** The variable list breaks its listed limits. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
mk = @(m, l, t) struct('exponents', int32([m l t 0 0 0 0]));
vars = [mk(1,-3,0), mk(0,1,-1), mk(0,1,0), mk(1,-1,-1)];
fprintf('%d\n', ricemath.dimensional.rank(vars));
```

```text
3
```

- **Method:** Uses exact rational row reduction.

### `product_dimension`

- **In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

- **Call:** `out = ricemath.dimensional.product_dimension(vars, exponents)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | struct row or column vector (each a dimension struct) | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |
| `exponents` | `int64` vector | unit 1 | one integer power for each variable | as many powers as variables; whole numbers |

- **Result:** dimension struct: field `exponents`, a 1-by-7 `int32` row.

- **Errors:** The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
mk = @(m, l, t) struct('exponents', int32([m l t 0 0 0 0]));
vars = [mk(1,-3,0), mk(0,1,-1), mk(0,1,0), mk(1,-1,-1)];
d = ricemath.dimensional.product_dimension(vars, int64([1 1 1 -1]));
disp(mat2str(double(d.exponents)));
```

```text
[0 0 0 0 0 0 0]
```

- **Method:** Sums the weighted dimension exponents in wider integer arithmetic.

### `nullspace_basis`

- **In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

- **Call:** `out = ricemath.dimensional.nullspace_basis(vars)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | struct row or column vector (each a dimension struct) | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |

- **Result:** `int64` column, unit 1: 16 entries for each basis vector. Use `reshape(out, 16, [])`; only the first `numel(vars)` rows of each column are exponents.

- **Errors:** The variables are invalid, output space is short, or an exact result exceeds its integer range. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
mk = @(m, l, t) struct('exponents', int32([m l t 0 0 0 0]));
vars = [mk(1,-3,0), mk(0,1,-1), mk(0,1,0), mk(1,-1,-1)];
b = reshape(ricemath.dimensional.nullspace_basis(vars), 16, []);
for j = 1:size(b, 2)
  disp(mat2str(double(b(1:numel(vars), j).')));
end
```

```text
[-1 -1 -1 1]
```

- **Method:** Reduces the matrix and makes each free-column vector a primitive integer vector.

### `default_repeating`

- **In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

- **Call:** `out = ricemath.dimensional.default_repeating(vars)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | struct row or column vector (each a dimension struct) | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |

- **Result:** `uint64` column, unit 1: the indices of the chosen variables.

- **Errors:** The variables are invalid or output space is short. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
mk = @(m, l, t) struct('exponents', int32([m l t 0 0 0 0]));
vars = [mk(1,-3,0), mk(0,1,-1), mk(0,1,0), mk(1,-1,-1)];
disp(mat2str(double(ricemath.dimensional.default_repeating(vars)).'));
```

```text
[0 1 2]
```

- **Method:** Uses exact rational row reduction.

### `pi_groups`

- **In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

- **Call:** `out = ricemath.dimensional.pi_groups(vars, repeating)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | struct row or column vector (each a dimension struct) | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |
| `repeating` | `uint64` vector | unit 1 | the chosen repeating variables; as many as the rank | zero-based; each index is below the variable count |

- **Result:** rational struct column, unit 1: 16 entries for each group; each has `num` and `den` (`int64`). Only the first `numel(vars)` entries of each group are powers.

- **Errors:** The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
mk = @(m, l, t) struct('exponents', int32([m l t 0 0 0 0]));
vars = [mk(1,-3,0), mk(0,1,-1), mk(0,1,0), mk(1,-1,-1)];
g = reshape(ricemath.dimensional.pi_groups(vars, uint64([0 1 2])), 16, []);
n = numel(vars);
for j = 1:size(g, 2)
  fprintf('%s %s\n', mat2str(double([g(1:n, j).num])), mat2str(double([g(1:n, j).den])));
end
```

```text
[-1 -1 -1 1] [1 1 1 1]
```

- **Method:** Uses exact rational row reduction.

### `dimension_product`

- **In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

- **Call:** `out = ricemath.dimensional.dimension_product(a, b)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | dimension struct or rational struct (as the function needs) | unit 1 | the first dimension | seven exponents |
| `b` | dimension struct or rational struct (as the function needs) | unit 1 | the second dimension | seven exponents |

- **Result:** dimension struct: field `exponents`, a 1-by-7 `int32` row.

- **Errors:** An output exponent is outside the `i32` range. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
a = struct('exponents', int32([1 0 0 0 0 0 0]));
b = struct('exponents', int32([0 1 -1 0 0 0 0]));
d = ricemath.dimensional.dimension_product(a, b);
disp(mat2str(double(d.exponents)));
```

```text
[1 1 -1 0 0 0 0]
```

- **Method:** It adds corresponding exponents with checked integer arithmetic.

### `dimension_quotient`

- **In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

- **Call:** `out = ricemath.dimensional.dimension_quotient(a, b)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | dimension struct or rational struct (as the function needs) | unit 1 | the dimension above the line | seven exponents |
| `b` | dimension struct or rational struct (as the function needs) | unit 1 | the dimension below the line | seven exponents |

- **Result:** dimension struct: field `exponents`, a 1-by-7 `int32` row.

- **Errors:** An output exponent is outside the `i32` range. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
a = struct('exponents', int32([1 0 0 0 0 0 0]));
b = struct('exponents', int32([0 1 -1 0 0 0 0]));
d = ricemath.dimensional.dimension_quotient(a, b);
disp(mat2str(double(d.exponents)));
```

```text
[1 -1 1 0 0 0 0]
```

- **Method:** It subtracts corresponding exponents with checked integer arithmetic.

### `dimension_power`

- **In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

- **Call:** `out = ricemath.dimensional.dimension_power(a, k)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | dimension struct or rational struct (as the function needs) | unit 1 | the dimension | seven exponents |
| `k` | `int32` scalar | unit 1 | the integer power | a whole number |

- **Result:** dimension struct: field `exponents`, a 1-by-7 `int32` row.

- **Errors:** An output exponent is outside the `i32` range. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
a = struct('exponents', int32([1 0 0 0 0 0 0]));
b = struct('exponents', int32([0 1 -1 0 0 0 0]));
d = ricemath.dimensional.dimension_power(b, int32(2));
disp(mat2str(double(d.exponents)));
```

```text
[0 2 -2 0 0 0 0]
```

- **Method:** Multiplies each exponent by the given integer with checked arithmetic.

### `rational_new`

- **In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

- **Call:** `out = ricemath.dimensional.rational_new(num, den)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `num` | `int64` scalar | unit 1 | the numerator | whole number |
| `den` | `int64` scalar | unit 1 | the denominator | whole number, not 0 |

- **Result:** rational struct: scalar `int64` fields `num` and `den`.

- **Errors:** The denominator is zero, or a reduced numerator or positive denominator does not fit in `i64`. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
q = ricemath.dimensional.rational_new(int64(6), int64(4));
fprintf('%d/%d\n', q.num, q.den);
```

```text
3/2
```

- **Method:** Divides by the greatest common divisor and makes the denominator positive.

### `rational_checked_add`

- **In plain words:** Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `out = ricemath.dimensional.rational_checked_add(a, b)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | dimension struct or rational struct (as the function needs) | unit 1 | the first fraction | any rational |
| `b` | dimension struct or rational struct (as the function needs) | unit 1 | the second fraction | any rational; for division, not 0 |

- **Result:** rational struct: scalar `int64` fields `num` and `den`.

- **Errors:** the reduced result does not fit in `i64`. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
a = struct('num', int64(1), 'den', int64(2));
b = struct('num', int64(1), 'den', int64(3));
q = ricemath.dimensional.rational_checked_add(a, b);
fprintf('%d/%d\n', q.num, q.den);
```

```text
5/6
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `rational_checked_sub`

- **In plain words:** Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `out = ricemath.dimensional.rational_checked_sub(a, b)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | dimension struct or rational struct (as the function needs) | unit 1 | the first fraction | any rational |
| `b` | dimension struct or rational struct (as the function needs) | unit 1 | the second fraction | any rational; for division, not 0 |

- **Result:** rational struct: scalar `int64` fields `num` and `den`.

- **Errors:** the reduced result does not fit in `i64`. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
a = struct('num', int64(1), 'den', int64(2));
b = struct('num', int64(1), 'den', int64(3));
q = ricemath.dimensional.rational_checked_sub(a, b);
fprintf('%d/%d\n', q.num, q.den);
```

```text
1/6
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `rational_checked_mul`

- **In plain words:** Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `out = ricemath.dimensional.rational_checked_mul(a, b)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | dimension struct or rational struct (as the function needs) | unit 1 | the first fraction | any rational |
| `b` | dimension struct or rational struct (as the function needs) | unit 1 | the second fraction | any rational; for division, not 0 |

- **Result:** rational struct: scalar `int64` fields `num` and `den`.

- **Errors:** the reduced result does not fit in `i64`. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
a = struct('num', int64(1), 'den', int64(2));
b = struct('num', int64(1), 'den', int64(3));
q = ricemath.dimensional.rational_checked_mul(a, b);
fprintf('%d/%d\n', q.num, q.den);
```

```text
1/6
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `rational_checked_div`

- **In plain words:** Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `out = ricemath.dimensional.rational_checked_div(a, b)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | dimension struct or rational struct (as the function needs) | unit 1 | the first fraction | any rational |
| `b` | dimension struct or rational struct (as the function needs) | unit 1 | the second fraction | any rational; for division, not 0 |

- **Result:** rational struct: scalar `int64` fields `num` and `den`.

- **Errors:** The divisor is zero, or the reduced result does not fit in `i64`. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
a = struct('num', int64(1), 'den', int64(2));
b = struct('num', int64(1), 'den', int64(3));
q = ricemath.dimensional.rational_checked_div(a, b);
fprintf('%d/%d\n', q.num, q.den);
```

```text
3/2
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `rational_checked_neg`

- **In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

- **Call:** `out = ricemath.dimensional.rational_checked_neg(a)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | dimension struct or rational struct (as the function needs) | unit 1 | the fraction | any rational |

- **Result:** rational struct: scalar `int64` fields `num` and `den`.

- **Errors:** The numerator is `i64::MIN`. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
a = struct('num', int64(1), 'den', int64(2));
b = struct('num', int64(1), 'den', int64(3));
q = ricemath.dimensional.rational_checked_neg(a);
fprintf('%d/%d\n', q.num, q.den);
```

```text
-1/2
```

- **Method:** Negates the numerator in wider integer arithmetic and reduces the result.

### `format_dimension`

- **In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

- **Call:** `out = ricemath.dimensional.format_dimension(d, capacity)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | dimension struct | unit 1 | the dimension to write as text | seven exponents |
| `capacity` | `uint64` scalar | unit 1 | size of the text buffer, with the end mark | optional; the text must fit |

- **Result:** character column: the dimension text.

- **Errors:** The buffer is too short. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
d = struct('exponents', int32([1 -1 -2 0 0 0 0]));
fprintf('%s\n', ricemath.dimensional.format_dimension(d));
```

```text
M L^-1 T^-2
```

- **Method:** Writes nonzero powers in base-quantity order.

### `parse_dimension`

- **In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

- **Call:** `out = ricemath.dimensional.parse_dimension(text)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | character vector | no unit | dimension text with the symbols M, L, T, I, Theta (or the temperature symbol), N and J and signed powers | must follow the dimension text grammar |

- **Result:** dimension struct: field `exponents`, a 1-by-7 `int32` row.

- **Errors:** The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
d = ricemath.dimensional.parse_dimension('M L^-1 T^-2');
disp(mat2str(double(d.exponents)));
```

```text
[1 -1 -2 0 0 0 0]
```

- **Method:** Splits symbols and powers, then adds matching exponents with checked arithmetic.

### `find`

- **In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

- **Call:** `out = ricemath.dimensional.find(symbol)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `symbol` | character vector | no unit | the exact symbol of a named number, for example `Re` | upper and lower case and spaces matter |

- **Result:** number struct: `symbol`, `name`, `function`, `definition` (character rows), `denominator`, `factor_count` (`int32`) and `factors` (1-by-6 cells). Each factor has `dimension`, `exponent` (`int32`) and `name`; only `factor_count` cells are used.

- **Errors:** The symbol is not in the catalog. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
n = ricemath.dimensional.find('Re');
fprintf('%s\n', n.symbol);
```

```text
Re
```

- **Method:** Searches the fixed table for an exact symbol match.

### `catalog`

- **In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

- **Call:** `out = ricemath.dimensional.catalog(index)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | `uint64` scalar | unit 1 | the position of a named number in the list | from 0 to one less than the list length |

- **Result:** number struct, with the same fields as the result of `find`.

- **Errors:** Never. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
n = ricemath.dimensional.catalog(uint64(0));
fprintf('%s\n', n.symbol);
```

```text
Re
```

- **Method:** Returns a fixed table of definitions.

### `archimedes`

- **In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

- **Call:** `out = ricemath.dimensional.archimedes(rho, drho, g, l, mu)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | double or single array | kg/m³ | density | finite, greater than 0 |
| `drho` | double or single array | kg/m³ | signed density difference | finite, any sign |
| `g` | double or single array | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `mu` | double or single array | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The archimedes value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.archimedes(2, 3, 4, 5, 6));
```

```text
83.3333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `galilei`

- **In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

- **Call:** `out = ricemath.dimensional.galilei(g, l, nu)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | double or single array | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `nu` | double or single array | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The galilei value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.galilei(2, 3, 4));
```

```text
3.375
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `morton`

- **In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

- **Call:** `out = ricemath.dimensional.morton(g, mu, drho, rho, sigma)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | double or single array | m/s² | acceleration due to gravity | finite, greater than 0 |
| `mu` | double or single array | Pa s | dynamic viscosity | finite, 0 or greater |
| `drho` | double or single array | kg/m³ | signed density difference | finite, any sign |
| `rho` | double or single array | kg/m³ | density | finite, greater than 0 |
| `sigma` | double or single array | N/m | surface tension | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The morton value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.morton(2, 3, 4, 5, 6));
```

```text
0.12
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `ohnesorge`

- **In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

- **Call:** `out = ricemath.dimensional.ohnesorge(mu, rho, sigma, l)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | double or single array | Pa s | dynamic viscosity | finite, 0 or greater |
| `rho` | double or single array | kg/m³ | density | finite, greater than 0 |
| `sigma` | double or single array | N/m | surface tension | finite, greater than 0 |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The ohnesorge value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.ohnesorge(2, 3, 4, 5));
```

```text
0.258198889747
```

- **Method:** Uses scaled products and a square root.

### `dean`

- **In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

- **Call:** `out = ricemath.dimensional.dean(rho, v, d, mu, dc)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | double or single array | kg/m³ | density | finite, greater than 0 |
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `d` | double or single array | m | pipe diameter | finite, greater than 0 |
| `mu` | double or single array | Pa s | dynamic viscosity | finite, greater than 0 |
| `dc` | double or single array | m | coil diameter | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The dean value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.dean(2, 3, 4, 5, 6));
```

```text
3.91918358845
```

- **Method:** Uses scaled products and a square root.

### `rossby`

- **In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

- **Call:** `out = ricemath.dimensional.rossby(v, f, l)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `f` | double or single array | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The rossby value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.rossby(2, 3, 4));
```

```text
0.166666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `ekman`

- **In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

- **Call:** `out = ricemath.dimensional.ekman(nu, f, l)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | double or single array | m²/s | kinematic viscosity | finite, 0 or greater |
| `f` | double or single array | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The ekman value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.ekman(2, 3, 4));
```

```text
0.0416666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `cauchy`

- **In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

- **Call:** `out = ricemath.dimensional.cauchy(rho, v, k_bulk)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | double or single array | kg/m³ | density | finite, greater than 0 |
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `k_bulk` | double or single array | Pa | bulk modulus | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The cauchy value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.cauchy(2, 3, 4));
```

```text
4.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stokes_number`

- **In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

- **Call:** `out = ricemath.dimensional.stokes_number(tau, v, l)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | double or single array | s | particle relaxation time | finite, 0 or greater |
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The stokes number value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.stokes_number(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `hartmann`

- **In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

- **Call:** `out = ricemath.dimensional.hartmann(b, l, sigma_e, mu)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | double or single array | T | magnetic flux density | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `sigma_e` | double or single array | S/m | electrical conductivity | finite, 0 or greater |
| `mu` | double or single array | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The hartmann value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.hartmann(2, 3, 4, 5));
```

```text
5.366563146
```

- **Method:** Uses scaled products and a square root.

### `jakob`

- **In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

- **Call:** `out = ricemath.dimensional.jakob(cp, dt, h_fg)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cp` | double or single array | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | double or single array | K | wall temperature minus saturation temperature | finite, any sign |
| `h_fg` | double or single array | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The jakob value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.jakob(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stefan`

- **In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

- **Call:** `out = ricemath.dimensional.stefan(cp, dt, l_f)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cp` | double or single array | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | double or single array | K | signed temperature difference | finite, any sign |
| `l_f` | double or single array | J/kg | latent heat of melting | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The stefan value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.stefan(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `graetz`

- **In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

- **Call:** `out = ricemath.dimensional.graetz(v, d, x, alpha)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | double or single array | m/s | flow speed | finite, 0 or greater |
| `d` | double or single array | m | pipe diameter | finite, greater than 0 |
| `x` | double or single array | m | distance from the entrance | finite, greater than 0 |
| `alpha` | double or single array | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The graetz value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.graetz(2, 3, 4, 5));
```

```text
0.9
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `boiling`

- **In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

- **Call:** `out = ricemath.dimensional.boiling(q, mass_flux, h_fg)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | double or single array | W/m² | heat flux at the surface | finite, 0 or greater |
| `mass_flux` | double or single array | kg/(m² s) | mass flow per area | finite, greater than 0 |
| `h_fg` | double or single array | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The boiling value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.boiling(2, 3, 4));
```

```text
0.166666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `damkohler`

- **In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

- **Call:** `out = ricemath.dimensional.damkohler(k, l, v)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | double or single array | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `v` | double or single array | m/s | flow speed | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The damkohler value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.damkohler(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `thiele_modulus`

- **In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

- **Call:** `out = ricemath.dimensional.thiele_modulus(l, k, d)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | double or single array | m | characteristic length | finite, 0 or greater |
| `k` | double or single array | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `d` | double or single array | m²/s | effective diffusivity inside the material | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The thiele modulus value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.thiele_modulus(2, 3, 4));
```

```text
1.73205080757
```

- **Method:** Uses scaled products and a square root.

### `mass_stanton`

- **In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

- **Call:** `out = ricemath.dimensional.mass_stanton(hm, v)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hm` | double or single array | m/s | mass transfer coefficient | finite, 0 or greater |
| `v` | double or single array | m/s | flow speed | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The mass stanton value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.mass_stanton(2, 3));
```

```text
0.666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mass_biot`

- **In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

- **Call:** `out = ricemath.dimensional.mass_biot(hm, l, d)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hm` | double or single array | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | double or single array | m | characteristic length | finite, greater than 0 |
| `d` | double or single array | m²/s | diffusivity inside the solid | finite, greater than 0 |

- **Result:** `double` or `single` array, as the inputs. The mass biot value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
fprintf('%.12g\n', ricemath.dimensional.mass_biot(2, 3, 4));
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `repeating_by_preference`

- **In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

- **Call:** `out = ricemath.dimensional.repeating_by_preference(vars, order)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | struct row or column vector (each a dimension struct) | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |
| `order` | `uint64` vector | unit 1 | the order of preference for the variables | each variable index once |

- **Result:** `uint64` column, unit 1: the indices of the chosen variables.

- **Errors:** The variables are invalid, order is not a permutation, or output space is short. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
mk = @(m, l, t) struct('exponents', int32([m l t 0 0 0 0]));
vars = [mk(1,-3,0), mk(0,1,-1), mk(0,1,0), mk(1,-1,-1)];
disp(mat2str(double(ricemath.dimensional.repeating_by_preference(vars, uint64([0 1 2 3]))).'));
```

```text
[0 1 2]
```

- **Method:** Uses exact rational row reduction.

### `is_repeating_set`

- **In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

- **Call:** `out = ricemath.dimensional.is_repeating_set(vars, repeating)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | struct row or column vector (each a dimension struct) | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |
| `repeating` | `uint64` vector | unit 1 | the chosen repeating variables | zero-based; each index is below the variable count |

- **Result:** `uint64` scalar: 1 when the set is a repeating set, 0 when not.

- **Errors:** The variables are invalid or an index is repeated or outside the variable list. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
mk = @(m, l, t) struct('exponents', int32([m l t 0 0 0 0]));
vars = [mk(1,-3,0), mk(0,1,-1), mk(0,1,0), mk(1,-1,-1)];
fprintf('%d\n', ricemath.dimensional.is_repeating_set(vars, uint64([0 1 2])));
```

```text
1
```

- **Method:** Uses exact rational row reduction.

### `pi_value`

- **In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

- **Call:** `out = ricemath.dimensional.pi_value(group, values)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `group` | vector of rational structs | unit 1 | the powers of the group, one for each value | 1 to 16 powers; denominator 1 or 2; from -16 to 16 |
| `values` | double or single vector | coherent units that match the group | one value for each power | finite and greater than 0 |

- **Result:** double or single array, unit 1: the group value.

- **Errors:** The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
r = @(n) struct('num', int64(n), 'den', int64(1));
group = [r(1), r(1), r(1), r(-1)];
fprintf('%.12g\n', ricemath.dimensional.pi_value(group, [2 3 4 5]));
```

```text
4.8
```

- **Method:** Uses scaled products and a square root for half-integer powers.

### `prototype_value`

- **In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

- **Call:** `out = ricemath.dimensional.prototype_value(group, model, prototype, unknown)` or `[out, err] = ...`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `group` | vector of rational structs | unit 1 | the powers of the group | 1 to 16 powers; denominator 1 or 2; from -16 to 16 |
| `model` | double or single vector | coherent units that match the group | one value for each power, from the model | finite and greater than 0 |
| `prototype` | double or single vector | coherent units that match the group | one value for each power, from the prototype | finite and greater than 0; the unknown place holds any such value |
| `unknown` | `uint64` scalar | unit 1 | the index of the power that has the unknown value | the power there is 1 or -1 |

- **Result:** double or single array, in the unit of the unknown value: the value for the prototype.

- **Errors:** The group, model, prototype or unknown breaks its listed rules, or the result overflows. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
r = @(n) struct('num', int64(n), 'den', int64(1));
group = [r(1), r(1), r(1), r(-1)];
fprintf('%.12g\n', ricemath.dimensional.prototype_value(group, [2 3 4 5], [2 3 6 5], uint64(2)));
```

```text
4
```

- **Method:** Solves the equal group values with scaled products and a square root.

### `catalog_len`

- **Call:** `ricemath.dimensional.catalog_len()` returns the count; `[count, err] = ricemath.dimensional.catalog_len()` also returns an empty error output.
- **Inputs:** None.
- **Result:** A `uint64` scalar giving the number of catalog entries. `err` is empty.
- **Errors:** Extra inputs raise `ricemath:dimensional:invalid_input`.
- **Method:** Calls the C catalog length function. Use zero-based indices below this count with `ricemath.dimensional.catalog`.

<!-- checked example -->
```matlab
count = ricemath.dimensional.catalog_len();
fprintf('%d\n', isempty(ricemath.dimensional.catalog(count - uint64(1))));
```

```text
0
```

### `version`

- **In plain words:** Gives the version text of the library. Use it to check which library your program calls.

- **Call:** `out = ricemath.dimensional.version()`

- **Inputs:**
  None.

- **Result:** character row: the version text.

- **Errors:** Never. The call throws `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`; with two outputs the struct `err` holds the kind. Correct the input that `err.field` names.

- **Example:**

<!-- checked example -->
```matlab
disp(ricemath.dimensional.version());
```

```text
0.1.2
```

- **Method:** Returns the version text that the C library stores.

## Errors

With one output, a failure throws an error. Catch it with `try` and `catch` and read `e.identifier`. The identifier is `ricemath:dimensional:<kind>`, for example `ricemath:dimensional:invalid_input` (an input breaks a rule) or `ricemath:dimensional:no_value` (the result is out of range).
With two outputs, `[out, err] = ...`, success gives `err = []`. A failure gives `out = []` and an `err` struct with these fields: `status` (the C status code), `kind_name`, `field` (the input that failed), `reason` and `message`. The optional fields `expected`, `found`, `index` (`uint64`), `expected_value` and `found_value` (`double`) exist only when the library sets them.
Other kinds are `null_pointer`, `panic` and `unknown_error`.
A wrong argument count, type or shape always throws `ricemath:dimensional:invalid_input`, even with two outputs. An array call stops at the first failure and returns no partial result.

## Number types

- Ordinary numeric inputs become `double`. If any float input is `single`, all float inputs and the result use `single`.
- Compatible array sizes broadcast: a scalar, an empty array or a singleton dimension expands to match the others. `pi_value` and `prototype_value` take independent vectors instead.
- A dimension is a scalar struct with `exponents`: seven `int32` values in the order M, L, T, I, Theta, N, J. Use `Theta` as an ASCII spelling of the temperature symbol.
- A rational is a scalar struct with `int64` fields `num` and `den`. The result is reduced and the denominator is positive.
- Indices, capacities, `repeating`, `order` and `unknown` are `uint64`. Indices start at zero. `exponents` is an `int64` vector. Text is a character vector.
- Single precision: a `single` input rounds before the call. The result is not the same as a `double` result cast to `single`.

## Accuracy

The tests compare every float result with the result of the native Rust code. The comparison is bit for bit, including extreme inputs and error codes. The largest difference is 0. Integer and rational results keep their exact types.

Not in this language: reynolds_u, reynolds_propagate, reynolds_kinematic_u, reynolds_kinematic_propagate, mach_u, mach_propagate, froude_u, froude_propagate, euler_u, euler_propagate, strouhal_u, strouhal_propagate, knudsen_u, knudsen_propagate, weber_u, weber_propagate, capillary_u, capillary_propagate, bond_u, bond_propagate, grashof_u, grashof_propagate, rayleigh_u, rayleigh_propagate, richardson_u, richardson_propagate, eckert_u, eckert_propagate, archimedes_u, archimedes_propagate, galilei_u, galilei_propagate, morton_u, morton_propagate, ohnesorge_u, ohnesorge_propagate, dean_u, dean_propagate, rossby_u, rossby_propagate, ekman_u, ekman_propagate, cauchy_u, cauchy_propagate, stokes_number_u, stokes_number_propagate, hartmann_u, hartmann_propagate, prandtl_u, prandtl_propagate, nusselt_u, nusselt_propagate, biot_u, biot_propagate, peclet_u, peclet_propagate, stanton_u, stanton_propagate, fourier_u, fourier_propagate, jakob_u, jakob_propagate, stefan_u, stefan_propagate, graetz_u, graetz_propagate, boiling_u, boiling_propagate, schmidt_u, schmidt_propagate, sherwood_u, sherwood_propagate, lewis_u, lewis_propagate, mass_peclet_u, mass_peclet_propagate, damkohler_u, damkohler_propagate, thiele_modulus_u, thiele_modulus_propagate, mass_stanton_u, mass_stanton_propagate, mass_biot_u, mass_biot_propagate

## Release notes

This interface is in this repository only. It has no release in a package registry.
The notes below show what a user of this page can see, newest first.

### Unreleased

- Additional Rust module functions compare reaction with transport, curved-pipe flow,
  rotation, magnetic effects, boiling and melting.
- Rust module functions let you choose repeating variables by preference, check a chosen
  set, calculate a pi group value and match a measurement between a model and a prototype.
- MATLAB and Octave, and Excel interfaces are available in this repository.
  Build them from a checkout with the instructions on this page.
- The shared function reference explains each function in plain words and gives its input limits.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-dimensional/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-dimensional/issues).

## Technical notes

These notes are for people who maintain the binding.

### C exports behind each call

| C export | MATLAB call | Arguments in order | Result fields or type |
|---|---|---|---|
| `rm_dimensional_reynolds[_f32]` | `ricemath.dimensional.reynolds(rho, v, l, mu)` | `rho, v, l, mu` | double / single array |
| `rm_dimensional_reynolds_kinematic[_f32]` | `ricemath.dimensional.reynolds_kinematic(v, l, nu)` | `v, l, nu` | double / single array |
| `rm_dimensional_mach[_f32]` | `ricemath.dimensional.mach(v, c)` | `v, c` | double / single array |
| `rm_dimensional_froude[_f32]` | `ricemath.dimensional.froude(v, g, l)` | `v, g, l` | double / single array |
| `rm_dimensional_euler[_f32]` | `ricemath.dimensional.euler(dp, rho, v)` | `dp, rho, v` | double / single array |
| `rm_dimensional_strouhal[_f32]` | `ricemath.dimensional.strouhal(f, l, v)` | `f, l, v` | double / single array |
| `rm_dimensional_knudsen[_f32]` | `ricemath.dimensional.knudsen(lambda, l)` | `lambda, l` | double / single array |
| `rm_dimensional_weber[_f32]` | `ricemath.dimensional.weber(rho, v, l, sigma)` | `rho, v, l, sigma` | double / single array |
| `rm_dimensional_capillary[_f32]` | `ricemath.dimensional.capillary(mu, v, sigma)` | `mu, v, sigma` | double / single array |
| `rm_dimensional_bond[_f32]` | `ricemath.dimensional.bond(drho, g, l, sigma)` | `drho, g, l, sigma` | double / single array |
| `rm_dimensional_prandtl[_f32]` | `ricemath.dimensional.prandtl(cp, mu, k)` | `cp, mu, k` | double / single array |
| `rm_dimensional_nusselt[_f32]` | `ricemath.dimensional.nusselt(h, l, k)` | `h, l, k` | double / single array |
| `rm_dimensional_biot[_f32]` | `ricemath.dimensional.biot(h, l, k)` | `h, l, k` | double / single array |
| `rm_dimensional_peclet[_f32]` | `ricemath.dimensional.peclet(v, l, alpha)` | `v, l, alpha` | double / single array |
| `rm_dimensional_stanton[_f32]` | `ricemath.dimensional.stanton(h, rho, v, cp)` | `h, rho, v, cp` | double / single array |
| `rm_dimensional_fourier[_f32]` | `ricemath.dimensional.fourier(alpha, t, l)` | `alpha, t, l` | double / single array |
| `rm_dimensional_schmidt[_f32]` | `ricemath.dimensional.schmidt(nu, d)` | `nu, d` | double / single array |
| `rm_dimensional_sherwood[_f32]` | `ricemath.dimensional.sherwood(hm, l, d)` | `hm, l, d` | double / single array |
| `rm_dimensional_lewis[_f32]` | `ricemath.dimensional.lewis(alpha, d)` | `alpha, d` | double / single array |
| `rm_dimensional_mass_peclet[_f32]` | `ricemath.dimensional.mass_peclet(v, l, d)` | `v, l, d` | double / single array |
| `rm_dimensional_grashof[_f32]` | `ricemath.dimensional.grashof(g, beta, dt, l, nu)` | `g, beta, dt, l, nu` | double / single array |
| `rm_dimensional_rayleigh[_f32]` | `ricemath.dimensional.rayleigh(g, beta, dt, l, nu, alpha)` | `g, beta, dt, l, nu, alpha` | double / single array |
| `rm_dimensional_richardson[_f32]` | `ricemath.dimensional.richardson(g, beta, dt, l, v)` | `g, beta, dt, l, v` | double / single array |
| `rm_dimensional_eckert[_f32]` | `ricemath.dimensional.eckert(v, cp, dt)` | `v, cp, dt` | double / single array |
| `rm_dimensional_echelon_form` | `ricemath.dimensional.echelon_form(vars)` | `vars` | echelon |
| `rm_dimensional_rank` | `ricemath.dimensional.rank(vars)` | `vars` | rank |
| `rm_dimensional_product_dimension` | `ricemath.dimensional.product_dimension(vars, exponents)` | `vars, exponents` | dimension |
| `rm_dimensional_nullspace_basis` | `ricemath.dimensional.nullspace_basis(vars)` | `vars` | basis |
| `rm_dimensional_default_repeating` | `ricemath.dimensional.default_repeating(vars)` | `vars` | indices |
| `rm_dimensional_pi_groups` | `ricemath.dimensional.pi_groups(vars, repeating)` | `vars, repeating` | groups |
| `rm_dimensional_dimension_product` | `ricemath.dimensional.dimension_product(a, b)` | `a, b` | dimension |
| `rm_dimensional_dimension_quotient` | `ricemath.dimensional.dimension_quotient(a, b)` | `a, b` | dimension |
| `rm_dimensional_dimension_power` | `ricemath.dimensional.dimension_power(a, k)` | `a, k` | dimension |
| `rm_dimensional_rational_new` | `ricemath.dimensional.rational_new(num, den)` | `num, den` | rational |
| `rm_dimensional_rational_checked_add` | `ricemath.dimensional.rational_checked_add(a, b)` | `a, b` | rational |
| `rm_dimensional_rational_checked_sub` | `ricemath.dimensional.rational_checked_sub(a, b)` | `a, b` | rational |
| `rm_dimensional_rational_checked_mul` | `ricemath.dimensional.rational_checked_mul(a, b)` | `a, b` | rational |
| `rm_dimensional_rational_checked_div` | `ricemath.dimensional.rational_checked_div(a, b)` | `a, b` | rational |
| `rm_dimensional_rational_checked_neg` | `ricemath.dimensional.rational_checked_neg(a)` | `a` | rational |
| `rm_dimensional_format_dimension` | `ricemath.dimensional.format_dimension(d)` | `d` | text |
| `rm_dimensional_parse_dimension` | `ricemath.dimensional.parse_dimension(text)` | `text` | dimension |
| `rm_dimensional_find` | `ricemath.dimensional.find(symbol)` | `symbol` | number |
| `rm_dimensional_catalog` | `ricemath.dimensional.catalog(index)` | `index` | number |
| `rm_dimensional_archimedes[_f32]` | `ricemath.dimensional.archimedes(rho, drho, g, l, mu)` | `rho, drho, g, l, mu` | double / single array |
| `rm_dimensional_galilei[_f32]` | `ricemath.dimensional.galilei(g, l, nu)` | `g, l, nu` | double / single array |
| `rm_dimensional_morton[_f32]` | `ricemath.dimensional.morton(g, mu, drho, rho, sigma)` | `g, mu, drho, rho, sigma` | double / single array |
| `rm_dimensional_ohnesorge[_f32]` | `ricemath.dimensional.ohnesorge(mu, rho, sigma, l)` | `mu, rho, sigma, l` | double / single array |
| `rm_dimensional_dean[_f32]` | `ricemath.dimensional.dean(rho, v, d, mu, dc)` | `rho, v, d, mu, dc` | double / single array |
| `rm_dimensional_rossby[_f32]` | `ricemath.dimensional.rossby(v, f, l)` | `v, f, l` | double / single array |
| `rm_dimensional_ekman[_f32]` | `ricemath.dimensional.ekman(nu, f, l)` | `nu, f, l` | double / single array |
| `rm_dimensional_cauchy[_f32]` | `ricemath.dimensional.cauchy(rho, v, k_bulk)` | `rho, v, k_bulk` | double / single array |
| `rm_dimensional_stokes_number[_f32]` | `ricemath.dimensional.stokes_number(tau, v, l)` | `tau, v, l` | double / single array |
| `rm_dimensional_hartmann[_f32]` | `ricemath.dimensional.hartmann(b, l, sigma_e, mu)` | `b, l, sigma_e, mu` | double / single array |
| `rm_dimensional_jakob[_f32]` | `ricemath.dimensional.jakob(cp, dt, h_fg)` | `cp, dt, h_fg` | double / single array |
| `rm_dimensional_stefan[_f32]` | `ricemath.dimensional.stefan(cp, dt, l_f)` | `cp, dt, l_f` | double / single array |
| `rm_dimensional_graetz[_f32]` | `ricemath.dimensional.graetz(v, d, x, alpha)` | `v, d, x, alpha` | double / single array |
| `rm_dimensional_boiling[_f32]` | `ricemath.dimensional.boiling(q, mass_flux, h_fg)` | `q, mass_flux, h_fg` | double / single array |
| `rm_dimensional_damkohler[_f32]` | `ricemath.dimensional.damkohler(k, l, v)` | `k, l, v` | double / single array |
| `rm_dimensional_thiele_modulus[_f32]` | `ricemath.dimensional.thiele_modulus(l, k, d)` | `l, k, d` | double / single array |
| `rm_dimensional_mass_stanton[_f32]` | `ricemath.dimensional.mass_stanton(hm, v)` | `hm, v` | double / single array |
| `rm_dimensional_mass_biot[_f32]` | `ricemath.dimensional.mass_biot(hm, l, d)` | `hm, l, d` | double / single array |
| `rm_dimensional_repeating_by_preference` | `ricemath.dimensional.repeating_by_preference(vars, order)` | `vars, order` | indices |
| `rm_dimensional_is_repeating_set` | `ricemath.dimensional.is_repeating_set(vars, repeating)` | `vars, repeating` | predicate |
| `rm_dimensional_pi_value[_f32]` | `ricemath.dimensional.pi_value(group, values)` | `group, values` | double / single array |
| `rm_dimensional_prototype_value[_f32]` | `ricemath.dimensional.prototype_value(group, model, prototype, unknown)` | `group, model, prototype, unknown` | double / single array |
| `rm_dimensional_version` | `ricemath.dimensional.version()` | `` | version text |

The C helpers `rm_dimensional_error_kind`, `rm_dimensional_error_kind_name` and `rm_dimensional_catalog_len` have no separate namespace wrappers. The gateway's `functions` command lists all bound namespace functions. See [the C API](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) for the C structs and status encoding.

### Result layouts

- **dimension**: struct with `exponents` (1-by-7 `int32`).
- **rational**: struct with `num`, `den` (`int64`).
- **echelon**: struct with `entries` (7-by-1 cells, each 16-by-1 rational structs),
  `pivots` (7-by-1 `int32`), `rank` and `variables` (`int32`); only the first rank pivots are used.
- **basis**: `int64` column, 16 entries per C output row. Reshape with `reshape(out,16,[])`;
  only the first `numel(vars)` entries of each column are variable exponents.
- **groups**: rational struct column in the same 16-entry layout, including unused entries.
- **indices**: `uint64` column; **rank** and **predicate**: scalar `uint64` (predicate is 0 or 1).
- **number**: struct with `symbol`, `name`, `function`, `definition` (character rows),
  `denominator`, `factor_count` (`int32`), and `factors` (1-by-6 cells). Each factor has
  `dimension`, `exponent` (`int32`), `name`; only `factor_count` cells are used. Powers are
  `exponent / denominator`.
- **text**: character column from `format_dimension`; version is a character row.

Lengths and output counts are handled by the gateway. The optional `uint64` capacity for `format_dimension(d, capacity)` includes the null terminator; its default is the C text buffer size.

### Bits


The MEX calls the same f64 or f32 C exports as the other bindings. Integer and rational results preserve their exact types. Floating results are checked bit for bit against native Rust results, including extreme inputs and error codes.
Converting a value to `single` rounds its input before the call; it does not promise the same result as casting a double result afterward. No comparison here assumes a fixed platform's printed float formatting.


### Lint and tests


Run `nice -n 10 tools/gate.sh`; success ends with `GATE GREEN`. It checks the generated bindings with `python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style matlab/`, `mh_lint matlab/` and `mh_metric --ci matlab/` when installed, and
lints the gateway C with the available C tools. The MATLAB style exception syntax is `% mh:ignore_style
-- <reason>`; a metric exception is `%| pragma Justify(mh_metric, "<metric>", "<reason>");`. This row needs no
exceptions.

With Octave and mkoctfile available, the gate builds the MEX and native fixture-results example, then calls `matlab/tests/run_tests.m`, which runs every `test_*.m` file's `%!test` blocks. Replay checks all fixture rows, float bits, codes
and detail fields. The documentation test compares the script and every output line below; a changed output names the mismatching line. The package test builds, installs, loads and calls the package from a temporary prefix, then uninstalls
it and removes the temporary folders with `onCleanup`. These new tests run in under one minute.

The documentation test also runs every `<!-- checked example -->` block on this page and compares its output with the `text` block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
