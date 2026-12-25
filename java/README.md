# dimensional, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

Find combinations of measurements whose units cancel, and compute named numbers such as the Reynolds number. Use it in Java 22 or later.

Source and issues: [github.com/ricemath/ricemath-dimensional/tree/main/java](https://github.com/ricemath/ricemath-dimensional/tree/main/java).

## What the library does

The library takes measurements, such as speed, pipe width and the fluid's resistance to flow. It gives you numbers whose units cancel. You can compare two flows with these numbers, for example a small test pipe and a large pipe.

Each function has a form for `double` and a form for `float`. The package is `com.ricemath.dimensional`. The class `Dimensional` holds every function as a static method. A call that the library rejects throws `DimensionalException`.

## Install from source

The package is not on Maven Central yet. Until then, build it from the source. The package uses the Foreign Function and Memory API of Java 22. It needs no other package. It calls the C library `ricemath_dimensional_capi`.

1. Build the C library from a checkout of the repository: `cargo build --release -p ricemath-dimensional-capi`. This makes `target/release/libricemath_dimensional_capi.so` (`.dylib` on macOS, `.dll` on Windows).
2. Compile the package: `javac --release 22 -d out $(find java/src/main/java -name '*.java')`.
3. Make the jar: `jar --create --file ricemath-dimensional.jar -C out .`.
4. Run your program with `--enable-native-access=ALL-UNNAMED`, with the jar on the class path and with the system property `-Dricemath.dimensional.lib=<full path of the C library file>`.

The package finds the C library in this order:

1. the file named by the system property `ricemath.dimensional.lib`;
2. the file named by the environment variable `RICEMATH_DIMENSIONAL_LIB`;
3. a library packed in the jar;
4. the system library path.

When none works, the error message names the property `ricemath.dimensional.lib` and the expected file name, for example `libricemath_dimensional_capi.so`.

## Install from Maven Central

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-dimensional</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-dimensional:0.1.2'
```

The jar holds the C library for each platform, so you install no C library. Platforms in the jar (`native/<os>-<arch>/`): `linux-x86_64`, `linux-aarch64`, `macos-x86_64`, `macos-aarch64`, `windows-x86_64`. Run Java with `--enable-native-access=ALL-UNNAMED`. On another platform the loader throws an error that names the platform and the property `ricemath.dimensional.lib`; set that property to your own build of the C library.

## Quick start

This program is complete. It computes one Reynolds number, then shows an error.

```java
import com.ricemath.dimensional.Dimensional;
import com.ricemath.dimensional.DimensionalException;

/** Computes one Reynolds number and shows how an error looks. */
public final class Example {
  private Example() {}

  /**
   * Runs the example.
   *
   * @param args not used
   */
  public static void main(String[] args) {
    double re = Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002);
    System.out.println("Reynolds number: " + re);
    try {
      Dimensional.reynolds(-1.0, 1.5, 0.05, 0.001002);
    } catch (DimensionalException e) {
      System.out.println("kind: " + e.kind());
      System.out.println("field: " + e.field());
      System.out.println("reason: " + e.reason());
    }
  }
}
```

<!-- expected output of java/examples/Example.java -->
```text
Reynolds number: 74715.56886227545
kind: INVALID_INPUT
field: rho
reason: must be finite and greater than 0
```

## Errors

A call that the library rejects throws `DimensionalException`. It is an unchecked exception. The process goes on.

- `kind()` is one of `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`. `INVALID_INPUT` means that an input breaks a rule. `NO_VALUE` means that the result does not fit the number type.
- `field()` names the input that broke a rule, such as `rho`.
- `parameter()` is the position of the parameter in the C call, or -1.
- `reason()` says in plain words what is wrong.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` give more numbers. Read one of them only when `hasExpected()`, `hasFound()`, `hasIndex()`, `hasExpectedValue()` or `hasFoundValue()` is true.

The example above shows the error for a negative density: the kind is `INVALID_INPUT`, the field is `rho`, and the reason is `must be finite and greater than 0`.

A status code of the C library never reaches your program as a number.

## Uncertain inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/numbers-with-an-uncertainty.md) has one worked example, warnings, unavailable outputs and correlated inputs.

Plain calls do not change. A call with `double` or `float` arguments gives the same result, with the same bits, as before. Each method also has a form that takes `Measured` values (a value and a standard deviation) and returns an `UncertainResult` with `value()`, `stdDev()`, `gradient()` and `warnings()`. Use `Measured.exact(x)` for an input with no deviation.

| Plain call | Corresponding call with a measured input |
| --- | --- |
| `double re = Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002);` | `UncertainResult re = Dimensional.reynolds(Measured.exact(998.2), new Measured(1.5, 0.03), Measured.exact(0.05), Measured.exact(0.001002));` |

The program `java/examples/UncertainExample.java` runs both calls:

<!-- expected output of java/examples/UncertainExample.java -->
```text
plain: 74715.56886227545
measured value: 74715.56886227545
measured stdDev: 1494.311377245509
```

The `value()` of the measured call has the bits of the plain call. An input that breaks a rule throws `DimensionalException`, as in a plain call. An input near a corner or an input limit gives the result with a `near_limit` warning in `warnings()`.

## Functions and threads

Every method is safe to call from more than one thread. Each call uses its own memory and keeps none after it returns. Arrays are copied for the call, so the library never keeps your array.

## Functions that Java does not have

- `rm_dimensional_error_kind` and `rm_dimensional_error_kind_name` turn a status code into a kind and a name. Java has no use for them, because the package turns each status code into `DimensionalException` with an enum `kind()`.
- No C function takes a callback, so no method takes a functional interface.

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

### echelonForm

**In plain words:** Reduces the variables to echelon form, a matrix that shows which variables are independent.

**Inputs:**

- `vars`: the dimension of each variable, 1 to 16 of them; each exponent at most 16 in size.

**Result:** An `Echelon` with seven rows of fractions, the pivot columns, the rank and the count of variables.

**It fails when:** `vars` is empty or has more than 16 variables, or an exponent is too large.

### rank

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

**Inputs:**

- `vars`: the dimension of each variable, 1 to 16 of them.

**Result:** The rank, as an `int`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### productDimension

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

**Inputs:**

- `vars`: the dimension of each variable.
- `exponents`: one whole power for each variable (`long[]`).

**Result:** The `Dimension` of the product.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### nullspaceBasis

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

**Inputs:**

- `vars`: the dimension of each variable.

**Result:** A `long[][]`: one list of powers for each basis vector.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### defaultRepeating

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

**Inputs:**

- `vars`: the dimension of each variable.

**Result:** An `int[]` of positions.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### piGroups

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

**Inputs:**

- `vars`: the dimension of each variable.
- `repeating`: positions of the repeating variables (`int[]`).

**Result:** A `Rational[][]`: one list of powers for each pi group.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### dimensionProduct

**In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

**Inputs:**

- `a`, `b`: two dimensions.

**Result:** A `Dimension`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### dimensionQuotient

**In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

**Inputs:**

- `a`, `b`: two dimensions; `a` is on top.

**Result:** A `Dimension`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### dimensionPower

**In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

**Inputs:**

- `a`: a dimension.
- `k`: a whole power.

**Result:** A `Dimension`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### rationalNew

**In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

**Inputs:**

- `num`, `den`: numerator and denominator; the denominator is not 0.

**Result:** A `Rational` in lowest terms.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### rationalCheckedAdd

**In plain words:** Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `a`, `b`: two fractions.

**Result:** A `Rational`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### rationalCheckedSub

**In plain words:** Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `a`, `b`: two fractions.

**Result:** A `Rational`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### rationalCheckedMul

**In plain words:** Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `a`, `b`: two fractions.

**Result:** A `Rational`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### rationalCheckedDiv

**In plain words:** Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `a`, `b`: two fractions; `b` is not 0.

**Result:** A `Rational`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### rationalCheckedNeg

**In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

**Inputs:**

- `a`: a fraction.

**Result:** A `Rational`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### formatDimension

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

**Inputs:**

- `dimension`: a dimension.

**Result:** The text, as a `String`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### parseDimension

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

**Inputs:**

- `text`: a dimension as text, such as `L M^-1`.

**Result:** A `Dimension`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### find

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

**Inputs:**

- `symbol`: the symbol of a named number, such as `Re`.

**Result:** A `NamedNumber`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### catalog

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

**Inputs:**

- `index`: a position from 0 to `catalogLen() - 1`.

**Result:** A `NamedNumber`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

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
- `kBulk` (Pa): bulk modulus; finite, greater than 0.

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
- `sigmaE` (S/m): electrical conductivity; finite, 0 or greater.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The hartmann value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### jakob
**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): wall temperature minus saturation temperature; finite, any sign.
- `hFg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The jakob value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### stefan
**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign.
- `lF` (J/kg): latent heat of melting; finite, greater than 0.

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
- `massFlux` (kg/(m² s)): mass flow per area; finite, greater than 0.
- `hFg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The boiling value (unit 1).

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

### repeatingByPreference

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

**Inputs:**

- `vars`: the dimension of each variable.
- `order`: positions of the variables, most preferred first (`int[]`).

**Result:** An `int[]` of positions.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### isRepeatingSet

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

**Inputs:**

- `vars`: the dimension of each variable.
- `repeating`: positions of the chosen variables (`int[]`).

**Result:** A `boolean`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### piValue

**In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

**Inputs:**

- `group`: one power (a `Rational`) for each value.
- `values`: the measured values, as `double[]` or `float[]`; the units cancel in the group.

**Result:** The value (unit 1), as `double` or `float`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

### prototypeValue

**In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

**Inputs:**

- `group`: one power (a `Rational`) for each value.
- `model`: the values of the model.
- `prototype`: the values of the prototype; the unknown one is ignored.
- `unknown`: the position of the unknown value.

**Result:** The value of the unknown, as `double` or `float`.

**It fails when:** An input breaks a rule, or the result does not fit its type. Java throws `DimensionalException`.

Not in this language: reynolds_u, reynolds_propagate, reynolds_kinematic_u, reynolds_kinematic_propagate, mach_u, mach_propagate, froude_u, froude_propagate, euler_u, euler_propagate, strouhal_u, strouhal_propagate, knudsen_u, knudsen_propagate, weber_u, weber_propagate, capillary_u, capillary_propagate, bond_u, bond_propagate, grashof_u, grashof_propagate, rayleigh_u, rayleigh_propagate, richardson_u, richardson_propagate, eckert_u, eckert_propagate, archimedes_u, archimedes_propagate, galilei_u, galilei_propagate, morton_u, morton_propagate, ohnesorge_u, ohnesorge_propagate, dean_u, dean_propagate, rossby_u, rossby_propagate, ekman_u, ekman_propagate, cauchy_u, cauchy_propagate, stokes_number_u, stokes_number_propagate, hartmann_u, hartmann_propagate, prandtl_u, prandtl_propagate, nusselt_u, nusselt_propagate, biot_u, biot_propagate, peclet_u, peclet_propagate, stanton_u, stanton_propagate, fourier_u, fourier_propagate, jakob_u, jakob_propagate, stefan_u, stefan_propagate, graetz_u, graetz_propagate, boiling_u, boiling_propagate, schmidt_u, schmidt_propagate, sherwood_u, sherwood_propagate, lewis_u, lewis_propagate, mass_peclet_u, mass_peclet_propagate, damkohler_u, damkohler_propagate, thiele_modulus_u, thiele_modulus_propagate, mass_stanton_u, mass_stanton_propagate, mass_biot_u, mass_biot_propagate

## Release notes

- 0.1.2: first release of the Java package. It has a method for every function of the C library, except the two that are named above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
