# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

Dimensional analysis for COBOL (GnuCOBOL, free format). A program calls the C library
`ricemath_dimensional` with `CALL`. The copybooks of `cobol/copy` give the status codes and the
record layouts.

## Example

Reynolds number of a flow with density 1.25, speed 1.625, length 2.0 and viscosity 2.375:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. PLAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCODES.
COPY RMDETAIL.
01 OUT-D                COMP-2.
01 STATUS-CODE          BINARY-LONG.
PROCEDURE DIVISION.
    CALL "rm_dimensional_reynolds" USING BY VALUE 1.25 BY VALUE 1.625
        BY VALUE 2.0 BY VALUE 2.375 BY REFERENCE OUT-D
        BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "status " STATUS-CODE " reynolds " OUT-D
    STOP RUN.
```

The status is 0 on success. Any other value is a kind plus 256 times the position of the
argument; `RM-DETAIL` holds the reason.

<!-- functions:begin -->

## Functions

This page has a section for each function of the page of functions. The words after **In plain words** are the same as there. Each call returns the status code.

**Flow**

### `reynolds`

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

- **Call:** `CALL "rm_dimensional_reynolds" USING BY VALUE RHO BY VALUE V BY VALUE L BY VALUE MU BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `COMP-2` | kg/m³ | density | finite, greater than 0 |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `mu` | `COMP-2` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** The reynolds value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_reynolds_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `reynolds_kinematic`

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

- **Call:** `CALL "rm_dimensional_reynolds_kinematic" USING BY VALUE V BY VALUE L BY VALUE NU BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `nu` | `COMP-2` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** The reynolds kinematic value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_reynolds_kinematic_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `mach`

**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

- **Call:** `CALL "rm_dimensional_mach" USING BY VALUE V BY VALUE C BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `c` | `COMP-2` | m/s | speed of sound | finite, greater than 0 |

- **Result:** The mach value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_mach_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `froude`

**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

- **Call:** `CALL "rm_dimensional_froude" USING BY VALUE V BY VALUE G BY VALUE L BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `g` | `COMP-2` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |

- **Result:** The froude value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_froude_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `euler`

**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

- **Call:** `CALL "rm_dimensional_euler" USING BY VALUE DP BY VALUE RHO BY VALUE V BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dp` | `COMP-2` | Pa | signed pressure difference | finite, any sign |
| `rho` | `COMP-2` | kg/m³ | density | finite, greater than 0 |
| `v` | `COMP-2` | m/s | flow speed | finite, greater than 0 |

- **Result:** The euler value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_euler_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

**Example for the group "Flow":** every call has the sample value 2.0 for each input.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. GROUPEX.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCODES.
COPY RMDETAIL.
01 SAMPLE-D            COMP-2 VALUE 2.0.
01 OUT-D               COMP-2.
01 STATUS-CODE         BINARY-LONG.
PROCEDURE DIVISION.
    CALL "rm_dimensional_reynolds" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "reynolds status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_reynolds_kinematic" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "reynolds_kinematic status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_mach" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "mach status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_froude" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "froude status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_euler" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "euler status " STATUS-CODE " value " OUT-D
    STOP RUN.
```

Output:

```text
reynolds status +0000000000 value 4
reynolds_kinematic status +0000000000 value 2
mach status +0000000000 value 1
froude status +0000000000 value 1
euler status +0000000000 value 0.25
```

**Forces and motion**

### `strouhal`

**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

- **Call:** `CALL "rm_dimensional_strouhal" USING BY VALUE F BY VALUE L BY VALUE V BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `COMP-2` | Hz | frequency | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `v` | `COMP-2` | m/s | flow speed | finite, greater than 0 |

- **Result:** The strouhal value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_strouhal_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `knudsen`

**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

- **Call:** `CALL "rm_dimensional_knudsen" USING BY VALUE LAMBDA BY VALUE L BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `COMP-2` | m | mean distance between molecular collisions | finite, greater than 0 |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |

- **Result:** The knudsen value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_knudsen_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `weber`

**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

- **Call:** `CALL "rm_dimensional_weber" USING BY VALUE RHO BY VALUE V BY VALUE L BY VALUE SIGMA BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `COMP-2` | kg/m³ | density | finite, greater than 0 |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `sigma` | `COMP-2` | N/m | surface tension | finite, greater than 0 |

- **Result:** The weber value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_weber_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `capillary`

**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

- **Call:** `CALL "rm_dimensional_capillary" USING BY VALUE MU BY VALUE V BY VALUE SIGMA BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `COMP-2` | Pa s | dynamic viscosity | finite, greater than 0 |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `sigma` | `COMP-2` | N/m | surface tension | finite, greater than 0 |

- **Result:** The capillary value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_capillary_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `bond`

**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

- **Call:** `CALL "rm_dimensional_bond" USING BY VALUE DRHO BY VALUE G BY VALUE L BY VALUE SIGMA BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `drho` | `COMP-2` | kg/m³ | signed density difference | finite, any sign |
| `g` | `COMP-2` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `sigma` | `COMP-2` | N/m | surface tension | finite, greater than 0 |

- **Result:** The bond value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_bond_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `archimedes`

**In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

- **Call:** `CALL "rm_dimensional_archimedes" USING BY VALUE RHO BY VALUE DRHO BY VALUE G BY VALUE L BY VALUE MU BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `COMP-2` | kg/m³ | density | finite, greater than 0 |
| `drho` | `COMP-2` | kg/m³ | signed density difference | finite, any sign |
| `g` | `COMP-2` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `mu` | `COMP-2` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** The archimedes value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_archimedes_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `galilei`

**In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

- **Call:** `CALL "rm_dimensional_galilei" USING BY VALUE G BY VALUE L BY VALUE NU BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `COMP-2` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `nu` | `COMP-2` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** The galilei value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_galilei_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `morton`

**In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

- **Call:** `CALL "rm_dimensional_morton" USING BY VALUE G BY VALUE MU BY VALUE DRHO BY VALUE RHO BY VALUE SIGMA BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `COMP-2` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `mu` | `COMP-2` | Pa s | dynamic viscosity | finite, 0 or greater |
| `drho` | `COMP-2` | kg/m³ | signed density difference | finite, any sign |
| `rho` | `COMP-2` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `COMP-2` | N/m | surface tension | finite, greater than 0 |

- **Result:** The morton value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_morton_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `ohnesorge`

**In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

- **Call:** `CALL "rm_dimensional_ohnesorge" USING BY VALUE MU BY VALUE RHO BY VALUE SIGMA BY VALUE L BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `COMP-2` | Pa s | dynamic viscosity | finite, 0 or greater |
| `rho` | `COMP-2` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `COMP-2` | N/m | surface tension | finite, greater than 0 |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |

- **Result:** The ohnesorge value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_ohnesorge_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `dean`

**In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

- **Call:** `CALL "rm_dimensional_dean" USING BY VALUE RHO BY VALUE V BY VALUE D BY VALUE MU BY VALUE DC BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `COMP-2` | kg/m³ | density | finite, greater than 0 |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `d` | `COMP-2` | m | pipe diameter | finite, greater than 0 |
| `mu` | `COMP-2` | Pa s | dynamic viscosity | finite, greater than 0 |
| `dc` | `COMP-2` | m | coil diameter | finite, greater than 0 |

- **Result:** The dean value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_dean_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `rossby`

**In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

- **Call:** `CALL "rm_dimensional_rossby" USING BY VALUE V BY VALUE F BY VALUE L BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `f` | `COMP-2` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |

- **Result:** The rossby value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_rossby_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `ekman`

**In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

- **Call:** `CALL "rm_dimensional_ekman" USING BY VALUE NU BY VALUE F BY VALUE L BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nu` | `COMP-2` | m²/s | kinematic viscosity | finite, 0 or greater |
| `f` | `COMP-2` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |

- **Result:** The ekman value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_ekman_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `cauchy`

**In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

- **Call:** `CALL "rm_dimensional_cauchy" USING BY VALUE RHO BY VALUE V BY VALUE K-BULK BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `COMP-2` | kg/m³ | density | finite, greater than 0 |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `k_bulk` | `COMP-2` | Pa | bulk modulus | finite, greater than 0 |

- **Result:** The cauchy value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_cauchy_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `stokes_number`

**In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

- **Call:** `CALL "rm_dimensional_stokes_number" USING BY VALUE TAU BY VALUE V BY VALUE L BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tau` | `COMP-2` | s | particle relaxation time | finite, 0 or greater |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |

- **Result:** The stokes number value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_stokes_number_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `hartmann`

**In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

- **Call:** `CALL "rm_dimensional_hartmann" USING BY VALUE B BY VALUE L BY VALUE SIGMA-E BY VALUE MU BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `COMP-2` | T | magnetic flux density | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `sigma_e` | `COMP-2` | S/m | electrical conductivity | finite, 0 or greater |
| `mu` | `COMP-2` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** The hartmann value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_hartmann_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

**Example for the group "Forces and motion":** every call has the sample value 2.0 for each input.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. GROUPEX.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCODES.
COPY RMDETAIL.
01 SAMPLE-D            COMP-2 VALUE 2.0.
01 OUT-D               COMP-2.
01 STATUS-CODE         BINARY-LONG.
PROCEDURE DIVISION.
    CALL "rm_dimensional_strouhal" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "strouhal status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_knudsen" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "knudsen status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_weber" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "weber status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_capillary" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "capillary status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_bond" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "bond status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_archimedes" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "archimedes status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_galilei" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "galilei status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_morton" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "morton status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_ohnesorge" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "ohnesorge status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_dean" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "dean status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_rossby" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "rossby status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_ekman" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "ekman status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_cauchy" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "cauchy status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_stokes_number" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "stokes_number status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_hartmann" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "hartmann status " STATUS-CODE " value " OUT-D
    STOP RUN.
```

Output:

```text
strouhal status +0000000000 value 2
knudsen status +0000000000 value 1
weber status +0000000000 value 8
capillary status +0000000000 value 2
bond status +0000000000 value 8
archimedes status +0000000000 value 16
galilei status +0000000000 value 4
morton status +0000000000 value 2
ohnesorge status +0000000000 value 0.7071067811865476
dean status +0000000000 value 4
rossby status +0000000000 value 0.5
ekman status +0000000000 value 0.25
cauchy status +0000000000 value 4
stokes_number status +0000000000 value 2
hartmann status +0000000000 value 4
```

**Substance transfer and reaction**

### `schmidt`

**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

- **Call:** `CALL "rm_dimensional_schmidt" USING BY VALUE NU BY VALUE D BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nu` | `COMP-2` | m²/s | kinematic viscosity | finite, greater than 0 |
| `d` | `COMP-2` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** The schmidt value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_schmidt_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `sherwood`

**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

- **Call:** `CALL "rm_dimensional_sherwood" USING BY VALUE HM BY VALUE L BY VALUE D BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `COMP-2` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `d` | `COMP-2` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** The sherwood value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_sherwood_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `lewis`

**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

- **Call:** `CALL "rm_dimensional_lewis" USING BY VALUE ALPHA BY VALUE D BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `COMP-2` | m²/s | thermal diffusivity | finite, greater than 0 |
| `d` | `COMP-2` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** The lewis value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_lewis_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `mass_peclet`

**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

- **Call:** `CALL "rm_dimensional_mass_peclet" USING BY VALUE V BY VALUE L BY VALUE D BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `d` | `COMP-2` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** The mass peclet value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_mass_peclet_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `damkohler`

**In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

- **Call:** `CALL "rm_dimensional_damkohler" USING BY VALUE K BY VALUE L BY VALUE V BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `COMP-2` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `v` | `COMP-2` | m/s | flow speed | finite, greater than 0 |

- **Result:** The damkohler value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_damkohler_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `thiele_modulus`

**In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

- **Call:** `CALL "rm_dimensional_thiele_modulus" USING BY VALUE L BY VALUE K BY VALUE D BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | `COMP-2` | m | characteristic length | finite, 0 or greater |
| `k` | `COMP-2` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `d` | `COMP-2` | m²/s | effective diffusivity inside the material | finite, greater than 0 |

- **Result:** The thiele modulus value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_thiele_modulus_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `mass_stanton`

**In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

- **Call:** `CALL "rm_dimensional_mass_stanton" USING BY VALUE HM BY VALUE V BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `COMP-2` | m/s | mass transfer coefficient | finite, 0 or greater |
| `v` | `COMP-2` | m/s | flow speed | finite, greater than 0 |

- **Result:** The mass stanton value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_mass_stanton_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `mass_biot`

**In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

- **Call:** `CALL "rm_dimensional_mass_biot" USING BY VALUE HM BY VALUE L BY VALUE D BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `COMP-2` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `d` | `COMP-2` | m²/s | diffusivity inside the solid | finite, greater than 0 |

- **Result:** The mass biot value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_mass_biot_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

**Example for the group "Substance transfer and reaction":** every call has the sample value 2.0 for each input.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. GROUPEX.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCODES.
COPY RMDETAIL.
01 SAMPLE-D            COMP-2 VALUE 2.0.
01 OUT-D               COMP-2.
01 STATUS-CODE         BINARY-LONG.
PROCEDURE DIVISION.
    CALL "rm_dimensional_schmidt" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "schmidt status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_sherwood" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "sherwood status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_lewis" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "lewis status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_mass_peclet" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "mass_peclet status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_damkohler" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "damkohler status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_thiele_modulus" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "thiele_modulus status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_mass_stanton" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "mass_stanton status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_mass_biot" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "mass_biot status " STATUS-CODE " value " OUT-D
    STOP RUN.
```

Output:

```text
schmidt status +0000000000 value 1
sherwood status +0000000000 value 2
lewis status +0000000000 value 1
mass_peclet status +0000000000 value 2
damkohler status +0000000000 value 2
thiele_modulus status +0000000000 value 2
mass_stanton status +0000000000 value 1
mass_biot status +0000000000 value 2
```

**Heat transfer**

### `prandtl`

**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

- **Call:** `CALL "rm_dimensional_prandtl" USING BY VALUE CP BY VALUE MU BY VALUE K BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `COMP-2` |  | value that the call writes or reads; see the result |  |
| `mu` | `COMP-2` | Pa s | dynamic viscosity | finite, greater than 0 |
| `k` | `COMP-2` |  | value that the call writes or reads; see the result |  |

- **Result:** The prandtl value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_prandtl_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `nusselt`

**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

- **Call:** `CALL "rm_dimensional_nusselt" USING BY VALUE H BY VALUE L BY VALUE K BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `COMP-2` |  | value that the call writes or reads; see the result |  |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `k` | `COMP-2` |  | value that the call writes or reads; see the result |  |

- **Result:** The nusselt value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_nusselt_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `biot`

**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

- **Call:** `CALL "rm_dimensional_biot" USING BY VALUE H BY VALUE L BY VALUE K BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `COMP-2` |  | value that the call writes or reads; see the result |  |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `k` | `COMP-2` |  | value that the call writes or reads; see the result |  |

- **Result:** The biot value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_biot_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `peclet`

**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

- **Call:** `CALL "rm_dimensional_peclet" USING BY VALUE V BY VALUE L BY VALUE ALPHA BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `alpha` | `COMP-2` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** The peclet value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_peclet_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `stanton`

**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

- **Call:** `CALL "rm_dimensional_stanton" USING BY VALUE H BY VALUE RHO BY VALUE V BY VALUE CP BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `COMP-2` |  | value that the call writes or reads; see the result |  |
| `rho` | `COMP-2` | kg/m³ | density | finite, greater than 0 |
| `v` | `COMP-2` | m/s | flow speed | finite, greater than 0 |
| `cp` | `COMP-2` |  | value that the call writes or reads; see the result |  |

- **Result:** The stanton value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_stanton_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `fourier`

**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

- **Call:** `CALL "rm_dimensional_fourier" USING BY VALUE ALPHA BY VALUE T BY VALUE L BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `COMP-2` | m²/s | thermal diffusivity | finite, greater than 0 |
| `t` | `COMP-2` | s | elapsed time | finite, 0 or greater |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |

- **Result:** The fourier value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_fourier_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `jakob`

**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

- **Call:** `CALL "rm_dimensional_jakob" USING BY VALUE CP BY VALUE DT BY VALUE H-FG BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `COMP-2` |  | value that the call writes or reads; see the result |  |
| `dt` | `COMP-2` | K | wall temperature minus saturation temperature | finite, any sign |
| `h_fg` | `COMP-2` | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** The jakob value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_jakob_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `stefan`

**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

- **Call:** `CALL "rm_dimensional_stefan" USING BY VALUE CP BY VALUE DT BY VALUE L-F BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `COMP-2` |  | value that the call writes or reads; see the result |  |
| `dt` | `COMP-2` | K | signed temperature difference | finite, any sign |
| `l_f` | `COMP-2` | J/kg | latent heat of melting | finite, greater than 0 |

- **Result:** The stefan value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_stefan_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `graetz`

**In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

- **Call:** `CALL "rm_dimensional_graetz" USING BY VALUE V BY VALUE D BY VALUE X BY VALUE ALPHA BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `d` | `COMP-2` | m | pipe diameter | finite, greater than 0 |
| `x` | `COMP-2` | m | distance from the entrance | finite, greater than 0 |
| `alpha` | `COMP-2` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** The graetz value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_graetz_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `boiling`

**In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

- **Call:** `CALL "rm_dimensional_boiling" USING BY VALUE Q BY VALUE MASS-FLUX BY VALUE H-FG BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `COMP-2` | W/m² | heat flux at the surface | finite, 0 or greater |
| `mass_flux` | `COMP-2` |  | value that the call writes or reads; see the result |  |
| `h_fg` | `COMP-2` | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** The boiling value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_boiling_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

**Example for the group "Heat transfer":** every call has the sample value 2.0 for each input.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. GROUPEX.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCODES.
COPY RMDETAIL.
01 SAMPLE-D            COMP-2 VALUE 2.0.
01 OUT-D               COMP-2.
01 STATUS-CODE         BINARY-LONG.
PROCEDURE DIVISION.
    CALL "rm_dimensional_prandtl" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "prandtl status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_nusselt" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "nusselt status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_biot" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "biot status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_peclet" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "peclet status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_stanton" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "stanton status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_fourier" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "fourier status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_jakob" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "jakob status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_stefan" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "stefan status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_graetz" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "graetz status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_boiling" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "boiling status " STATUS-CODE " value " OUT-D
    STOP RUN.
```

Output:

```text
prandtl status +0000000000 value 2
nusselt status +0000000000 value 2
biot status +0000000000 value 2
peclet status +0000000000 value 2
stanton status +0000000000 value 0.25
fourier status +0000000000 value 1
jakob status +0000000000 value 2
stefan status +0000000000 value 2
graetz status +0000000000 value 2
boiling status +0000000000 value 0.5
```

**Motion caused by heating**

### `grashof`

**In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

- **Call:** `CALL "rm_dimensional_grashof" USING BY VALUE G BY VALUE BETA BY VALUE DT BY VALUE L BY VALUE NU BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `COMP-2` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `COMP-2` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `COMP-2` | K | signed temperature difference | finite, any sign |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `nu` | `COMP-2` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** The grashof value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_grashof_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `rayleigh`

**In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

- **Call:** `CALL "rm_dimensional_rayleigh" USING BY VALUE G BY VALUE BETA BY VALUE DT BY VALUE L BY VALUE NU BY VALUE ALPHA BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `COMP-2` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `COMP-2` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `COMP-2` | K | signed temperature difference | finite, any sign |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `nu` | `COMP-2` | m²/s | kinematic viscosity | finite, greater than 0 |
| `alpha` | `COMP-2` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** The rayleigh value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_rayleigh_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `richardson`

**In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

- **Call:** `CALL "rm_dimensional_richardson" USING BY VALUE G BY VALUE BETA BY VALUE DT BY VALUE L BY VALUE V BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `COMP-2` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `COMP-2` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `COMP-2` | K | signed temperature difference | finite, any sign |
| `l` | `COMP-2` | m | characteristic length | finite, greater than 0 |
| `v` | `COMP-2` | m/s | flow speed | finite, greater than 0 |

- **Result:** The richardson value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_richardson_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

### `eckert`

**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

- **Call:** `CALL "rm_dimensional_eckert" USING BY VALUE V BY VALUE CP BY VALUE DT BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `COMP-2` | m/s | flow speed | finite, 0 or greater |
| `cp` | `COMP-2` |  | value that the call writes or reads; see the result |  |
| `dt` | `COMP-2` | K | signed temperature difference | finite, any sign, but not 0 |

- **Result:** The eckert value (unit 1). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_eckert_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - An input breaks its listed rule, or the result overflows the chosen float type.

**Example for the group "Motion caused by heating":** every call has the sample value 2.0 for each input.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. GROUPEX.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCODES.
COPY RMDETAIL.
01 SAMPLE-D            COMP-2 VALUE 2.0.
01 OUT-D               COMP-2.
01 STATUS-CODE         BINARY-LONG.
PROCEDURE DIVISION.
    CALL "rm_dimensional_grashof" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "grashof status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_rayleigh" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "rayleigh status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_richardson" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "richardson status " STATUS-CODE " value " OUT-D
    CALL "rm_dimensional_eckert" USING BY VALUE SAMPLE-D BY VALUE SAMPLE-D BY VALUE SAMPLE-D
        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "eckert status " STATUS-CODE " value " OUT-D
    STOP RUN.
```

Output:

```text
grashof status +0000000000 value 16
rayleigh status +0000000000 value 16
richardson status +0000000000 value 4
eckert status +0000000000 value 1
```

**Matrices and groups**

### `rank`

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

- **Call:** `CALL "rm_dimensional_rank" USING BY REFERENCE VARS BY VALUE VARS-LEN BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `reference` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `vars` | 0 or greater |
| `out` | `reference` |  | value that the call writes or reads; see the result |  |

- **Result:** The rank (unit 1), from 0 to 7; the group count is the variable count minus rank. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_rank_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The variable list breaks its listed limits.

### `product_dimension`

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

- **Call:** `CALL "rm_dimensional_product_dimension" USING BY REFERENCE VARS BY VALUE VARS-LEN BY REFERENCE EXPONENTS BY VALUE EXPONENTS-LEN BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `reference` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `vars` | 0 or greater |
| `exponents` | `reference` | unit 1 | one `i64` power for each variable | every `i64` value is allowed |
| `exponents_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `exponents` | 0 or greater |
| `out` | `reference` |  | value that the call writes or reads; see the result |  |

- **Result:** The dimension of the product. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_product_dimension_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`.

### `nullspace_basis`

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

- **Call:** `CALL "rm_dimensional_nullspace_basis" USING BY REFERENCE VARS BY VALUE VARS-LEN BY REFERENCE OUT BY VALUE OUT-LEN BY REFERENCE OUT-COUNT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `reference` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `vars` | 0 or greater |
| `out` | `reference` | unit 1 | output rows of 16 `i64` entries | at least variable count minus rank rows |
| `out_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `out` | 0 or greater |
| `out_count` | `reference` |  | number of entries or characters written | set by the call |

- **Result:** The number of rows written; each row holds integer powers, with unused entries zero and the rows after them unchanged. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_nullspace_basis_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The variables are invalid, output space is short, or an exact result exceeds its integer range.

### `default_repeating`

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

- **Call:** `CALL "rm_dimensional_default_repeating" USING BY REFERENCE VARS BY VALUE VARS-LEN BY REFERENCE OUT BY VALUE OUT-LEN BY REFERENCE OUT-COUNT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `reference` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `vars` | 0 or greater |
| `out` | `reference` | unit 1 | an index buffer with at least rank entries |  |
| `out_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `out` | 0 or greater |
| `out_count` | `reference` |  | number of entries or characters written | set by the call |

- **Result:** The count written; the first independent variable indices, in input order; later entries are unchanged. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_default_repeating_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The variables are invalid or output space is short.

### `repeating_by_preference`

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

- **Call:** `CALL "rm_dimensional_repeating_by_preference" USING BY REFERENCE VARS BY VALUE VARS-LEN BY REFERENCE ORDER BY VALUE ORDER-LEN BY REFERENCE OUT BY VALUE OUT-LEN BY REFERENCE OUT-COUNT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `reference` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `vars` | 0 or greater |
| `order` | `reference` | unit 1 | every variable index exactly once, in preference order |  |
| `order_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `order` | 0 or greater |
| `out` | `reference` | unit 1 | an index buffer with at least rank entries |  |
| `out_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `out` | 0 or greater |
| `out_count` | `reference` |  | number of entries or characters written | set by the call |

- **Result:** The count written; independent variable indices in preference order, with later entries unchanged. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_repeating_by_preference_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The variables are invalid, order is not a permutation, or output space is short.

### `is_repeating_set`

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

- **Call:** `CALL "rm_dimensional_is_repeating_set" USING BY REFERENCE VARS BY VALUE VARS-LEN BY REFERENCE REPEATING BY VALUE REPEATING-LEN BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `reference` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `vars` | 0 or greater |
| `repeating` | `reference` | unit 1 | distinct indices, each less than the variable count |  |
| `repeating_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `repeating` | 0 or greater |
| `out` | `reference` |  | value that the call writes or reads; see the result |  |

- **Result:** True for an independent set of rank variables; false for dependent sets or a wrong count. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_is_repeating_set_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The variables are invalid or an index is repeated or outside the variable list.

### `pi_groups`

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

- **Call:** `CALL "rm_dimensional_pi_groups" USING BY REFERENCE VARS BY VALUE VARS-LEN BY REFERENCE REPEATING BY VALUE REPEATING-LEN BY REFERENCE OUT BY VALUE OUT-LEN BY REFERENCE OUT-COUNT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `reference` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `vars_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `vars` | 0 or greater |
| `repeating` | `reference` | unit 1 | rank distinct valid variable indices | their dimensions must be independent |
| `repeating_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `repeating` | 0 or greater |
| `out` | `reference` | unit 1 | rows of 16 rational powers | at least variable count minus rank rows |
| `out_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `out` | 0 or greater |
| `out_count` | `reference` |  | number of entries or characters written | set by the call |

- **Result:** The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and the rows after them unchanged. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_pi_groups_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range.

### `pi_value`

**In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

- **Call:** `CALL "rm_dimensional_pi_value" USING BY REFERENCE GROUP BY VALUE GROUP-LEN BY REFERENCE VALUES BY VALUE VALUES-LEN BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `group` | `reference` | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
| `group_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `group` | 0 or greater |
| `values` | `reference` | coherent units matching the group | one finite, positive value for each power |  |
| `values_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `values` | 0 or greater |
| `out` | `reference` |  | value that the call writes or reads; see the result |  |

- **Result:** The group value (unit 1 for powers that cancel the input dimensions). The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_pi_value_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows.

### `prototype_value`

**In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

- **Call:** `CALL "rm_dimensional_prototype_value" USING BY REFERENCE GROUP BY VALUE GROUP-LEN BY REFERENCE MODEL BY VALUE MODEL-LEN BY REFERENCE PROTOTYPE BY VALUE PROTOTYPE-LEN BY VALUE UNKNOWN BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `group` | `reference` | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
| `group_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `group` | 0 or greater |
| `model` | `reference` | coherent units | one finite, positive measurement per power |  |
| `model_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `model` | 0 or greater |
| `prototype` | `reference` | same coherent units | one finite, positive measurement per power, including a positive placeholder at the unknown position |  |
| `prototype_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `prototype` | 0 or greater |
| `unknown` | `BINARY-DOUBLE UNSIGNED` | unit 1 | a valid group index whose power is 1 or -1 |  |
| `out` | `reference` |  | value that the call writes or reads; see the result |  |

- **Result:** The unknown prototype measurement, in the same unit as that model entry. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_prototype_value_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The group, model, prototype or unknown breaks its listed rules, or the result overflows.

**Dimension text and definitions**

### `format_dimension`

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

- **Call:** `CALL "rm_dimensional_format_dimension" USING BY REFERENCE D BY REFERENCE BUF BY VALUE BUF-LEN BY REFERENCE TEXT-LEN BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `reference` | unit 1 | any dimension with `i32` exponents |  |
| `buf` | `reference` | bytes | a writable buffer large enough for the complete UTF-8 text |  |
| `buf_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `buf` | 0 or greater |
| `text_len` | `reference` |  | number of entries of `text` | 0 or greater |

- **Result:** Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_format_dimension_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The buffer is too short.

### `parse_dimension`

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

- **Call:** `CALL "rm_dimensional_parse_dimension" USING BY REFERENCE TEXT BY VALUE TEXT-LEN BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | `reference` | no physical units | `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^` | `Theta` also means `Θ`; separators are spaces, `*` or `·` |
| `text_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `text` | 0 or greater |
| `out` | `reference` |  | value that the call writes or reads; see the result |  |

- **Result:** The parsed dimension; repeated symbols have their powers added. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_parse_dimension_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`.

### `catalog`

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

- **Call:** `CALL "rm_dimensional_catalog" USING BY VALUE INDEX BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index` | `BINARY-DOUBLE UNSIGNED` |  | value that the call writes or reads; see the result |  |
| `out` | `reference` |  | value that the call writes or reads; see the result |  |

- **Result:** A borrowed list of 23 named definitions, including factor dimensions and powers; Reynolds has two calculation forms. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_catalog_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - Never.

### `find`

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

- **Call:** `CALL "rm_dimensional_find" USING BY REFERENCE SYMBOL BY VALUE SYMBOL-LEN BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `symbol` | `reference` | text, no physical units | an exact catalog symbol such as `Re` | case and spaces matter |
| `symbol_len` | `BINARY-DOUBLE UNSIGNED` |  | number of entries of `symbol` | 0 or greater |
| `out` | `reference` |  | value that the call writes or reads; see the result |  |

- **Result:** A borrowed definition with its name, calculation function and factors. The call returns the status code in `STATUS-CODE`; 0 is success. The `f32` form is `rm_dimensional_find_f32` with `COMP-1` items.
- **Errors:**
  - Status other than 0: an input breaks its limit, or the result does not fit the number type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names the input. Correct it: give a value inside the limits.
  - The symbol is not in the catalog.

<!-- functions:end -->

## Dimension, rational and catalog functions

These calls take and give the records of the copybooks `RMDIM`, `RMRATIONAL` and `RMECHELON`. Each call returns the status code in `STATUS-CODE`; 0 is success. The tests in `cobol/tests/api.cob` call them.

### `dimension_product`

**In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

- **Call:** `CALL "rm_dimensional_dimension_product" USING BY REFERENCE DIM-A BY REFERENCE DIM-B BY REFERENCE DIM-OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Result:** `DIM-OUT` (copybook `RMDIM`) holds the sum of the exponents of `DIM-A` and `DIM-B`. An exponent that overflows gives a status other than 0.

### `dimension_quotient`

**In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

- **Call:** `CALL "rm_dimensional_dimension_quotient" USING BY REFERENCE DIM-A BY REFERENCE DIM-B BY REFERENCE DIM-OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Result:** `DIM-OUT` holds the exponents of `DIM-A` minus those of `DIM-B`.

### `dimension_power`

**In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

- **Call:** `CALL "rm_dimensional_dimension_power" USING BY REFERENCE DIM-A BY VALUE K BY REFERENCE DIM-OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Result:** `DIM-OUT` holds the exponents of `DIM-A` times the integer `K` (`BINARY-LONG`).

### `rational_new`

**In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

- **Call:** `CALL "rm_dimensional_rational_new" USING BY VALUE NUM BY VALUE DEN BY REFERENCE RAT-OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Result:** `RAT-OUT` (copybook `RMRATIONAL`) holds the reduced fraction; `DEN` must not be 0.

### `rational_checked_add`, `rational_checked_sub`, `rational_checked_mul`, `rational_checked_div`

- **Call:** `CALL "rm_dimensional_rational_checked_add" USING BY REFERENCE RAT-A BY REFERENCE RAT-B BY REFERENCE RAT-OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Call:** `CALL "rm_dimensional_rational_checked_sub" USING BY REFERENCE RAT-A BY REFERENCE RAT-B BY REFERENCE RAT-OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Call:** `CALL "rm_dimensional_rational_checked_mul" USING BY REFERENCE RAT-A BY REFERENCE RAT-B BY REFERENCE RAT-OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Call:** `CALL "rm_dimensional_rational_checked_div" USING BY REFERENCE RAT-A BY REFERENCE RAT-B BY REFERENCE RAT-OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Result:** `RAT-OUT` holds the result. An overflow, or a division by a zero fraction, gives a status other than 0.

### `rational_checked_neg`

**In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

- **Call:** `CALL "rm_dimensional_rational_checked_neg" USING BY REFERENCE RAT-A BY REFERENCE RAT-OUT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Result:** `RAT-OUT` holds the negated fraction; an overflow gives a status other than 0.

### `echelon_form`

- **Call:** `CALL "rm_dimensional_echelon_form" USING BY REFERENCE VARS BY VALUE VARS-LEN BY REFERENCE RM-ECHELON BY REFERENCE RM-DETAIL RETURNING STATUS-CODE`
- **Result:** `RM-ECHELON` (copybook `RMECHELON`) holds the rational rows, the pivots, `RM-E-RANK` and `RM-E-VARIABLES`.

### `catalog_len`

- **Call:** `CALL "rm_dimensional_catalog_len" RETURNING CATALOG-LEN`
- **Result:** The number of entries of the catalog, in a `BINARY-DOUBLE UNSIGNED` item. There is no status code.

### `version`

- **Call:** `CALL "rm_dimensional_version" RETURNING VERSION-PTR`
- **Result:** A `POINTER` to the version text, ended by a null byte. There is no status code.

## Functions with arrays

Four C functions take arrays: `rm_dimensional_pi_value`, `rm_dimensional_prototype_value`,
`rm_dimensional_product_dimension` and `rm_dimensional_repeating_by_preference`. Pass each table
BY REFERENCE and each length BY VALUE as an unsigned 64-bit item (`BINARY-DOUBLE UNSIGNED`). A group
power is a `BINARY-DOUBLE` numerator and denominator pair (`RMRATIONAL.cpy`); a variable is seven
`BINARY-LONG` exponents (`RMDIM.cpy`). The result is a status code. A bad input gives a status, never
a stop: `RM-D-FIELD` of `RMDETAIL.cpy` names the argument. The functions have no unit; the group is
dimensionless. `pi_value` fails with `NoValue` when the result overflows. COBOL offers the `f32`
forms only through a call by a name that the compiler links at build time: see `cobol/tests/replay.cob`.

`cobol/examples/pigroup.cob` writes the Reynolds group as the halves 2 2 2 -2 and prints:

```text
status +0000000000 pi 74715.56886227545
status +0000000769 field values
```

## Measured inputs

A measured call takes a value and a standard deviation for each input, in the order of the
plain call. Include `RMUNC.cpy` in `WORKING-STORAGE` and `RMUNCALL.cpy` at the end of the
procedure division. The copybook `RMUNCALL.cpy` has one `-U` paragraph for each named number,
for example `REYNOLDS-U` and `SCHMIDT-U`. The paragraph passes the arrays `UNC-VALUES` and
`UNC-SDS` by reference to the C function `rm_dimensional_<name>_propagate`.

| Plain call | Measured call |
| --- | --- |
| `CALL "rm_dimensional_schmidt"` with values by value | `PERFORM SCHMIDT-U` with `UNC-VALUE(i)` and `UNC-SD(i)` set |
| result in `OUT-D` | `UNC-OUT-VALUE` (same bits), `UNC-OUT-SD`, `UNC-GRAD(i)`, `UNC-NOTE` |
| status in `RETURNING` | status in `UNC-STATUS` |

An exact input has deviation 0. Set `UNC-USE-CORR` to 1 and fill `UNC-CORR` (n by n, row-major)
for correlated inputs; with 0 the inputs are independent. A negative, infinite or NaN deviation
gives kind 6 and `RM-D-FIELD` is `std_dev`. A plain error keeps its plain code.

### Reading a note

After a successful call, `PERFORM NOTE-TEXT-U` writes the note to `UNC-TEXT`: `none`, or
`near_limit: ` and the name of the input whose two-standard-deviation interval leaves its range.
The value and the standard deviation are still valid. `UNC-NOTE-KIND` and `UNC-NOTE-INPUT`
hold the kind and the one-based input position. When a result jumps within the interval the call
fails with kind 8 and writes nothing. See `cobol/examples/notes.cob`.

The plain calls do not change: plain calls do not change their names, types, errors or results,
and a program that does not include the two copybooks needs nothing new.

## Release notes

**0.1.2** (2026-12-14)

- This page has a section for each function of the page of functions that this language has.
- Each section gives the call, the inputs with units and limits, the result and the errors.

Read the [full change log](https://github.com/ricemath/ricemath-dimensional/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-dimensional/issues).

## Technical notes

### Tests

The tests `cobol/tests/arrays.cob` replay data files of the folder `tests/` for the four functions.
They are part of `tools/gate.sh`, with `cobol/tests/run.sh`. The scripts need `cobc` 3.2 or later.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
