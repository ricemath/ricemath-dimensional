# dimensional, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

<!-- package: in preparation -->
The Kotlin package is in preparation. A Kotlin program on a desktop or a server with Java 22 or later can call the Java classes of this library now. It does not run on Android.

Use the page [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) now.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<!-- functions: begin (written by tools/gen_kotlin.py, do not edit) -->
## Function table

| Function | Inputs with units | Result with unit | Forms |
| --- | --- | --- | --- |
| `reynolds` | rho (kg/m³), v (m/s), l (m), mu (Pa s) | The reynolds value (unit 1) | Double, Float, Measured, arrays and correlation |
| `reynoldsKinematic` | v (m/s), l (m), nu (m²/s) | The reynolds kinematic value (unit 1) | Double, Float, Measured, arrays and correlation |
| `mach` | v (m/s), c (m/s) | The mach value (unit 1) | Double, Float, Measured, arrays and correlation |
| `froude` | v (m/s), g (m/s²), l (m) | The froude value (unit 1) | Double, Float, Measured, arrays and correlation |
| `euler` | dp (Pa), rho (kg/m³), v (m/s) | The euler value (unit 1) | Double, Float, Measured, arrays and correlation |
| `strouhal` | f (Hz), l (m), v (m/s) | The strouhal value (unit 1) | Double, Float, Measured, arrays and correlation |
| `knudsen` | lambda (m), l (m) | The knudsen value (unit 1) | Double, Float, Measured, arrays and correlation |
| `weber` | rho (kg/m³), v (m/s), l (m), sigma (N/m) | The weber value (unit 1) | Double, Float, Measured, arrays and correlation |
| `capillary` | mu (Pa s), v (m/s), sigma (N/m) | The capillary value (unit 1) | Double, Float, Measured, arrays and correlation |
| `bond` | drho (kg/m³), g (m/s²), l (m), sigma (N/m) | The bond value (unit 1) | Double, Float, Measured, arrays and correlation |
| `prandtl` | cp, mu (Pa s), k | The prandtl value (unit 1) | Double, Float, Measured, arrays and correlation |
| `nusselt` | h, l (m), k | The nusselt value (unit 1) | Double, Float, Measured, arrays and correlation |
| `biot` | h, l (m), k | The biot value (unit 1) | Double, Float, Measured, arrays and correlation |
| `peclet` | v (m/s), l (m), alpha (m²/s) | The peclet value (unit 1) | Double, Float, Measured, arrays and correlation |
| `stanton` | h, rho (kg/m³), v (m/s), cp | The stanton value (unit 1) | Double, Float, Measured, arrays and correlation |
| `fourier` | alpha (m²/s), t (s), l (m) | The fourier value (unit 1) | Double, Float, Measured, arrays and correlation |
| `schmidt` | nu (m²/s), d (m²/s) | The schmidt value (unit 1) | Double, Float, Measured, arrays and correlation |
| `sherwood` | hm (m/s), l (m), d (m²/s) | The sherwood value (unit 1) | Double, Float, Measured, arrays and correlation |
| `lewis` | alpha (m²/s), d (m²/s) | The lewis value (unit 1) | Double, Float, Measured, arrays and correlation |
| `massPeclet` | v (m/s), l (m), d (m²/s) | The mass peclet value (unit 1) | Double, Float, Measured, arrays and correlation |
| `grashof` | g (m/s²), beta (1/K), dt (K), l (m), nu (m²/s) | The grashof value (unit 1) | Double, Float, Measured, arrays and correlation |
| `rayleigh` | g (m/s²), beta (1/K), dt (K), l (m), nu (m²/s), alpha (m²/s) | The rayleigh value (unit 1) | Double, Float, Measured, arrays and correlation |
| `richardson` | g (m/s²), beta (1/K), dt (K), l (m), v (m/s) | The richardson value (unit 1) | Double, Float, Measured, arrays and correlation |
| `eckert` | v (m/s), cp, dt (K) | The eckert value (unit 1) | Double, Float, Measured, arrays and correlation |
| `archimedes` | rho (kg/m³), drho (kg/m³), g (m/s²), l (m), mu (Pa s) | The archimedes value (unit 1) | Double, Float, Measured, arrays and correlation |
| `galilei` | g (m/s²), l (m), nu (m²/s) | The galilei value (unit 1) | Double, Float, Measured, arrays and correlation |
| `morton` | g (m/s²), mu (Pa s), drho (kg/m³), rho (kg/m³), sigma (N/m) | The morton value (unit 1) | Double, Float, Measured, arrays and correlation |
| `ohnesorge` | mu (Pa s), rho (kg/m³), sigma (N/m), l (m) | The ohnesorge value (unit 1) | Double, Float, Measured, arrays and correlation |
| `dean` | rho (kg/m³), v (m/s), d (m), mu (Pa s), dc (m) | The dean value (unit 1) | Double, Float, Measured, arrays and correlation |
| `rossby` | v (m/s), f (rad/s), l (m) | The rossby value (unit 1) | Double, Float, Measured, arrays and correlation |
| `ekman` | nu (m²/s), f (rad/s), l (m) | The ekman value (unit 1) | Double, Float, Measured, arrays and correlation |
| `cauchy` | rho (kg/m³), v (m/s), kBulk (Pa) | The cauchy value (unit 1) | Double, Float, Measured, arrays and correlation |
| `stokesNumber` | tau (s), v (m/s), l (m) | The stokes number value (unit 1) | Double, Float, Measured, arrays and correlation |
| `hartmann` | b (T), l (m), sigmaE (S/m), mu (Pa s) | The hartmann value (unit 1) | Double, Float, Measured, arrays and correlation |
| `jakob` | cp, dt (K), hFg (J/kg) | The jakob value (unit 1) | Double, Float, Measured, arrays and correlation |
| `stefan` | cp, dt (K), lF (J/kg) | The stefan value (unit 1) | Double, Float, Measured, arrays and correlation |
| `graetz` | v (m/s), d (m), x (m), alpha (m²/s) | The graetz value (unit 1) | Double, Float, Measured, arrays and correlation |
| `boiling` | q (W/m²), massFlux, hFg (J/kg) | The boiling value (unit 1) | Double, Float, Measured, arrays and correlation |
| `damkohler` | k (1/s), l (m), v (m/s) | The damkohler value (unit 1) | Double, Float, Measured, arrays and correlation |
| `thieleModulus` | l (m), k (1/s), d (m²/s) | The thiele modulus value (unit 1) | Double, Float, Measured, arrays and correlation |
| `massStanton` | hm (m/s), v (m/s) | The mass stanton value (unit 1) | Double, Float, Measured, arrays and correlation |
| `massBiot` | hm (m/s), l (m), d (m²/s) | The mass biot value (unit 1) | Double, Float, Measured, arrays and correlation |
| `echelonForm` | vars | the reduced matrix | Array<Dimension> |
| `rank` | vars | the rank | Array<Dimension> |
| `productDimension` | vars, exponents | the dimension of the product | Array<Dimension> |
| `nullspaceBasis` | vars | one list of powers for each basis vector, each with one power for every variable | Array<Dimension> |
| `defaultRepeating` | vars | the positions of the chosen variables | Array<Dimension> |
| `repeatingByPreference` | vars, order | the positions of the chosen variables | Array<Dimension> |
| `isRepeatingSet` | vars, repeating | true when the chosen variables are independent and cancel the units of the others | Array<Dimension> |
| `piGroups` | vars, repeating | one group for each pi group, each with one power for every variable | Array<Dimension> |
| `piValue` | group, values | the value of the group | Array<Rational> |
| `prototypeValue` | group, model, prototype, unknown | the value of the unknown | Array<Rational> |
| `dimensionProduct` | a, b | the dimension of the product | Dimension |
| `dimensionQuotient` | a, b | the dimension of the quotient | Dimension |
| `dimensionPower` | a, k | the dimension of the power | Dimension |
| `rationalNew` | num, den | the fraction | Long |
| `rationalCheckedAdd` | a, b | the sum | Rational |
| `rationalCheckedSub` | a, b | the difference | Rational |
| `rationalCheckedMul` | a, b | the product | Rational |
| `rationalCheckedDiv` | a, b | the quotient | Rational |
| `rationalCheckedNeg` | a | the negative of the fraction | Rational |
| `formatDimension` | dimension | the text | Dimension |
| `parseDimension` | text | the dimension | String |
| `find` | symbol | the entry of the catalog | String |
| `catalog` | index | the entry | Int |
| `catalogLen` | none | the count | one form |
| `version` | none | the version text | one form |

## Functions that Kotlin does not have

| C function | Reason |
| --- | --- |
| `rm_dimensional_error_kind` | the package turns each status code into DimensionalException with a kind |
| `rm_dimensional_error_kind_name` | the package turns each status code into DimensionalException with a kind |
| `rm_dimensional_note_text` | a note is a Warning value with a kind and the position of the input |
| `rm_dimensional_reynolds_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_reynolds_kinematic_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_mach_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_froude_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_euler_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_strouhal_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_knudsen_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_weber_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_capillary_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_bond_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_prandtl_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_nusselt_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_biot_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_peclet_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_stanton_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_fourier_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_schmidt_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_sherwood_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_lewis_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_mass_peclet_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_grashof_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_rayleigh_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_richardson_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_eckert_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_archimedes_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_galilei_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_morton_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_ohnesorge_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_dean_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_rossby_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_ekman_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_cauchy_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_stokes_number_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_hartmann_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_jakob_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_stefan_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_graetz_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_boiling_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_damkohler_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_thiele_modulus_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_mass_stanton_f32_u` | Java has no single precision call with measured inputs; use the double call |
| `rm_dimensional_mass_biot_f32_u` | Java has no single precision call with measured inputs; use the double call |

## Functions

### reynolds

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The reynolds value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### reynoldsKinematic

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The reynolds kinematic value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### mach

**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `c` (m/s): speed of sound; finite, greater than 0.

**Result:** The mach value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### froude

**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The froude value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### euler

**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

**Inputs:**

- `dp` (Pa): signed pressure difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The euler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### strouhal

**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

**Inputs:**

- `f` (Hz): frequency; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The strouhal value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### knudsen

**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

**Inputs:**

- `lambda` (m): mean distance between molecular collisions; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The knudsen value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### weber

**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The weber value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### capillary

**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The capillary value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### bond

**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

**Inputs:**

- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The bond value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### archimedes

**In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The archimedes value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### galilei

**In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The galilei value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### morton

**In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The morton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### ohnesorge

**In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ohnesorge value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### dean

**In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `dc` (m): coil diameter; finite, greater than 0.

**Result:** The dean value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### rossby

**In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The rossby value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### ekman

**In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ekman value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### cauchy

**In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `k_bulk` (Pa): bulk modulus; finite, greater than 0.

**Result:** The cauchy value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### stokesNumber

**In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

**Inputs:**

- `tau` (s): particle relaxation time; finite, 0 or greater.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The stokes number value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### hartmann

**In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

**Inputs:**

- `b` (T): magnetic flux density; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma_e` (S/m): electrical conductivity; finite, 0 or greater.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The hartmann value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### schmidt

**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The schmidt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### sherwood

**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The sherwood value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### lewis

**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The lewis value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### massPeclet

**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The mass peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### damkohler

**In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

**Inputs:**

- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The damkohler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### thieleModulus

**In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

**Inputs:**

- `l` (m): characteristic length; finite, 0 or greater.
- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `d` (m²/s): effective diffusivity inside the material; finite, greater than 0.

**Result:** The thiele modulus value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### massStanton

**In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The mass stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### massBiot

**In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): diffusivity inside the solid; finite, greater than 0.

**Result:** The mass biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### prandtl

**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity; finite, greater than 0.

**Result:** The prandtl value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### nusselt

**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the fluid; finite, greater than 0.

**Result:** The nusselt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### biot

**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the solid; finite, greater than 0.

**Result:** The biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### peclet

**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### stanton

**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.

**Result:** The stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### fourier

**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `t` (s): elapsed time; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The fourier value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### jakob

**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): wall temperature minus saturation temperature; finite, any sign.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The jakob value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### stefan

**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign.
- `l_f` (J/kg): latent heat of melting; finite, greater than 0.

**Result:** The stefan value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### graetz

**In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `x` (m): distance from the entrance; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The graetz value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### boiling

**In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

**Inputs:**

- `q` (W/m²): heat flux at the surface; finite, 0 or greater.
- `mass_flux` (kg/(m² s)): mass flow per area; finite, greater than 0.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The boiling value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### grashof

**In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The grashof value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### rayleigh

**In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The rayleigh value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### richardson

**In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The richardson value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### eckert

**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign, but not 0.

**Result:** The eckert value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### rank

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

**Inputs:** - `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.

**Result:** The rank (unit 1), from 0 to 7; the group count is the variable count minus rank.

**It fails when:** The variable list breaks its listed limits.

### productDimension

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `exponents` (unit 1): one `i64` power for each variable; every `i64` value is allowed.

**Result:** The dimension of the product.

**It fails when:** The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`.

### nullspaceBasis

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `out` (unit 1): output rows of 16 `i64` entries; at least variable count minus rank rows.

**Result:** The number of rows written; each row holds integer powers, with unused entries zero and later rows unchanged.

**It fails when:** The variables are invalid, output space is short, or an exact result exceeds its integer range.

### defaultRepeating

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `out` (unit 1): an index buffer with at least rank entries.

**Result:** The count written; the first independent variable indices, in input order; later entries are unchanged.

**It fails when:** The variables are invalid or output space is short.

### repeatingByPreference

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `order` (unit 1): every variable index exactly once, in preference order.
- `out` (unit 1): an index buffer with at least rank entries.

**Result:** The count written; independent variable indices in preference order, with later entries unchanged.

**It fails when:** The variables are invalid, order is not a permutation, or output space is short.

### isRepeatingSet

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `repeating` (unit 1): distinct indices, each less than the variable count.

**Result:** True for an independent set of rank variables; false for dependent sets or a wrong count.

**It fails when:** The variables are invalid or an index is repeated or outside the variable list.

### piGroups

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `repeating` (unit 1): rank distinct valid variable indices; their dimensions must be independent.
- `out` (unit 1): rows of 16 rational powers; at least variable count minus rank rows.

**Result:** The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and later rows unchanged.

**It fails when:** The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range.

### piValue

**In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

**Inputs:**

- `group` (unit 1): 1 to 16 rational powers; reduced denominators 1 or 2, with powers from -16 to 16.
- `values` (coherent units matching the group): one finite, positive value for each power.

**Result:** The group value (unit 1 for powers that cancel the input dimensions).

**It fails when:** The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows.

### prototypeValue

**In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

**Inputs:**

- `group` (unit 1): 1 to 16 rational powers; reduced denominators 1 or 2, with powers from -16 to 16.
- `model` (coherent units): one finite, positive measurement per power.
- `prototype` (same coherent units): one finite, positive measurement per power, including a positive placeholder at the unknown position.
- `unknown` (unit 1): a valid group index whose power is 1 or -1.

**Result:** The unknown prototype measurement, in the same unit as that model entry.

**It fails when:** The group, model, prototype or unknown breaks its listed rules, or the result overflows.

### formatDimension

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

**Inputs:**

- `d` (unit 1): any dimension with `i32` exponents.
- `buf` (bytes): a writable buffer large enough for the complete UTF-8 text.

**Result:** Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units.

**It fails when:** The buffer is too short.

### parseDimension

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

**Inputs:** - `text` (no physical units): `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^`; `Theta` also means `Θ`; separators are spaces, `*` or `·`.

**Result:** The parsed dimension; repeated symbols have their powers added.

**It fails when:** The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`.

### catalog

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

**Inputs:** - None.

**Result:** A borrowed list of 23 named definitions, including factor dimensions and powers; Reynolds has two calculation forms.

**It fails when:** Never.

### find

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

**Inputs:** - `symbol` (text, no physical units): an exact catalog symbol such as `Re`; case and spaces matter.

**Result:** A borrowed definition with its name, calculation function and factors.

**It fails when:** The symbol is not in the catalog.

<!-- functions: end -->