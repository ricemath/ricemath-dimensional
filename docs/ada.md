# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

`ada/` is the Ada 2022 port of the Rust crate. The Alire crate is `ricemath_dimensional`. It finds combinations of measurements whose units cancel, and it calculates named dimensionless numbers such as the Reynolds number. All example numbers are test numbers, not fluid or material property data.

## What the library does

The library works with the seven base dimensions: mass, length, time, current, temperature, amount and luminous intensity. It does these jobs:

- It calculates named dimensionless numbers from values in coherent SI units.
- It finds the rank of a set of dimensions, and the combinations whose units cancel.
- It chooses repeating variables and gives the powers of each pi group.
- It writes and reads dimensions as text, for example `M L^-1 T^-2`.
- It lists the named numbers and finds one by its symbol.

## Install

The library is not in the Alire index yet. Use a copy of this repository:

1. Copy the repository: `git clone https://github.com/ricemath/ricemath-dimensional`.
2. With Alire, add the crate `ricemath_dimensional` from the copy. In your crate, run this command with the path of the copy:

```sh
alr with ricemath_dimensional --use=<path of the copy>/ada
```

Or add the project file `ada/ricemath_dimensional.gpr` of the copy to your own project file and build with `gprbuild`:

```ada
with "path/to/ricemath-dimensional/ada/ricemath_dimensional.gpr";
```

Use GNAT with Ada 2022 support (`-gnat2022`). The library has no dependency.

## Use

The named-number packages are generic. Instantiate one with `Float` or `Long_Float`. The exact packages (`Matrix`, `Nullspace`, `Pi`, `Notation` and `Catalog`) are not generic.

An error is a value, not an exception. Each function gives a record with a `Boolean` field `Ok`. When `Ok` is true, read `Value`. When `Ok` is false, read the error (`Fault` or `Err`) and call `Message` for its text. There are two kinds of error:

| Kind | Text from `Message` | Meaning |
|---|---|---|
| `Invalid_Input` | `invalid input {name}: {reason}` | An argument breaks its rule. The error names the first such argument. |
| `No_Value` | `no value: {reason}` | The inputs are valid, but the result does not fit the type. |

Units are coherent SI units. Named numbers have unit 1. Rational powers, ranks and indexes have no unit. Dimension lists hold 1 to 16 dimensions, and each base exponent is from -16 to 16. Indexes start at 0.

## Functions

Each function has the same description as the other language pages.

### Reynolds

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The reynolds value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Reynolds (Rho, V, L, Mu : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Flow` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Flow_Long is new Ricemath_Dimensional.Flow (Long_Float);
R : constant Flow_Long.Result := Flow_Long.Reynolds (1.5, 2.0, 2.5, 3.0);
```

### Reynolds_Kinematic

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The reynolds kinematic value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Reynolds_Kinematic (V, L, Nu : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Flow` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Flow_Long is new Ricemath_Dimensional.Flow (Long_Float);
R : constant Flow_Long.Result := Flow_Long.Reynolds_Kinematic (1.5, 2.0, 2.5);
```

### Mach

**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `c` (m/s): speed of sound; finite, greater than 0.

**Result:** The mach value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Mach (V, C : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Flow` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Flow_Long is new Ricemath_Dimensional.Flow (Long_Float);
R : constant Flow_Long.Result := Flow_Long.Mach (1.5, 2.0);
```

### Froude

**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The froude value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

**Ada call:**

```ada
function Froude (V, G, L : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Flow` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Flow_Long is new Ricemath_Dimensional.Flow (Long_Float);
R : constant Flow_Long.Result := Flow_Long.Froude (1.5, 2.0, 2.5);
```

### Euler

**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

**Inputs:**

- `dp` (Pa): signed pressure difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The euler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

## Forces and motion

**Ada call:**

```ada
function Euler (Dp, Rho, V : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Flow` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Flow_Long is new Ricemath_Dimensional.Flow (Long_Float);
R : constant Flow_Long.Result := Flow_Long.Euler (1.5, 2.0, 2.5);
```

### Strouhal

**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

**Inputs:**

- `f` (Hz): frequency; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The strouhal value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Strouhal (F, L, V : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Strouhal (1.5, 2.0, 2.5);
```

### Knudsen

**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

**Inputs:**

- `lambda` (m): mean distance between molecular collisions; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The knudsen value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Knudsen (Lambda, L : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Knudsen (1.5, 2.0);
```

### Weber

**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The weber value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Weber (Rho, V, L, Sigma : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Weber (1.5, 2.0, 2.5, 3.0);
```

### Capillary

**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The capillary value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Capillary (Mu, V, Sigma : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Capillary (1.5, 2.0, 2.5);
```

### Bond

**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

**Inputs:**

- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The bond value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Bond (Drho, G, L, Sigma : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Bond (1.5, 2.0, 2.5, 3.0);
```

### Archimedes

**In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The archimedes value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Archimedes (Rho, Drho, G, L, Mu : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Archimedes (1.5, 2.0, 2.5, 3.0, 3.5);
```

### Galilei

**In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The galilei value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Galilei (G, L, Nu : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Galilei (1.5, 2.0, 2.5);
```

### Morton

**In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The morton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Morton (G, Mu, Drho, Rho, Sigma : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Morton (1.5, 2.0, 2.5, 3.0, 3.5);
```

### Ohnesorge

**In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ohnesorge value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

**Ada call:**

```ada
function Ohnesorge (Mu, Rho, Sigma, L : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Ohnesorge (1.5, 2.0, 2.5, 3.0);
```

### Dean

**In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `dc` (m): coil diameter; finite, greater than 0.

**Result:** The dean value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

**Ada call:**

```ada
function Dean (Rho, V, D, Mu, Dc : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Dean (1.5, 2.0, 2.5, 3.0, 3.5);
```

### Rossby

**In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The rossby value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Rossby (V, F, L : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Rossby (1.5, 2.0, 2.5);
```

### Ekman

**In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ekman value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Ekman (Nu, F, L : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Ekman (1.5, 2.0, 2.5);
```

### Cauchy

**In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `k_bulk` (Pa): bulk modulus; finite, greater than 0.

**Result:** The cauchy value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Cauchy (Rho, V, K_Bulk : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Cauchy (1.5, 2.0, 2.5);
```

### Stokes_Number

**In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

**Inputs:**

- `tau` (s): particle relaxation time; finite, 0 or greater.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The stokes number value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Stokes_Number (Tau, V, L : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Stokes_Number (1.5, 2.0, 2.5);
```

### Hartmann

**In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

**Inputs:**

- `b` (T): magnetic flux density; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma_e` (S/m): electrical conductivity; finite, 0 or greater.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The hartmann value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

## Substance transfer and reaction

**Ada call:**

```ada
function Hartmann (B, L, Sigma_E, Mu : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Forces` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Forces_Long is new Ricemath_Dimensional.Forces (Long_Float);
R : constant Forces_Long.Result := Forces_Long.Hartmann (1.5, 2.0, 2.5, 3.0);
```

### Schmidt

**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The schmidt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Schmidt (Nu, D : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Mass_Transfer` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Mass_Transfer_Long is new Ricemath_Dimensional.Mass_Transfer (Long_Float);
R : constant Mass_Transfer_Long.Result := Mass_Transfer_Long.Schmidt (1.5, 2.0);
```

### Sherwood

**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The sherwood value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Sherwood (Hm, L, D : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Mass_Transfer` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Mass_Transfer_Long is new Ricemath_Dimensional.Mass_Transfer (Long_Float);
R : constant Mass_Transfer_Long.Result := Mass_Transfer_Long.Sherwood (1.5, 2.0, 2.5);
```

### Lewis

**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The lewis value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Lewis (Alpha, D : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Mass_Transfer` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Mass_Transfer_Long is new Ricemath_Dimensional.Mass_Transfer (Long_Float);
R : constant Mass_Transfer_Long.Result := Mass_Transfer_Long.Lewis (1.5, 2.0);
```

### Mass_Peclet

**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The mass peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Mass_Peclet (V, L, D : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Mass_Transfer` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Mass_Transfer_Long is new Ricemath_Dimensional.Mass_Transfer (Long_Float);
R : constant Mass_Transfer_Long.Result := Mass_Transfer_Long.Mass_Peclet (1.5, 2.0, 2.5);
```

### Damkohler

**In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

**Inputs:**

- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The damkohler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Damkohler (K, L, V : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Mass_Transfer` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Mass_Transfer_Long is new Ricemath_Dimensional.Mass_Transfer (Long_Float);
R : constant Mass_Transfer_Long.Result := Mass_Transfer_Long.Damkohler (1.5, 2.0, 2.5);
```

### Thiele_Modulus

**In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

**Inputs:**

- `l` (m): characteristic length; finite, 0 or greater.
- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `d` (m²/s): effective diffusivity inside the material; finite, greater than 0.

**Result:** The thiele modulus value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

**Ada call:**

```ada
function Thiele_Modulus (L, K, D : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Mass_Transfer` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Mass_Transfer_Long is new Ricemath_Dimensional.Mass_Transfer (Long_Float);
R : constant Mass_Transfer_Long.Result := Mass_Transfer_Long.Thiele_Modulus (1.5, 2.0, 2.5);
```

### Mass_Stanton

**In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The mass stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Mass_Stanton (Hm, V : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Mass_Transfer` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Mass_Transfer_Long is new Ricemath_Dimensional.Mass_Transfer (Long_Float);
R : constant Mass_Transfer_Long.Result := Mass_Transfer_Long.Mass_Stanton (1.5, 2.0);
```

### Mass_Biot

**In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): diffusivity inside the solid; finite, greater than 0.

**Result:** The mass biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

## Heat transfer

**Ada call:**

```ada
function Mass_Biot (Hm, L, D : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Mass_Transfer` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Mass_Transfer_Long is new Ricemath_Dimensional.Mass_Transfer (Long_Float);
R : constant Mass_Transfer_Long.Result := Mass_Transfer_Long.Mass_Biot (1.5, 2.0, 2.5);
```

### Prandtl

**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity; finite, greater than 0.

**Result:** The prandtl value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Prandtl (Cp, Mu, K : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Heat` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Heat_Long is new Ricemath_Dimensional.Heat (Long_Float);
R : constant Heat_Long.Result := Heat_Long.Prandtl (1.5, 2.0, 2.5);
```

### Nusselt

**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the fluid; finite, greater than 0.

**Result:** The nusselt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Nusselt (H, L, K : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Heat` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Heat_Long is new Ricemath_Dimensional.Heat (Long_Float);
R : constant Heat_Long.Result := Heat_Long.Nusselt (1.5, 2.0, 2.5);
```

### Biot

**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the solid; finite, greater than 0.

**Result:** The biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Biot (H, L, K : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Heat` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Heat_Long is new Ricemath_Dimensional.Heat (Long_Float);
R : constant Heat_Long.Result := Heat_Long.Biot (1.5, 2.0, 2.5);
```

### Peclet

**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Peclet (V, L, Alpha : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Heat` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Heat_Long is new Ricemath_Dimensional.Heat (Long_Float);
R : constant Heat_Long.Result := Heat_Long.Peclet (1.5, 2.0, 2.5);
```

### Stanton

**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.

**Result:** The stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Stanton (H, Rho, V, Cp : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Heat` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Heat_Long is new Ricemath_Dimensional.Heat (Long_Float);
R : constant Heat_Long.Result := Heat_Long.Stanton (1.5, 2.0, 2.5, 3.0);
```

### Fourier

**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `t` (s): elapsed time; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The fourier value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Fourier (Alpha, T, L : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Heat` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Heat_Long is new Ricemath_Dimensional.Heat (Long_Float);
R : constant Heat_Long.Result := Heat_Long.Fourier (1.5, 2.0, 2.5);
```

### Jakob

**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): wall temperature minus saturation temperature; finite, any sign.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The jakob value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Jakob (Cp, Dt, H_Fg : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Heat` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Heat_Long is new Ricemath_Dimensional.Heat (Long_Float);
R : constant Heat_Long.Result := Heat_Long.Jakob (1.5, 2.0, 2.5);
```

### Stefan

**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign.
- `l_f` (J/kg): latent heat of melting; finite, greater than 0.

**Result:** The stefan value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Stefan (Cp, Dt, L_F : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Heat` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Heat_Long is new Ricemath_Dimensional.Heat (Long_Float);
R : constant Heat_Long.Result := Heat_Long.Stefan (1.5, 2.0, 2.5);
```

### Graetz

**In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `x` (m): distance from the entrance; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The graetz value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Graetz (V, D, X, Alpha : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Heat` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Heat_Long is new Ricemath_Dimensional.Heat (Long_Float);
R : constant Heat_Long.Result := Heat_Long.Graetz (1.5, 2.0, 2.5, 3.0);
```

### Boiling

**In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

**Inputs:**

- `q` (W/m²): heat flux at the surface; finite, 0 or greater.
- `mass_flux` (kg/(m² s)): mass flow per area; finite, greater than 0.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The boiling value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

## Motion caused by heating

**Ada call:**

```ada
function Boiling (Q, Mass_Flux, H_Fg : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Heat` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Heat_Long is new Ricemath_Dimensional.Heat (Long_Float);
R : constant Heat_Long.Result := Heat_Long.Boiling (1.5, 2.0, 2.5);
```

### Grashof

**In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The grashof value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Grashof (G, Beta, Dt, L, Nu : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Convection` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Convection_Long is new Ricemath_Dimensional.Convection (Long_Float);
R : constant Convection_Long.Result := Convection_Long.Grashof (1.5, 2.0, 2.5, 3.0, 3.5);
```

### Rayleigh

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

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Rayleigh (G, Beta, Dt, L, Nu, Alpha : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Convection` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Convection_Long is new Ricemath_Dimensional.Convection (Long_Float);
R : constant Convection_Long.Result := Convection_Long.Rayleigh (1.5, 2.0, 2.5, 3.0, 3.5, 4.0);
```

### Richardson

**In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The richardson value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Ada call:**

```ada
function Richardson (G, Beta, Dt, L, V : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Convection` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Convection_Long is new Ricemath_Dimensional.Convection (Long_Float);
R : constant Convection_Long.Result := Convection_Long.Richardson (1.5, 2.0, 2.5, 3.0, 3.5);
```

### Eckert

**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign, but not 0.

**Result:** The eckert value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

## Dimensions

**Ada call:**

```ada
function Eckert (V, Cp, Dt : Real) return Result;
```

Instantiate `Ricemath_Dimensional.Convection` with `Float` or `Long_Float`. Every argument has type `Real`. The result is a record. When `Ok` is true, `Value` holds the number. When `Ok` is false, `Fault` holds the error.

**Example:**

```ada
package Convection_Long is new Ricemath_Dimensional.Convection (Long_Float);
R : constant Convection_Long.Result := Convection_Long.Eckert (1.5, 2.0, 2.5);
```

### Echelon::new (Make_Echelon)

**In plain words:** Builds a reduced table of measurement kinds. Use it to inspect which measurements add independent information.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.

**Result:** An exact reduced matrix with seven rows. 

**It fails when:** The variable list breaks its listed limits.

**Method:** Uses exact rational row reduction.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Matrix
function Make_Echelon (Vars : Dimension_Array) return Echelon_Results.Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
E : constant Matrix.Echelon_Results.Result := Matrix.Make_Echelon (Vars);
```

### Rank

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.

**Result:** The rank (unit 1), from 0 to 7; the group count is the variable count minus rank.

**It fails when:** The variable list breaks its listed limits.

**Method:** Uses exact rational row reduction.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Matrix
function Rank (Vars : Dimension_Array) return Natural_Results.Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
Vars : constant Matrix.Dimension_Array := [Density, Speed, Length, Dynamic_Viscosity];
R : constant Matrix.Natural_Results.Result := Matrix.Rank (Vars);
```

### Echelon::rank (Rank)

**In plain words:** Counts the independent columns in a reduced table. Use it after you have built the table.

**Inputs:**

- `self` (unit 1): any matrix made by `Echelon::new`.

**Result:** The rank (unit 1), from 0 to 7.

**It fails when:** Never.

**Method:** Reads the stored matrix metadata.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Matrix
function Rank (E : Echelon) return Natural;
```

**Example:**

```ada
N : constant Natural := Matrix.Rank (E.Value);
```

### Echelon::variables (Variables)

**In plain words:** Counts all input measurements in a reduced table. Use it to know how many columns you can read.

**Inputs:**

- `self` (unit 1): any matrix made by `Echelon::new`.

**Result:** The column count (unit 1), from 1 to 16.

**It fails when:** Never.

**Method:** Reads the stored matrix metadata.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Matrix
function Variables (E : Echelon) return Natural;
```

**Example:**

```ada
N : constant Natural := Matrix.Variables (E.Value);
```

### Echelon::pivots (Pivots)

**In plain words:** Shows which input measurements supply independent information. Use their positions to choose repeating variables.

**Inputs:**

- `self` (unit 1): any matrix made by `Echelon::new`.

**Result:** A borrowed list of rank column indices (unit 1), in increasing order.

**It fails when:** Never.

**Method:** Reads the stored matrix metadata.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Matrix
function Pivots (E : Echelon) return Column_Array;
```

**Example:**

```ada
P : constant Matrix.Column_Array := Matrix.Pivots (E.Value);
```

### Echelon::entry (Entry_At)

**In plain words:** Reads one exact value from a reduced table. Use it to inspect a relationship between measurements.

**Inputs:**

- `self` (unit 1): any reduced matrix.
- `row`, `column` (unit 1): any `usize` indices; active rows are 0 to 6 and active columns are 0 to the variable count minus 1.

**Result:** The exact fraction at that position (unit 1); zero outside the stored table of 7 rows and 16 columns.

**It fails when:** Never.

**Method:** Reads the stored entry with bounds checks.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Matrix
function Entry_At (E : Echelon; Row, Column : Natural) return Rational;
```

**Example:**

```ada
Q : constant Rational := Matrix.Entry_At (E.Value, 0, 0);
```

### Product_Dimension

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `exponents` (unit 1): one `i64` power for each variable; every `i64` value is allowed.

**Result:** The dimension of the product.

**It fails when:** The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`.

**Method:** Sums the weighted dimension exponents in wider integer arithmetic.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Matrix
function Product_Dimension (Vars : Dimension_Array; Exponents : Integer_Array) return Dimension_Results.Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
D : constant Matrix.Dimension_Results.Result :=
  Matrix.Product_Dimension ([Speed, Length], [1, 1]);
```

### Nullspace_Basis

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `out` (unit 1): output rows of 16 `i64` entries; at least variable count minus rank rows.

**Result:** The number of rows written; each row holds integer powers, with unused entries zero and the rows after them unchanged.

**It fails when:** The variables are invalid, output space is short, or an exact result exceeds its integer range.

**Method:** Reduces the matrix and makes each free-column vector a primitive integer vector.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Nullspace
function Nullspace_Basis (Vars : Dimension_Array; Output : in out Vector_Array) return Natural_Results.Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
Out_Rows : Nullspace.Vector_Array (0 .. 15);
Count : constant Matrix.Natural_Results.Result :=
  Nullspace.Nullspace_Basis (Vars, Out_Rows);
```

### Default_Repeating

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `out` (unit 1): an index buffer with at least rank entries.

**Result:** The count written; the first independent variable indices, in input order; later entries are unchanged.

**It fails when:** The variables are invalid or output space is short.

**Method:** Uses exact rational row reduction.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Pi
function Default_Repeating (Vars : Dimension_Array; Output : in out Column_Array) return Natural_Results.Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
Cols : Matrix.Column_Array (0 .. 15);
Count : constant Matrix.Natural_Results.Result :=
  Pi.Default_Repeating (Vars, Cols);
```

### Repeating_By_Preference

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `order` (unit 1): every variable index exactly once, in preference order.
- `out` (unit 1): an index buffer with at least rank entries.

**Result:** The count written; independent variable indices in preference order, with later entries unchanged.

**It fails when:** The variables are invalid, order is not a permutation, or output space is short.

**Method:** Uses exact rational row reduction.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Pi
function Repeating_By_Preference (Vars : Dimension_Array; Order : Column_Array; Output : in out Column_Array) return Natural_Results.Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
Count : constant Matrix.Natural_Results.Result :=
  Pi.Repeating_By_Preference (Vars, [3, 2, 1, 0], Cols);
```

### Is_Repeating_Set

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `repeating` (unit 1): distinct indices, each less than the variable count.

**Result:** True for an independent set of rank variables; false for dependent sets or a wrong count.

**It fails when:** The variables are invalid or an index is repeated or outside the variable list.

**Method:** Uses exact rational row reduction.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Pi
function Is_Repeating_Set (Vars : Dimension_Array; Repeating : Column_Array) return Boolean_Results.Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
Ok : constant Pi.Boolean_Results.Result :=
  Pi.Is_Repeating_Set (Vars, [0, 1, 2]);
```

### Pi_Groups

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `repeating` (unit 1): rank distinct valid variable indices; their dimensions must be independent.
- `out` (unit 1): rows of 16 rational powers; at least variable count minus rank rows.

**Result:** The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and the rows after them unchanged.

**It fails when:** The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range.

**Method:** Uses exact rational row reduction.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Pi
function Pi_Groups (Vars : Dimension_Array; Repeating : Column_Array; Output : in out Row_List) return Natural_Results.Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
Rows : Pi.Row_List (0 .. 15);
Count : constant Matrix.Natural_Results.Result :=
  Pi.Pi_Groups (Vars, [0, 1, 2], Rows);
```

### Format_Dimension

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

**Inputs:**

- `d` (unit 1): any dimension with `i32` exponents.
- `buf` (bytes): a writable buffer large enough for the complete UTF-8 text.

**Result:** Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units.

**It fails when:** The buffer is too short.

**Method:** Writes nonzero powers in base-quantity order.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Notation
function Format_Dimension (D : Dimension; Capacity : Natural) return Text_Results.Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
T : constant Notation.Text_Results.Result :=
  Notation.Format_Dimension (Speed, 64);
```

### Parse_Dimension

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

**Inputs:**

- `text` (no physical units): `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^`; `Theta` also means `Θ`; separators are spaces, `*` or `·`.

**Result:** The parsed dimension; repeated symbols have their powers added.

**It fails when:** The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`.

**Method:** Splits symbols and powers, then adds matching exponents with checked arithmetic.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Notation
function Parse_Dimension (Item : String) return Matrix.Dimension_Results.Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
D : constant Matrix.Dimension_Results.Result :=
  Notation.Parse_Dimension ("L T^-1");
```

### Catalog

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

**Inputs:**

- None.

**Result:** A borrowed list of 23 named definitions, including factor dimensions and powers; Reynolds has two calculation forms.

**It fails when:** Never.

**Method:** Returns a fixed table of definitions.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Catalog
function Catalog return Catalog_Access;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
All_Numbers : constant Catalog.Catalog_Access := Catalog.Catalog;
```

### Find

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

**Inputs:**

- `symbol` (text, no physical units): an exact catalog symbol such as `Re`; case and spaces matter.

**Result:** A borrowed definition with its name, calculation function and factors.

**It fails when:** The symbol is not in the catalog.

**Method:** Searches the fixed table for an exact symbol match.

## Float operations

These methods belong to `Float`, the shared interface for `f32` and `f64`.
They return values directly, including infinity or NaN where stated.
They do not return `Error`.

**Ada call:**

```ada
--  package Ricemath_Dimensional.Catalog
function Find (Symbol : String) return Result;
```

An error is a value. The result record has `Ok`, and then `Value` or the error.

**Example:**

```ada
Found : constant Catalog.Result := Catalog.Find ("Re");
```


Not in this language: Dimension::new, Dimension::is_dimensionless, Dimension::product, Dimension::quotient, Dimension::power, Rational::from_int, Rational::new, Rational::numer, Rational::denom, Rational::is_zero, Rational::is_integer, Rational::checked_add, Rational::checked_sub, Rational::checked_mul, Rational::checked_div, Rational::checked_neg, pi_value, prototype_value, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::frexp, Float::ldexp, Float::is_finite, reynolds_u, reynolds_propagate, reynolds_kinematic_u, reynolds_kinematic_propagate, mach_u, mach_propagate, froude_u, froude_propagate, euler_u, euler_propagate, strouhal_u, strouhal_propagate, knudsen_u, knudsen_propagate, weber_u, weber_propagate, capillary_u, capillary_propagate, bond_u, bond_propagate, grashof_u, grashof_propagate, rayleigh_u, rayleigh_propagate, richardson_u, richardson_propagate, eckert_u, eckert_propagate, archimedes_u, archimedes_propagate, galilei_u, galilei_propagate, morton_u, morton_propagate, ohnesorge_u, ohnesorge_propagate, dean_u, dean_propagate, rossby_u, rossby_propagate, ekman_u, ekman_propagate, cauchy_u, cauchy_propagate, stokes_number_u, stokes_number_propagate, hartmann_u, hartmann_propagate, prandtl_u, prandtl_propagate, nusselt_u, nusselt_propagate, biot_u, biot_propagate, peclet_u, peclet_propagate, stanton_u, stanton_propagate, fourier_u, fourier_propagate, jakob_u, jakob_propagate, stefan_u, stefan_propagate, graetz_u, graetz_propagate, boiling_u, boiling_propagate, schmidt_u, schmidt_propagate, sherwood_u, sherwood_propagate, lewis_u, lewis_propagate, mass_peclet_u, mass_peclet_propagate, damkohler_u, damkohler_propagate, thiele_modulus_u, thiele_modulus_propagate, mass_stanton_u, mass_stanton_propagate, mass_biot_u, mass_biot_propagate

## Example

The example is in [ada/examples/doc_example.adb](../ada/examples/doc_example.adb). Build and run it with the `Show_Example` main program. A test compares the code and the output below with that program.

<!-- example code of ada/examples/doc_example.adb -->
```ada
Good : constant Flow.Result := Flow.Reynolds (1_000.0, 2.0, 0.1, 0.001);
Bad  : constant Flow.Result := Flow.Reynolds (-1.0, 2.0, 0.1, 0.001);
Vars : constant Matrix.Dimension_Array :=
  [Density, Speed, Length, Dynamic_Viscosity];
Rank : constant Matrix.Natural_Results.Result := Matrix.Rank (Vars);
if Good.Ok then
   Ada.Text_IO.Put ("Re = ");
   Ada.Long_Float_Text_IO.Put (Good.Value, Fore => 1, Aft => 1, Exp => 0);
   Ada.Text_IO.New_Line;
end if;
if not Bad.Ok then
   Ada.Text_IO.Put_Line (Message (Bad.Fault));
end if;
if Rank.Ok then
   Ada.Text_IO.Put_Line ("rank =" & Natural'Image (Rank.Value));
end if;
```

The output is:

<!-- expected output of ada/examples/doc_example.adb -->
```text
Re = 200000.0
invalid input rho: must be finite and greater than 0
rank = 3
```

The second line is the error case: the density is negative.

## Measured inputs

This section is separate from the plain example above. Read the plain example first: it has no uncertainty, and it does not change.

A named number also has a form with the same name that takes one `Measured` value for each input, in the same order as the plain call. A `Measured` value has a `Value` and a `Std_Dev` (standard deviation, in the units of the value). A `Std_Dev` of 0.0 means that the input is exact. A temperature difference stays a difference. The last argument is an optional correlation matrix. Its default is the identity matrix: independent inputs.

Compare the two calls. The plain call takes numbers and gives a `Result`. The measured call takes `Measured` values and gives a `Measured_Result`:

```ada
Plain    : constant Flow.Result := Flow.Mach (3.0, 2.0);
Measured : constant Flow.Measured_Result :=
  Flow.Mach ((Value => 3.0, Std_Dev => 0.1), (Value => 2.0, Std_Dev => 0.0));
```

The nominal value of the measured call has the same bits as the plain call. The deviation comes from the full gradient and the correlation matrix. A negative, infinite or NaN `Std_Dev` is an error that names `Std_Dev`. An invalid nominal input gives the same reason as the plain call.

Each output has a note. Read it with `Note_Of`, and write it as text with `Image`. When the interval of two standard deviations of an input leaves the valid range of that input, the call still succeeds, and the note is `near_limit` with the name of the input. When a seam of the formula is too near, the affected output is not available. The result then holds the reason, and reading `Value`, `Std_Dev` or `Note_Of` of that output raises `Unavailable_Value`. A call with no usable output fails.

The plain calls do not change: the same signatures, results, errors and speed, and plain calls with real literals still compile without qualification.

## Release notes

### Ada 0.1.1

The Ada library has the version of the Rust crate. It has the named numbers, the exact functions for rank, null space, repeating sets and pi groups, the text form of dimensions and the catalog.

## Licence

MIT or Apache-2.0, at your option. See the licence links below.

## Technical notes

### Tests

From the repository root, run `tools/gate.sh`. The Ada steps build the library with warnings as errors, run the formatter and the checkers, and run the AUnit tests. The documentation tests check that the example and its output equal this page, and that this page has a section for each public function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
