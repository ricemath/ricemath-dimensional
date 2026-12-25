# Dimensional numbers in Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

The Fortran module `ricemath_dimensional` calls the C library of this repository. Every named
number has one generic name, for example `reynolds`. A call returns the status code; 0 is
success. The result goes to the last argument before the optional error detail.

## Example

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_dimensional
  implicit none
  real(c_double) :: re
  integer(c_int32_t) :: status
  status = reynolds(1000.0_c_double, 2.0_c_double, 0.1_c_double, 0.001_c_double, re)
  if (status == rm_ok) print *, 'Reynolds number:', re
end program example
```

Build the C library of `capi/`, then link your program with the module sources in `fortran/src/`
and the library.

<!-- functions:begin (made by tools/gen_language_pages.py) -->

## Functions

This page has a section for each function of the page of functions. The words after **In plain words** are the same as there. Each call returns the status code.
The Fortran name of `rank` is `matrix_rank`, and the Fortran name of `find` is `find_number`.

**Flow**

### `reynolds`

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

- **Call:** `status = reynolds(rho, v, l, mu, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `real(c_double)` | kg/m³ | density | finite, greater than 0 |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `mu` | `real(c_double)` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The reynolds value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `reynolds_kinematic`

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

- **Call:** `status = reynolds_kinematic(v, l, nu, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `nu` | `real(c_double)` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The reynolds kinematic value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `mach`

**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

- **Call:** `status = mach(v, c, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `c` | `real(c_double)` | m/s | speed of sound | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The mach value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `froude`

**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

- **Call:** `status = froude(v, g, l, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `g` | `real(c_double)` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The froude value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `euler`

**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

- **Call:** `status = euler(dp, rho, v, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dp` | `real(c_double)` | Pa | signed pressure difference | finite, any sign |
| `rho` | `real(c_double)` | kg/m³ | density | finite, greater than 0 |
| `v` | `real(c_double)` | m/s | flow speed | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The euler value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

**Example for the group "Flow":** every call has the sample value 2.0 for each input.

```fortran
program group_example
  use, intrinsic :: iso_c_binding
  use ricemath_dimensional
  implicit none
  real(c_double) :: out
  integer(c_int32_t) :: status
  status = reynolds(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'reynolds status ', status, ' value ', out
  status = reynolds_kinematic(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'reynolds_kinematic status ', status, ' value ', out
  status = mach(2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'mach status ', status, ' value ', out
  status = froude(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'froude status ', status, ' value ', out
  status = euler(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'euler status ', status, ' value ', out
end program group_example
```

Output:

```text
reynolds status 0 value 4.0000000000000000
reynolds_kinematic status 0 value 2.0000000000000000
mach status 0 value 1.0000000000000000
froude status 0 value 1.0000000000000000
euler status 0 value 0.25000000000000000
```

**Forces and motion**

### `strouhal`

**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

- **Call:** `status = strouhal(f, l, v, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `real(c_double)` | Hz | frequency | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `v` | `real(c_double)` | m/s | flow speed | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The strouhal value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `knudsen`

**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

- **Call:** `status = knudsen(lambda, l, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `real(c_double)` | m | mean distance between molecular collisions | finite, greater than 0 |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The knudsen value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `weber`

**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

- **Call:** `status = weber(rho, v, l, sigma, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `real(c_double)` | kg/m³ | density | finite, greater than 0 |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `sigma` | `real(c_double)` | N/m | surface tension | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The weber value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `capillary`

**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

- **Call:** `status = capillary(mu, v, sigma, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `real(c_double)` | Pa s | dynamic viscosity | finite, greater than 0 |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `sigma` | `real(c_double)` | N/m | surface tension | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The capillary value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `bond`

**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

- **Call:** `status = bond(drho, g, l, sigma, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `drho` | `real(c_double)` | kg/m³ | signed density difference | finite, any sign |
| `g` | `real(c_double)` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `sigma` | `real(c_double)` | N/m | surface tension | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The bond value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `archimedes`

**In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

- **Call:** `status = archimedes(rho, drho, g, l, mu, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `real(c_double)` | kg/m³ | density | finite, greater than 0 |
| `drho` | `real(c_double)` | kg/m³ | signed density difference | finite, any sign |
| `g` | `real(c_double)` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `mu` | `real(c_double)` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The archimedes value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `galilei`

**In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

- **Call:** `status = galilei(g, l, nu, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `real(c_double)` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `nu` | `real(c_double)` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The galilei value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `morton`

**In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

- **Call:** `status = morton(g, mu, drho, rho, sigma, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `real(c_double)` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `mu` | `real(c_double)` | Pa s | dynamic viscosity | finite, 0 or greater |
| `drho` | `real(c_double)` | kg/m³ | signed density difference | finite, any sign |
| `rho` | `real(c_double)` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `real(c_double)` | N/m | surface tension | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The morton value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `ohnesorge`

**In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

- **Call:** `status = ohnesorge(mu, rho, sigma, l, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `real(c_double)` | Pa s | dynamic viscosity | finite, 0 or greater |
| `rho` | `real(c_double)` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `real(c_double)` | N/m | surface tension | finite, greater than 0 |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The ohnesorge value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `dean`

**In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

- **Call:** `status = dean(rho, v, d, mu, dc, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `real(c_double)` | kg/m³ | density | finite, greater than 0 |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `d` | `real(c_double)` | m | pipe diameter | finite, greater than 0 |
| `mu` | `real(c_double)` | Pa s | dynamic viscosity | finite, greater than 0 |
| `dc` | `real(c_double)` | m | coil diameter | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The dean value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `rossby`

**In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

- **Call:** `status = rossby(v, f, l, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `f` | `real(c_double)` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The rossby value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `ekman`

**In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

- **Call:** `status = ekman(nu, f, l, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nu` | `real(c_double)` | m²/s | kinematic viscosity | finite, 0 or greater |
| `f` | `real(c_double)` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The ekman value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `cauchy`

**In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

- **Call:** `status = cauchy(rho, v, k_bulk, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `real(c_double)` | kg/m³ | density | finite, greater than 0 |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `k_bulk` | `real(c_double)` | Pa | bulk modulus | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The cauchy value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `stokes_number`

**In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

- **Call:** `status = stokes_number(tau, v, l, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tau` | `real(c_double)` | s | particle relaxation time | finite, 0 or greater |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The stokes number value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `hartmann`

**In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

- **Call:** `status = hartmann(b, l, sigma_e, mu, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `real(c_double)` | T | magnetic flux density | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `sigma_e` | `real(c_double)` | S/m | electrical conductivity | finite, 0 or greater |
| `mu` | `real(c_double)` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The hartmann value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

**Example for the group "Forces and motion":** every call has the sample value 2.0 for each input.

```fortran
program group_example
  use, intrinsic :: iso_c_binding
  use ricemath_dimensional
  implicit none
  real(c_double) :: out
  integer(c_int32_t) :: status
  status = strouhal(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'strouhal status ', status, ' value ', out
  status = knudsen(2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'knudsen status ', status, ' value ', out
  status = weber(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'weber status ', status, ' value ', out
  status = capillary(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'capillary status ', status, ' value ', out
  status = bond(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'bond status ', status, ' value ', out
  status = archimedes(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'archimedes status ', status, ' value ', out
  status = galilei(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'galilei status ', status, ' value ', out
  status = morton(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'morton status ', status, ' value ', out
  status = ohnesorge(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'ohnesorge status ', status, ' value ', out
  status = dean(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'dean status ', status, ' value ', out
  status = rossby(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'rossby status ', status, ' value ', out
  status = ekman(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'ekman status ', status, ' value ', out
  status = cauchy(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'cauchy status ', status, ' value ', out
  status = stokes_number(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'stokes_number status ', status, ' value ', out
  status = hartmann(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'hartmann status ', status, ' value ', out
end program group_example
```

Output:

```text
strouhal status 0 value 2.0000000000000000
knudsen status 0 value 1.0000000000000000
weber status 0 value 8.0000000000000000
capillary status 0 value 2.0000000000000000
bond status 0 value 8.0000000000000000
archimedes status 0 value 16.000000000000000
galilei status 0 value 4.0000000000000000
morton status 0 value 2.0000000000000000
ohnesorge status 0 value 0.70710678118654757
dean status 0 value 4.0000000000000000
rossby status 0 value 0.50000000000000000
ekman status 0 value 0.25000000000000000
cauchy status 0 value 4.0000000000000000
stokes_number status 0 value 2.0000000000000000
hartmann status 0 value 4.0000000000000000
```

**Substance transfer and reaction**

### `schmidt`

**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

- **Call:** `status = schmidt(nu, d, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nu` | `real(c_double)` | m²/s | kinematic viscosity | finite, greater than 0 |
| `d` | `real(c_double)` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The schmidt value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `sherwood`

**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

- **Call:** `status = sherwood(hm, l, d, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `real(c_double)` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `d` | `real(c_double)` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The sherwood value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `lewis`

**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

- **Call:** `status = lewis(alpha, d, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `real(c_double)` | m²/s | thermal diffusivity | finite, greater than 0 |
| `d` | `real(c_double)` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The lewis value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `mass_peclet`

**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

- **Call:** `status = mass_peclet(v, l, d, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `d` | `real(c_double)` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The mass peclet value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `damkohler`

**In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

- **Call:** `status = damkohler(k, l, v, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `real(c_double)` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `v` | `real(c_double)` | m/s | flow speed | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The damkohler value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `thiele_modulus`

**In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

- **Call:** `status = thiele_modulus(l, k, d, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | `real(c_double)` | m | characteristic length | finite, 0 or greater |
| `k` | `real(c_double)` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `d` | `real(c_double)` | m²/s | effective diffusivity inside the material | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The thiele modulus value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `mass_stanton`

**In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

- **Call:** `status = mass_stanton(hm, v, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `real(c_double)` | m/s | mass transfer coefficient | finite, 0 or greater |
| `v` | `real(c_double)` | m/s | flow speed | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The mass stanton value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `mass_biot`

**In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

- **Call:** `status = mass_biot(hm, l, d, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `real(c_double)` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `d` | `real(c_double)` | m²/s | diffusivity inside the solid | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The mass biot value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

**Example for the group "Substance transfer and reaction":** every call has the sample value 2.0 for each input.

```fortran
program group_example
  use, intrinsic :: iso_c_binding
  use ricemath_dimensional
  implicit none
  real(c_double) :: out
  integer(c_int32_t) :: status
  status = schmidt(2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'schmidt status ', status, ' value ', out
  status = sherwood(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'sherwood status ', status, ' value ', out
  status = lewis(2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'lewis status ', status, ' value ', out
  status = mass_peclet(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'mass_peclet status ', status, ' value ', out
  status = damkohler(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'damkohler status ', status, ' value ', out
  status = thiele_modulus(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'thiele_modulus status ', status, ' value ', out
  status = mass_stanton(2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'mass_stanton status ', status, ' value ', out
  status = mass_biot(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'mass_biot status ', status, ' value ', out
end program group_example
```

Output:

```text
schmidt status 0 value 1.0000000000000000
sherwood status 0 value 2.0000000000000000
lewis status 0 value 1.0000000000000000
mass_peclet status 0 value 2.0000000000000000
damkohler status 0 value 2.0000000000000000
thiele_modulus status 0 value 2.0000000000000000
mass_stanton status 0 value 1.0000000000000000
mass_biot status 0 value 2.0000000000000000
```

**Heat transfer**

### `prandtl`

**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

- **Call:** `status = prandtl(cp, mu, k, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `real(c_double)` |  | value that the call writes or reads; see the result |  |
| `mu` | `real(c_double)` | Pa s | dynamic viscosity | finite, greater than 0 |
| `k` | `real(c_double)` |  | value that the call writes or reads; see the result |  |

- **Result:** `out`, `real(c_double)`: The prandtl value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `nusselt`

**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

- **Call:** `status = nusselt(h, l, k, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `real(c_double)` |  | value that the call writes or reads; see the result |  |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `k` | `real(c_double)` |  | value that the call writes or reads; see the result |  |

- **Result:** `out`, `real(c_double)`: The nusselt value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `biot`

**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

- **Call:** `status = biot(h, l, k, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `real(c_double)` |  | value that the call writes or reads; see the result |  |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `k` | `real(c_double)` |  | value that the call writes or reads; see the result |  |

- **Result:** `out`, `real(c_double)`: The biot value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `peclet`

**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

- **Call:** `status = peclet(v, l, alpha, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `alpha` | `real(c_double)` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The peclet value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `stanton`

**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

- **Call:** `status = stanton(h, rho, v, cp, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `real(c_double)` |  | value that the call writes or reads; see the result |  |
| `rho` | `real(c_double)` | kg/m³ | density | finite, greater than 0 |
| `v` | `real(c_double)` | m/s | flow speed | finite, greater than 0 |
| `cp` | `real(c_double)` |  | value that the call writes or reads; see the result |  |

- **Result:** `out`, `real(c_double)`: The stanton value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `fourier`

**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

- **Call:** `status = fourier(alpha, t, l, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `real(c_double)` | m²/s | thermal diffusivity | finite, greater than 0 |
| `t` | `real(c_double)` | s | elapsed time | finite, 0 or greater |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The fourier value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `jakob`

**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

- **Call:** `status = jakob(cp, dt, h_fg, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `real(c_double)` |  | value that the call writes or reads; see the result |  |
| `dt` | `real(c_double)` | K | wall temperature minus saturation temperature | finite, any sign |
| `h_fg` | `real(c_double)` | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The jakob value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `stefan`

**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

- **Call:** `status = stefan(cp, dt, l_f, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `real(c_double)` |  | value that the call writes or reads; see the result |  |
| `dt` | `real(c_double)` | K | signed temperature difference | finite, any sign |
| `l_f` | `real(c_double)` | J/kg | latent heat of melting | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The stefan value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `graetz`

**In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

- **Call:** `status = graetz(v, d, x, alpha, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `d` | `real(c_double)` | m | pipe diameter | finite, greater than 0 |
| `x` | `real(c_double)` | m | distance from the entrance | finite, greater than 0 |
| `alpha` | `real(c_double)` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The graetz value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `boiling`

**In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

- **Call:** `status = boiling(q, mass_flux, h_fg, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `real(c_double)` | W/m² | heat flux at the surface | finite, 0 or greater |
| `mass_flux` | `real(c_double)` |  | value that the call writes or reads; see the result |  |
| `h_fg` | `real(c_double)` | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The boiling value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

**Example for the group "Heat transfer":** every call has the sample value 2.0 for each input.

```fortran
program group_example
  use, intrinsic :: iso_c_binding
  use ricemath_dimensional
  implicit none
  real(c_double) :: out
  integer(c_int32_t) :: status
  status = prandtl(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'prandtl status ', status, ' value ', out
  status = nusselt(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'nusselt status ', status, ' value ', out
  status = biot(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'biot status ', status, ' value ', out
  status = peclet(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'peclet status ', status, ' value ', out
  status = stanton(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'stanton status ', status, ' value ', out
  status = fourier(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'fourier status ', status, ' value ', out
  status = jakob(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'jakob status ', status, ' value ', out
  status = stefan(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'stefan status ', status, ' value ', out
  status = graetz(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'graetz status ', status, ' value ', out
  status = boiling(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'boiling status ', status, ' value ', out
end program group_example
```

Output:

```text
prandtl status 0 value 2.0000000000000000
nusselt status 0 value 2.0000000000000000
biot status 0 value 2.0000000000000000
peclet status 0 value 2.0000000000000000
stanton status 0 value 0.25000000000000000
fourier status 0 value 1.0000000000000000
jakob status 0 value 2.0000000000000000
stefan status 0 value 2.0000000000000000
graetz status 0 value 2.0000000000000000
boiling status 0 value 0.50000000000000000
```

**Motion caused by heating**

### `grashof`

**In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

- **Call:** `status = grashof(g, beta, dt, l, nu, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `real(c_double)` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `real(c_double)` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `real(c_double)` | K | signed temperature difference | finite, any sign |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `nu` | `real(c_double)` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The grashof value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `rayleigh`

**In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

- **Call:** `status = rayleigh(g, beta, dt, l, nu, alpha, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `real(c_double)` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `real(c_double)` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `real(c_double)` | K | signed temperature difference | finite, any sign |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `nu` | `real(c_double)` | m²/s | kinematic viscosity | finite, greater than 0 |
| `alpha` | `real(c_double)` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The rayleigh value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `richardson`

**In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

- **Call:** `status = richardson(g, beta, dt, l, v, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `real(c_double)` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `real(c_double)` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `real(c_double)` | K | signed temperature difference | finite, any sign |
| `l` | `real(c_double)` | m | characteristic length | finite, greater than 0 |
| `v` | `real(c_double)` | m/s | flow speed | finite, greater than 0 |

- **Result:** `out`, `real(c_double)`: The richardson value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `eckert`

**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

- **Call:** `status = eckert(v, cp, dt, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `real(c_double)` | m/s | flow speed | finite, 0 or greater |
| `cp` | `real(c_double)` |  | value that the call writes or reads; see the result |  |
| `dt` | `real(c_double)` | K | signed temperature difference | finite, any sign, but not 0 |

- **Result:** `out`, `real(c_double)`: The eckert value (unit 1). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

**Example for the group "Motion caused by heating":** every call has the sample value 2.0 for each input.

```fortran
program group_example
  use, intrinsic :: iso_c_binding
  use ricemath_dimensional
  implicit none
  real(c_double) :: out
  integer(c_int32_t) :: status
  status = grashof(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'grashof status ', status, ' value ', out
  status = rayleigh(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'rayleigh status ', status, ' value ', out
  status = richardson(2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'richardson status ', status, ' value ', out
  status = eckert(2.0_c_double, 2.0_c_double, 2.0_c_double, out)
  print '(a,i0,a,g0)', 'eckert status ', status, ' value ', out
end program group_example
```

Output:

```text
grashof status 0 value 16.000000000000000
rayleigh status 0 value 16.000000000000000
richardson status 0 value 4.0000000000000000
eckert status 0 value 1.0000000000000000
```

**Matrices and groups**

### `matrix_rank`

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

- **Call:** `status = matrix_rank(vars, vars_len, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `type(rm_dimension)` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `integer(c_size_t)` |  | number of entries of `vars` | 0 or greater |

- **Result:** `out`, `integer(c_size_t)`: The rank (unit 1), from 0 to 7; the group count is the variable count minus rank. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The variable list breaks its listed limits.

### `product_dimension`

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

- **Call:** `status = product_dimension(vars, vars_len, exponents, exponents_len, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `type(rm_dimension)` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `integer(c_size_t)` |  | number of entries of `vars` | 0 or greater |
| `exponents` | `integer(c_int64_t)` | unit 1 | one `i64` power for each variable | every `i64` value is allowed |
| `exponents_len` | `integer(c_size_t)` |  | number of entries of `exponents` | 0 or greater |

- **Result:** `out`, `type(rm_dimension)`: The dimension of the product. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`.

### `nullspace_basis`

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

- **Call:** `status = nullspace_basis(vars, vars_len, out, out_len, out_count[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `type(rm_dimension)` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `integer(c_size_t)` |  | number of entries of `vars` | 0 or greater |
| `out_len` | `integer(c_size_t)` |  | number of entries of `out` | 0 or greater |
| `out_count` | `integer(c_size_t)` |  | number of entries or characters written | set by the call |

- **Result:** `out`, `integer(c_int64_t)`: The number of rows written; each row holds integer powers, with unused entries zero and later rows unchanged. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The variables are invalid, output space is short, or an exact result exceeds its integer range.

### `default_repeating`

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

- **Call:** `status = default_repeating(vars, vars_len, out, out_len, out_count[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `type(rm_dimension)` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `integer(c_size_t)` |  | number of entries of `vars` | 0 or greater |
| `out_len` | `integer(c_size_t)` |  | number of entries of `out` | 0 or greater |
| `out_count` | `integer(c_size_t)` |  | number of entries or characters written | set by the call |

- **Result:** `out`, `integer(c_size_t)`: The count written; the first independent variable indices, in input order; later entries are unchanged. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The variables are invalid or output space is short.

### `repeating_by_preference`

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

- **Call:** `status = repeating_by_preference(vars, vars_len, order, order_len, out, out_len, out_count[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `type(rm_dimension)` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `integer(c_size_t)` |  | number of entries of `vars` | 0 or greater |
| `order` | `integer(c_size_t)` | unit 1 | every variable index exactly once, in preference order |  |
| `order_len` | `integer(c_size_t)` |  | number of entries of `order` | 0 or greater |
| `out_len` | `integer(c_size_t)` |  | number of entries of `out` | 0 or greater |
| `out_count` | `integer(c_size_t)` |  | number of entries or characters written | set by the call |

- **Result:** `out`, `integer(c_size_t)`: The count written; independent variable indices in preference order, with later entries unchanged. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The variables are invalid, order is not a permutation, or output space is short.

### `is_repeating_set`

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

- **Call:** `status = is_repeating_set(vars, vars_len, repeating, repeating_len, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `type(rm_dimension)` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `integer(c_size_t)` |  | number of entries of `vars` | 0 or greater |
| `repeating` | `integer(c_size_t)` | unit 1 | distinct indices, each less than the variable count |  |
| `repeating_len` | `integer(c_size_t)` |  | number of entries of `repeating` | 0 or greater |

- **Result:** `out`, `integer(c_size_t)`: True for an independent set of rank variables; false for dependent sets or a wrong count. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The variables are invalid or an index is repeated or outside the variable list.

### `pi_groups`

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

- **Call:** `status = pi_groups(vars, vars_len, repeating, repeating_len, out, out_len, out_count[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `type(rm_dimension)` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `integer(c_size_t)` |  | number of entries of `vars` | 0 or greater |
| `repeating` | `integer(c_size_t)` | unit 1 | rank distinct valid variable indices | their dimensions must be independent |
| `repeating_len` | `integer(c_size_t)` |  | number of entries of `repeating` | 0 or greater |
| `out_len` | `integer(c_size_t)` |  | number of entries of `out` | 0 or greater |
| `out_count` | `integer(c_size_t)` |  | number of entries or characters written | set by the call |

- **Result:** `out`, `type(rm_rational)`: The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and later rows unchanged. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range.

### `pi_value`

**In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

- **Call:** `status = pi_value(group, group_len, values, values_len, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `group` | `type(rm_rational)` | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
| `group_len` | `integer(c_size_t)` |  | number of entries of `group` | 0 or greater |
| `values` | `real(c_double)` | coherent units matching the group | one finite, positive value for each power |  |
| `values_len` | `integer(c_size_t)` |  | number of entries of `values` | 0 or greater |

- **Result:** `out`, `real(c_double)`: The group value (unit 1 for powers that cancel the input dimensions). The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows.

### `prototype_value`

**In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

- **Call:** `status = prototype_value(group, group_len, model, model_len, prototype, prototype_len, unknown, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `group` | `type(rm_rational)` | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
| `group_len` | `integer(c_size_t)` |  | number of entries of `group` | 0 or greater |
| `model` | `real(c_double)` | coherent units | one finite, positive measurement per power |  |
| `model_len` | `integer(c_size_t)` |  | number of entries of `model` | 0 or greater |
| `prototype` | `real(c_double)` | same coherent units | one finite, positive measurement per power, including a positive placeholder at the unknown position |  |
| `prototype_len` | `integer(c_size_t)` |  | number of entries of `prototype` | 0 or greater |
| `unknown` | `integer(c_size_t)` | unit 1 | a valid group index whose power is 1 or -1 |  |

- **Result:** `out`, `real(c_double)`: The unknown prototype measurement, in the same unit as that model entry. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The group, model, prototype or unknown breaks its listed rules, or the result overflows.

**Dimension text and definitions**

### `format_dimension`

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

- **Call:** `status = format_dimension(d, buf, buf_len, text_len[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `type(rm_dimension)` | unit 1 | any dimension with `i32` exponents |  |
| `buf` | `character(kind=c_char)` | bytes | a writable buffer large enough for the complete UTF-8 text |  |
| `buf_len` | `integer(c_size_t)` |  | number of entries of `buf` | 0 or greater |
| `text_len` | `integer(c_size_t)` |  | number of entries of `text` | 0 or greater |

- **Result:** `out`, `integer`: Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The buffer is too short.

### `parse_dimension`

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

- **Call:** `status = parse_dimension(text, text_len, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | `character(kind=c_char)` | no physical units | `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^` | `Theta` also means `Θ`; separators are spaces, `*` or `·` |
| `text_len` | `integer(c_size_t)` |  | number of entries of `text` | 0 or greater |

- **Result:** `out`, `type(rm_dimension)`: The parsed dimension; repeated symbols have their powers added. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`.

### `catalog`

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

- **Call:** `status = catalog(index, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index` | `integer(c_size_t)` |  | value that the call writes or reads; see the result |  |

- **Result:** `out`, `type(rm_number)`: A borrowed list of 23 named definitions, including factor dimensions and powers; Reynolds has two calculation forms. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - Never.

### `find_number`

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

- **Call:** `status = find_number(symbol, symbol_len, out[, detail])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `symbol` | `character(kind=c_char)` | text, no physical units | an exact catalog symbol such as `Re` | case and spaces matter |
| `symbol_len` | `integer(c_size_t)` |  | number of entries of `symbol` | 0 or greater |

- **Result:** `out`, `type(rm_number)`: A borrowed definition with its name, calculation function and factors. The function returns the status code; 0 is `rm_ok`. For a generic name of a number, the single-precision form has the same arguments with `real(c_float)`.
- **Errors:**
  - Status 1 to 8: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `detail%field` names the input. Correct it: give a value inside the limits.
  - The symbol is not in the catalog.

<!-- functions:end -->

## Measured inputs

Use the module `ricemath_dimensional_measured` when an input has a standard deviation. It
re-exports the plain module, and each generic name takes `measured(value, std_dev)` arguments
in the plain order. An exact input has `std_dev` 0. The result is a `measured_result` with
`value`, `std_dev`, `gradient` (one entry for each input, in plain order) and `note`. The
optional matrix `corr` is the n by n correlation of the inputs; without it the inputs are
independent.

The plain call and the measured call side by side:

```fortran
program measured_example
  use, intrinsic :: iso_c_binding
  use ricemath_dimensional_measured
  implicit none
  real(c_double) :: re
  type(measured_result) :: result
  integer(c_int32_t) :: status
  status = reynolds(1000.0_c_double, 2.0_c_double, 0.1_c_double, 0.001_c_double, re)
  status = reynolds(measured(1000.0_c_double, 1.0_c_double), measured(2.0_c_double, 0.02_c_double), &
                    measured(0.1_c_double, 0.001_c_double), measured(0.001_c_double, 0.00001_c_double), &
                    result)
  if (status == rm_ok) then
    print *, result%value, result%std_dev, result%gradient
    print *, note_text(result%note)
  end if
end program measured_example
```

`result%value` has the same bits as `re`. The function `note_text(result%note)` gives `none`, or
`near_limit: ` and the name of the input whose interval of two standard deviations reaches the
edge of its range. A note is not an error: the result is complete. A negative or non-finite
`std_dev` gives status 6 and the detail field `std_dev`. A seam where the uncertainty cannot be
given linearly gives status 8, and `result` stays unchanged. A matrix of the wrong shape gives
status 7.

The plain calls do not change: their arguments, types, results and errors are the same as
before, and a program that uses only `ricemath_dimensional` needs nothing new.

## Release notes

**0.1.2** (2026-12-14)

- This page has a section for each function of the page of functions that this language has.
- Each section gives the call, the inputs with units and limits, the result and the errors.

Read the [full change log](https://github.com/ricemath/ricemath-dimensional/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-dimensional/issues).

## Technical notes

### Tests

`fortran/test/replay.f90` replays `reynolds`, `reynolds_kinematic` and `mach` rows of
`tests/fixtures/values.tsv` and one bad input. `tools/gate.sh` builds the C library and runs
`fpm test --profile release` with `RICEMATH_FIXTURES` set to the fixture folder. A missing `fpm` or
`gfortran` stops the gate. The four array functions (`pi_value`, `prototype_value`,
`product_dimension`, `repeating_by_preference`) are already in the module.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
