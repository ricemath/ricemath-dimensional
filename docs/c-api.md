# C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

This library helps you compare measurements in a calculation.
It finds combinations that give the same answer when you change the units.
For example, you can compare flow in a small test pipe with flow in a larger pipe.
You supply measurements such as speed, pipe width and the fluid's resistance to flow.
The library gives you numbers that help you compare the two flows.
Engineers, scientists and students can use it in their own programs.

The C library is a thin layer over the Rust library. It has no formula of its own. It uses stack arrays, no allocation and no state. The header `ricemath_dimensional.h` also works in C++.

## Argument errors

For numeric domain errors, the first invalid argument in signature order is reported,
even when a numerator is zero. All arguments must pass validation before evaluation.
Null-pointer checks precede argument conversion and core validation.
An argument that becomes nonfinite after conversion to `f32` gives `InvalidInput`
(`invalid_input` in the C status). A result overflow with valid finite inputs gives
`NoValue` (`no_value` in the C status).

## Number types

The plain call uses `double`. The `_f32` call takes `float` inputs and writes a `float`.
For example, `rm_dimensional_mach_f32(170.0f, 340.0f, &single, NULL)` writes `0.5f`.

The `_ratio` call takes `rm_ratio { int64_t num; int64_t den; }` inputs by value.
For example, `rm_dimensional_mach_ratio((rm_ratio){1, 1}, (rm_ratio){3, 1}, &ratio, NULL)`
writes `{1, 3}`. A zero denominator is an error. Negative denominators are accepted.
Exact outputs are reduced, with a positive denominator. A numerator or denominator outside
`int64_t` is an error; the output stays unchanged.

The `_i64` call takes `int64_t` inputs and has the same output type as `_ratio`.
For example, `rm_dimensional_mach_i64(170, 340, &ratio, NULL)` writes `{1, 2}`.
This form is necessary because C converts an `int64_t` to `double` without a message,
even above 2^53. An `int32_t` converts to `_i64` without loss.

Square-root definitions (`froude`, `ohnesorge`, `dean`, `hartmann`, `thiele_modulus`)
have rounded ratio and integer forms that write `double`. For example,
`rm_dimensional_froude_i64(3, 2, 8, &value, NULL)` writes `0.75`.
They reject integers that `double` cannot represent exactly, including 2^53 + 1.
Noninteger ratios round once per input.

`knudsen` has no ratio or integer form because the shared index does not declare one.
`pi_value` and `prototype_value` keep their existing allocation-free array forms in `double`
and `float`; the shared index declares no ratio or integer form for them.
Catalog, dimension, matrix, notation and repeating-set operations have no real scalar
number forms. Measured inputs keep the existing `_u` and `_f32_u` forms.


## Install

The C library is in this repository. It is in no package registry. Build it from a checkout.
You need a Rust toolchain (version 1.85 or later) and a C99 compiler on Linux. Python 3 checks the header.

```sh
cargo build --release -p ricemath-dimensional-capi
python3 -I tools/gen_capi.py --check
```

The build gives a static library (`target/release/libricemath_dimensional_capi.a`) and a shared library. The header is `capi/include/ricemath_dimensional.h`.
A program finds the shared library by its short name (`libricemath_dimensional_capi.so`, or `@rpath/...dylib` on macOS) in the folder where it is installed, not in the build folder. Link with `-L` and `-l` as shown below, or set an rpath.
Include line: `#include "ricemath_dimensional.h"`. Compile a program `prog.c` against either library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_dimensional_capi.a -ldl -lpthread -lm
./a.out
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_dimensional_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

## Quick start

A program that gets a result.

```c
#include "ricemath_dimensional.h"
#include <stdio.h>

int main(void) {
    double re = 0;
    int32_t code = rm_dimensional_reynolds(998.2, 1.5, 0.05, 0.001002, &re, NULL);
    printf("%d %.15g\n", (int)code, re);
    return code;
}
```

Printed result:

```text
0 74715.5688622755
```

A program that shows an error.

```c
#include "ricemath_dimensional.h"
#include <stdio.h>

int main(void) {
    double re = 0;
    rm_dimensional_error_detail detail;
    int32_t code = rm_dimensional_reynolds(998.2, 1.5, 0.05, 0.0, &re, &detail);
    printf("%d %s %d %s\n", (int)code, rm_dimensional_error_kind_name(code), (int)(code / 256 - 1), detail.field);
    return 0;
}
```

Printed result:

```text
1025 invalid_input 3 mu
```

## Functions

Each function name here has the prefix `rm_dimensional_` in the header. The section name leaves the prefix out.
Each named-number function has a `double` form and a `_f32` form with `float`. Each example below is a block of a `main` function that includes the header and `<stdio.h>`.

| Group | Functions |
| --- | --- |
| Flow and force numbers | [`reynolds`](#reynolds), [`reynolds_kinematic`](#reynolds_kinematic), [`mach`](#mach), [`froude`](#froude), [`euler`](#euler), [`strouhal`](#strouhal), [`knudsen`](#knudsen), [`weber`](#weber), [`capillary`](#capillary), [`bond`](#bond) |
| Heat transfer numbers | [`prandtl`](#prandtl), [`nusselt`](#nusselt), [`biot`](#biot), [`peclet`](#peclet), [`stanton`](#stanton), [`fourier`](#fourier) |
| Mass transfer numbers | [`schmidt`](#schmidt), [`sherwood`](#sherwood), [`lewis`](#lewis), [`mass_peclet`](#mass_peclet), [`mass_stanton`](#mass_stanton), [`mass_biot`](#mass_biot) |
| Convection numbers | [`grashof`](#grashof), [`rayleigh`](#rayleigh), [`richardson`](#richardson), [`eckert`](#eckert) |
| Other named numbers | [`archimedes`](#archimedes), [`galilei`](#galilei), [`morton`](#morton), [`ohnesorge`](#ohnesorge), [`dean`](#dean), [`rossby`](#rossby), [`ekman`](#ekman), [`cauchy`](#cauchy), [`stokes_number`](#stokes_number), [`hartmann`](#hartmann), [`jakob`](#jakob), [`stefan`](#stefan), [`graetz`](#graetz), [`boiling`](#boiling), [`damkohler`](#damkohler), [`thiele_modulus`](#thiele_modulus) |
| Buckingham Pi analysis | [`rank`](#rank), [`nullspace_basis`](#nullspace_basis), [`default_repeating`](#default_repeating), [`repeating_by_preference`](#repeating_by_preference), [`is_repeating_set`](#is_repeating_set), [`pi_groups`](#pi_groups), [`pi_value`](#pi_value), [`prototype_value`](#prototype_value), [`product_dimension`](#product_dimension), [`echelon_form`](#echelon_form) |
| Dimension arithmetic | [`dimension_product`](#dimension_product), [`dimension_quotient`](#dimension_quotient), [`dimension_power`](#dimension_power) |
| Exact fractions | [`rational_new`](#rational_new), [`rational_checked_add`](#rational_checked_add), [`rational_checked_sub`](#rational_checked_sub), [`rational_checked_mul`](#rational_checked_mul), [`rational_checked_div`](#rational_checked_div), [`rational_checked_neg`](#rational_checked_neg) |
| Text and catalog | [`parse_dimension`](#parse_dimension), [`format_dimension`](#format_dimension), [`find`](#find), [`catalog`](#catalog) |
| Library information | [`catalog_len`](#catalog_len), [`error_kind`](#error_kind), [`error_kind_name`](#error_kind_name), [`version`](#version) |

### `reynolds`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

- **Call:** `int32_t rm_dimensional_reynolds(double rho, double v, double l, double mu, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_reynolds_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `double` | kg/m³ | density | finite, greater than 0 |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `mu` | `double` | Pa s | dynamic viscosity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The reynolds value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_reynolds(2, 3, 5, 7, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_reynolds_f32(2.0f, 3.0f, 5.0f, 7.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 4.28571428571429
f32: 0 4.285714
```

### `reynolds_kinematic`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

- **Call:** `int32_t rm_dimensional_reynolds_kinematic(double v, double l, double nu, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_reynolds_kinematic_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `nu` | `double` | m²/s | kinematic viscosity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The reynolds kinematic value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_reynolds_kinematic(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_reynolds_kinematic_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `mach`

- **In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

- **Call:** `int32_t rm_dimensional_mach(double v, double c, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_mach_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `c` | `double` | m/s | speed of sound | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The mach value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_mach(2, 3, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_mach_f32(2.0f, 3.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.666666666666667
f32: 0 0.6666667
```

### `froude`

- **In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

- **Call:** `int32_t rm_dimensional_froude(double v, double g, double l, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_froude_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `g` | `double` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The froude value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses scaled products and a square root.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_froude(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_froude_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.516397779494322
f32: 0 0.5163978
```

### `euler`

- **In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

- **Call:** `int32_t rm_dimensional_euler(double dp, double rho, double v, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_euler_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dp` | `double` | Pa | signed pressure difference | finite, any sign |
| `rho` | `double` | kg/m³ | density | finite, greater than 0 |
| `v` | `double` | m/s | flow speed | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The euler value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_euler(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_euler_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.0266666666666667
f32: 0 0.02666667
```

### `strouhal`

- **In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

- **Call:** `int32_t rm_dimensional_strouhal(double f, double l, double v, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_strouhal_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `double` | Hz | frequency | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `v` | `double` | m/s | flow speed | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The strouhal value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_strouhal(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_strouhal_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `knudsen`

- **In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

- **Call:** `int32_t rm_dimensional_knudsen(double lambda, double l, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_knudsen_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `double` | m | mean distance between molecular collisions | finite, greater than 0 |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The knudsen value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_knudsen(2, 3, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_knudsen_f32(2.0f, 3.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.666666666666667
f32: 0 0.6666667
```

### `weber`

- **In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

- **Call:** `int32_t rm_dimensional_weber(double rho, double v, double l, double sigma, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_weber_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `double` | kg/m³ | density | finite, greater than 0 |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `sigma` | `double` | N/m | surface tension | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The weber value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_weber(2, 3, 5, 7, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_weber_f32(2.0f, 3.0f, 5.0f, 7.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 12.8571428571429
f32: 0 12.85714
```

### `capillary`

- **In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

- **Call:** `int32_t rm_dimensional_capillary(double mu, double v, double sigma, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_capillary_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `double` | Pa s | dynamic viscosity | finite, greater than 0 |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `sigma` | `double` | N/m | surface tension | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The capillary value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_capillary(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_capillary_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `bond`

- **In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

- **Call:** `int32_t rm_dimensional_bond(double drho, double g, double l, double sigma, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_bond_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `drho` | `double` | kg/m³ | signed density difference | finite, any sign |
| `g` | `double` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `sigma` | `double` | N/m | surface tension | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The bond value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_bond(2, 3, 5, 7, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_bond_f32(2.0f, 3.0f, 5.0f, 7.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 21.4285714285714
f32: 0 21.42857
```

### `prandtl`

- **In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

- **Call:** `int32_t rm_dimensional_prandtl(double cp, double mu, double k, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_prandtl_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `double` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `mu` | `double` | Pa s | dynamic viscosity | finite, greater than 0 |
| `k` | `double` | W/(m K) | thermal conductivity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The prandtl value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_prandtl(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_prandtl_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `nusselt`

- **In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

- **Call:** `int32_t rm_dimensional_nusselt(double h, double l, double k, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_nusselt_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `double` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `k` | `double` | W/(m K) | thermal conductivity of the fluid | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The nusselt value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_nusselt(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_nusselt_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `biot`

- **In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

- **Call:** `int32_t rm_dimensional_biot(double h, double l, double k, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_biot_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `double` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `k` | `double` | W/(m K) | thermal conductivity of the solid | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The biot value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_biot(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_biot_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `peclet`

- **In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

- **Call:** `int32_t rm_dimensional_peclet(double v, double l, double alpha, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_peclet_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `alpha` | `double` | m²/s | thermal diffusivity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The peclet value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_peclet(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_peclet_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `stanton`

- **In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

- **Call:** `int32_t rm_dimensional_stanton(double h, double rho, double v, double cp, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_stanton_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `double` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `rho` | `double` | kg/m³ | density | finite, greater than 0 |
| `v` | `double` | m/s | flow speed | finite, greater than 0 |
| `cp` | `double` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The stanton value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_stanton(2, 3, 5, 7, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_stanton_f32(2.0f, 3.0f, 5.0f, 7.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.019047619047619
f32: 0 0.01904762
```

### `fourier`

- **In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

- **Call:** `int32_t rm_dimensional_fourier(double alpha, double t, double l, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_fourier_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `double` | m²/s | thermal diffusivity | finite, greater than 0 |
| `t` | `double` | s | elapsed time | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The fourier value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_fourier(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_fourier_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.24
f32: 0 0.24
```

### `schmidt`

- **In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

- **Call:** `int32_t rm_dimensional_schmidt(double nu, double d, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_schmidt_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nu` | `double` | m²/s | kinematic viscosity | finite, greater than 0 |
| `d` | `double` | m²/s | mass diffusivity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The schmidt value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_schmidt(2, 3, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_schmidt_f32(2.0f, 3.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.666666666666667
f32: 0 0.6666667
```

### `sherwood`

- **In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

- **Call:** `int32_t rm_dimensional_sherwood(double hm, double l, double d, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_sherwood_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `double` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `d` | `double` | m²/s | mass diffusivity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The sherwood value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_sherwood(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_sherwood_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `lewis`

- **In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

- **Call:** `int32_t rm_dimensional_lewis(double alpha, double d, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_lewis_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `double` | m²/s | thermal diffusivity | finite, greater than 0 |
| `d` | `double` | m²/s | mass diffusivity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The lewis value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_lewis(2, 3, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_lewis_f32(2.0f, 3.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.666666666666667
f32: 0 0.6666667
```

### `mass_peclet`

- **In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

- **Call:** `int32_t rm_dimensional_mass_peclet(double v, double l, double d, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_mass_peclet_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `d` | `double` | m²/s | mass diffusivity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The mass peclet value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_mass_peclet(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_mass_peclet_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `mass_stanton`

- **In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

- **Call:** `int32_t rm_dimensional_mass_stanton(double hm, double v, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_mass_stanton_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `double` | m/s | mass transfer coefficient | finite, 0 or greater |
| `v` | `double` | m/s | flow speed | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The mass stanton value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_mass_stanton(2, 3, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_mass_stanton_f32(2.0f, 3.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.666666666666667
f32: 0 0.6666667
```

### `mass_biot`

- **In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

- **Call:** `int32_t rm_dimensional_mass_biot(double hm, double l, double d, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_mass_biot_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `double` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `d` | `double` | m²/s | diffusivity inside the solid | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The mass biot value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_mass_biot(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_mass_biot_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `grashof`

- **In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

- **Call:** `int32_t rm_dimensional_grashof(double g, double beta, double dt, double l, double nu, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_grashof_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `double` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `double` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `double` | K | signed temperature difference | finite, any sign |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `nu` | `double` | m²/s | kinematic viscosity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The grashof value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_grashof(2, 3, 5, 7, 11, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_grashof_f32(2.0f, 3.0f, 5.0f, 7.0f, 11.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 85.0413223140496
f32: 0 85.04132
```

### `rayleigh`

- **In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

- **Call:** `int32_t rm_dimensional_rayleigh(double g, double beta, double dt, double l, double nu, double alpha, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_rayleigh_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `double` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `double` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `double` | K | signed temperature difference | finite, any sign |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `nu` | `double` | m²/s | kinematic viscosity | finite, greater than 0 |
| `alpha` | `double` | m²/s | thermal diffusivity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The rayleigh value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_rayleigh(2, 3, 5, 7, 11, 13, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_rayleigh_f32(2.0f, 3.0f, 5.0f, 7.0f, 11.0f, 13.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 71.958041958042
f32: 0 71.95804
```

### `richardson`

- **In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

- **Call:** `int32_t rm_dimensional_richardson(double g, double beta, double dt, double l, double v, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_richardson_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `double` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `double` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `double` | K | signed temperature difference | finite, any sign |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `v` | `double` | m/s | flow speed | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The richardson value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_richardson(2, 3, 5, 7, 11, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_richardson_f32(2.0f, 3.0f, 5.0f, 7.0f, 11.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.73553719008264
f32: 0 1.735537
```

### `eckert`

- **In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

- **Call:** `int32_t rm_dimensional_eckert(double v, double cp, double dt, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_eckert_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `cp` | `double` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | `double` | K | signed temperature difference | finite, any sign, but not 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The eckert value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_eckert(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_eckert_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.266666666666667
f32: 0 0.2666667
```

### `archimedes`

- **In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

- **Call:** `int32_t rm_dimensional_archimedes(double rho, double drho, double g, double l, double mu, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_archimedes_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `double` | kg/m³ | density | finite, greater than 0 |
| `drho` | `double` | kg/m³ | signed density difference | finite, any sign |
| `g` | `double` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `mu` | `double` | Pa s | dynamic viscosity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The archimedes value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_archimedes(2, 3, 5, 7, 11, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_archimedes_f32(2.0f, 3.0f, 5.0f, 7.0f, 11.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 85.0413223140496
f32: 0 85.04132
```

### `galilei`

- **In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

- **Call:** `int32_t rm_dimensional_galilei(double g, double l, double nu, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_galilei_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `double` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `nu` | `double` | m²/s | kinematic viscosity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The galilei value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_galilei(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_galilei_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 2.16
f32: 0 2.16
```

### `morton`

- **In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

- **Call:** `int32_t rm_dimensional_morton(double g, double mu, double drho, double rho, double sigma, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_morton_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `double` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `mu` | `double` | Pa s | dynamic viscosity | finite, 0 or greater |
| `drho` | `double` | kg/m³ | signed density difference | finite, any sign |
| `rho` | `double` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `double` | N/m | surface tension | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The morton value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_morton(2, 3, 5, 7, 11, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_morton_f32(2.0f, 3.0f, 5.0f, 7.0f, 11.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.0124196936475567
f32: 0 0.01241969
```

### `ohnesorge`

- **In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

- **Call:** `int32_t rm_dimensional_ohnesorge(double mu, double rho, double sigma, double l, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_ohnesorge_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `double` | Pa s | dynamic viscosity | finite, 0 or greater |
| `rho` | `double` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `double` | N/m | surface tension | finite, greater than 0 |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The ohnesorge value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses scaled products and a square root.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_ohnesorge(2, 3, 5, 7, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_ohnesorge_f32(2.0f, 3.0f, 5.0f, 7.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.195180014589707
f32: 0 0.19518
```

### `dean`

- **In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

- **Call:** `int32_t rm_dimensional_dean(double rho, double v, double d, double mu, double dc, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_dean_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `double` | kg/m³ | density | finite, greater than 0 |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `d` | `double` | m | pipe diameter | finite, greater than 0 |
| `mu` | `double` | Pa s | dynamic viscosity | finite, greater than 0 |
| `dc` | `double` | m | coil diameter | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The dean value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses scaled products and a square root.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_dean(2, 3, 5, 7, 11, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_dean_f32(2.0f, 3.0f, 5.0f, 7.0f, 11.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 2.88942798198532
f32: 0 2.889428
```

### `rossby`

- **In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

- **Call:** `int32_t rm_dimensional_rossby(double v, double f, double l, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_rossby_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `f` | `double` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The rossby value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_rossby(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_rossby_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.133333333333333
f32: 0 0.1333333
```

### `ekman`

- **In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

- **Call:** `int32_t rm_dimensional_ekman(double nu, double f, double l, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_ekman_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nu` | `double` | m²/s | kinematic viscosity | finite, 0 or greater |
| `f` | `double` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The ekman value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_ekman(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_ekman_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.0266666666666667
f32: 0 0.02666667
```

### `cauchy`

- **In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

- **Call:** `int32_t rm_dimensional_cauchy(double rho, double v, double k_bulk, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_cauchy_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `double` | kg/m³ | density | finite, greater than 0 |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `k_bulk` | `double` | Pa | bulk modulus | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The cauchy value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_cauchy(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_cauchy_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 3.6
f32: 0 3.6
```

### `stokes_number`

- **In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

- **Call:** `int32_t rm_dimensional_stokes_number(double tau, double v, double l, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_stokes_number_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tau` | `double` | s | particle relaxation time | finite, 0 or greater |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The stokes number value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_stokes_number(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_stokes_number_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `hartmann`

- **In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

- **Call:** `int32_t rm_dimensional_hartmann(double b, double l, double sigma_e, double mu, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_hartmann_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `double` | T | magnetic flux density | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `sigma_e` | `double` | S/m | electrical conductivity | finite, 0 or greater |
| `mu` | `double` | Pa s | dynamic viscosity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The hartmann value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses scaled products and a square root.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_hartmann(2, 3, 5, 7, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_hartmann_f32(2.0f, 3.0f, 5.0f, 7.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 5.0709255283711
f32: 0 5.070925
```

### `jakob`

- **In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

- **Call:** `int32_t rm_dimensional_jakob(double cp, double dt, double h_fg, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_jakob_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `double` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | `double` | K | wall temperature minus saturation temperature | finite, any sign |
| `h_fg` | `double` | J/kg | latent heat of vaporization | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The jakob value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_jakob(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_jakob_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `stefan`

- **In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

- **Call:** `int32_t rm_dimensional_stefan(double cp, double dt, double l_f, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_stefan_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `double` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | `double` | K | signed temperature difference | finite, any sign |
| `l_f` | `double` | J/kg | latent heat of melting | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The stefan value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_stefan(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_stefan_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `graetz`

- **In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

- **Call:** `int32_t rm_dimensional_graetz(double v, double d, double x, double alpha, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_graetz_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `double` | m/s | flow speed | finite, 0 or greater |
| `d` | `double` | m | pipe diameter | finite, greater than 0 |
| `x` | `double` | m | distance from the entrance | finite, greater than 0 |
| `alpha` | `double` | m²/s | thermal diffusivity | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The graetz value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_graetz(2, 3, 5, 7, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_graetz_f32(2.0f, 3.0f, 5.0f, 7.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.514285714285714
f32: 0 0.5142857
```

### `boiling`

- **In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

- **Call:** `int32_t rm_dimensional_boiling(double q, double mass_flux, double h_fg, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_boiling_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `double` | W/m² | heat flux at the surface | finite, 0 or greater |
| `mass_flux` | `double` | kg/(m² s) | mass flow per area | finite, greater than 0 |
| `h_fg` | `double` | J/kg | latent heat of vaporization | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The boiling value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_boiling(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_boiling_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 0.133333333333333
f32: 0 0.1333333
```

### `damkohler`

- **In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

- **Call:** `int32_t rm_dimensional_damkohler(double k, double l, double v, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_damkohler_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `double` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `l` | `double` | m | characteristic length | finite, greater than 0 |
| `v` | `double` | m/s | flow speed | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The damkohler value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_damkohler(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_damkohler_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.2
f32: 0 1.2
```

### `thiele_modulus`

- **In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

- **Call:** `int32_t rm_dimensional_thiele_modulus(double l, double k, double d, double *out, rm_dimensional_error_detail *detail);` Single precision: `rm_dimensional_thiele_modulus_f32` has the same arguments with `float` in place of `double`, and a `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | `double` | m | characteristic length | finite, 0 or greater |
| `k` | `double` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `d` | `double` | m²/s | effective diffusivity inside the material | finite, greater than 0 |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The thiele modulus value (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: An input breaks its listed rule, or the result overflows the chosen float type. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses scaled products and a square root.

**Example:** a call with test values.

```c
double out = 0;
float out32 = 0;
int32_t code = rm_dimensional_thiele_modulus(2, 3, 5, &out, NULL);
printf("f64: %d %.15g\n", (int)code, out);
code = rm_dimensional_thiele_modulus_f32(2.0f, 3.0f, 5.0f, &out32, NULL);
printf("f32: %d %.7g\n", (int)code, (double)out32);
```

Printed result:

```text
f64: 0 1.54919333848297
f32: 0 1.549193
```

### `rank`

- **In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

- **Call:** `int32_t rm_dimensional_rank(const rm_dimensional_dimension *vars, size_t vars_len, size_t *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `const rm_dimensional_dimension *` | unit 1 | 1 to 16 dimensions | not NULL; each base exponent is from -16 to 16 |
| `vars_len` | `size_t` | unit 1 | Number of entries of `vars` | the real size of `vars` or less |
| `out` | `size_t *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The rank (unit 1), from 0 to 7; the group count is the variable count minus rank.
- **Errors:** Gives kind 1 (`invalid_input`) when: The variable list breaks its listed limits. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```c
const rm_dimensional_dimension vars[3] = {{{0, 2, 0, 0, 0, 0, 0}}, {{0, 1, 0, 0, 0, 0, 0}}, {{0, 0, 1, 0, 0, 0, 0}}};
size_t rank = 0;
int32_t code = rm_dimensional_rank(vars, 3, &rank, NULL);
printf("%d: %zu\n", (int)code, rank);
```

Printed result:

```text
0: 2
```

### `nullspace_basis`

- **In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

- **Call:** `int32_t rm_dimensional_nullspace_basis(const rm_dimensional_dimension *vars, size_t vars_len, int64_t (*out)[RM_DIMENSIONAL_MAX_VARIABLES], size_t out_len, size_t *out_count, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `const rm_dimensional_dimension *` | unit 1 | 1 to 16 dimensions | not NULL; each base exponent is from -16 to 16 |
| `vars_len` | `size_t` | unit 1 | Number of entries of `vars` | the real size of `vars` or less |
| `out` | `int64_t (*)[RM_DIMENSIONAL_MAX_VARIABLES]` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `out_len` | `size_t` | unit 1 | Space in `out`, in rows or entries | enough for the result |
| `out_count` | `size_t *` | unit 1 | Where the number of rows or entries written goes | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The number of rows written; each row holds integer powers, with unused entries zero and the rows after them unchanged.
- **Errors:** Gives kind 1 (`invalid_input`) when: The variables are invalid, output space is short, or an exact result exceeds its integer range. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Reduces the matrix and makes each free-column vector a primitive integer vector.

**Example:** a call with test values.

```c
const rm_dimensional_dimension ns[4] = {{{0, 0, 1, 0, 0, 0, 0}}, {{0, 1, 0, 0, 0, 0, 0}}, {{1, 0, 0, 0, 0, 0, 0}}, {{0, 1, -2, 0, 0, 0, 0}}};
int64_t basis[1][RM_DIMENSIONAL_MAX_VARIABLES] = {{0}};
size_t count = 0;
int32_t code = rm_dimensional_nullspace_basis(ns, 4, basis, 1, &count, NULL);
printf("%d: %zu row; %lld %lld %lld %lld\n", (int)code, count, (long long)basis[0][0], (long long)basis[0][1], (long long)basis[0][2], (long long)basis[0][3]);
```

Printed result:

```text
0: 1 row; 2 -1 0 1
```

### `default_repeating`

- **In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

- **Call:** `int32_t rm_dimensional_default_repeating(const rm_dimensional_dimension *vars, size_t vars_len, size_t *out, size_t out_len, size_t *out_count, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `const rm_dimensional_dimension *` | unit 1 | 1 to 16 dimensions | not NULL; each base exponent is from -16 to 16 |
| `vars_len` | `size_t` | unit 1 | Number of entries of `vars` | the real size of `vars` or less |
| `out` | `size_t *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `out_len` | `size_t` | unit 1 | Space in `out`, in rows or entries | enough for the result |
| `out_count` | `size_t *` | unit 1 | Where the number of rows or entries written goes | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The count written; the first independent variable indices, in input order; later entries are unchanged.
- **Errors:** Gives kind 1 (`invalid_input`) when: The variables are invalid or output space is short. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```c
const rm_dimensional_dimension vars[3] = {{{0, 2, 0, 0, 0, 0, 0}}, {{0, 1, 0, 0, 0, 0, 0}}, {{0, 0, 1, 0, 0, 0, 0}}};
size_t repeating[7] = {0};
size_t count = 0;
int32_t code = rm_dimensional_default_repeating(vars, 3, repeating, 7, &count, NULL);
printf("%d: %zu indices; %zu %zu\n", (int)code, count, repeating[0], repeating[1]);
```

Printed result:

```text
0: 2 indices; 0 2
```

### `repeating_by_preference`

- **In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

- **Call:** `int32_t rm_dimensional_repeating_by_preference(const rm_dimensional_dimension *vars, size_t vars_len, const size_t *order, size_t order_len, size_t *out, size_t out_len, size_t *out_count, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `const rm_dimensional_dimension *` | unit 1 | 1 to 16 dimensions | not NULL; each base exponent is from -16 to 16 |
| `vars_len` | `size_t` | unit 1 | Number of entries of `vars` | the real size of `vars` or less |
| `order` | `const size_t *` | unit 1 | every variable index exactly once, in preference order. | not NULL; none |
| `order_len` | `size_t` | unit 1 | Number of entries of `order` | the real size of `order` or less |
| `out` | `size_t *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `out_len` | `size_t` | unit 1 | Space in `out`, in rows or entries | enough for the result |
| `out_count` | `size_t *` | unit 1 | Where the number of rows or entries written goes | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The count written; independent variable indices in preference order, with later entries unchanged.
- **Errors:** Gives kind 1 (`invalid_input`) when: The variables are invalid, order is not a permutation, or output space is short. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```c
const rm_dimensional_dimension vars[3] = {{{0, 2, 0, 0, 0, 0, 0}}, {{0, 1, 0, 0, 0, 0, 0}}, {{0, 0, 1, 0, 0, 0, 0}}};
const size_t order[3] = {2, 1, 0};
size_t chosen[7] = {0};
size_t count = 0;
int32_t code = rm_dimensional_repeating_by_preference(vars, 3, order, 3, chosen, 7, &count, NULL);
printf("%d: %zu indices; %zu %zu\n", (int)code, count, chosen[0], chosen[1]);
```

Printed result:

```text
0: 2 indices; 2 1
```

### `is_repeating_set`

- **In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

- **Call:** `int32_t rm_dimensional_is_repeating_set(const rm_dimensional_dimension *vars, size_t vars_len, const size_t *repeating, size_t repeating_len, size_t *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `const rm_dimensional_dimension *` | unit 1 | 1 to 16 dimensions | not NULL; each base exponent is from -16 to 16 |
| `vars_len` | `size_t` | unit 1 | Number of entries of `vars` | the real size of `vars` or less |
| `repeating` | `const size_t *` | unit 1 | distinct indices, each less than the variable count. | not NULL; none |
| `repeating_len` | `size_t` | unit 1 | Number of entries of `repeating` | the real size of `repeating` or less |
| `out` | `size_t *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. True for an independent set of rank variables; false for dependent sets or a wrong count.
- **Errors:** Gives kind 1 (`invalid_input`) when: The variables are invalid or an index is repeated or outside the variable list. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```c
const rm_dimensional_dimension vars[3] = {{{0, 2, 0, 0, 0, 0, 0}}, {{0, 1, 0, 0, 0, 0, 0}}, {{0, 0, 1, 0, 0, 0, 0}}};
const size_t repeating[2] = {0, 2};
size_t answer = 0;
int32_t code = rm_dimensional_is_repeating_set(vars, 3, repeating, 2, &answer, NULL);
printf("%d: %zu\n", (int)code, answer);
```

Printed result:

```text
0: 1
```

### `pi_groups`

- **In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

- **Call:** `int32_t rm_dimensional_pi_groups(const rm_dimensional_dimension *vars, size_t vars_len, const size_t *repeating, size_t repeating_len, rm_dimensional_rational (*out)[RM_DIMENSIONAL_MAX_VARIABLES], size_t out_len, size_t *out_count, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `const rm_dimensional_dimension *` | unit 1 | 1 to 16 dimensions | not NULL; each base exponent is from -16 to 16 |
| `vars_len` | `size_t` | unit 1 | Number of entries of `vars` | the real size of `vars` or less |
| `repeating` | `const size_t *` | unit 1 | rank distinct valid variable indices | not NULL; their dimensions must be independent |
| `repeating_len` | `size_t` | unit 1 | Number of entries of `repeating` | the real size of `repeating` or less |
| `out` | `rm_dimensional_rational (*)[RM_DIMENSIONAL_MAX_VARIABLES]` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `out_len` | `size_t` | unit 1 | Space in `out`, in rows or entries | enough for the result |
| `out_count` | `size_t *` | unit 1 | Where the number of rows or entries written goes | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and the rows after them unchanged.
- **Errors:** Gives kind 1 (`invalid_input`) when: The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```c
const rm_dimensional_dimension vars[3] = {{{0, 2, 0, 0, 0, 0, 0}}, {{0, 1, 0, 0, 0, 0, 0}}, {{0, 0, 1, 0, 0, 0, 0}}};
const size_t repeating[2] = {0, 2};
rm_dimensional_rational groups[1][RM_DIMENSIONAL_MAX_VARIABLES] = {{{0, 1}}};
size_t count = 0;
int32_t code = rm_dimensional_pi_groups(vars, 3, repeating, 2, groups, 1, &count, NULL);
printf("%d: %zu group; %lld/%lld %lld/%lld %lld/%lld\n", (int)code, count, (long long)groups[0][0].num, (long long)groups[0][0].den, (long long)groups[0][1].num, (long long)groups[0][1].den, (long long)groups[0][2].num, (long long)groups[0][2].den);
```

Printed result:

```text
0: 1 group; -1/2 1/1 0/1
```

### `pi_value`

- **In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

- **Call:** `int32_t rm_dimensional_pi_value(const rm_dimensional_rational *group, size_t group_len, const double *values, size_t values_len, double *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `group` | `const rm_dimensional_rational *` | unit 1 | 1 to 16 rational powers | not NULL; reduced denominators 1 or 2, with powers from -16 to 16 |
| `group_len` | `size_t` | unit 1 | Number of entries of `group` | the real size of `group` or less |
| `values` | `const double *` | coherent units matching the group | one finite, positive value for each power. | not NULL; none |
| `values_len` | `size_t` | unit 1 | Number of entries of `values` | the real size of `values` or less |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The group value (unit 1 for powers that cancel the input dimensions).
- **Errors:** Gives kind 1 (`invalid_input`) when: The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses scaled products and a square root for half-integer powers.

**Example:** a call with test values.

```c
const rm_dimensional_rational group[2] = {{1, 1}, {-1, 2}};
const double values[2] = {8, 4};
double out = 0;
int32_t code = rm_dimensional_pi_value(group, 2, values, 2, &out, NULL);
printf("%d: %.15g\n", (int)code, out);
```

Printed result:

```text
0: 4
```

### `prototype_value`

- **In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

- **Call:** `int32_t rm_dimensional_prototype_value(const rm_dimensional_rational *group, size_t group_len, const double *model, size_t model_len, const double *prototype, size_t prototype_len, size_t unknown, double *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `group` | `const rm_dimensional_rational *` | unit 1 | 1 to 16 rational powers | not NULL; reduced denominators 1 or 2, with powers from -16 to 16 |
| `group_len` | `size_t` | unit 1 | Number of entries of `group` | the real size of `group` or less |
| `model` | `const double *` | coherent units | one finite, positive measurement per power. | not NULL; none |
| `model_len` | `size_t` | unit 1 | Number of entries of `model` | the real size of `model` or less |
| `prototype` | `const double *` | same coherent units | one finite, positive measurement per power, including a positive placeholder at the unknown position. | not NULL; none |
| `prototype_len` | `size_t` | unit 1 | Number of entries of `prototype` | the real size of `prototype` or less |
| `unknown` | `size_t` | unit 1 | a valid group index whose power is 1 or -1. | none |
| `out` | `double *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The unknown prototype measurement, in the same unit as that model entry.
- **Errors:** Gives kind 1 (`invalid_input`) when: The group, model, prototype or unknown breaks its listed rules, or the result overflows. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Solves the equal group values with scaled products and a square root.

**Example:** a call with test values.

```c
const rm_dimensional_rational group[2] = {{1, 1}, {-1, 1}};
const double model[2] = {2, 4};
const double prototype[2] = {6, 1};
double out = 0;
int32_t code = rm_dimensional_prototype_value(group, 2, model, 2, prototype, 2, 1, &out, NULL);
printf("%d: %.15g\n", (int)code, out);
```

Printed result:

```text
0: 12
```

### `product_dimension`

- **In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

- **Call:** `int32_t rm_dimensional_product_dimension(const rm_dimensional_dimension *vars, size_t vars_len, const int64_t *exponents, size_t exponents_len, rm_dimensional_dimension *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `const rm_dimensional_dimension *` | unit 1 | 1 to 16 dimensions | not NULL; each base exponent is from -16 to 16 |
| `vars_len` | `size_t` | unit 1 | Number of entries of `vars` | the real size of `vars` or less |
| `exponents` | `const int64_t *` | unit 1 | one `i64` power for each variable | not NULL; every `i64` value is allowed |
| `exponents_len` | `size_t` | unit 1 | Number of entries of `exponents` | the real size of `exponents` or less |
| `out` | `rm_dimensional_dimension *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The dimension of the product.
- **Errors:** Gives kind 1 (`invalid_input`) when: The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Sums the weighted dimension exponents in wider integer arithmetic.

**Example:** a call with test values.

```c
const rm_dimensional_dimension vars[3] = {{{0, 2, 0, 0, 0, 0, 0}}, {{0, 1, 0, 0, 0, 0, 0}}, {{0, 0, 1, 0, 0, 0, 0}}};
const int64_t powers[3] = {1, -1, 0};
rm_dimensional_dimension out;
int32_t code = rm_dimensional_product_dimension(vars, 3, powers, 3, &out, NULL);
printf("%d: %d %d %d %d %d %d %d\n", (int)code, (int)out.exponents[0], (int)out.exponents[1], (int)out.exponents[2], (int)out.exponents[3], (int)out.exponents[4], (int)out.exponents[5], (int)out.exponents[6]);
```

Printed result:

```text
0: 0 1 0 0 0 0 0
```

### `echelon_form`

- **In plain words:** Builds a reduced table of measurement kinds. Use it to inspect which measurements add independent information.

- **Call:** `int32_t rm_dimensional_echelon_form(const rm_dimensional_dimension *vars, size_t vars_len, rm_dimensional_echelon *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `const rm_dimensional_dimension *` | unit 1 | 1 to 16 dimensions | not NULL; each base exponent is from -16 to 16 |
| `vars_len` | `size_t` | unit 1 | Number of entries of `vars` | the real size of `vars` or less |
| `out` | `rm_dimensional_echelon *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. An exact reduced matrix with seven rows.
- **Errors:** Gives kind 1 (`invalid_input`) when: The variable list breaks its listed limits. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```c
const rm_dimensional_dimension vars[3] = {{{0, 2, 0, 0, 0, 0, 0}}, {{0, 1, 0, 0, 0, 0, 0}}, {{0, 0, 1, 0, 0, 0, 0}}};
rm_dimensional_echelon out;
int32_t code = rm_dimensional_echelon_form(vars, 3, &out, NULL);
printf("%d: rank %d, variables %d\n", (int)code, (int)out.rank, (int)out.variables);
```

Printed result:

```text
0: rank 2, variables 3
```

### `dimension_product`

- **In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

- **Call:** `int32_t rm_dimensional_dimension_product(const rm_dimensional_dimension *a, const rm_dimensional_dimension *b, rm_dimensional_dimension *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const rm_dimensional_dimension *` | unit 1 | the first operand | not NULL; any value of the type |
| `b` | `const rm_dimensional_dimension *` | unit 1 | the second operand | not NULL; any value of the type |
| `out` | `rm_dimensional_dimension *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The resulting dimension.
- **Errors:** Gives kind 1 (`invalid_input`) when: An output exponent is outside the `i32` range. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** It adds corresponding exponents with checked integer arithmetic.

**Example:** a call with test values.

```c
const rm_dimensional_dimension a = {{1, 0, 0, 0, 0, 0, 0}};
const rm_dimensional_dimension b = {{0, 1, 0, 0, 0, 0, 0}};
rm_dimensional_dimension out;
int32_t code = rm_dimensional_dimension_product(&a, &b, &out, NULL);
printf("%d: %d %d %d %d %d %d %d\n", (int)code, (int)out.exponents[0], (int)out.exponents[1], (int)out.exponents[2], (int)out.exponents[3], (int)out.exponents[4], (int)out.exponents[5], (int)out.exponents[6]);
```

Printed result:

```text
0: 1 1 0 0 0 0 0
```

### `dimension_quotient`

- **In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

- **Call:** `int32_t rm_dimensional_dimension_quotient(const rm_dimensional_dimension *a, const rm_dimensional_dimension *b, rm_dimensional_dimension *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const rm_dimensional_dimension *` | unit 1 | the first operand | not NULL; any value of the type |
| `b` | `const rm_dimensional_dimension *` | unit 1 | the second operand | not NULL; any value of the type |
| `out` | `rm_dimensional_dimension *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The resulting dimension.
- **Errors:** Gives kind 1 (`invalid_input`) when: An output exponent is outside the `i32` range. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** It subtracts corresponding exponents with checked integer arithmetic.

**Example:** a call with test values.

```c
const rm_dimensional_dimension a = {{1, 0, 0, 0, 0, 0, 0}};
const rm_dimensional_dimension b = {{0, 1, 0, 0, 0, 0, 0}};
rm_dimensional_dimension out;
int32_t code = rm_dimensional_dimension_quotient(&a, &b, &out, NULL);
printf("%d: %d %d %d %d %d %d %d\n", (int)code, (int)out.exponents[0], (int)out.exponents[1], (int)out.exponents[2], (int)out.exponents[3], (int)out.exponents[4], (int)out.exponents[5], (int)out.exponents[6]);
```

Printed result:

```text
0: 1 -1 0 0 0 0 0
```

### `dimension_power`

- **In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

- **Call:** `int32_t rm_dimensional_dimension_power(const rm_dimensional_dimension *a, int32_t k, rm_dimensional_dimension *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const rm_dimensional_dimension *` | unit 1 | the first operand | not NULL; any value of the type |
| `k` | `int32_t` | unit 1 | the power | every `i32` value is allowed |
| `out` | `rm_dimensional_dimension *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The resulting dimension.
- **Errors:** Gives kind 1 (`invalid_input`) when: An output exponent is outside the `i32` range. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Multiplies each exponent by the given integer with checked arithmetic.

**Example:** a call with test values.

```c
const rm_dimensional_dimension a = {{0, 1, 0, 0, 0, 0, 0}};
rm_dimensional_dimension out;
int32_t code = rm_dimensional_dimension_power(&a, 2, &out, NULL);
printf("%d: %d %d %d %d %d %d %d\n", (int)code, (int)out.exponents[0], (int)out.exponents[1], (int)out.exponents[2], (int)out.exponents[3], (int)out.exponents[4], (int)out.exponents[5], (int)out.exponents[6]);
```

Printed result:

```text
0: 0 2 0 0 0 0 0
```

### `rational_new`

- **In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

- **Call:** `int32_t rm_dimensional_rational_new(int64_t num, int64_t den, rm_dimensional_rational *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `num` | `int64_t` | unit 1 | numerator | every `i64` value |
| `den` | `int64_t` | unit 1 | denominator | every nonzero `i64` value |
| `out` | `rm_dimensional_rational *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. A reduced fraction with a positive denominator.
- **Errors:** Gives kind 1 (`invalid_input`) when: The denominator is zero, or a reduced numerator or positive denominator does not fit in `i64`. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Divides by the greatest common divisor and makes the denominator positive.

**Example:** a call with test values.

```c
rm_dimensional_rational out;
int32_t code = rm_dimensional_rational_new(6, 4, &out, NULL);
printf("%d: %lld/%lld\n", (int)code, (long long)out.num, (long long)out.den);
```

Printed result:

```text
0: 3/2
```

### `rational_checked_add`

- **In plain words:** Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `int32_t rm_dimensional_rational_checked_add(const rm_dimensional_rational *a, const rm_dimensional_rational *b, rm_dimensional_rational *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const rm_dimensional_rational *` | unit 1 | the first operand | not NULL; any value of the type |
| `b` | `const rm_dimensional_rational *` | unit 1 | the second operand | not NULL; any value of the type |
| `out` | `rm_dimensional_rational *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The exact sum of `self` and `other` (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: the reduced result does not fit in `i64`. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

**Example:** a call with test values.

```c
const rm_dimensional_rational a = {1, 2};
const rm_dimensional_rational b = {1, 3};
rm_dimensional_rational out;
int32_t code = rm_dimensional_rational_checked_add(&a, &b, &out, NULL);
printf("%d: %lld/%lld\n", (int)code, (long long)out.num, (long long)out.den);
```

Printed result:

```text
0: 5/6
```

### `rational_checked_sub`

- **In plain words:** Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `int32_t rm_dimensional_rational_checked_sub(const rm_dimensional_rational *a, const rm_dimensional_rational *b, rm_dimensional_rational *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const rm_dimensional_rational *` | unit 1 | the first operand | not NULL; any value of the type |
| `b` | `const rm_dimensional_rational *` | unit 1 | the second operand | not NULL; any value of the type |
| `out` | `rm_dimensional_rational *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The exact difference, `self` minus `other` (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: the reduced result does not fit in `i64`. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

**Example:** a call with test values.

```c
const rm_dimensional_rational a = {1, 2};
const rm_dimensional_rational b = {1, 3};
rm_dimensional_rational out;
int32_t code = rm_dimensional_rational_checked_sub(&a, &b, &out, NULL);
printf("%d: %lld/%lld\n", (int)code, (long long)out.num, (long long)out.den);
```

Printed result:

```text
0: 1/6
```

### `rational_checked_mul`

- **In plain words:** Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `int32_t rm_dimensional_rational_checked_mul(const rm_dimensional_rational *a, const rm_dimensional_rational *b, rm_dimensional_rational *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const rm_dimensional_rational *` | unit 1 | the first operand | not NULL; any value of the type |
| `b` | `const rm_dimensional_rational *` | unit 1 | the second operand | not NULL; any value of the type |
| `out` | `rm_dimensional_rational *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The exact product of `self` and `other` (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: the reduced result does not fit in `i64`. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

**Example:** a call with test values.

```c
const rm_dimensional_rational a = {1, 2};
const rm_dimensional_rational b = {1, 3};
rm_dimensional_rational out;
int32_t code = rm_dimensional_rational_checked_mul(&a, &b, &out, NULL);
printf("%d: %lld/%lld\n", (int)code, (long long)out.num, (long long)out.den);
```

Printed result:

```text
0: 1/6
```

### `rational_checked_div`

- **In plain words:** Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `int32_t rm_dimensional_rational_checked_div(const rm_dimensional_rational *a, const rm_dimensional_rational *b, rm_dimensional_rational *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const rm_dimensional_rational *` | unit 1 | the first operand | not NULL; any value of the type |
| `b` | `const rm_dimensional_rational *` | unit 1 | the second operand | not NULL; any value of the type |
| `out` | `rm_dimensional_rational *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The exact quotient, `self` divided by `other` (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: The divisor is zero, or the reduced result does not fit in `i64`. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

**Example:** a call with test values.

```c
const rm_dimensional_rational a = {1, 2};
const rm_dimensional_rational b = {1, 3};
rm_dimensional_rational out;
int32_t code = rm_dimensional_rational_checked_div(&a, &b, &out, NULL);
printf("%d: %lld/%lld\n", (int)code, (long long)out.num, (long long)out.den);
```

Printed result:

```text
0: 3/2
```

### `rational_checked_neg`

- **In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

- **Call:** `int32_t rm_dimensional_rational_checked_neg(const rm_dimensional_rational *a, rm_dimensional_rational *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const rm_dimensional_rational *` | unit 1 | the first operand | not NULL; any value of the type |
| `out` | `rm_dimensional_rational *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The fraction with the opposite sign (unit 1).
- **Errors:** Gives kind 1 (`invalid_input`) when: The numerator is `i64::MIN`. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Negates the numerator in wider integer arithmetic and reduces the result.

**Example:** a call with test values.

```c
const rm_dimensional_rational a = {1, 2};
rm_dimensional_rational out;
int32_t code = rm_dimensional_rational_checked_neg(&a, &out, NULL);
printf("%d: %lld/%lld\n", (int)code, (long long)out.num, (long long)out.den);
```

Printed result:

```text
0: -1/2
```

### `parse_dimension`

- **In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

- **Call:** `int32_t rm_dimensional_parse_dimension(const char *text, size_t text_len, rm_dimensional_dimension *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | `const char *` | no physical units | `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^` | not NULL; `Theta` also means `Θ`; separators are spaces, `*` or `·` |
| `text_len` | `size_t` | bytes | Where the length of the text written goes, without the final 0 byte | not NULL; written only when the code is 0 |
| `out` | `rm_dimensional_dimension *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The parsed dimension; repeated symbols have their powers added.
- **Errors:** Gives kind 1 (`invalid_input`) when: The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Splits symbols and powers, then adds matching exponents with checked arithmetic.

**Example:** a call with test values.

```c
const char text[] = "M L^-1 T^-2";
rm_dimensional_dimension out;
int32_t code = rm_dimensional_parse_dimension(text, sizeof(text) - 1, &out, NULL);
printf("%d: %d %d %d %d %d %d %d\n", (int)code, (int)out.exponents[0], (int)out.exponents[1], (int)out.exponents[2], (int)out.exponents[3], (int)out.exponents[4], (int)out.exponents[5], (int)out.exponents[6]);
```

Printed result:

```text
0: 1 -1 -2 0 0 0 0
```

### `format_dimension`

- **In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

- **Call:** `int32_t rm_dimensional_format_dimension(const rm_dimensional_dimension *d, char *buf, size_t buf_len, size_t *text_len, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `const rm_dimensional_dimension *` | unit 1 | any dimension with `i32` exponents. | not NULL; none |
| `buf` | `char *` | bytes | a writable buffer large enough for the complete UTF-8 text. | not NULL; none |
| `buf_len` | `size_t` | unit 1 | Number of entries of `buf` | the real size of `buf` or less |
| `text_len` | `size_t *` | bytes | Where the length of the text written goes, without the final 0 byte | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units.
- **Errors:** Gives kind 1 (`invalid_input`) when: The buffer is too short. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Writes nonzero powers in base-quantity order.

**Example:** a call with test values.

```c
const rm_dimensional_dimension d = {{1, -1, -2, 0, 0, 0, 0}};
char text[RM_DIMENSIONAL_TEXT_SIZE] = {0};
size_t len = 0;
int32_t code = rm_dimensional_format_dimension(&d, text, sizeof(text), &len, NULL);
printf("%d: %s (%zu bytes)\n", (int)code, text, len);
```

Printed result:

```text
0: M L^-1 T^-2 (11 bytes)
```

### `find`

- **In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

- **Call:** `int32_t rm_dimensional_find(const char *symbol, size_t symbol_len, rm_dimensional_number *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `symbol` | `const char *` | text, no physical units | an exact catalog symbol such as `Re` | not NULL; case and spaces matter |
| `symbol_len` | `size_t` | unit 1 | Number of entries of `symbol` | the real size of `symbol` or less |
| `out` | `rm_dimensional_number *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The definition is copied into `out`: its name, calculation function and factors.
- **Errors:** Gives kind 1 (`invalid_input`) when: The symbol is not in the catalog. The code tells which argument is in error, and `detail->field` gives its name. Correct that argument and call again. Gives kind 3 (`null_pointer`) when an argument that must not be NULL is NULL.
- **Method:** Searches the fixed table for an exact symbol match.

**Example:** a call with test values.

```c
rm_dimensional_number number;
int32_t code = rm_dimensional_find("Re", 2, &number, NULL);
printf("%d: %s; %s\n", (int)code, number.name, number.definition);
```

Printed result:

```text
0: Reynolds number; rho v l / mu
```

### `catalog`

- **In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

- **Call:** `int32_t rm_dimensional_catalog(size_t index, rm_dimensional_number *out, rm_dimensional_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index` | `size_t` | unit 1 | the position of the entry | 0 or greater and less than the catalog size |
| `out` | `rm_dimensional_number *` | see Result | Where the result is written | not NULL; written only when the code is 0 |
| `detail` | `rm_dimensional_error_detail *` | unit 1 | Space for the error detail | may be NULL; written once for each call |

- **Result:** The function returns an `int32_t` code: 0 for success. On success it writes the result to `out`. The definition at `index` is copied into `out`.
- **Errors:** None. This function does not fail.
- **Method:** Returns a fixed table of definitions.

**Example:** a call with test values.

```c
rm_dimensional_number number;
int32_t code = rm_dimensional_catalog(0, &number, NULL);
printf("%d: %s; %s\n", (int)code, number.symbol, number.name);
```

Printed result:

```text
0: Re; Reynolds number
```

### `catalog_len`

- **In plain words:** Counts the named numbers in the catalog. Use it to know how many entries `catalog` can give.

- **Call:** `size_t rm_dimensional_catalog_len(void);`
- **Inputs:**

None.

- **Result:** `size_t`: the number of entries (unit 1).
- **Errors:** None. This function does not fail and gives no code.
- **Method:** Counts the fixed table of definitions.

**Example:** a call with test values.

```c
printf("%zu\n", rm_dimensional_catalog_len());
```

Printed result:

```text
23
```

### `error_kind`

- **In plain words:** Reads the kind from an error code. Use it to compare the kind without the argument position.

- **Call:** `int32_t rm_dimensional_error_kind(int32_t code);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | `int32_t` | unit 1 | the error code | any `int32_t` |

- **Result:** `int32_t`: the kind, from 0 to 255 (unit 1).
- **Errors:** None. This function does not fail and gives no code.
- **Method:** Takes the low byte of the code.

**Example:** a call with test values.

```c
printf("%d\n", (int)rm_dimensional_error_kind(1025));
```

Printed result:

```text
1
```

### `error_kind_name`

- **In plain words:** Gives the name of an error kind. Use it to print a code in words.

- **Call:** `const char * rm_dimensional_error_kind_name(int32_t code);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | `int32_t` | unit 1 | the error code | any `int32_t` |

- **Result:** `const char *`: a static text such as `invalid_input`. Do not free it.
- **Errors:** None. This function does not fail and gives no code.
- **Method:** Looks the kind up in a fixed list of names.

**Example:** a call with test values.

```c
printf("%s\n", rm_dimensional_error_kind_name(1025));
```

Printed result:

```text
invalid_input
```

### `version`

- **In plain words:** Gives the version of the library as text. Use it to log which build you use.

- **Call:** `const char * rm_dimensional_version(void);`
- **Inputs:**

None.

- **Result:** `const char *`: a static text such as `0.1.2`. Do not free it.
- **Errors:** None. This function does not fail and gives no code.
- **Method:** Returns the version text of the library.

**Example:** a call with test values.

```c
printf("%s\n", rm_dimensional_version());
```

Printed result:

```text
0.1.2
```

## Errors

A function returns an `int32_t` code. The code is 0 on success. Otherwise it is the kind plus 256 times (the position of the argument plus 1), or the kind alone when no argument applies. The position is zero-based. For example, `reynolds` with zero `mu` gives 1025 = 1 + 256 * (3 + 1).

| Kind | Name |
| --- | --- |
| 0 | `ok` |
| 1 | `invalid_input` |
| 2 | `no_value` |
| 3 | `null_pointer` |
| 4 | `panic` |
| 5 | `unknown_error` |

Other kinds give the name `unknown`. Use `rm_dimensional_error_kind(code)` for the kind and `rm_dimensional_error_kind_name(code)` for its name.

To read the detail, pass a pointer to an `rm_dimensional_error_detail` as the last argument:

- The struct is written once for every call, even for success. On success it is all zero.
- On an error, `code` is the code, `field` is the name of the argument in error, and `reason` is a text that ends in 0.
- You may pass NULL when you do not need the detail.
- Use one detail struct for each call in progress. It must not overlap any other argument.

Rules for memory and pointers:

- Every pointer argument except `detail` must not be NULL, even when its length is 0. The first NULL argument gives the error.
- Pointers must be aligned and valid for the access that the function does.
- The caller owns every buffer. The library writes outputs other than `detail` only when the code is 0.
- Strings that the library returns (`error_kind_name`, `version`) are static. Do not free them.
- Text that you pass is UTF-8 bytes and a length. Text that the library writes ends with a 0 byte. `RM_DIMENSIONAL_TEXT_SIZE` is always enough for a dimension text.
- No state is kept. Calls with separate outputs can run at the same time on any thread.

## Number types

- `double` for the `rm_dimensional_<function>` form, `float` for the `_f32` form.
- Use coherent units. The library has no unit conversion and no material property data.
- `rm_dimensional_dimension`: `int32_t exponents[7]`, in the order M L T I Theta N J.
- `rm_dimensional_rational`: `int64_t num, den`. Results are reduced and the denominator is positive.
- Matrix functions take 1 to 16 variables. Each base exponent is at most 16 in magnitude. Output rows have 16 entries.
- `rm_dimensional_number`: a catalog entry with `symbol`, `name`, `function`, `definition`, a `denominator` and up to 6 `factors`.

## Accuracy

The library was compared with independent calculations. For float results, the check used the Python package mpmath at high precision, and a second check used logarithmic products. A third check used the Python packages fluids, numpy and scipy. Exact results were compared with Python fractions and integer determinants. The comparison has 660 rows for each float type and 501 exact rows. The text notation and the catalog have no independent package check.

The largest error found is 0.8936 for `f64` and 1.022 for `f32`. The unit of this error is `eps * |correct result| + tiny`, where `eps` is the smallest step of the float type. These are measured errors for the rows that were compared, not a promise for all inputs. Exact results are compared without rounding.

## Prebuilt archives

Prebuilt archives are on the release page: https://github.com/ricemath/ricemath-dimensional/releases

Each archive is named `ricemath-dimensional-capi-<version>-<target>.tar.gz`. On Windows, the archive is a `.zip` file.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

| Archive | Name ends with | Use |
| --- | --- | --- |
| Normal (recommended) | `<target>` | Runs on every processor of the target. |
| x86-64-v3 | `<target>-x86-64-v3` | Linux and Windows on x86-64 only. Needs AVX2 and BMI2. |
| x86-64-v4 | `<target>-x86-64-v4` | Linux and Windows on x86-64 only. Needs AVX-512. |

The level builds do not use fused multiply-add, so the results are bit for bit the same as the normal archive.
To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. It lists the levels that
the processor supports. A program stops on a processor below the level of its archive. If a release text says
that a level archive was "built and not run", the build runner had no processor of that level, so the archive was not tested.

Each archive has the header, the shared and static libraries, and the license files.

Download `SHA256SUMS.txt` with the archives. Then verify them with this command:

```sh
sha256sum -c SHA256SUMS.txt
```

Not in this language: reynolds_u, reynolds_propagate, reynolds_kinematic_u, reynolds_kinematic_propagate, mach_u, mach_propagate, froude_u, froude_propagate, euler_u, euler_propagate, strouhal_u, strouhal_propagate, knudsen_u, knudsen_propagate, weber_u, weber_propagate, capillary_u, capillary_propagate, bond_u, bond_propagate, grashof_u, grashof_propagate, rayleigh_u, rayleigh_propagate, richardson_u, richardson_propagate, eckert_u, eckert_propagate, archimedes_u, archimedes_propagate, galilei_u, galilei_propagate, morton_u, morton_propagate, ohnesorge_u, ohnesorge_propagate, dean_u, dean_propagate, rossby_u, rossby_propagate, ekman_u, ekman_propagate, cauchy_u, cauchy_propagate, stokes_number_u, stokes_number_propagate, hartmann_u, hartmann_propagate, prandtl_u, prandtl_propagate, nusselt_u, nusselt_propagate, biot_u, biot_propagate, peclet_u, peclet_propagate, stanton_u, stanton_propagate, fourier_u, fourier_propagate, jakob_u, jakob_propagate, stefan_u, stefan_propagate, graetz_u, graetz_propagate, boiling_u, boiling_propagate, schmidt_u, schmidt_propagate, sherwood_u, sherwood_propagate, lewis_u, lewis_propagate, mass_peclet_u, mass_peclet_propagate, damkohler_u, damkohler_propagate, thiele_modulus_u, thiele_modulus_propagate, mass_stanton_u, mass_stanton_propagate, mass_biot_u, mass_biot_propagate

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-dimensional/blob/main/CHANGELOG.md).

### Unreleased

- Additional Rust module functions compare reaction with transport, curved-pipe flow,
  rotation, magnetic effects, boiling and melting.
- Rust module functions let you choose repeating variables by preference, check a chosen
  set, calculate a pi group value and match a measurement between a model and a prototype.
- Go, C, Perl, MATLAB and Octave, and Excel interfaces are available in this repository.
  Build them from a checkout with the instructions in the corresponding language page.
  Go has no release yet; `go get` does not work yet.
- The shared function reference explains each function in plain words and gives its input limits.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-dimensional/issues).

## Numbers with an uncertainty

This part is optional. A plain caller needs nothing from it, and `ricemath_dimensional.h` does not change. To measure an uncertainty, include `ricemath_dimensional_uncertain.h`. It declares a `_u` function (double) and a `_f32_u` function (float) for each function above.

A measured call replaces each real input with a `rm_measured` struct (`value`, `std_dev`) in plain order. It writes one `rm_measured_out` struct (`value`, `std_dev`, `note`). The error detail stays last. The `value` is the plain result, with the same bits. Use `std_dev` 0 for an exact input. A `std_dev` that is negative, infinite or NaN gives code 6 and names `std_dev`. An error leaves the output unchanged.

| Plain call | Measured call |
| --- | --- |
| `rm_dimensional_schmidt(nu, d, &out, &detail)` | `rm_dimensional_schmidt_u(nu, d, &out, &detail)` |
| `rm_dimensional_schmidt_f32(nu, d, &out, &detail)` | `rm_dimensional_schmidt_f32_u(nu, d, &out, &detail)` |

Read `note` after every call. Zero means no report. Kind 1 (`near_limit`) means the two-standard-deviation interval of an input reaches a limit. Kind 2 (`unavailable`) means no usable `std_dev`. Use `rm_dimensional_note_text` for the text and `RM_DIMENSIONAL_NOTE_INPUT` for the zero-based input. A note is not an error: the call still returns 0. A jump of the only output is an error, code 8.

The lower-level form, `rm_dimensional_<name>_propagate`, takes arrays of values and deviations, an optional correlation matrix, and can return the gradient. Use it last, when you need correlated inputs or the slopes.

The complete C99 program is [capi/examples/uncertain_example.c](../capi/examples/uncertain_example.c).

<!-- expected output of capi/examples/uncertain_example.c -->
```text
plain: code 0 value 0.333333
measured: code 0 value 0.333333 std_dev 0.200000
note: near_limit, input 0
propagate: code 0 value 0.333333 std_dev 0.200000 gradient 0.333333 -0.111111 note near_limit
```

## Batch tables

`rm_dimensional_reynolds_batch`, `rm_dimensional_mach_batch`,
`rm_dimensional_prandtl_batch` and `rm_dimensional_nusselt_batch` take each
`const double *` input followed by its `size_t` length, then `double *out`,
`size_t out_len`, `size_t *out_index`, and the optional error detail pointer.
Every input length must equal `out_len`. All pointers except detail must be
non-null, including at length zero. Outputs must overlap no input or other output.
A completed batch writes every row, with scalar bits for valid rows and NaN for
invalid rows, and returns the first row's error status and index. On success,
`*out_index` is `SIZE_MAX`. A null pointer or invalid length leaves out and
out_index unchanged. The error detail follows the scalar status conventions.

## Technical notes

The gate builds the no_std static library with this command (target must be installed):

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-dimensional-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

It has its own panic handler that loops. Firmware links one Rust static library only.

#### Names, arrays and structs
`rm_dimensional_<function>` uses f64 (`double`); `_f32` uses f32 (`float`).
Exact functions have one form. See the [generated header](../capi/include/ricemath_dimensional.h)
for all parameter lists and constants. Slices are a pointer and a `size_t` length.
Use coherent units; no unit conversion or fluid or material property data is provided. Float input rules are those of the corresponding Rust function and [spec](../spec/).

| Struct (`rm_dimensional_` prefix) | Layout and meaning |
|---|---|
| `dimension` | `int32_t exponents[7]`; size 28; order M L T I Theta N J |
| `rational` | `int64_t num, den`; size 16; offsets 0, 8; results reduced, denominator positive |
| `echelon` | rational `entries[7][16]`, `int32_t pivots[7], rank, variables`; size 1832; offsets 0, 1792, 1820, 1824 |
| `factor` | dimension, `int32_t exponent`, `char name[8]`; size 40; offsets 0, 28, 32 |
| `number` | `symbol[8], name[32], function[16], definition[32]`, `int32_t denominator, factor_count`, `factors[6]`; size 336; offsets 0, 8, 40, 56, 88, 92, 96 |

Matrix functions accept 1 to 16 variables, each base exponent at most 16 in magnitude.
Output rows have 16 entries; out_len is capacity in rows and out_count is the number of rows written.
For nullspace and pi outputs, the first `vars_len` entries of each row are the exponents.
Echelon rows are base quantities and columns are variables; unused entries are 0/1.
Only the first `rank` pivot indices are used. Repeating indices must be distinct, in range and independent, and their count must equal the rank.
Text input is UTF-8 bytes and a length; text output includes a final 0 byte.
RM_DIMENSIONAL_TEXT_SIZE is always enough for a dimension text.
`text_len` excludes the final 0 byte. Returned strings are static and must not be freed.
Catalog symbols are case-sensitive. Factor powers are `exponent / denominator`;
unused factors are zero. A catalog entry that does not fit the struct gives code 5.

#### Functions
Names below omit `rm_dimensional_`. The 42 named-number functions have both forms.

| Core module | Float functions → dimensionless result |
|---|---|
| `flow` | `reynolds`, `reynolds_kinematic` → Reynolds; `mach` → Mach; `froude` → Froude; `euler` → Euler |
| `forces` | `strouhal` → Strouhal; `knudsen` → Knudsen; `weber` → Weber; `capillary` → Capillary; `bond` → Bond; `archimedes`, `galilei`, `morton`, `ohnesorge`, `dean`, `rossby`, `ekman`, `cauchy`, `stokes_number`, `hartmann` |
| `heat` | `prandtl` → Prandtl; `nusselt` → Nusselt; `biot` → Biot; `peclet` → thermal Peclet; `stanton` → Stanton; `fourier` → Fourier; `jakob` → Jakob; `stefan` → Stefan; `graetz` → Graetz; `boiling` → boiling |
| `mass` | `schmidt` → Schmidt; `sherwood` → Sherwood; `lewis` → Lewis; `mass_peclet` → mass Peclet; `damkohler` → Damkohler; `thiele_modulus` → Thiele modulus; `mass_stanton` → mass Stanton; `mass_biot` → mass Biot |
| `convection` | `grashof` → Grashof; `rayleigh` → Rayleigh; `richardson` → Richardson; `eckert` → Eckert |

These 22 exact functions include the additional echelon and checked arithmetic adapters:

| Core module | Exact functions → result |
|---|---|
| `matrix` | `echelon_form` → reduced matrix; `rank` → rank; `product_dimension` → dimension |
| `nullspace` | `nullspace_basis` → primitive integer vectors, free entry positive, and count |
| `pi` | `default_repeating` → first independent column indices and count; `pi_groups` → rational exponent rows and count; `repeating_by_preference` → preferred independent indices and count; `is_repeating_set` → size_t 0 or 1 |
| `dimension` | `dimension_product`, `dimension_quotient`, `dimension_power` → dimension |
| `rational` | `rational_new`, `rational_checked_add`, `rational_checked_sub`, `rational_checked_mul`, `rational_checked_div`, `rational_checked_neg` → reduced fraction |
| `notation` | `format_dimension` → text and byte length; `parse_dimension` → dimension |
| `catalog` | `catalog`, `find` → number; `catalog_len` → count (no error code) |

`pi_value(group, group_len, values, values_len, out, detail)` and
`prototype_value(group, group_len, model, model_len, prototype, prototype_len, unknown, out, detail)`
have f64 and f32 forms. Groups are rational arrays; float vectors have separate lengths.

`error_kind` gives the low byte, `error_kind_name` its static name, and `version` a static version string.
The C interface omits Rust traits, generic type parameters, iterator and slice accessors,
constructors and dimension constants: use the concrete structs and stack arrays instead.
It exposes no Rust `Result`, borrowed `Number`/`Factor` or error enum; C receives copied values and codes.
#### Errors and calls
Codes: 0 on success; otherwise kind + 256 * (position + 1), with a zero-based
C parameter position, or kind alone when no parameter applies.
For example, `reynolds` with zero `mu` gives 1025 = 1 + 256 * (3 + 1).

| Kind | Name |
|---|---|
| 0 | `ok` |
| 1 | `invalid_input` |
| 2 | `no_value` |
| 3 | `null_pointer` |
| 4 | `panic` |
| 5 | `unknown_error` |

Other low bytes give the name `unknown`. Lookup uses the parameter with the same name as the core error. The core
divisor belongs to den of rm_dimensional_rational_new and b of
rm_dimensional_rational_checked_div. A zero den in an input struct belongs
to that struct's pointer parameter.

| Core error name | C parameter |
|---|---|
| Same name | Parameter with the same name |
| `divisor` in `rational_new` | `den` |
| `divisor` in `rational_checked_div` | `b` |
| Zero `den` in an input struct | That struct's pointer parameter |
| No matching parameter or no field | Kind alone |

#### Caller-owned error details
`rm_dimensional_error_detail` has size 208; offsets of `code, set, expected, found, index, expected_value, found_value, field, reason` are 0, 4, 8, 16, 24, 32, 40, 48, 80.
`RM_DIMENSIONAL_DETAIL_*` set bits are EXPECTED=1, FOUND=2, INDEX=4, EXPECTED_VALUE=8, FOUND_VALUE=16; no error of this crate sets one now.
A null detail is allowed. Otherwise the struct is written once for every
outcome: all zero on success; else code, core field name and reason.
The `field` is the core name (for example `divisor`); the code gives the C argument. `reason` is UTF-8 text ending in 0.
Use one detail struct for each call in progress, with no overlap with any
other argument. The same struct type serves double and float calls.

Outputs other than detail are written only on code 0. Each pointer argument
except detail must be non-null, even for length 0; the first null wins.
Pointers must be aligned and valid for the stated access.
No state is stored: calls with separate outputs can run concurrently on any
thread. Returned strings are static and must not be freed.
With `std`, caught panics give code 4; panic aborts cannot be caught.
Without `std`, the firmware panic handler loops. The core functions return errors and do not panic.
Only the C boundary uses `unsafe`; the Rust core forbids unsafe code.

#### Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
The gate links it with both libraries and compares both outputs with this block.

<!-- expected output of capi/examples/example.c -->
```text
Re: 74715.5688622755
Re f32: 74715.6
rank: 2
repeating: 0 2
pi: -1/2 1/1 0/1
nullspace: 2 -1 0 1
pressure: M L^-1 T^-2
catalog: Reynolds number; reynolds; rho v l / mu
error: 1025; kind 1; invalid_input; position 3; field mu
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
