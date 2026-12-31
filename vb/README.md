# dimensional, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

Find combinations of measurements whose units cancel, and compute named numbers such as the Reynolds number. Use it from Visual Basic (VB.NET) on .NET 10 or later.

Source and issues: [github.com/ricemath/ricemath-dimensional/tree/main/vb](https://github.com/ricemath/ricemath-dimensional/tree/main/vb).

This page is for VB.NET. VBA in Office is not covered; for Excel, use the page [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md).

## What the library does

The library takes measurements, such as speed, pipe width and the fluid's resistance to flow. It gives you numbers whose units cancel. You can compare two flows with these numbers, for example a small test pipe and a large pipe.

Visual Basic has no separate package. It calls the assembly `RiceMath.Dimensional` of the C# package. The static class `Dimensional` holds every function as a shared method in PascalCase. Each function has a form for `Double` and a form for `Single`. A call that the library rejects throws `DimensionalException`.

## Install

```text
dotnet add package RiceMath.Dimensional --version 0.1.2
```

If the registry does not have this version, build it from the source:

1. Build the C library from a checkout of the repository: `cargo build --release -p ricemath-dimensional-capi`. This makes `target/release/libricemath_dimensional_capi.so` (`.dylib` on macOS, `.dll` on Windows).
2. Add a project reference to the assembly project from your project: `<ProjectReference Include="csharp/src/RiceMath.Dimensional.csproj" />`. Use the right path from your project file.
3. Set the environment variable `RICEMATH_DIMENSIONAL_LIB` to the full path of the C library file from step 1.

When the variable is not set, the error message names the variable and the expected file name.

## Quick start

This program is complete. It computes one Reynolds number, shows an error, and then shows a result with a standard deviation.

```vb
Imports RiceMath.Dimensional

Module Example
    Sub Main()
        Dim re As Double = Dimensional.Reynolds(998.2, 1.5, 0.05, 0.001002)
        Console.WriteLine("Reynolds number: " & re.ToString(System.Globalization.CultureInfo.InvariantCulture))
        Try
            Dimensional.Reynolds(-1.0, 1.5, 0.05, 0.001002)
        Catch e As DimensionalException
            Console.WriteLine("kind: " & e.Kind.ToString())
            Console.WriteLine("field: " & e.Field)
            Console.WriteLine("reason: " & e.Reason)
        End Try
        Dim u As Uncertain = Dimensional.Reynolds(Measured.Exact(998.2), New Measured(1.5, 0.03), Measured.Exact(0.05), Measured.Exact(0.001002))
        Console.WriteLine("value: " & u.Value.ToString(System.Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine("std_dev: " & u.StdDev.ToString(System.Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine(Dimensional.Mach(New Measured(2.0, 0.1), New Measured(1.0, 0.6)))
    End Sub
End Module
```

<!-- expected output of vb/example/Program.vb -->
```text
Reynolds number: 74715.56886227545
kind: InvalidInput
field: rho
reason: must be finite and greater than 0
value: 74715.56886227545
std_dev: 1494.311377245509
2 +/- 1.2041594578792294 [near_limit: input c is within 2 standard deviations of its limit]
```

## Errors

A call that the library rejects throws `DimensionalException`. The process goes on.

- `Kind` is one of `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation` and `Unavailable`. `InvalidInput` means that an input breaks a rule. `NoValue` means that the result does not fit the number type.
- `Field` names the input that broke a rule, such as `rho`.
- `Parameter` is the position of the parameter in the C call, or -1.
- `Reason` says in plain words what is wrong.
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` give more numbers. Each is `Nothing` when the library gave none.

The example shows the error for a negative density: the kind is `InvalidInput`, the field is `rho`, and the reason is `must be finite and greater than 0`.

## Numbers with a standard deviation

To add a standard deviation, replace each input with `New Measured(value, stdDev)` in the same order. `Measured.Exact(x)` is an input with no standard deviation. The result is an `Uncertain` record. `Value` is the plain result. `StdDev` is the standard deviation of the result. `Gradient` has one slope for each input. `Warnings` holds notes. `IsAvailable` tells if the standard deviation is usable.

When an input is within 2 standard deviations of the edge of its range, you get the full result and a `near_limit` note that names the input. In the example, the last line shows this note. It is not an error. A value outside the range throws `DimensionalException`.

When the output has no usable standard deviation, `IsAvailable` is false, and to read `StdDev` throws `DimensionalException` with kind `Unavailable`. A standard deviation that is negative, infinite or not a number throws kind `BadStdDev`. A bad correlation matrix throws kind `BadCorrelation`.

## Functions

Each function has the same name, inputs and result as in the page [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md). Visual Basic does not distinguish upper and lower case in names.

| Function | What it does |
|---|---|
| `Reynolds` | Compares the tendency of a flow to keep moving with its resistance to flow. |
| `ReynoldsKinematic` | Compares the tendency of a flow to keep moving with its resistance to flow. |
| `Mach` | Compares the speed of a flow with the speed of sound. |
| `Froude` | Compares flow motion with the effect of gravity. |
| `Euler` | Compares a pressure difference with the effect of flow motion. |
| `Strouhal` | Compares the rate of a repeated motion with the time for flow to pass a length. |
| `Knudsen` | Compares the distance a molecule travels between collisions with the size of a passage. |
| `Weber` | Compares flow motion with the force that holds a liquid surface together. |
| `Capillary` | Compares resistance to flow with the force that holds a liquid surface together. |
| `Bond` | Compares the effect of gravity with the force that holds a liquid surface together. |
| `Prandtl` | Compares how fast motion spreads with how fast heat spreads. |
| `Nusselt` | Compares heat transfer at a surface with conduction through the fluid. |
| `Biot` | Compares heat transfer at a surface with conduction inside a solid. |
| `Peclet` | Compares heat carried by moving fluid with heat spreading by diffusion. |
| `Stanton` | Compares heat transfer at a surface with the heat carried by a flow. |
| `Fourier` | Compares elapsed time with the time for heat to spread across a length. |
| `Schmidt` | Compares how fast motion spreads with how fast a substance spreads. |
| `Sherwood` | Compares substance transfer at a boundary with spreading by diffusion. |
| `Lewis` | Compares how fast heat spreads with how fast a substance spreads. |
| `MassPeclet` | Compares transport by moving fluid with spreading of a substance by diffusion. |
| `Grashof` | Compares motion caused by a temperature-related density change with resistance to flow. |
| `Rayleigh` | Compares motion caused by heating with the spreading of both heat and motion. |
| `Richardson` | Compares motion caused by heating with motion supplied by a flow. |
| `Eckert` | Compares energy of flow motion with heat from a temperature difference. |
| `Archimedes` | Compares the force from a density difference with resistance to flow. |
| `Galilei` | Compares the effect of gravity with resistance to flow. |
| `Morton` | Combines the effects of gravity, resistance to flow and liquid surface forces. |
| `Ohnesorge` | Compares resistance to flow with motion and liquid surface forces. |
| `Dean` | Measures the effect of a bend on flow in a curved pipe. |
| `Rossby` | Compares flow motion with the turning effect of rotation. |
| `Ekman` | Compares resistance to flow with the turning effect of rotation. |
| `Cauchy` | Compares flow motion with resistance to compression. |
| `StokesNumber` | Compares the time a particle needs to adjust its speed with the time for flow to pass an object. |
| `Hartmann` | Compares magnetic effects with resistance to flow. |
| `Jakob` | Compares heat from a temperature change with heat needed for vaporization. |
| `Stefan` | Compares heat from a temperature change with heat needed for melting. |
| `Graetz` | Compares heat carried along a passage with heat spreading across it. |
| `Boiling` | Compares heat supplied at a surface with heat needed to vaporize the flowing mass. |
| `Damkohler` | Compares the rate of a first-order reaction with transport by moving fluid. |
| `ThieleModulus` | Compares a first-order reaction with spreading inside a material. |
| `MassStanton` | Compares substance transfer at a boundary with transport by moving fluid. |
| `MassBiot` | Compares substance transfer at a boundary with spreading inside a solid. |

#### Details of each function

### Reynolds
**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The reynolds value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### ReynoldsKinematic
**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The reynolds kinematic value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Mach
**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `c` (m/s): speed of sound; finite, greater than 0.

**Result:** The mach value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Froude
**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The froude value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Euler
**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

**Inputs:**

- `dp` (Pa): signed pressure difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The euler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Strouhal
**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

**Inputs:**

- `f` (Hz): frequency; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The strouhal value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Knudsen
**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

**Inputs:**

- `lambda` (m): mean distance between molecular collisions; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The knudsen value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Weber
**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The weber value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Capillary
**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The capillary value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Bond
**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

**Inputs:**

- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The bond value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Prandtl
**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity; finite, greater than 0.

**Result:** The prandtl value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Nusselt
**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the fluid; finite, greater than 0.

**Result:** The nusselt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Biot
**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the solid; finite, greater than 0.

**Result:** The biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Peclet
**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Stanton
**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.

**Result:** The stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Fourier
**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `t` (s): elapsed time; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The fourier value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Schmidt
**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The schmidt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Sherwood
**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The sherwood value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Lewis
**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The lewis value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### MassPeclet
**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The mass peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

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

### Eckert
**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign, but not 0.

**Result:** The eckert value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### EchelonForm

**In plain words:** Reduces the variables to echelon form, a matrix that shows which variables are independent.

**Inputs:**

- `vars`: the dimension of each variable, 1 to 16 of them; each exponent at most 16 in size.

**Result:** An `Echelon` with seven rows of fractions, the pivot columns, the rank and the count of variables.

**It fails when:** `vars` is empty or has more than 16 variables, or an exponent is too large.

### Rank

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

**Inputs:**

- `vars`: the dimension of each variable, 1 to 16 of them.

**Result:** The rank, as an `int`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### ProductDimension

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

**Inputs:**

- `vars`: the dimension of each variable.
- `exponents`: one whole power for each variable (a span of `long`).

**Result:** The `Dimension` of the product.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### NullspaceBasis

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

**Inputs:**

- `vars`: the dimension of each variable.

**Result:** A `long[][]` (an array of arrays): one list of powers for each basis vector.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### DefaultRepeating

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

**Inputs:**

- `vars`: the dimension of each variable.

**Result:** An `int[]` of positions.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### PiGroups

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

**Inputs:**

- `vars`: the dimension of each variable.
- `repeating`: positions of the repeating variables (`int[]`).

**Result:** A `Rational[][]`: one list of powers for each pi group.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### DimensionProduct

**In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

**Inputs:**

- `a`, `b`: two dimensions.

**Result:** A `Dimension`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### DimensionQuotient

**In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

**Inputs:**

- `a`, `b`: two dimensions; `a` is on top.

**Result:** A `Dimension`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### DimensionPower

**In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

**Inputs:**

- `a`: a dimension.
- `k`: a whole power.

**Result:** A `Dimension`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### RationalNew

**In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

**Inputs:**

- `num`, `den`: numerator and denominator; the denominator is not 0.

**Result:** A `Rational` in lowest terms.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### RationalCheckedAdd

**In plain words:** Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `a`, `b`: two fractions.

**Result:** A `Rational`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### RationalCheckedSub

**In plain words:** Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `a`, `b`: two fractions.

**Result:** A `Rational`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### RationalCheckedMul

**In plain words:** Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `a`, `b`: two fractions.

**Result:** A `Rational`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### RationalCheckedDiv

**In plain words:** Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `a`, `b`: two fractions; `b` is not 0.

**Result:** A `Rational`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### RationalCheckedNeg

**In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

**Inputs:**

- `a`: a fraction.

**Result:** A `Rational`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### FormatDimension

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

**Inputs:**

- `dimension`: a dimension.

**Result:** The text, as a `String`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### ParseDimension

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

**Inputs:**

- `text`: a dimension as text, such as `L M^-1`.

**Result:** A `Dimension`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### Find

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

**Inputs:**

- `symbol`: the symbol of a named number, such as `Re`.

**Result:** A `NamedNumber`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### Catalog

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

**Inputs:**

- `index`: a position from 0 to `catalogLen() - 1`.

**Result:** A `NamedNumber`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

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

### Galilei
**In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The galilei value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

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

### Ohnesorge
**In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ohnesorge value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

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

### Rossby
**In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The rossby value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Ekman
**In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ekman value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Cauchy
**In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `kBulk` (Pa): bulk modulus; finite, greater than 0.

**Result:** The cauchy value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### StokesNumber
**In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

**Inputs:**

- `tau` (s): particle relaxation time; finite, 0 or greater.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The stokes number value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Hartmann
**In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

**Inputs:**

- `b` (T): magnetic flux density; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigmaE` (S/m): electrical conductivity; finite, 0 or greater.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The hartmann value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Jakob
**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): wall temperature minus saturation temperature; finite, any sign.
- `hFg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The jakob value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Stefan
**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign.
- `lF` (J/kg): latent heat of melting; finite, greater than 0.

**Result:** The stefan value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Graetz
**In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `x` (m): distance from the entrance; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The graetz value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Boiling
**In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

**Inputs:**

- `q` (W/m²): heat flux at the surface; finite, 0 or greater.
- `massFlux` (kg/(m² s)): mass flow per area; finite, greater than 0.
- `hFg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The boiling value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### Damkohler
**In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

**Inputs:**

- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The damkohler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### ThieleModulus
**In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

**Inputs:**

- `l` (m): characteristic length; finite, 0 or greater.
- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `d` (m²/s): effective diffusivity inside the material; finite, greater than 0.

**Result:** The thiele modulus value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### MassStanton
**In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The mass stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### MassBiot
**In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): diffusivity inside the solid; finite, greater than 0.

**Result:** The mass biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### RepeatingByPreference

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

**Inputs:**

- `vars`: the dimension of each variable.
- `order`: positions of the variables, most preferred first (`int[]`).

**Result:** An `int[]` of positions.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### IsRepeatingSet

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

**Inputs:**

- `vars`: the dimension of each variable.
- `repeating`: positions of the chosen variables (`int[]`).

**Result:** A `boolean`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### PiValue

**In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

**Inputs:**

- `group`: one power (a `Rational`) for each value.
- `values`: the measured values, as a span of `double` or of `float`; the units cancel in the group.

**Result:** The value (unit 1), as `double` or `float`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

### PrototypeValue

**In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

**Inputs:**

- `group`: one power (a `Rational`) for each value.
- `model`: the values of the model.
- `prototype`: the values of the prototype; the unknown one is ignored.
- `unknown`: the position of the unknown value.

**Result:** The value of the unknown, as `double` or `float`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Visual Basic throws `DimensionalException`.

The dimensionless numbers also have a `Measured` overload and a `Propagate` method. See [Numbers with a standard deviation](#numbers-with-a-standard-deviation).

## Methods with a correlation matrix

Each dimensionless number also has a `Propagate` method. It takes arrays of values and standard deviations, and an array with the correlation matrix, row by row. The array can be empty when the inputs are not correlated.

Not in this language: reynolds_u, reynolds_kinematic_u, mach_u, froude_u, euler_u, strouhal_u, knudsen_u, weber_u, capillary_u, bond_u, prandtl_u, nusselt_u, biot_u, peclet_u, stanton_u, fourier_u, schmidt_u, sherwood_u, lewis_u, mass_peclet_u, grashof_u, rayleigh_u, richardson_u, eckert_u, archimedes_u, galilei_u, morton_u, ohnesorge_u, dean_u, rossby_u, ekman_u, cauchy_u, stokes_number_u, hartmann_u, jakob_u, stefan_u, graetz_u, boiling_u, damkohler_u, thiele_modulus_u, mass_stanton_u, mass_biot_u

### ReynoldsPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds number.

**Inputs:** `values` and `stdDevs` hold 4 numbers in the order of `Reynolds`; `correlation` is empty or holds 16 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### ReynoldsKinematicPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds kinematic number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `ReynoldsKinematic`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### MachPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mach number.

**Inputs:** `values` and `stdDevs` hold 2 numbers in the order of `Mach`; `correlation` is empty or holds 4 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### FroudePropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the froude number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Froude`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### EulerPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the euler number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Euler`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### StrouhalPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the strouhal number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Strouhal`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### KnudsenPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the knudsen number.

**Inputs:** `values` and `stdDevs` hold 2 numbers in the order of `Knudsen`; `correlation` is empty or holds 4 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### WeberPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the weber number.

**Inputs:** `values` and `stdDevs` hold 4 numbers in the order of `Weber`; `correlation` is empty or holds 16 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### CapillaryPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the capillary number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Capillary`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### BondPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the bond number.

**Inputs:** `values` and `stdDevs` hold 4 numbers in the order of `Bond`; `correlation` is empty or holds 16 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### PrandtlPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the prandtl number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Prandtl`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### NusseltPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the nusselt number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Nusselt`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### BiotPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the biot number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Biot`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### PecletPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the peclet number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Peclet`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### StantonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stanton number.

**Inputs:** `values` and `stdDevs` hold 4 numbers in the order of `Stanton`; `correlation` is empty or holds 16 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### FourierPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the fourier number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Fourier`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### SchmidtPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the schmidt number.

**Inputs:** `values` and `stdDevs` hold 2 numbers in the order of `Schmidt`; `correlation` is empty or holds 4 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### SherwoodPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the sherwood number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Sherwood`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### LewisPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the lewis number.

**Inputs:** `values` and `stdDevs` hold 2 numbers in the order of `Lewis`; `correlation` is empty or holds 4 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### MassPecletPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass peclet number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `MassPeclet`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### GrashofPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the grashof number.

**Inputs:** `values` and `stdDevs` hold 5 numbers in the order of `Grashof`; `correlation` is empty or holds 25 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### RayleighPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rayleigh number.

**Inputs:** `values` and `stdDevs` hold 6 numbers in the order of `Rayleigh`; `correlation` is empty or holds 36 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### RichardsonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the richardson number.

**Inputs:** `values` and `stdDevs` hold 5 numbers in the order of `Richardson`; `correlation` is empty or holds 25 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### EckertPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the eckert number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Eckert`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### ArchimedesPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the archimedes number.

**Inputs:** `values` and `stdDevs` hold 5 numbers in the order of `Archimedes`; `correlation` is empty or holds 25 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### GalileiPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the galilei number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Galilei`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### MortonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the morton number.

**Inputs:** `values` and `stdDevs` hold 5 numbers in the order of `Morton`; `correlation` is empty or holds 25 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### OhnesorgePropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ohnesorge number.

**Inputs:** `values` and `stdDevs` hold 4 numbers in the order of `Ohnesorge`; `correlation` is empty or holds 16 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### DeanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the dean number.

**Inputs:** `values` and `stdDevs` hold 5 numbers in the order of `Dean`; `correlation` is empty or holds 25 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### RossbyPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rossby number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Rossby`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### EkmanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ekman number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Ekman`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### CauchyPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the cauchy number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Cauchy`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### StokesNumberPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stokes number number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `StokesNumber`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### HartmannPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the hartmann number.

**Inputs:** `values` and `stdDevs` hold 4 numbers in the order of `Hartmann`; `correlation` is empty or holds 16 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### JakobPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the jakob number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Jakob`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### StefanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stefan number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Stefan`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### GraetzPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the graetz number.

**Inputs:** `values` and `stdDevs` hold 4 numbers in the order of `Graetz`; `correlation` is empty or holds 16 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### BoilingPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the boiling number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Boiling`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### DamkohlerPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the damkohler number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `Damkohler`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### ThieleModulusPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the thiele modulus number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `ThieleModulus`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### MassStantonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass stanton number.

**Inputs:** `values` and `stdDevs` hold 2 numbers in the order of `MassStanton`; `correlation` is empty or holds 4 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

### MassBiotPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass biot number.

**Inputs:** `values` and `stdDevs` hold 3 numbers in the order of `MassBiot`; `correlation` is empty or holds 9 numbers, row by row.

**Result:** An `Uncertain` record.

**It fails when:** The plain call fails, a standard deviation or the matrix breaks a rule, or the output is unavailable. Visual Basic throws `DimensionalException`.

Not in this language: reynolds_u, reynolds_kinematic_u, mach_u, froude_u, euler_u, strouhal_u, knudsen_u, weber_u, capillary_u, bond_u, prandtl_u, nusselt_u, biot_u, peclet_u, stanton_u, fourier_u, schmidt_u, sherwood_u, lewis_u, mass_peclet_u, grashof_u, rayleigh_u, richardson_u, eckert_u, archimedes_u, galilei_u, morton_u, ohnesorge_u, dean_u, rossby_u, ekman_u, cauchy_u, stokes_number_u, hartmann_u, jakob_u, stefan_u, graetz_u, boiling_u, damkohler_u, thiele_modulus_u, mass_stanton_u, mass_biot_u

In Visual Basic the call with `Measured` inputs has the name of the plain method, so a `_u` name does not exist.


## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
