# DIMENSIONAL functions, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb)

This library helps you compare measurements in a calculation.
It finds combinations that give the same answer when you change the units.
For example, you can compare flow in a small test pipe with flow in a larger pipe.
You supply measurements such as speed, pipe width and the fluid's resistance to flow.
The library gives you numbers that help you compare the two flows.
Engineers, scientists and students can use it in their own programs.

This page is for Excel. Each function is a worksheet formula with the namespace `DIMENSIONAL`, for example `=DIMENSIONAL.REYNOLDS(2,3,4,2)`.
Every number in an example is a test number, not property data. Nothing converts units: use one coherent unit system, such as SI.

## Install

The add-in is in this repository only. It is not on AppSource and not in a package registry. Build it from a checkout. There are two kinds of add-in. They give the same functions.

- **Office add-in (Office.js).** It works in Excel on the web, on Mac and on Windows. It runs a small web page on your own computer (`https://localhost:3000`). Choose it when you use Excel on the web or on Mac, or when you want a simple sideload.
- **XLL.** It is a native file for 64-bit Excel for Windows desktop only. It needs no web server and has less call overhead on large sheets. Choose it for Windows desktop. Its steps are in [the XLL page](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel-xll.md).

Load only one of the two. Both register the same names, so a second one causes name conflicts.
The functions need an Excel host that supports custom functions (for the Office add-in, the shared runtime). No import line is needed: type the formula in a cell.

### Steps for the Office add-in


These are owner steps, not run by the gate as a sideload or online validation:

1. Install the wasm target if needed: `rustup target add wasm32-unknown-unknown`.
2. Build the Rust module from the repository root:
   `nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-dimensional-wasm`.
   Create `target/wasm/` and copy
   `target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm` into it.
3. With the host JavaScript tools on `PATH` (see below), run
   `node excel/tools/addin.mjs build target/excel/dist`.
   The build compiles the TypeScript, checks metadata and manifest, and copies runtime assets.
   It prints SKIPPED if the wasm module is absent; a working add-in needs that module included.
4. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a development certificate
   trusted by the Excel host. The manifest's URLs are placeholders for this local setup;
   they are not a deployed service. Keep the served directory layout intact so relative imports,
   `functions.json`, and the wasm fetch resolve.
5. In an Excel host that supports custom functions and the shared runtime, use
   **Insert > Add-ins > Upload My Add-in** and choose `target/excel/dist/manifest.xml`.
   Availability of the upload option depends on the host and administrator policy.
6. As a separate owner check with network access and the manifest validator installed, run
   `office-addin-manifest validate target/excel/dist/manifest.xml`. This online check is not
   part of the gate. Try the formulas below in worksheet cells after the runtime loads.

Nothing in these steps publishes the add-in. The gate builds assets and tests under Node;
it does not start an HTTPS server, open Excel, sideload or run the online validator.

## Quick start

The first program calls five formulas and shows two errors. Its output follows it. Run it from the repository root: `node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_dimensional_wasm.wasm`. The first argument is the wasm module path. Values show 12 significant digits.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Cell value (12 significant digits); error hover message
=DIMENSIONAL.REYNOLDS(2,3,4,2) | 12.0000000000
=DIMENSIONAL.WEBER(2,3,4,2) | 36.0000000000
=DIMENSIONAL.NUSSELT(10,2,4) | 5.00000000000
=DIMENSIONAL.SCHMIDT(2,3) | 0.666666666667
=DIMENSIONAL.GRASHOF(2,0.5,4,2,2) | 8.00000000000
=DIMENSIONAL.REYNOLDS(2,3,4,0) | #NUM!: invalid_input (mu): must be finite and greater than 0
=DIMENSIONAL.RANK({0,1}) | #VALUE!: bad_call: dimension needs seven exponents
```

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/dimensional.js";
import { setEngine } from "../src/engine.ts";
import { grashof, nusselt, rank, reynolds, schmidt, weber } from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(readFileSync(path)));

// Test numbers in coherent SI units; these are not material property data.
const cells: [string, () => number][] = [
  ["=DIMENSIONAL.REYNOLDS(2,3,4,2)", (): number => reynolds(2, 3, 4, 2)],
  ["=DIMENSIONAL.WEBER(2,3,4,2)", (): number => weber(2, 3, 4, 2)],
  ["=DIMENSIONAL.NUSSELT(10,2,4)", (): number => nusselt(10, 2, 4)],
  ["=DIMENSIONAL.SCHMIDT(2,3)", (): number => schmidt(2, 3)],
  ["=DIMENSIONAL.GRASHOF(2,0.5,4,2,2)", (): number => grashof(2, 0.5, 4, 2, 2)],
  ["=DIMENSIONAL.REYNOLDS(2,3,4,0)", (): number => reynolds(2, 3, 4, 0)],
  ["=DIMENSIONAL.RANK({0,1})", (): number => rank([[0, 1]])],
];
console.log("Formula | Cell value (12 significant digits); error hover message");
for (const [formula, evaluate] of cells) {
  try {
    console.log(`${formula} | ${evaluate().toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!): /.test(error.message)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
```

In a worksheet, type a formula in a cell. A bad value shows a cell error. For example, `=DIMENSIONAL.REYNOLDS(2,3,4,0)` shows `#NUM!` because the viscosity is 0.

## Functions

Each function has its own section below. In every formula, an argument is a number, a cell such as `A1`, or a range such as `A1:G4`. Arguments are in call order.

| Function | What it does |
|---|---|
| [`DIMENSIONAL.CATALOG`](#catalog) | Lists the named comparison numbers that have stored definitions. |
| [`DIMENSIONAL.FIND`](#find) | Looks up the meaning of a named comparison number. |
| [`DIMENSIONAL.GRASHOF`](#grashof) | Compares motion caused by a temperature-related density change with resistance to flow. |
| [`DIMENSIONAL.RAYLEIGH`](#rayleigh) | Compares motion caused by heating with the spreading of both heat and motion. |
| [`DIMENSIONAL.RICHARDSON`](#richardson) | Compares motion caused by heating with motion supplied by a flow. |
| [`DIMENSIONAL.ECKERT`](#eckert) | Compares energy of flow motion with heat from a temperature difference. |
| [`DIMENSIONAL.REYNOLDS`](#reynolds) | Compares the tendency of a flow to keep moving with its resistance to flow. |
| [`DIMENSIONAL.REYNOLDS_KINEMATIC`](#reynolds_kinematic) | Compares the tendency of a flow to keep moving with its resistance to flow. |
| [`DIMENSIONAL.MACH`](#mach) | Compares the speed of a flow with the speed of sound. |
| [`DIMENSIONAL.FROUDE`](#froude) | Compares flow motion with the effect of gravity. |
| [`DIMENSIONAL.EULER`](#euler) | Compares a pressure difference with the effect of flow motion. |
| [`DIMENSIONAL.STROUHAL`](#strouhal) | Compares the rate of a repeated motion with the time for flow to pass a length. |
| [`DIMENSIONAL.KNUDSEN`](#knudsen) | Compares the distance a molecule travels between collisions with the size of a passage. |
| [`DIMENSIONAL.WEBER`](#weber) | Compares flow motion with the force that holds a liquid surface together. |
| [`DIMENSIONAL.CAPILLARY`](#capillary) | Compares resistance to flow with the force that holds a liquid surface together. |
| [`DIMENSIONAL.BOND`](#bond) | Compares the effect of gravity with the force that holds a liquid surface together. |
| [`DIMENSIONAL.ARCHIMEDES`](#archimedes) | Compares the force from a density difference with resistance to flow. |
| [`DIMENSIONAL.GALILEI`](#galilei) | Compares the effect of gravity with resistance to flow. |
| [`DIMENSIONAL.MORTON`](#morton) | Combines the effects of gravity, resistance to flow and liquid surface forces. |
| [`DIMENSIONAL.OHNESORGE`](#ohnesorge) | Compares resistance to flow with motion and liquid surface forces. |
| [`DIMENSIONAL.DEAN`](#dean) | Measures the effect of a bend on flow in a curved pipe. |
| [`DIMENSIONAL.ROSSBY`](#rossby) | Compares flow motion with the turning effect of rotation. |
| [`DIMENSIONAL.EKMAN`](#ekman) | Compares resistance to flow with the turning effect of rotation. |
| [`DIMENSIONAL.CAUCHY`](#cauchy) | Compares flow motion with resistance to compression. |
| [`DIMENSIONAL.STOKES_NUMBER`](#stokes_number) | Compares the time a particle needs to adjust its speed with the time for flow to pass an object. |
| [`DIMENSIONAL.HARTMANN`](#hartmann) | Compares magnetic effects with resistance to flow. |
| [`DIMENSIONAL.PRANDTL`](#prandtl) | Compares how fast motion spreads with how fast heat spreads. |
| [`DIMENSIONAL.NUSSELT`](#nusselt) | Compares heat transfer at a surface with conduction through the fluid. |
| [`DIMENSIONAL.BIOT`](#biot) | Compares heat transfer at a surface with conduction inside a solid. |
| [`DIMENSIONAL.PECLET`](#peclet) | Compares heat carried by moving fluid with heat spreading by diffusion. |
| [`DIMENSIONAL.STANTON`](#stanton) | Compares heat transfer at a surface with the heat carried by a flow. |
| [`DIMENSIONAL.FOURIER`](#fourier) | Compares elapsed time with the time for heat to spread across a length. |
| [`DIMENSIONAL.JAKOB`](#jakob) | Compares heat from a temperature change with heat needed for vaporization. |
| [`DIMENSIONAL.STEFAN`](#stefan) | Compares heat from a temperature change with heat needed for melting. |
| [`DIMENSIONAL.GRAETZ`](#graetz) | Compares heat carried along a passage with heat spreading across it. |
| [`DIMENSIONAL.BOILING`](#boiling) | Compares heat supplied at a surface with heat needed to vaporize the flowing mass. |
| [`DIMENSIONAL.SCHMIDT`](#schmidt) | Compares how fast motion spreads with how fast a substance spreads. |
| [`DIMENSIONAL.SHERWOOD`](#sherwood) | Compares substance transfer at a boundary with spreading by diffusion. |
| [`DIMENSIONAL.LEWIS`](#lewis) | Compares how fast heat spreads with how fast a substance spreads. |
| [`DIMENSIONAL.MASS_PECLET`](#mass_peclet) | Compares transport by moving fluid with spreading of a substance by diffusion. |
| [`DIMENSIONAL.DAMKOHLER`](#damkohler) | Compares the rate of a first-order reaction with transport by moving fluid. |
| [`DIMENSIONAL.THIELE_MODULUS`](#thiele_modulus) | Compares a first-order reaction with spreading inside a material. |
| [`DIMENSIONAL.MASS_STANTON`](#mass_stanton) | Compares substance transfer at a boundary with transport by moving fluid. |
| [`DIMENSIONAL.MASS_BIOT`](#mass_biot) | Compares substance transfer at a boundary with spreading inside a solid. |
| [`DIMENSIONAL.RANK`](#rank) | Counts the independent measurement kinds in a list. |
| [`DIMENSIONAL.PRODUCT_DIMENSION`](#product_dimension) | Finds which units remain in a product of powered quantities. |
| [`DIMENSIONAL.FORMAT_DIMENSION`](#format_dimension) | Writes the kind of measurement as short text. |
| [`DIMENSIONAL.PARSE_DIMENSION`](#parse_dimension) | Reads a kind of measurement from short text. |
| [`DIMENSIONAL.NULLSPACE_BASIS`](#nullspace_basis) | Finds independent ways to combine measurements so their units cancel. |
| [`DIMENSIONAL.DEFAULT_REPEATING`](#default_repeating) | Chooses measurements that can cancel the units of the others. |
| [`DIMENSIONAL.REPEATING_BY_PREFERENCE`](#repeating_by_preference) | Chooses measurements that can cancel the units of the others in your preferred order. |
| [`DIMENSIONAL.IS_REPEATING_SET`](#is_repeating_set) | Checks whether your chosen measurements can cancel all the other units. |
| [`DIMENSIONAL.PI_GROUPS`](#pi_groups) | Builds combinations of measurements whose units cancel. |
| [`DIMENSIONAL.PI_VALUE`](#pi_value) | Calculates the value of a combination whose units cancel. |
| [`DIMENSIONAL.PROTOTYPE_VALUE`](#prototype_value) | Finds a measurement for a full-size system that keeps the same comparison number as a model. |

Notes for ranges:

- A matrix argument is an Excel range or an array constant such as `{1,2;3,4}`. Each row of `vars` describes one variable with seven exponents in the order M, L, T, I, Theta, N, J. A dimension range has 1 to 16 rows and integer exponents from -16 to 16.
- Lists of indices or values are flattened row by row. Indices start at zero.
- A function that returns many values spills them into the cells below and to the right. Keep enough empty cells there.

### `catalog`

- **In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

- **Call:** `=DIMENSIONAL.CATALOG(index)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | number | unit 1 | the position of a named number in the list | from 0 to one less than the list length |

- **Result:** number, unit 1: how many named numbers the list holds.

- **Errors:** Never. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.CATALOG()
```

```text
23.0000000000
```

- **Method:** Returns a fixed table of definitions.

### `find`

- **In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

- **Call:** `=DIMENSIONAL.FIND(symbol)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `symbol` | text | no unit | the exact symbol of a named number, for example `Re` | upper and lower case and spaces matter |

- **Result:** number, unit 1: the zero-based index of the named number in the list.

- **Errors:** The symbol is not in the catalog. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.FIND("Re")
```

```text
0.00000000000
```

- **Method:** Searches the fixed table for an exact symbol match.

### `grashof`

- **In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

- **Call:** `=DIMENSIONAL.GRASHOF(g, beta, dt, l, nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number (cell or value) | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | number (cell or value) | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | number (cell or value) | K | signed temperature difference | finite, any sign |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `nu` | number (cell or value) | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** number, the grashof value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.GRASHOF(2,3,4,5,6)
```

```text
83.3333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `rayleigh`

- **In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

- **Call:** `=DIMENSIONAL.RAYLEIGH(g, beta, dt, l, nu, alpha)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number (cell or value) | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | number (cell or value) | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | number (cell or value) | K | signed temperature difference | finite, any sign |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `nu` | number (cell or value) | m²/s | kinematic viscosity | finite, greater than 0 |
| `alpha` | number (cell or value) | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** number, the rayleigh value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.RAYLEIGH(2,3,4,5,6,7)
```

```text
71.4285714286
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `richardson`

- **In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

- **Call:** `=DIMENSIONAL.RICHARDSON(g, beta, dt, l, v)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number (cell or value) | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | number (cell or value) | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | number (cell or value) | K | signed temperature difference | finite, any sign |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `v` | number (cell or value) | m/s | flow speed | finite, greater than 0 |

- **Result:** number, the richardson value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.RICHARDSON(2,3,4,5,6)
```

```text
3.33333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `eckert`

- **In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

- **Call:** `=DIMENSIONAL.ECKERT(v, cp, dt)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `cp` | number (cell or value) | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | number (cell or value) | K | signed temperature difference | finite, any sign, but not 0 |

- **Result:** number, the eckert value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.ECKERT(2,3,4)
```

```text
0.333333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `reynolds`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

- **Call:** `=DIMENSIONAL.REYNOLDS(rho, v, l, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | number (cell or value) | kg/m³ | density | finite, greater than 0 |
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `mu` | number (cell or value) | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** number, the reynolds value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.REYNOLDS(2,3,4,5)
```

```text
4.80000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `reynolds_kinematic`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

- **Call:** `=DIMENSIONAL.REYNOLDS_KINEMATIC(v, l, nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `nu` | number (cell or value) | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** number, the reynolds kinematic value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.REYNOLDS_KINEMATIC(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mach`

- **In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

- **Call:** `=DIMENSIONAL.MACH(v, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `c` | number (cell or value) | m/s | speed of sound | finite, greater than 0 |

- **Result:** number, the mach value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.MACH(2,3)
```

```text
0.666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `froude`

- **In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

- **Call:** `=DIMENSIONAL.FROUDE(v, g, l)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `g` | number (cell or value) | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |

- **Result:** number, the froude value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.FROUDE(2,3,4)
```

```text
0.577350269190
```

- **Method:** Uses scaled products and a square root.

### `euler`

- **In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

- **Call:** `=DIMENSIONAL.EULER(dp, rho, v)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | number (cell or value) | Pa | signed pressure difference | finite, any sign |
| `rho` | number (cell or value) | kg/m³ | density | finite, greater than 0 |
| `v` | number (cell or value) | m/s | flow speed | finite, greater than 0 |

- **Result:** number, the euler value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.EULER(2,3,4)
```

```text
0.0416666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `strouhal`

- **In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

- **Call:** `=DIMENSIONAL.STROUHAL(f, l, v)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | number (cell or value) | Hz | frequency | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `v` | number (cell or value) | m/s | flow speed | finite, greater than 0 |

- **Result:** number, the strouhal value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.STROUHAL(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `knudsen`

- **In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

- **Call:** `=DIMENSIONAL.KNUDSEN(lambda, l)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | number (cell or value) | m | mean distance between molecular collisions | finite, greater than 0 |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |

- **Result:** number, the knudsen value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.KNUDSEN(2,3)
```

```text
0.666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `weber`

- **In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

- **Call:** `=DIMENSIONAL.WEBER(rho, v, l, sigma)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | number (cell or value) | kg/m³ | density | finite, greater than 0 |
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `sigma` | number (cell or value) | N/m | surface tension | finite, greater than 0 |

- **Result:** number, the weber value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.WEBER(2,3,4,5)
```

```text
14.4000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `capillary`

- **In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

- **Call:** `=DIMENSIONAL.CAPILLARY(mu, v, sigma)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | number (cell or value) | Pa s | dynamic viscosity | finite, greater than 0 |
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `sigma` | number (cell or value) | N/m | surface tension | finite, greater than 0 |

- **Result:** number, the capillary value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.CAPILLARY(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `bond`

- **In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

- **Call:** `=DIMENSIONAL.BOND(drho, g, l, sigma)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `drho` | number (cell or value) | kg/m³ | signed density difference | finite, any sign |
| `g` | number (cell or value) | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `sigma` | number (cell or value) | N/m | surface tension | finite, greater than 0 |

- **Result:** number, the bond value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.BOND(2,3,4,5)
```

```text
19.2000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `archimedes`

- **In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

- **Call:** `=DIMENSIONAL.ARCHIMEDES(rho, drho, g, l, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | number (cell or value) | kg/m³ | density | finite, greater than 0 |
| `drho` | number (cell or value) | kg/m³ | signed density difference | finite, any sign |
| `g` | number (cell or value) | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `mu` | number (cell or value) | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** number, the archimedes value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.ARCHIMEDES(2,3,4,5,6)
```

```text
83.3333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `galilei`

- **In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

- **Call:** `=DIMENSIONAL.GALILEI(g, l, nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number (cell or value) | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `nu` | number (cell or value) | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** number, the galilei value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.GALILEI(2,3,4)
```

```text
3.37500000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `morton`

- **In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

- **Call:** `=DIMENSIONAL.MORTON(g, mu, drho, rho, sigma)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number (cell or value) | m/s² | acceleration due to gravity | finite, greater than 0 |
| `mu` | number (cell or value) | Pa s | dynamic viscosity | finite, 0 or greater |
| `drho` | number (cell or value) | kg/m³ | signed density difference | finite, any sign |
| `rho` | number (cell or value) | kg/m³ | density | finite, greater than 0 |
| `sigma` | number (cell or value) | N/m | surface tension | finite, greater than 0 |

- **Result:** number, the morton value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.MORTON(2,3,4,5,6)
```

```text
0.120000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `ohnesorge`

- **In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

- **Call:** `=DIMENSIONAL.OHNESORGE(mu, rho, sigma, l)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | number (cell or value) | Pa s | dynamic viscosity | finite, 0 or greater |
| `rho` | number (cell or value) | kg/m³ | density | finite, greater than 0 |
| `sigma` | number (cell or value) | N/m | surface tension | finite, greater than 0 |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |

- **Result:** number, the ohnesorge value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.OHNESORGE(2,3,4,5)
```

```text
0.258198889747
```

- **Method:** Uses scaled products and a square root.

### `dean`

- **In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

- **Call:** `=DIMENSIONAL.DEAN(rho, v, d, mu, dc)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | number (cell or value) | kg/m³ | density | finite, greater than 0 |
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `d` | number (cell or value) | m | pipe diameter | finite, greater than 0 |
| `mu` | number (cell or value) | Pa s | dynamic viscosity | finite, greater than 0 |
| `dc` | number (cell or value) | m | coil diameter | finite, greater than 0 |

- **Result:** number, the dean value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.DEAN(2,3,4,5,6)
```

```text
3.91918358845
```

- **Method:** Uses scaled products and a square root.

### `rossby`

- **In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

- **Call:** `=DIMENSIONAL.ROSSBY(v, f, l)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `f` | number (cell or value) | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |

- **Result:** number, the rossby value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.ROSSBY(2,3,4)
```

```text
0.166666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `ekman`

- **In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

- **Call:** `=DIMENSIONAL.EKMAN(nu, f, l)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | number (cell or value) | m²/s | kinematic viscosity | finite, 0 or greater |
| `f` | number (cell or value) | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |

- **Result:** number, the ekman value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.EKMAN(2,3,4)
```

```text
0.0416666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `cauchy`

- **In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

- **Call:** `=DIMENSIONAL.CAUCHY(rho, v, k_bulk)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | number (cell or value) | kg/m³ | density | finite, greater than 0 |
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `k_bulk` | number (cell or value) | Pa | bulk modulus | finite, greater than 0 |

- **Result:** number, the cauchy value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.CAUCHY(2,3,4)
```

```text
4.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stokes_number`

- **In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

- **Call:** `=DIMENSIONAL.STOKES_NUMBER(tau, v, l)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | number (cell or value) | s | particle relaxation time | finite, 0 or greater |
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |

- **Result:** number, the stokes number value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.STOKES_NUMBER(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `hartmann`

- **In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

- **Call:** `=DIMENSIONAL.HARTMANN(b, l, sigma_e, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | number (cell or value) | T | magnetic flux density | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `sigma_e` | number (cell or value) | S/m | electrical conductivity | finite, 0 or greater |
| `mu` | number (cell or value) | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** number, the hartmann value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.HARTMANN(2,3,4,5)
```

```text
5.36656314600
```

- **Method:** Uses scaled products and a square root.

### `prandtl`

- **In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

- **Call:** `=DIMENSIONAL.PRANDTL(cp, mu, k)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cp` | number (cell or value) | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `mu` | number (cell or value) | Pa s | dynamic viscosity | finite, greater than 0 |
| `k` | number (cell or value) | W/(m K) | thermal conductivity | finite, greater than 0 |

- **Result:** number, the prandtl value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.PRANDTL(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `nusselt`

- **In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

- **Call:** `=DIMENSIONAL.NUSSELT(h, l, k)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | number (cell or value) | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `k` | number (cell or value) | W/(m K) | thermal conductivity of the fluid | finite, greater than 0 |

- **Result:** number, the nusselt value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.NUSSELT(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `biot`

- **In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

- **Call:** `=DIMENSIONAL.BIOT(h, l, k)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | number (cell or value) | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `k` | number (cell or value) | W/(m K) | thermal conductivity of the solid | finite, greater than 0 |

- **Result:** number, the biot value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.BIOT(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `peclet`

- **In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

- **Call:** `=DIMENSIONAL.PECLET(v, l, alpha)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `alpha` | number (cell or value) | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** number, the peclet value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.PECLET(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stanton`

- **In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

- **Call:** `=DIMENSIONAL.STANTON(h, rho, v, cp)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | number (cell or value) | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `rho` | number (cell or value) | kg/m³ | density | finite, greater than 0 |
| `v` | number (cell or value) | m/s | flow speed | finite, greater than 0 |
| `cp` | number (cell or value) | J/(kg K) | specific heat capacity | finite, greater than 0 |

- **Result:** number, the stanton value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.STANTON(2,3,4,5)
```

```text
0.0333333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `fourier`

- **In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

- **Call:** `=DIMENSIONAL.FOURIER(alpha, t, l)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | number (cell or value) | m²/s | thermal diffusivity | finite, greater than 0 |
| `t` | number (cell or value) | s | elapsed time | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |

- **Result:** number, the fourier value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.FOURIER(2,3,4)
```

```text
0.375000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `jakob`

- **In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

- **Call:** `=DIMENSIONAL.JAKOB(cp, dt, h_fg)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cp` | number (cell or value) | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | number (cell or value) | K | wall temperature minus saturation temperature | finite, any sign |
| `h_fg` | number (cell or value) | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** number, the jakob value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.JAKOB(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `stefan`

- **In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

- **Call:** `=DIMENSIONAL.STEFAN(cp, dt, l_f)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cp` | number (cell or value) | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | number (cell or value) | K | signed temperature difference | finite, any sign |
| `l_f` | number (cell or value) | J/kg | latent heat of melting | finite, greater than 0 |

- **Result:** number, the stefan value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.STEFAN(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `graetz`

- **In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

- **Call:** `=DIMENSIONAL.GRAETZ(v, d, x, alpha)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `d` | number (cell or value) | m | pipe diameter | finite, greater than 0 |
| `x` | number (cell or value) | m | distance from the entrance | finite, greater than 0 |
| `alpha` | number (cell or value) | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** number, the graetz value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.GRAETZ(2,3,4,5)
```

```text
0.900000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `boiling`

- **In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

- **Call:** `=DIMENSIONAL.BOILING(q, mass_flux, h_fg)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or value) | W/m² | heat flux at the surface | finite, 0 or greater |
| `mass_flux` | number (cell or value) | kg/(m² s) | mass flow per area | finite, greater than 0 |
| `h_fg` | number (cell or value) | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** number, the boiling value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.BOILING(2,3,4)
```

```text
0.166666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `schmidt`

- **In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

- **Call:** `=DIMENSIONAL.SCHMIDT(nu, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | number (cell or value) | m²/s | kinematic viscosity | finite, greater than 0 |
| `d` | number (cell or value) | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** number, the schmidt value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.SCHMIDT(2,3)
```

```text
0.666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `sherwood`

- **In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

- **Call:** `=DIMENSIONAL.SHERWOOD(hm, l, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hm` | number (cell or value) | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `d` | number (cell or value) | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** number, the sherwood value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.SHERWOOD(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `lewis`

- **In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

- **Call:** `=DIMENSIONAL.LEWIS(alpha, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | number (cell or value) | m²/s | thermal diffusivity | finite, greater than 0 |
| `d` | number (cell or value) | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** number, the lewis value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.LEWIS(2,3)
```

```text
0.666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mass_peclet`

- **In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

- **Call:** `=DIMENSIONAL.MASS_PECLET(v, l, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | number (cell or value) | m/s | flow speed | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `d` | number (cell or value) | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** number, the mass peclet value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.MASS_PECLET(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `damkohler`

- **In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

- **Call:** `=DIMENSIONAL.DAMKOHLER(k, l, v)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number (cell or value) | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `v` | number (cell or value) | m/s | flow speed | finite, greater than 0 |

- **Result:** number, the damkohler value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.DAMKOHLER(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `thiele_modulus`

- **In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

- **Call:** `=DIMENSIONAL.THIELE_MODULUS(l, k, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | number (cell or value) | m | characteristic length | finite, 0 or greater |
| `k` | number (cell or value) | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `d` | number (cell or value) | m²/s | effective diffusivity inside the material | finite, greater than 0 |

- **Result:** number, the thiele modulus value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.THIELE_MODULUS(2,3,4)
```

```text
1.73205080757
```

- **Method:** Uses scaled products and a square root.

### `mass_stanton`

- **In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

- **Call:** `=DIMENSIONAL.MASS_STANTON(hm, v)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hm` | number (cell or value) | m/s | mass transfer coefficient | finite, 0 or greater |
| `v` | number (cell or value) | m/s | flow speed | finite, greater than 0 |

- **Result:** number, the mass stanton value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.MASS_STANTON(2,3)
```

```text
0.666666666667
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `mass_biot`

- **In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

- **Call:** `=DIMENSIONAL.MASS_BIOT(hm, l, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hm` | number (cell or value) | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | number (cell or value) | m | characteristic length | finite, greater than 0 |
| `d` | number (cell or value) | m²/s | diffusivity inside the solid | finite, greater than 0 |

- **Result:** number, the mass biot value (unit 1).

- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.MASS_BIOT(2,3,4)
```

```text
1.50000000000
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `rank`

- **In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

- **Call:** `=DIMENSIONAL.RANK(vars)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | range, 1 to 16 rows by 7 columns | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |

- **Result:** number, unit 1: the rank, from 0 to 7.

- **Errors:** The variable list breaks its listed limits. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.RANK({1,-3,0,0,0,0,0;0,1,-1,0,0,0,0;0,1,0,0,0,0,0;1,-1,-1,0,0,0,0})
```

```text
3.00000000000
```

- **Method:** Uses exact rational row reduction.

### `product_dimension`

- **In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

- **Call:** `=DIMENSIONAL.PRODUCT_DIMENSION(vars, exponents)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | range, 1 to 16 rows by 7 columns | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |
| `exponents` | range, one column | unit 1 | one integer power for each variable | as many powers as variables; whole numbers |

- **Result:** 1 row by 7 columns of whole numbers: the exponents of the product.

- **Errors:** The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.PRODUCT_DIMENSION({1,-3,0,0,0,0,0;0,1,-1,0,0,0,0;0,1,0,0,0,0,0;1,-1,-1,0,0,0,0},{1;1;1;-1})
```

```text
0, 0, 0, 0, 0, 0, 0
```

- **Method:** Sums the weighted dimension exponents in wider integer arithmetic.

### `format_dimension`

- **In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

- **Call:** `=DIMENSIONAL.FORMAT_DIMENSION(d, capacity)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | range, 1 row by 7 columns | unit 1 | the dimension to write as text | seven exponents |
| `capacity` | number | unit 1 | size of the text buffer, with the end mark | optional; the text must fit |

- **Result:** text: the dimension text.

- **Errors:** The buffer is too short. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.FORMAT_DIMENSION({1,-1,-2,0,0,0,0},64)
```

```text
M L^-1 T^-2
```

- **Method:** Writes nonzero powers in base-quantity order.

### `parse_dimension`

- **In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

- **Call:** `=DIMENSIONAL.PARSE_DIMENSION(text)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | text | no unit | dimension text with the symbols M, L, T, I, Theta (or the temperature symbol), N and J and signed powers | must follow the dimension text grammar |

- **Result:** 1 row by 7 columns of whole numbers: the exponents.

- **Errors:** The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.PARSE_DIMENSION("M L^-1 T^-2")
```

```text
1, -1, -2, 0, 0, 0, 0
```

- **Method:** Splits symbols and powers, then adds matching exponents with checked arithmetic.

### `nullspace_basis`

- **In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

- **Call:** `=DIMENSIONAL.NULLSPACE_BASIS(vars)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | range, 1 to 16 rows by 7 columns | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |

- **Result:** whole numbers, spilled: one row for each basis vector, one column for each variable.

- **Errors:** The variables are invalid, output space is short, or an exact result exceeds its integer range. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.NULLSPACE_BASIS({1,-3,0,0,0,0,0;0,1,-1,0,0,0,0;0,1,0,0,0,0,0;1,-1,-1,0,0,0,0})
```

```text
-1, -1, -1, 1
```

- **Method:** Reduces the matrix and makes each free-column vector a primitive integer vector.

### `default_repeating`

- **In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

- **Call:** `=DIMENSIONAL.DEFAULT_REPEATING(vars)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | range, 1 to 16 rows by 7 columns | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |

- **Result:** whole numbers, spilled: one row for each chosen variable index.

- **Errors:** The variables are invalid or output space is short. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.DEFAULT_REPEATING({1,-3,0,0,0,0,0;0,1,-1,0,0,0,0;0,1,0,0,0,0,0;1,-1,-1,0,0,0,0})
```

```text
0; 1; 2
```

- **Method:** Uses exact rational row reduction.

### `repeating_by_preference`

- **In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

- **Call:** `=DIMENSIONAL.REPEATING_BY_PREFERENCE(vars, order)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | range, 1 to 16 rows by 7 columns | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |
| `order` | range, one column | unit 1 | the order of preference for the variables | each variable index once |

- **Result:** whole numbers, spilled: one row for each chosen variable index.

- **Errors:** The variables are invalid, order is not a permutation, or output space is short. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.REPEATING_BY_PREFERENCE({1,-3,0,0,0,0,0;0,1,-1,0,0,0,0;0,1,0,0,0,0,0;1,-1,-1,0,0,0,0},{0;1;2;3})
```

```text
0; 1; 2
```

- **Method:** Uses exact rational row reduction.

### `is_repeating_set`

- **In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

- **Call:** `=DIMENSIONAL.IS_REPEATING_SET(vars, repeating)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | range, 1 to 16 rows by 7 columns | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |
| `repeating` | range, one column | unit 1 | the chosen repeating variables | zero-based; each index is below the variable count |

- **Result:** boolean: TRUE when the set is a repeating set.

- **Errors:** The variables are invalid or an index is repeated or outside the variable list. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.IS_REPEATING_SET({1,-3,0,0,0,0,0;0,1,-1,0,0,0,0;0,1,0,0,0,0,0;1,-1,-1,0,0,0,0},{0;1;2})
```

```text
TRUE
```

- **Method:** Uses exact rational row reduction.

### `pi_groups`

- **In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

- **Call:** `=DIMENSIONAL.PI_GROUPS(vars, repeating)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | range, 1 to 16 rows by 7 columns | unit 1 | one row of seven exponents for each variable, in the order M, L, T, I, Theta, N, J | 1 to 16 variables; each exponent from -16 to 16 |
| `repeating` | range, one column | unit 1 | the chosen repeating variables; as many as the rank | zero-based; each index is below the variable count |

- **Result:** whole numbers, spilled: one row for each group; each variable gives a numerator and a denominator, in that order.

- **Errors:** The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.PI_GROUPS({1,-3,0,0,0,0,0;0,1,-1,0,0,0,0;0,1,0,0,0,0,0;1,-1,-1,0,0,0,0},{0;1;2})
```

```text
-1, 1, -1, 1, -1, 1, 1, 1
```

- **Method:** Uses exact rational row reduction.

### `pi_value`

- **In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

- **Call:** `=DIMENSIONAL.PI_VALUE(group, values)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `group` | range, 1 to 16 rows by 2 columns | unit 1 | the powers of the group, one for each value | 1 to 16 powers; denominator 1 or 2; from -16 to 16 |
| `values` | range, one column | coherent units that match the group | one value for each power | finite and greater than 0 |

- **Result:** number, unit 1: the group value.

- **Errors:** The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.PI_VALUE({1,1;1,1;1,1;-1,1},{2;3;4;5})
```

```text
4.80000000000
```

- **Method:** Uses scaled products and a square root for half-integer powers.

### `prototype_value`

- **In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

- **Call:** `=DIMENSIONAL.PROTOTYPE_VALUE(group, model, prototype, unknown)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `group` | range, 1 to 16 rows by 2 columns | unit 1 | the powers of the group | 1 to 16 powers; denominator 1 or 2; from -16 to 16 |
| `model` | range, one column | coherent units that match the group | one value for each power, from the model | finite and greater than 0 |
| `prototype` | range, one column | coherent units that match the group | one value for each power, from the prototype | finite and greater than 0; the unknown place holds any such value |
| `unknown` | number | unit 1 | the index of the power that has the unknown value | the power there is 1 or -1 |

- **Result:** number, in the unit of the unknown value.

- **Errors:** The group, model, prototype or unknown breaks its listed rules, or the result overflows. The cell shows `#NUM!` for a bad value or a result out of range, and `#VALUE!` for a malformed range. Correct the argument that the hover message names.

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.PROTOTYPE_VALUE({1,1;1,1;1,1;-1,1},{2;3;4;5},{2;3;6;5},2)
```

```text
4.00000000000
```

- **Method:** Solves the equal group values with scaled products and a square root.


<!-- uncertain-start -->
## Uncertainty

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/numbers-with-an-uncertainty.md) has one worked example, warnings, unavailable outputs and correlated inputs.

Existing formulas do not change: a formula such as `=DIMENSIONAL.REYNOLDS(2,3,4,2)` gives the same number as before.

Each function that has measured inputs has a twin with `_U` at the end of its name. The same name cannot work, because one cell holds one number. The twin gives a row of three cells that spill to the right: the value, its standard deviation (std_dev) and a note.

- The arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. A standard deviation has the unit of its input; for a temperature it is a difference.
- An empty standard deviation cell counts as 0, which means that the input is exact. If all inputs are exact, the std_dev is 0.
- The value is the same number as the plain formula gives.
- The note cell is empty, or it has the text `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. The result is still complete.
- If no valid std_dev exists for the result, the first two cells show `#N/A` and the note cell gives the reason.
- A standard deviation that is negative, infinite or not a number shows `#NUM!`, like any other bad input. The hover text names std_dev.

Plain and uncertain formula side by side:

| Plain | With standard deviations |
|---|---|
| `=DIMENSIONAL.REYNOLDS(2,3,4,2)` | `=DIMENSIONAL.REYNOLDS_U(2,3,4,2,0.01,0.01,0.01,0.01)` |

Every function of the table above has a `_U` twin. All of them are in scope, so no function is missing. The functions that take a range (`RANK`, `PRODUCT_DIMENSION`, `FORMAT_DIMENSION`, `PARSE_DIMENSION`, `NULLSPACE_BASIS`, `DEFAULT_REPEATING`, `REPEATING_BY_PREFERENCE`, `IS_REPEATING_SET`, `PI_GROUPS`, `PI_VALUE`, `PROTOTYPE_VALUE`) and `CATALOG` and `FIND` have no `_U` twin, because they have no measured inputs.

### `grashof_u`

- **In plain words:** Calculates the grashof number with input standard deviations.

- **Name:** `DIMENSIONAL.GRASHOF_U`

- **Call:** `=DIMENSIONAL.GRASHOF_U(g, beta, dt, l, nu, g_sd, beta_sd, dt_sd, l_sd, nu_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.GRASHOF_U(2,3,4,5,6,0.01,0.01,0.01,0.01,0.01)
```

```text
83.3333333333, 0.788247979092, 
```

### `rayleigh_u`

- **In plain words:** Calculates the rayleigh number with input standard deviations.

- **Name:** `DIMENSIONAL.RAYLEIGH_U`

- **Call:** `=DIMENSIONAL.RAYLEIGH_U(g, beta, dt, l, nu, alpha, g_sd, beta_sd, dt_sd, l_sd, nu_sd, alpha_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.RAYLEIGH_U(2,3,4,5,6,7,0.01,0.01,0.01,0.01,0.01,0.01)
```

```text
71.4285714286, 0.651449346534, 
```

### `richardson_u`

- **In plain words:** Calculates the richardson number with input standard deviations.

- **Name:** `DIMENSIONAL.RICHARDSON_U`

- **Call:** `=DIMENSIONAL.RICHARDSON_U(g, beta, dt, l, v, g_sd, beta_sd, dt_sd, l_sd, v_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.RICHARDSON_U(2,3,4,5,6,0.01,0.01,0.01,0.01,0.01)
```

```text
3.33333333333, 0.0252701453679, 
```

### `eckert_u`

- **In plain words:** Calculates the eckert number with input standard deviations.

- **Name:** `DIMENSIONAL.ECKERT_U`

- **Call:** `=DIMENSIONAL.ECKERT_U(v, cp, dt, v_sd, cp_sd, dt_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.ECKERT_U(2,3,4,0.01,0.01,0.01)
```

```text
0.333333333333, 0.00361111111111, 
```

### `reynolds_u`

- **In plain words:** Calculates the reynolds number with input standard deviations.

- **Name:** `DIMENSIONAL.REYNOLDS_U`

- **Call:** `=DIMENSIONAL.REYNOLDS_U(rho, v, l, mu, rho_sd, v_sd, l_sd, mu_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.REYNOLDS_U(2,3,4,5,0.01,0.01,0.01,0.01)
```

```text
4.80000000000, 0.0326827171453, 
```

### `reynolds_kinematic_u`

- **In plain words:** Calculates the reynolds kinematic number with input standard deviations.

- **Name:** `DIMENSIONAL.REYNOLDS_KINEMATIC_U`

- **Call:** `=DIMENSIONAL.REYNOLDS_KINEMATIC_U(v, l, nu, v_sd, l_sd, nu_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.REYNOLDS_KINEMATIC_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `mach_u`

- **In plain words:** Calculates the mach number with input standard deviations.

- **Name:** `DIMENSIONAL.MACH_U`

- **Call:** `=DIMENSIONAL.MACH_U(v, c, v_sd, c_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.MACH_U(2,3,0.01,0.01)
```

```text
0.666666666667, 0.00400616808385, 
```

### `froude_u`

- **In plain words:** Calculates the froude number with input standard deviations.

- **Name:** `DIMENSIONAL.FROUDE_U`

- **Call:** `=DIMENSIONAL.FROUDE_U(v, g, l, v_sd, g_sd, l_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.FROUDE_U(2,3,4,0.01,0.01,0.01)
```

```text
0.577350269190, 0.00312731395811, 
```

### `euler_u`

- **In plain words:** Calculates the euler number with input standard deviations.

- **Name:** `DIMENSIONAL.EULER_U`

- **Call:** `=DIMENSIONAL.EULER_U(dp, rho, v, dp_sd, rho_sd, v_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.EULER_U(2,3,4,0.01,0.01,0.01)
```

```text
0.0416666666667, 0.000325723316654, 
```

### `strouhal_u`

- **In plain words:** Calculates the strouhal number with input standard deviations.

- **Name:** `DIMENSIONAL.STROUHAL_U`

- **Call:** `=DIMENSIONAL.STROUHAL_U(f, l, v, f_sd, l_sd, v_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.STROUHAL_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `knudsen_u`

- **In plain words:** Calculates the knudsen number with input standard deviations.

- **Name:** `DIMENSIONAL.KNUDSEN_U`

- **Call:** `=DIMENSIONAL.KNUDSEN_U(lambda, l, lambda_sd, l_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.KNUDSEN_U(2,3,0.01,0.01)
```

```text
0.666666666667, 0.00400616808385, 
```

### `weber_u`

- **In plain words:** Calculates the weber number with input standard deviations.

- **Name:** `DIMENSIONAL.WEBER_U`

- **Call:** `=DIMENSIONAL.WEBER_U(rho, v, l, sigma, rho_sd, v_sd, l_sd, sigma_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.WEBER_U(2,3,4,5,0.01,0.01,0.01,0.01)
```

```text
14.4000000000, 0.128551312712, 
```

### `capillary_u`

- **In plain words:** Calculates the capillary number with input standard deviations.

- **Name:** `DIMENSIONAL.CAPILLARY_U`

- **Call:** `=DIMENSIONAL.CAPILLARY_U(mu, v, sigma, mu_sd, v_sd, sigma_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.CAPILLARY_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `bond_u`

- **In plain words:** Calculates the bond number with input standard deviations.

- **Name:** `DIMENSIONAL.BOND_U`

- **Call:** `=DIMENSIONAL.BOND_U(drho, g, l, sigma, drho_sd, g_sd, l_sd, sigma_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.BOND_U(2,3,4,5,0.01,0.01,0.01,0.01)
```

```text
19.2000000000, 0.154927595992, 
```

### `archimedes_u`

- **In plain words:** Calculates the archimedes number with input standard deviations.

- **Name:** `DIMENSIONAL.ARCHIMEDES_U`

- **Call:** `=DIMENSIONAL.ARCHIMEDES_U(rho, drho, g, l, mu, rho_sd, drho_sd, g_sd, l_sd, mu_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.ARCHIMEDES_U(2,3,4,5,6,0.01,0.01,0.01,0.01,0.01)
```

```text
83.3333333333, 0.788247979092, 
```

### `galilei_u`

- **In plain words:** Calculates the galilei number with input standard deviations.

- **Name:** `DIMENSIONAL.GALILEI_U`

- **Call:** `=DIMENSIONAL.GALILEI_U(g, l, nu, g_sd, l_sd, nu_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.GALILEI_U(2,3,4,0.01,0.01,0.01)
```

```text
3.37500000000, 0.0413351394095, 
```

### `morton_u`

- **In plain words:** Calculates the morton number with input standard deviations.

- **Name:** `DIMENSIONAL.MORTON_U`

- **Call:** `=DIMENSIONAL.MORTON_U(g, mu, drho, rho, sigma, g_sd, mu_sd, drho_sd, rho_sd, sigma_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.MORTON_U(2,3,4,5,6,0.01,0.01,0.01,0.01,0.01)
```

```text
0.120000000000, 0.00189747200243, 
```

### `ohnesorge_u`

- **In plain words:** Calculates the ohnesorge number with input standard deviations.

- **Name:** `DIMENSIONAL.OHNESORGE_U`

- **Call:** `=DIMENSIONAL.OHNESORGE_U(mu, rho, sigma, l, mu_sd, rho_sd, sigma_sd, l_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.OHNESORGE_U(2,3,4,5,0.01,0.01,0.01,0.01)
```

```text
0.258198889747, 0.00142221137149, 
```

### `dean_u`

- **In plain words:** Calculates the dean number with input standard deviations.

- **Name:** `DIMENSIONAL.DEAN_U`

- **Call:** `=DIMENSIONAL.DEAN_U(rho, v, d, mu, dc, rho_sd, v_sd, d_sd, mu_sd, dc_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.DEAN_U(2,3,4,5,6,0.01,0.01,0.01,0.01,0.01)
```

```text
3.91918358845, 0.0290305586121, 
```

### `rossby_u`

- **In plain words:** Calculates the rossby number with input standard deviations.

- **Name:** `DIMENSIONAL.ROSSBY_U`

- **Call:** `=DIMENSIONAL.ROSSBY_U(v, f, l, v_sd, f_sd, l_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.ROSSBY_U(2,3,4,0.01,0.01,0.01)
```

```text
0.166666666667, 0.00108475689943, 
```

### `ekman_u`

- **In plain words:** Calculates the ekman number with input standard deviations.

- **Name:** `DIMENSIONAL.EKMAN_U`

- **Call:** `=DIMENSIONAL.EKMAN_U(nu, f, l, nu_sd, f_sd, l_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.EKMAN_U(2,3,4,0.01,0.01,0.01)
```

```text
0.0416666666667, 0.000325723316654, 
```

### `cauchy_u`

- **In plain words:** Calculates the cauchy number with input standard deviations.

- **Name:** `DIMENSIONAL.CAUCHY_U`

- **Call:** `=DIMENSIONAL.CAUCHY_U(rho, v, k_bulk, rho_sd, v_sd, k_bulk_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.CAUCHY_U(2,3,4,0.01,0.01,0.01)
```

```text
4.50000000000, 0.0391511494084, 
```

### `stokes_number_u`

- **In plain words:** Calculates the stokes number number with input standard deviations.

- **Name:** `DIMENSIONAL.STOKES_NUMBER_U`

- **Call:** `=DIMENSIONAL.STOKES_NUMBER_U(tau, v, l, tau_sd, v_sd, l_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.STOKES_NUMBER_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `hartmann_u`

- **In plain words:** Calculates the hartmann number with input standard deviations.

- **Name:** `DIMENSIONAL.HARTMANN_U`

- **Call:** `=DIMENSIONAL.HARTMANN_U(b, l, sigma_e, mu, b_sd, l_sd, sigma_e_sd, mu_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.HARTMANN_U(2,3,4,5,0.01,0.01,0.01,0.01)
```

```text
5.36656314600, 0.0333736422945, 
```

### `prandtl_u`

- **In plain words:** Calculates the prandtl number with input standard deviations.

- **Name:** `DIMENSIONAL.PRANDTL_U`

- **Call:** `=DIMENSIONAL.PRANDTL_U(cp, mu, k, cp_sd, mu_sd, k_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.PRANDTL_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `nusselt_u`

- **In plain words:** Calculates the nusselt number with input standard deviations.

- **Name:** `DIMENSIONAL.NUSSELT_U`

- **Call:** `=DIMENSIONAL.NUSSELT_U(h, l, k, h_sd, l_sd, k_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.NUSSELT_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `biot_u`

- **In plain words:** Calculates the biot number with input standard deviations.

- **Name:** `DIMENSIONAL.BIOT_U`

- **Call:** `=DIMENSIONAL.BIOT_U(h, l, k, h_sd, l_sd, k_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.BIOT_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `peclet_u`

- **In plain words:** Calculates the peclet number with input standard deviations.

- **Name:** `DIMENSIONAL.PECLET_U`

- **Call:** `=DIMENSIONAL.PECLET_U(v, l, alpha, v_sd, l_sd, alpha_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.PECLET_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `stanton_u`

- **In plain words:** Calculates the stanton number with input standard deviations.

- **Name:** `DIMENSIONAL.STANTON_U`

- **Call:** `=DIMENSIONAL.STANTON_U(h, rho, v, cp, h_sd, rho_sd, v_sd, cp_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.STANTON_U(2,3,4,5,0.01,0.01,0.01,0.01)
```

```text
0.0333333333333, 0.000226963313509, 
```

### `fourier_u`

- **In plain words:** Calculates the fourier number with input standard deviations.

- **Name:** `DIMENSIONAL.FOURIER_U`

- **Call:** `=DIMENSIONAL.FOURIER_U(alpha, t, l, alpha_sd, t_sd, l_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.FOURIER_U(2,3,4,0.01,0.01,0.01)
```

```text
0.375000000000, 0.00293150984989, 
```

### `jakob_u`

- **In plain words:** Calculates the jakob number with input standard deviations.

- **Name:** `DIMENSIONAL.JAKOB_U`

- **Call:** `=DIMENSIONAL.JAKOB_U(cp, dt, h_fg, cp_sd, dt_sd, h_fg_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.JAKOB_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `stefan_u`

- **In plain words:** Calculates the stefan number with input standard deviations.

- **Name:** `DIMENSIONAL.STEFAN_U`

- **Call:** `=DIMENSIONAL.STEFAN_U(cp, dt, l_f, cp_sd, dt_sd, l_f_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.STEFAN_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `graetz_u`

- **In plain words:** Calculates the graetz number with input standard deviations.

- **Name:** `DIMENSIONAL.GRAETZ_U`

- **Call:** `=DIMENSIONAL.GRAETZ_U(v, d, x, alpha, v_sd, d_sd, x_sd, alpha_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.GRAETZ_U(2,3,4,5,0.01,0.01,0.01,0.01)
```

```text
0.900000000000, 0.00803445704451, 
```

### `boiling_u`

- **In plain words:** Calculates the boiling number with input standard deviations.

- **Name:** `DIMENSIONAL.BOILING_U`

- **Call:** `=DIMENSIONAL.BOILING_U(q, mass_flux, h_fg, q_sd, mass_flux_sd, h_fg_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.BOILING_U(2,3,4,0.01,0.01,0.01)
```

```text
0.166666666667, 0.00108475689943, 
```

### `schmidt_u`

- **In plain words:** Calculates the schmidt number with input standard deviations.

- **Name:** `DIMENSIONAL.SCHMIDT_U`

- **Call:** `=DIMENSIONAL.SCHMIDT_U(nu, d, nu_sd, d_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.SCHMIDT_U(2,3,0.01,0.01)
```

```text
0.666666666667, 0.00400616808385, 
```

### `sherwood_u`

- **In plain words:** Calculates the sherwood number with input standard deviations.

- **Name:** `DIMENSIONAL.SHERWOOD_U`

- **Call:** `=DIMENSIONAL.SHERWOOD_U(hm, l, d, hm_sd, l_sd, d_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.SHERWOOD_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `lewis_u`

- **In plain words:** Calculates the lewis number with input standard deviations.

- **Name:** `DIMENSIONAL.LEWIS_U`

- **Call:** `=DIMENSIONAL.LEWIS_U(alpha, d, alpha_sd, d_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.LEWIS_U(2,3,0.01,0.01)
```

```text
0.666666666667, 0.00400616808385, 
```

### `mass_peclet_u`

- **In plain words:** Calculates the mass peclet number with input standard deviations.

- **Name:** `DIMENSIONAL.MASS_PECLET_U`

- **Call:** `=DIMENSIONAL.MASS_PECLET_U(v, l, d, v_sd, l_sd, d_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.MASS_PECLET_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `damkohler_u`

- **In plain words:** Calculates the damkohler number with input standard deviations.

- **Name:** `DIMENSIONAL.DAMKOHLER_U`

- **Call:** `=DIMENSIONAL.DAMKOHLER_U(k, l, v, k_sd, l_sd, v_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.DAMKOHLER_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

### `thiele_modulus_u`

- **In plain words:** Calculates the thiele modulus number with input standard deviations.

- **Name:** `DIMENSIONAL.THIELE_MODULUS_U`

- **Call:** `=DIMENSIONAL.THIELE_MODULUS_U(l, k, d, l_sd, k_sd, d_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.THIELE_MODULUS_U(2,3,4,0.01,0.01,0.01)
```

```text
1.73205080757, 0.00938194187433, 
```

### `mass_stanton_u`

- **In plain words:** Calculates the mass stanton number with input standard deviations.

- **Name:** `DIMENSIONAL.MASS_STANTON_U`

- **Call:** `=DIMENSIONAL.MASS_STANTON_U(hm, v, hm_sd, v_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.MASS_STANTON_U(2,3,0.01,0.01)
```

```text
0.666666666667, 0.00400616808385, 
```

### `mass_biot_u`

- **In plain words:** Calculates the mass biot number with input standard deviations.

- **Name:** `DIMENSIONAL.MASS_BIOT_U`

- **Call:** `=DIMENSIONAL.MASS_BIOT_U(hm, l, d, hm_sd, l_sd, d_sd)`

- **Example:**

<!-- checked cell example -->
```excel
=DIMENSIONAL.MASS_BIOT_U(2,3,4,0.01,0.01,0.01)
```

```text
1.50000000000, 0.00976281209488, 
```

<!-- uncertain-end -->

## Errors

| Engine error | Excel cell | Cause and what to correct |
| --- | --- | --- |
| `invalid_input` | `#NUM!` | An argument is not allowed: not finite, or outside its limits. The function reports the first invalid argument in signature order (the input order shown in the call). Correct that argument first. |
| `no_value` | `#NUM!` | The arguments are valid, but the result is out of the number range. Use smaller or larger values. |
| Other errors, including `bad_call` | `#VALUE!` | The call is malformed, for example a dimension row that does not have seven exponents. Correct the range. |

Hover over an error cell to see its message. The message holds the error name, the input name and the reason, for example `invalid_input (mu): must be finite and greater than 0`. `#N/A` is not used today. The XLL shows the cell error without the hover text.

## Number types

- Every number is a double (`f64`). There is no single-precision choice.
- Whole numbers must be safe integers: magnitude at most 9007199254740991. Dimension exponents are `i32` values from -2147483648 to 2147483647 where a function takes a full dimension.
- A result with a unit of 1 has no unit. `PROTOTYPE_VALUE` returns the unit of the unknown value.
- A function that returns text gives text. `IS_REPEATING_SET` gives a boolean.

## Accuracy

The tests run every function through the same binding code as the add-in and compare the results with the results of the native Rust code and with stored reference results. Each stored row states its own tolerance. The example values on this page come from the same replay, so they match the code.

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

These notes are for people who maintain the add-in. The XLL page ([docs/excel-xll.md](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel-xll.md)) holds the XLL install and technical text.

### How it works


The manifest selects namespace `DIMENSIONAL` and the shared runtime page
`excel/src/functions.html`. That page loads Office.js and `register.js`. After Office is ready,
the runtime fetches the colocated wasm module, calls `load`, sets the engine and error factory,
and associates each function id with its TypeScript wrapper. Wrappers use `engine().f64`.

`excel/generated/functions.json` is generated from the `@customfunction` and `@param` JSDoc in
`excel/src/functions.ts`; it supplies Excel names, descriptions, argument types and scalar or
matrix shapes. Do not edit it by hand. `node excel/tools/addin.mjs functions-json` regenerates it;
`node excel/tools/addin.mjs functions-json --check` verifies it without writing.

The JavaScript wrapper in `wasm/js/dimensional.js` calls the Rust `wasm/` member's C ABI.
That member uses the C library code in `capi/`, which calls the Rust dimensional-analysis core.
See [the wasm document](wasm.md) for its ABI and error details. Mathematical definitions and
source provenance remain those of the Rust module documentation; no additional citations apply.

### Lint and tests


Install the host tools outside the checkout as an owner step:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select a different tool prefix. There is no runtime npm dependency;
the gate never runs `npm install`. TypeScript must support erasable syntax and Node must support
`--experimental-strip-types` (Node 22.6 or later).

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps are:

- Check `functions.json` against JSDoc.
- Run `tsc --strict --noEmit` on the source and, with `@types/node`, on the test modules.
- Check lint exception syntax; run typescript-eslint strict checks and `prettier --check excel`.
- Check the manifest's XML, version, namespace and resource references offline.
- Run every `excel/tests/*.test.ts` under `node:test` over the wasm module, with no Excel needed.
  The gate sets `RICEMATH_DIMENSIONAL_WASM` to the built module and
  `RICEMATH_DIMENSIONAL_RESULTS` to native fixture results. Tests replay generated fixtures,
  check errors and registration, and compare this document's example output and source.
- Build the add-in into `target/excel/dist`.

Missing tools print SKIPPED; the Node execution step also requires the installed wasm Rust target.
A successful gate exits 0 and ends with `GATE GREEN`. The only allowed lint exception syntax is
`// eslint-disable-next-line <rule> -- <reason>`; name the rule and give a reason on that line.

To run the document check alone after the wasm build:

```sh
RICEMATH_DIMENSIONAL_WASM="$PWD/target/wasm/ricemath_dimensional_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

The document test also replays every `<!-- checked cell example -->` block on this page and compares its output with the `text` block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
