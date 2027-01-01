# @ricemath/dimensional, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

This library helps you compare measurements in a calculation.
It finds combinations that give the same answer when you change the units.
For example, you can compare flow in a small test pipe with flow in a larger pipe.
You supply measurements such as speed, pipe width and the fluid's resistance to flow.
The library gives you numbers that help you compare the two flows.
Engineers, scientists and students can use it in their own programs.

This package works in Node and in the browser. Every number comes from the packaged `.wasm` file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/dimensional
```

- Use Node 22 or later, or a browser with WebAssembly.
- The package is an ES module only. Use `import`, not `require`.
- TypeScript types come with the package (`dimensional.d.ts`).
- Import line: `import {load, DimensionalError, STATUS} from "@ricemath/dimensional";`

## Quick start

Node: get a result.

```js
import {load} from "@ricemath/dimensional";

const m = await load();
console.log(m.f64.reynolds(2, 3, 5, 2));
console.log(m.f32.mach(6, 2));
console.log(m.f64.nusselt(10, 2, 4));
```

Printed result:

```text
15
3
5
```

Node: show an error.

```js
import {load, DimensionalError} from "@ricemath/dimensional";

const m = await load();
try {
  m.f64.reynolds(1, 1, 1, 0);
} catch (e) {
  if (e instanceof DimensionalError) console.log(e.status, e.code, e.input);
}
```

Printed result:

```text
1025 invalid_input mu
```

Browser: `load()` with no argument loads `dimensional.wasm` from the folder of `dimensional.js`.
A bundler can move the `.wasm` file. Then give `load` the bytes or a compiled `WebAssembly.Module`.

```js
import {load} from "@ricemath/dimensional";

const bytes = await (await fetch("/assets/dimensional.wasm")).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Each of `f64` and `f32` has the functions below. An `f32` function rounds each argument to f32 and widens the result to f64.
Each example below uses `m` from `const m = await load();`.

| Group | Functions |
| --- | --- |
| Flow and force numbers | [`reynolds`](#reynolds), [`reynoldsKinematic`](#reynoldskinematic), [`mach`](#mach), [`froude`](#froude), [`euler`](#euler), [`strouhal`](#strouhal), [`knudsen`](#knudsen), [`weber`](#weber), [`capillary`](#capillary), [`bond`](#bond) |
| Heat transfer numbers | [`prandtl`](#prandtl), [`nusselt`](#nusselt), [`biot`](#biot), [`peclet`](#peclet), [`stanton`](#stanton), [`fourier`](#fourier) |
| Mass transfer numbers | [`schmidt`](#schmidt), [`sherwood`](#sherwood), [`lewis`](#lewis), [`massPeclet`](#masspeclet), [`massStanton`](#massstanton), [`massBiot`](#massbiot) |
| Convection numbers | [`grashof`](#grashof), [`rayleigh`](#rayleigh), [`richardson`](#richardson), [`eckert`](#eckert) |
| Other named numbers | [`archimedes`](#archimedes), [`galilei`](#galilei), [`morton`](#morton), [`ohnesorge`](#ohnesorge), [`dean`](#dean), [`rossby`](#rossby), [`ekman`](#ekman), [`cauchy`](#cauchy), [`stokesNumber`](#stokesnumber), [`hartmann`](#hartmann), [`jakob`](#jakob), [`stefan`](#stefan), [`graetz`](#graetz), [`boiling`](#boiling), [`damkohler`](#damkohler), [`thieleModulus`](#thielemodulus) |
| Buckingham Pi analysis | [`rank`](#rank), [`nullspaceBasis`](#nullspacebasis), [`defaultRepeating`](#defaultrepeating), [`repeatingByPreference`](#repeatingbypreference), [`isRepeatingSet`](#isrepeatingset), [`piGroups`](#pigroups), [`piValue`](#pivalue), [`prototypeValue`](#prototypevalue), [`productDimension`](#productdimension), [`echelonForm`](#echelonform) |
| Dimension arithmetic | [`dimensionProduct`](#dimensionproduct), [`dimensionQuotient`](#dimensionquotient), [`dimensionPower`](#dimensionpower) |
| Exact fractions | [`rationalNew`](#rationalnew), [`rationalCheckedAdd`](#rationalcheckedadd), [`rationalCheckedSub`](#rationalcheckedsub), [`rationalCheckedMul`](#rationalcheckedmul), [`rationalCheckedDiv`](#rationalcheckeddiv), [`rationalCheckedNeg`](#rationalcheckedneg) |
| Text and catalog | [`parseDimension`](#parsedimension), [`formatDimension`](#formatdimension), [`find`](#find), [`catalog`](#catalog) |
| Call by name | [`call`](#call) |

### `reynolds`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

- **Call:** `m.f64.reynolds(rho, v, l, mu)`. Single precision: `m.f32.reynolds(rho, v, l, mu)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `number` | kg/m³ | density | finite, greater than 0 |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `mu` | `number` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `number`. The reynolds value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.reynolds(2, 3, 5, 7));
console.log(m.f32.reynolds(2, 3, 5, 7));
```

Printed result:

```text
4.285714285714286
4.285714149475098
```

### `reynoldsKinematic`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

- **Call:** `m.f64.reynoldsKinematic(v, l, nu)`. Single precision: `m.f32.reynoldsKinematic(v, l, nu)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `nu` | `number` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `number`. The reynolds kinematic value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.reynoldsKinematic(2, 3, 5));
console.log(m.f32.reynoldsKinematic(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `mach`

- **In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

- **Call:** `m.f64.mach(v, c)`. Single precision: `m.f32.mach(v, c)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `c` | `number` | m/s | speed of sound | finite, greater than 0 |

- **Result:** `number`. The mach value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.mach(2, 3));
console.log(m.f32.mach(2, 3));
```

Printed result:

```text
0.6666666666666666
0.6666666865348816
```

### `froude`

- **In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

- **Call:** `m.f64.froude(v, g, l)`. Single precision: `m.f32.froude(v, g, l)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `g` | `number` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `number` | m | characteristic length | finite, greater than 0 |

- **Result:** `number`. The froude value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses scaled products and a square root.

**Example:** a call with test values.

```js
console.log(m.f64.froude(2, 3, 5));
console.log(m.f32.froude(2, 3, 5));
```

Printed result:

```text
0.5163977794943222
0.5163977742195129
```

### `euler`

- **In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

- **Call:** `m.f64.euler(dp, rho, v)`. Single precision: `m.f32.euler(dp, rho, v)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dp` | `number` | Pa | signed pressure difference | finite, any sign |
| `rho` | `number` | kg/m³ | density | finite, greater than 0 |
| `v` | `number` | m/s | flow speed | finite, greater than 0 |

- **Result:** `number`. The euler value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.euler(2, 3, 5));
console.log(m.f32.euler(2, 3, 5));
```

Printed result:

```text
0.026666666666666665
0.02666666731238365
```

### `strouhal`

- **In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

- **Call:** `m.f64.strouhal(f, l, v)`. Single precision: `m.f32.strouhal(f, l, v)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `number` | Hz | frequency | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `v` | `number` | m/s | flow speed | finite, greater than 0 |

- **Result:** `number`. The strouhal value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.strouhal(2, 3, 5));
console.log(m.f32.strouhal(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `knudsen`

- **In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

- **Call:** `m.f64.knudsen(lambda, l)`. Single precision: `m.f32.knudsen(lambda, l)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | m | mean distance between molecular collisions | finite, greater than 0 |
| `l` | `number` | m | characteristic length | finite, greater than 0 |

- **Result:** `number`. The knudsen value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.knudsen(2, 3));
console.log(m.f32.knudsen(2, 3));
```

Printed result:

```text
0.6666666666666666
0.6666666865348816
```

### `weber`

- **In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

- **Call:** `m.f64.weber(rho, v, l, sigma)`. Single precision: `m.f32.weber(rho, v, l, sigma)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `number` | kg/m³ | density | finite, greater than 0 |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `sigma` | `number` | N/m | surface tension | finite, greater than 0 |

- **Result:** `number`. The weber value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.weber(2, 3, 5, 7));
console.log(m.f32.weber(2, 3, 5, 7));
```

Printed result:

```text
12.857142857142858
12.857142448425293
```

### `capillary`

- **In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

- **Call:** `m.f64.capillary(mu, v, sigma)`. Single precision: `m.f32.capillary(mu, v, sigma)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `number` | Pa s | dynamic viscosity | finite, greater than 0 |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `sigma` | `number` | N/m | surface tension | finite, greater than 0 |

- **Result:** `number`. The capillary value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.capillary(2, 3, 5));
console.log(m.f32.capillary(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `bond`

- **In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

- **Call:** `m.f64.bond(drho, g, l, sigma)`. Single precision: `m.f32.bond(drho, g, l, sigma)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `drho` | `number` | kg/m³ | signed density difference | finite, any sign |
| `g` | `number` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `sigma` | `number` | N/m | surface tension | finite, greater than 0 |

- **Result:** `number`. The bond value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.bond(2, 3, 5, 7));
console.log(m.f32.bond(2, 3, 5, 7));
```

Printed result:

```text
21.428571428571427
21.428571701049805
```

### `prandtl`

- **In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

- **Call:** `m.f64.prandtl(cp, mu, k)`. Single precision: `m.f32.prandtl(cp, mu, k)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `number` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `mu` | `number` | Pa s | dynamic viscosity | finite, greater than 0 |
| `k` | `number` | W/(m K) | thermal conductivity | finite, greater than 0 |

- **Result:** `number`. The prandtl value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.prandtl(2, 3, 5));
console.log(m.f32.prandtl(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `nusselt`

- **In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

- **Call:** `m.f64.nusselt(h, l, k)`. Single precision: `m.f32.nusselt(h, l, k)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `number` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `k` | `number` | W/(m K) | thermal conductivity of the fluid | finite, greater than 0 |

- **Result:** `number`. The nusselt value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.nusselt(2, 3, 5));
console.log(m.f32.nusselt(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `biot`

- **In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

- **Call:** `m.f64.biot(h, l, k)`. Single precision: `m.f32.biot(h, l, k)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `number` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `k` | `number` | W/(m K) | thermal conductivity of the solid | finite, greater than 0 |

- **Result:** `number`. The biot value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.biot(2, 3, 5));
console.log(m.f32.biot(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `peclet`

- **In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

- **Call:** `m.f64.peclet(v, l, alpha)`. Single precision: `m.f32.peclet(v, l, alpha)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `alpha` | `number` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `number`. The peclet value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.peclet(2, 3, 5));
console.log(m.f32.peclet(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `stanton`

- **In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

- **Call:** `m.f64.stanton(h, rho, v, cp)`. Single precision: `m.f32.stanton(h, rho, v, cp)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `number` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
| `rho` | `number` | kg/m³ | density | finite, greater than 0 |
| `v` | `number` | m/s | flow speed | finite, greater than 0 |
| `cp` | `number` | J/(kg K) | specific heat capacity | finite, greater than 0 |

- **Result:** `number`. The stanton value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.stanton(2, 3, 5, 7));
console.log(m.f32.stanton(2, 3, 5, 7));
```

Printed result:

```text
0.019047619047619046
0.01904761977493763
```

### `fourier`

- **In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

- **Call:** `m.f64.fourier(alpha, t, l)`. Single precision: `m.f32.fourier(alpha, t, l)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `number` | m²/s | thermal diffusivity | finite, greater than 0 |
| `t` | `number` | s | elapsed time | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |

- **Result:** `number`. The fourier value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.fourier(2, 3, 5));
console.log(m.f32.fourier(2, 3, 5));
```

Printed result:

```text
0.24
0.24000000953674316
```

### `schmidt`

- **In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

- **Call:** `m.f64.schmidt(nu, d)`. Single precision: `m.f32.schmidt(nu, d)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nu` | `number` | m²/s | kinematic viscosity | finite, greater than 0 |
| `d` | `number` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `number`. The schmidt value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.schmidt(2, 3));
console.log(m.f32.schmidt(2, 3));
```

Printed result:

```text
0.6666666666666666
0.6666666865348816
```

### `sherwood`

- **In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

- **Call:** `m.f64.sherwood(hm, l, d)`. Single precision: `m.f32.sherwood(hm, l, d)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `number` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `d` | `number` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `number`. The sherwood value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.sherwood(2, 3, 5));
console.log(m.f32.sherwood(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `lewis`

- **In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

- **Call:** `m.f64.lewis(alpha, d)`. Single precision: `m.f32.lewis(alpha, d)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `number` | m²/s | thermal diffusivity | finite, greater than 0 |
| `d` | `number` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `number`. The lewis value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.lewis(2, 3));
console.log(m.f32.lewis(2, 3));
```

Printed result:

```text
0.6666666666666666
0.6666666865348816
```

### `massPeclet`

- **In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

- **Call:** `m.f64.massPeclet(v, l, d)`. Single precision: `m.f32.massPeclet(v, l, d)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `d` | `number` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `number`. The mass peclet value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.massPeclet(2, 3, 5));
console.log(m.f32.massPeclet(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `massStanton`

- **In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

- **Call:** `m.f64.massStanton(hm, v)`. Single precision: `m.f32.massStanton(hm, v)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `number` | m/s | mass transfer coefficient | finite, 0 or greater |
| `v` | `number` | m/s | flow speed | finite, greater than 0 |

- **Result:** `number`. The mass stanton value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.massStanton(2, 3));
console.log(m.f32.massStanton(2, 3));
```

Printed result:

```text
0.6666666666666666
0.6666666865348816
```

### `massBiot`

- **In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

- **Call:** `m.f64.massBiot(hm, l, d)`. Single precision: `m.f32.massBiot(hm, l, d)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hm` | `number` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `d` | `number` | m²/s | diffusivity inside the solid | finite, greater than 0 |

- **Result:** `number`. The mass biot value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.massBiot(2, 3, 5));
console.log(m.f32.massBiot(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `grashof`

- **In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

- **Call:** `m.f64.grashof(g, beta, dt, l, nu)`. Single precision: `m.f32.grashof(g, beta, dt, l, nu)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `number` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `number` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `number` | K | signed temperature difference | finite, any sign |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `nu` | `number` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `number`. The grashof value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.grashof(2, 3, 5, 7, 11));
console.log(m.f32.grashof(2, 3, 5, 7, 11));
```

Printed result:

```text
85.0413223140496
85.04132080078125
```

### `rayleigh`

- **In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

- **Call:** `m.f64.rayleigh(g, beta, dt, l, nu, alpha)`. Single precision: `m.f32.rayleigh(g, beta, dt, l, nu, alpha)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `number` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `number` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `number` | K | signed temperature difference | finite, any sign |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `nu` | `number` | m²/s | kinematic viscosity | finite, greater than 0 |
| `alpha` | `number` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `number`. The rayleigh value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.rayleigh(2, 3, 5, 7, 11, 13));
console.log(m.f32.rayleigh(2, 3, 5, 7, 11, 13));
```

Printed result:

```text
71.95804195804196
71.95803833007812
```

### `richardson`

- **In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

- **Call:** `m.f64.richardson(g, beta, dt, l, v)`. Single precision: `m.f32.richardson(g, beta, dt, l, v)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `number` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `number` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `number` | K | signed temperature difference | finite, any sign |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `v` | `number` | m/s | flow speed | finite, greater than 0 |

- **Result:** `number`. The richardson value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.richardson(2, 3, 5, 7, 11));
console.log(m.f32.richardson(2, 3, 5, 7, 11));
```

Printed result:

```text
1.7355371900826446
1.7355372905731201
```

### `eckert`

- **In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

- **Call:** `m.f64.eckert(v, cp, dt)`. Single precision: `m.f32.eckert(v, cp, dt)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `cp` | `number` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | `number` | K | signed temperature difference | finite, any sign, but not 0 |

- **Result:** `number`. The eckert value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.eckert(2, 3, 5));
console.log(m.f32.eckert(2, 3, 5));
```

Printed result:

```text
0.26666666666666666
0.2666666805744171
```

### `archimedes`

- **In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

- **Call:** `m.f64.archimedes(rho, drho, g, l, mu)`. Single precision: `m.f32.archimedes(rho, drho, g, l, mu)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `number` | kg/m³ | density | finite, greater than 0 |
| `drho` | `number` | kg/m³ | signed density difference | finite, any sign |
| `g` | `number` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `mu` | `number` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `number`. The archimedes value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.archimedes(2, 3, 5, 7, 11));
console.log(m.f32.archimedes(2, 3, 5, 7, 11));
```

Printed result:

```text
85.0413223140496
85.04132080078125
```

### `galilei`

- **In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

- **Call:** `m.f64.galilei(g, l, nu)`. Single precision: `m.f32.galilei(g, l, nu)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `number` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `nu` | `number` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `number`. The galilei value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.galilei(2, 3, 5));
console.log(m.f32.galilei(2, 3, 5));
```

Printed result:

```text
2.16
2.1600000858306885
```

### `morton`

- **In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

- **Call:** `m.f64.morton(g, mu, drho, rho, sigma)`. Single precision: `m.f32.morton(g, mu, drho, rho, sigma)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `number` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `mu` | `number` | Pa s | dynamic viscosity | finite, 0 or greater |
| `drho` | `number` | kg/m³ | signed density difference | finite, any sign |
| `rho` | `number` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `number` | N/m | surface tension | finite, greater than 0 |

- **Result:** `number`. The morton value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.morton(2, 3, 5, 7, 11));
console.log(m.f32.morton(2, 3, 5, 7, 11));
```

Printed result:

```text
0.012419693647556695
0.012419694103300571
```

### `ohnesorge`

- **In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

- **Call:** `m.f64.ohnesorge(mu, rho, sigma, l)`. Single precision: `m.f32.ohnesorge(mu, rho, sigma, l)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `number` | Pa s | dynamic viscosity | finite, 0 or greater |
| `rho` | `number` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `number` | N/m | surface tension | finite, greater than 0 |
| `l` | `number` | m | characteristic length | finite, greater than 0 |

- **Result:** `number`. The ohnesorge value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses scaled products and a square root.

**Example:** a call with test values.

```js
console.log(m.f64.ohnesorge(2, 3, 5, 7));
console.log(m.f32.ohnesorge(2, 3, 5, 7));
```

Printed result:

```text
0.19518001458970663
0.1951800137758255
```

### `dean`

- **In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

- **Call:** `m.f64.dean(rho, v, d, mu, dc)`. Single precision: `m.f32.dean(rho, v, d, mu, dc)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `number` | kg/m³ | density | finite, greater than 0 |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `d` | `number` | m | pipe diameter | finite, greater than 0 |
| `mu` | `number` | Pa s | dynamic viscosity | finite, greater than 0 |
| `dc` | `number` | m | coil diameter | finite, greater than 0 |

- **Result:** `number`. The dean value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses scaled products and a square root.

**Example:** a call with test values.

```js
console.log(m.f64.dean(2, 3, 5, 7, 11));
console.log(m.f32.dean(2, 3, 5, 7, 11));
```

Printed result:

```text
2.8894279819853232
2.889427900314331
```

### `rossby`

- **In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

- **Call:** `m.f64.rossby(v, f, l)`. Single precision: `m.f32.rossby(v, f, l)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `f` | `number` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `number` | m | characteristic length | finite, greater than 0 |

- **Result:** `number`. The rossby value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.rossby(2, 3, 5));
console.log(m.f32.rossby(2, 3, 5));
```

Printed result:

```text
0.13333333333333333
0.13333334028720856
```

### `ekman`

- **In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

- **Call:** `m.f64.ekman(nu, f, l)`. Single precision: `m.f32.ekman(nu, f, l)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nu` | `number` | m²/s | kinematic viscosity | finite, 0 or greater |
| `f` | `number` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `number` | m | characteristic length | finite, greater than 0 |

- **Result:** `number`. The ekman value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.ekman(2, 3, 5));
console.log(m.f32.ekman(2, 3, 5));
```

Printed result:

```text
0.026666666666666665
0.02666666731238365
```

### `cauchy`

- **In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

- **Call:** `m.f64.cauchy(rho, v, k_bulk)`. Single precision: `m.f32.cauchy(rho, v, k_bulk)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `number` | kg/m³ | density | finite, greater than 0 |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `k_bulk` | `number` | Pa | bulk modulus | finite, greater than 0 |

- **Result:** `number`. The cauchy value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.cauchy(2, 3, 5));
console.log(m.f32.cauchy(2, 3, 5));
```

Printed result:

```text
3.6
3.5999999046325684
```

### `stokesNumber`

- **In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

- **Call:** `m.f64.stokesNumber(tau, v, l)`. Single precision: `m.f32.stokesNumber(tau, v, l)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tau` | `number` | s | particle relaxation time | finite, 0 or greater |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |

- **Result:** `number`. The stokes number value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.stokesNumber(2, 3, 5));
console.log(m.f32.stokesNumber(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `hartmann`

- **In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

- **Call:** `m.f64.hartmann(b, l, sigma_e, mu)`. Single precision: `m.f32.hartmann(b, l, sigma_e, mu)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `number` | T | magnetic flux density | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `sigma_e` | `number` | S/m | electrical conductivity | finite, 0 or greater |
| `mu` | `number` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `number`. The hartmann value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses scaled products and a square root.

**Example:** a call with test values.

```js
console.log(m.f64.hartmann(2, 3, 5, 7));
console.log(m.f32.hartmann(2, 3, 5, 7));
```

Printed result:

```text
5.0709255283711
5.070925235748291
```

### `jakob`

- **In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

- **Call:** `m.f64.jakob(cp, dt, h_fg)`. Single precision: `m.f32.jakob(cp, dt, h_fg)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `number` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | `number` | K | wall temperature minus saturation temperature | finite, any sign |
| `h_fg` | `number` | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** `number`. The jakob value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.jakob(2, 3, 5));
console.log(m.f32.jakob(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `stefan`

- **In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

- **Call:** `m.f64.stefan(cp, dt, l_f)`. Single precision: `m.f32.stefan(cp, dt, l_f)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cp` | `number` | J/(kg K) | specific heat capacity | finite, greater than 0 |
| `dt` | `number` | K | signed temperature difference | finite, any sign |
| `l_f` | `number` | J/kg | latent heat of melting | finite, greater than 0 |

- **Result:** `number`. The stefan value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.stefan(2, 3, 5));
console.log(m.f32.stefan(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `graetz`

- **In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

- **Call:** `m.f64.graetz(v, d, x, alpha)`. Single precision: `m.f32.graetz(v, d, x, alpha)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `number` | m/s | flow speed | finite, 0 or greater |
| `d` | `number` | m | pipe diameter | finite, greater than 0 |
| `x` | `number` | m | distance from the entrance | finite, greater than 0 |
| `alpha` | `number` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `number`. The graetz value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.graetz(2, 3, 5, 7));
console.log(m.f32.graetz(2, 3, 5, 7));
```

Printed result:

```text
0.5142857142857143
0.514285683631897
```

### `boiling`

- **In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

- **Call:** `m.f64.boiling(q, mass_flux, h_fg)`. Single precision: `m.f32.boiling(q, mass_flux, h_fg)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `number` | W/m² | heat flux at the surface | finite, 0 or greater |
| `mass_flux` | `number` | kg/(m² s) | mass flow per area | finite, greater than 0 |
| `h_fg` | `number` | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** `number`. The boiling value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.boiling(2, 3, 5));
console.log(m.f32.boiling(2, 3, 5));
```

Printed result:

```text
0.13333333333333333
0.13333334028720856
```

### `damkohler`

- **In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

- **Call:** `m.f64.damkohler(k, l, v)`. Single precision: `m.f32.damkohler(k, l, v)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `number` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `l` | `number` | m | characteristic length | finite, greater than 0 |
| `v` | `number` | m/s | flow speed | finite, greater than 0 |

- **Result:** `number`. The damkohler value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Example:** a call with test values.

```js
console.log(m.f64.damkohler(2, 3, 5));
console.log(m.f32.damkohler(2, 3, 5));
```

Printed result:

```text
1.2
1.2000000476837158
```

### `thieleModulus`

- **In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

- **Call:** `m.f64.thieleModulus(l, k, d)`. Single precision: `m.f32.thieleModulus(l, k, d)` rounds each argument to f32 and widens the result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | `number` | m | characteristic length | finite, 0 or greater |
| `k` | `number` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `d` | `number` | m²/s | effective diffusivity inside the material | finite, greater than 0 |

- **Result:** `number`. The thiele modulus value (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An input breaks its listed rule, or the result overflows the chosen float type. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses scaled products and a square root.

**Example:** a call with test values.

```js
console.log(m.f64.thieleModulus(2, 3, 5));
console.log(m.f32.thieleModulus(2, 3, 5));
```

Printed result:

```text
1.5491933384829668
1.5491933822631836
```

### `rank`

- **In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

- **Call:** `m.f64.rank(vars)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `readonly Dimension[]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |

- **Result:** `number`. The rank (unit 1), from 0 to 7; the group count is the variable count minus rank.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The variable list breaks its listed limits. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```js
const vars = [{exponents: [0, 2, 0, 0, 0, 0, 0]}, {exponents: [0, 1, 0, 0, 0, 0, 0]}, {exponents: [0, 0, 1, 0, 0, 0, 0]}];
console.log(m.f64.rank(vars));
```

Printed result:

```text
2
```

### `nullspaceBasis`

- **In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

- **Call:** `m.f64.nullspaceBasis(vars)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `readonly Dimension[]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |

- **Result:** `readonly (readonly number[])[]`. The number of rows written; each row holds integer powers, with unused entries zero and the rows after them unchanged.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The variables are invalid, output space is short, or an exact result exceeds its integer range. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Reduces the matrix and makes each free-column vector a primitive integer vector.

**Example:** a call with test values.

```js
const ns = [{exponents: [0, 0, 1, 0, 0, 0, 0]}, {exponents: [0, 1, 0, 0, 0, 0, 0]}, {exponents: [1, 0, 0, 0, 0, 0, 0]}, {exponents: [0, 1, -2, 0, 0, 0, 0]}];
console.log(m.f64.nullspaceBasis(ns));
```

Printed result:

```text
[ [ 2, -1, 0, 1 ] ]
```

### `defaultRepeating`

- **In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

- **Call:** `m.f64.defaultRepeating(vars)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `readonly Dimension[]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |

- **Result:** `readonly number[]`. The count written; the first independent variable indices, in input order; later entries are unchanged.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The variables are invalid or output space is short. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```js
const vars = [{exponents: [0, 2, 0, 0, 0, 0, 0]}, {exponents: [0, 1, 0, 0, 0, 0, 0]}, {exponents: [0, 0, 1, 0, 0, 0, 0]}];
console.log(m.f64.defaultRepeating(vars));
```

Printed result:

```text
[ 0, 2 ]
```

### `repeatingByPreference`

- **In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

- **Call:** `m.f64.repeatingByPreference(vars, order)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `readonly Dimension[]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `order` | `readonly number[]` | unit 1 | every variable index exactly once, in preference order. | none |

- **Result:** `readonly number[]`. The count written; independent variable indices in preference order, with later entries unchanged.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The variables are invalid, order is not a permutation, or output space is short. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```js
const vars = [{exponents: [0, 2, 0, 0, 0, 0, 0]}, {exponents: [0, 1, 0, 0, 0, 0, 0]}, {exponents: [0, 0, 1, 0, 0, 0, 0]}];
console.log(m.f64.repeatingByPreference(vars, [2, 1, 0]));
```

Printed result:

```text
[ 2, 1 ]
```

### `isRepeatingSet`

- **In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

- **Call:** `m.f64.isRepeatingSet(vars, repeating)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `readonly Dimension[]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `repeating` | `readonly number[]` | unit 1 | distinct indices, each less than the variable count. | none |

- **Result:** `boolean`. True for an independent set of rank variables; false for dependent sets or a wrong count.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The variables are invalid or an index is repeated or outside the variable list. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```js
const vars = [{exponents: [0, 2, 0, 0, 0, 0, 0]}, {exponents: [0, 1, 0, 0, 0, 0, 0]}, {exponents: [0, 0, 1, 0, 0, 0, 0]}];
console.log(m.f64.isRepeatingSet(vars, [0, 2]));
```

Printed result:

```text
true
```

### `piGroups`

- **In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

- **Call:** `m.f64.piGroups(vars, repeating)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `readonly Dimension[]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `repeating` | `readonly number[]` | unit 1 | rank distinct valid variable indices | their dimensions must be independent |

- **Result:** `readonly (readonly Rational[])[]`. The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and the rows after them unchanged.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```js
const vars = [{exponents: [0, 2, 0, 0, 0, 0, 0]}, {exponents: [0, 1, 0, 0, 0, 0, 0]}, {exponents: [0, 0, 1, 0, 0, 0, 0]}];
console.log(m.f64.piGroups(vars, [0, 2]));
```

Printed result:

```text
[
  [ { num: -1n, den: 2n }, { num: 1n, den: 1n }, { num: 0n, den: 1n } ]
]
```

### `piValue`

- **In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

- **Call:** `m.f64.piValue(group, values)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `group` | `readonly RationalInput[]` | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
| `values` | `readonly number[]` | coherent units matching the group | one finite, positive value for each power. | none |

- **Result:** `number`. The group value (unit 1 for powers that cancel the input dimensions).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Uses scaled products and a square root for half-integer powers.

**Example:** a call with test values.

```js
const group = [{num: 1, den: 1}, {num: -1, den: 2}];
console.log(m.f64.piValue(group, [8, 4]));
```

Printed result:

```text
4
```

### `prototypeValue`

- **In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

- **Call:** `m.f64.prototypeValue(group, model, prototype, unknown)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `group` | `readonly RationalInput[]` | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
| `model` | `readonly number[]` | coherent units | one finite, positive measurement per power. | none |
| `prototype` | `readonly number[]` | same coherent units | one finite, positive measurement per power, including a positive placeholder at the unknown position. | none |
| `unknown` | `number` | unit 1 | a valid group index whose power is 1 or -1. | none |

- **Result:** `number`. The unknown prototype measurement, in the same unit as that model entry.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The group, model, prototype or unknown breaks its listed rules, or the result overflows. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Solves the equal group values with scaled products and a square root.

**Example:** a call with test values.

```js
const group = [{num: 1, den: 1}, {num: -1, den: 1}];
console.log(m.f64.prototypeValue(group, [2, 4], [6, 1], 1));
```

Printed result:

```text
12
```

### `productDimension`

- **In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

- **Call:** `m.f64.productDimension(vars, exponents)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `readonly Dimension[]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `exponents` | `readonly number[]` | unit 1 | one `i64` power for each variable | every `i64` value is allowed |

- **Result:** `Dimension`. The dimension of the product.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Sums the weighted dimension exponents in wider integer arithmetic.

**Example:** a call with test values.

```js
const vars = [{exponents: [0, 2, 0, 0, 0, 0, 0]}, {exponents: [0, 1, 0, 0, 0, 0, 0]}, {exponents: [0, 0, 1, 0, 0, 0, 0]}];
console.log(m.f64.productDimension(vars, [1, -1, 0]));
```

Printed result:

```text
{
  exponents: [
    0, 1, 0, 0,
    0, 0, 0
  ]
}
```

### `echelonForm`

- **In plain words:** Builds a reduced table of measurement kinds. Use it to inspect which measurements add independent information.

- **Call:** `m.f64.echelonForm(vars)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vars` | `readonly Dimension[]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |

- **Result:** `Echelon`. An exact reduced matrix with seven rows.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The variable list breaks its listed limits. The field `input` names the argument in error. Correct that argument and call again. Today the module reserves this call and it throws `bad_call` with status 100.
- **Method:** Uses exact rational row reduction.

**Example:** a call with test values.

```js
const vars = [{exponents: [0, 2, 0, 0, 0, 0, 0]}, {exponents: [0, 1, 0, 0, 0, 0, 0]}, {exponents: [0, 0, 1, 0, 0, 0, 0]}];
try {
  console.log(m.f64.echelonForm(vars));
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed result:

```text
100 bad_call
```

### `dimensionProduct`

- **In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

- **Call:** `m.f64.dimensionProduct(a, b)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Dimension` | unit 1 | the first operand | any value of the type |
| `b` | `Dimension` | unit 1 | the second operand | any value of the type |

- **Result:** `Dimension`. The resulting dimension.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An output exponent is outside the `i32` range. The field `input` names the argument in error. Correct that argument and call again. Today the module reserves this call and it throws `bad_call` with status 100.
- **Method:** It adds corresponding exponents with checked integer arithmetic.

**Example:** a call with test values.

```js
const a = {exponents: [1, 0, 0, 0, 0, 0, 0]};
const b = {exponents: [0, 1, 0, 0, 0, 0, 0]};
try {
  console.log(m.f64.dimensionProduct(a, b));
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed result:

```text
100 bad_call
```

### `dimensionQuotient`

- **In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

- **Call:** `m.f64.dimensionQuotient(a, b)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Dimension` | unit 1 | the first operand | any value of the type |
| `b` | `Dimension` | unit 1 | the second operand | any value of the type |

- **Result:** `Dimension`. The resulting dimension.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An output exponent is outside the `i32` range. The field `input` names the argument in error. Correct that argument and call again. Today the module reserves this call and it throws `bad_call` with status 100.
- **Method:** It subtracts corresponding exponents with checked integer arithmetic.

**Example:** a call with test values.

```js
const a = {exponents: [1, 0, 0, 0, 0, 0, 0]};
const b = {exponents: [0, 1, 0, 0, 0, 0, 0]};
try {
  console.log(m.f64.dimensionQuotient(a, b));
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed result:

```text
100 bad_call
```

### `dimensionPower`

- **In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

- **Call:** `m.f64.dimensionPower(d, exponent)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `Dimension` | unit 1 | the dimension | any dimension |
| `exponent` | `number` | unit 1 | the integer power | any 32-bit integer |

- **Result:** `Dimension`. The resulting dimension.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: An output exponent is outside the `i32` range. The field `input` names the argument in error. Correct that argument and call again. Today the module reserves this call and it throws `bad_call` with status 100.
- **Method:** Multiplies each exponent by the given integer with checked arithmetic.

**Example:** a call with test values.

```js
const a = {exponents: [0, 1, 0, 0, 0, 0, 0]};
try {
  console.log(m.f64.dimensionPower(a, 2));
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed result:

```text
100 bad_call
```

### `rationalNew`

- **In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

- **Call:** `m.f64.rationalNew(num, den)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `num` | `number \| bigint` | unit 1 | numerator | every `i64` value |
| `den` | `number \| bigint` | unit 1 | denominator | every nonzero `i64` value |

- **Result:** `Rational`. A reduced fraction with a positive denominator.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The denominator is zero, or a reduced numerator or positive denominator does not fit in `i64`. The field `input` names the argument in error. Correct that argument and call again. Today the module reserves this call and it throws `bad_call` with status 100.
- **Method:** Divides by the greatest common divisor and makes the denominator positive.

**Example:** a call with test values.

```js
try {
  console.log(m.f64.rationalNew(6, 4));
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed result:

```text
100 bad_call
```

### `rationalCheckedAdd`

- **In plain words:** Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `m.f64.rationalCheckedAdd(a, b)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `RationalInput` | unit 1 | the first operand | any value of the type |
| `b` | `RationalInput` | unit 1 | the second operand | any value of the type |

- **Result:** `Rational`. The exact sum of `self` and `other` (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: the reduced result does not fit in `i64`. The field `input` names the argument in error. Correct that argument and call again. Today the module reserves this call and it throws `bad_call` with status 100.
- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

**Example:** a call with test values.

```js
const a = {num: 1, den: 2};
const b = {num: 1, den: 3};
try {
  console.log(m.f64.rationalCheckedAdd(a, b));
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed result:

```text
100 bad_call
```

### `rationalCheckedSub`

- **In plain words:** Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `m.f64.rationalCheckedSub(a, b)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `RationalInput` | unit 1 | the first operand | any value of the type |
| `b` | `RationalInput` | unit 1 | the second operand | any value of the type |

- **Result:** `Rational`. The exact difference, `self` minus `other` (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: the reduced result does not fit in `i64`. The field `input` names the argument in error. Correct that argument and call again. Today the module reserves this call and it throws `bad_call` with status 100.
- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

**Example:** a call with test values.

```js
const a = {num: 1, den: 2};
const b = {num: 1, den: 3};
try {
  console.log(m.f64.rationalCheckedSub(a, b));
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed result:

```text
100 bad_call
```

### `rationalCheckedMul`

- **In plain words:** Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `m.f64.rationalCheckedMul(a, b)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `RationalInput` | unit 1 | the first operand | any value of the type |
| `b` | `RationalInput` | unit 1 | the second operand | any value of the type |

- **Result:** `Rational`. The exact product of `self` and `other` (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: the reduced result does not fit in `i64`. The field `input` names the argument in error. Correct that argument and call again. Today the module reserves this call and it throws `bad_call` with status 100.
- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

**Example:** a call with test values.

```js
const a = {num: 1, den: 2};
const b = {num: 1, den: 3};
try {
  console.log(m.f64.rationalCheckedMul(a, b));
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed result:

```text
100 bad_call
```

### `rationalCheckedDiv`

- **In plain words:** Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `m.f64.rationalCheckedDiv(a, b)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `RationalInput` | unit 1 | the first operand | any value of the type |
| `b` | `RationalInput` | unit 1 | the second operand | any value of the type |

- **Result:** `Rational`. The exact quotient, `self` divided by `other` (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The divisor is zero, or the reduced result does not fit in `i64`. The field `input` names the argument in error. Correct that argument and call again. Today the module reserves this call and it throws `bad_call` with status 100.
- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

**Example:** a call with test values.

```js
const a = {num: 1, den: 2};
const b = {num: 1, den: 3};
try {
  console.log(m.f64.rationalCheckedDiv(a, b));
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed result:

```text
100 bad_call
```

### `rationalCheckedNeg`

- **In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

- **Call:** `m.f64.rationalCheckedNeg(a)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `RationalInput` | unit 1 | the first operand | any value of the type |

- **Result:** `Rational`. The fraction with the opposite sign (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The numerator is `i64::MIN`. The field `input` names the argument in error. Correct that argument and call again. Today the module reserves this call and it throws `bad_call` with status 100.
- **Method:** Negates the numerator in wider integer arithmetic and reduces the result.

**Example:** a call with test values.

```js
const a = {num: 1, den: 2};
try {
  console.log(m.f64.rationalCheckedNeg(a));
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed result:

```text
100 bad_call
```

### `parseDimension`

- **In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

- **Call:** `m.f64.parseDimension(text)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | `string` | no physical units | `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^` | `Theta` also means `Θ`; separators are spaces, `*` or `·` |

- **Result:** `Dimension`. The parsed dimension; repeated symbols have their powers added.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Splits symbols and powers, then adds matching exponents with checked arithmetic.

**Example:** a call with test values.

```js
console.log(m.f64.parseDimension("M L^-1 T^-2"));
```

Printed result:

```text
{
  exponents: [
    1, -1, -2, 0,
    0,  0,  0
  ]
}
```

### `formatDimension`

- **In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

- **Call:** `m.f64.formatDimension(d, bufferSize)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `Dimension` | unit 1 | any dimension with `i32` exponents. | none |
| `bufferSize` | `number` | bytes | the size of the output buffer | large enough for the text |

- **Result:** `string`. Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units.
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The buffer is too short. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Writes nonzero powers in base-quantity order.

**Example:** a call with test values.

```js
const d = {exponents: [1, -1, -2, 0, 0, 0, 0]};
console.log(m.f64.formatDimension(d, 64));
```

Printed result:

```text
M L^-1 T^-2
```

### `find`

- **In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

- **Call:** `m.f64.find(symbol)`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `symbol` | `string` | text, no physical units | an exact catalog symbol such as `Re` | case and spaces matter |

- **Result:** `number`. the index of the entry in the catalog (unit 1).
- **Errors:** Throws `DimensionalError` with `code` `invalid_input` when: The symbol is not in the catalog. The field `input` names the argument in error. Correct that argument and call again.
- **Method:** Searches the fixed table for an exact symbol match.

**Example:** a call with test values.

```js
console.log(m.f64.find("Re"));
```

Printed result:

```text
0
```

### `catalog`

- **In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

- **Call:** `m.f64.catalog()`. The `f32` object has the same function. It rounds each number argument to f32 and widens a number result to f64.
- **Inputs:**

None.

- **Result:** `number`. the count of entries in the catalog (unit 1).
- **Errors:** None. This function does not fail.
- **Method:** Returns a fixed table of definitions.

**Example:** a call with test values.

```js
console.log(m.f64.catalog());
```

Printed result:

```text
23
```

### `call`

- **In plain words:** Calls one function of the module by its name. Use it when the name comes from data, or when you want the flat list of numbers that the module gives.
- **Call:** `m.f64.call(name, args)`. The `f32` object has the same function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `name` | `string` | none | the name of a function of the module, as in `m.functionNames` | an unknown name is an error |
| `args` | `ArrayLike<number>` | the units of that function | the flat list of numbers for that function | at most 16777216 values |

- **Result:** `readonly number[]`: a frozen array of the numbers that the module gives.
- **Errors:** Throws `DimensionalError` with `code` `bad_call` and status 100 when the name is unknown. It throws the error of the called function when that function fails.
- **Method:** Looks up the name in `functionNames`, copies the numbers into the module and reads the result back.

**Example:** a call with test values.

```js
console.log(m.f64.call("reynolds", [2, 3, 5, 2]));
```

Printed result:

```text
[ 15 ]
```

## Errors

A failed call throws a `DimensionalError`. It has these fields:

- `status`: the full C code, with the position of the argument.
- `code`: the kind name, for example `invalid_input`.
- `input`: the name of the argument in error.
- `reason`: the explanation of the module.

The status codes are in `STATUS`: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
An unknown function name throws `bad_call` with status 100 before any call of the module.
Ten functions are reserved: `echelonForm`, `dimensionProduct`, `dimensionQuotient`, `dimensionPower`, `rationalNew` and the five `rationalChecked...` functions. They are in the types, but the module throws status 100 for them today.

## Number types

Plain scalar calls take and return JavaScript numbers. The existing `m.f32` group
rounds inputs and results to single precision. The suffix forms below are available
in both precision groups; the suffix chooses the number type.

- `nameF32` takes numbers, rounds each input with `Math.fround`, and returns a
  number rounded to single precision.
- `nameRatio` accepts `bigint` integers and `{num, den}` records with `bigint`
  parts, mixed in one call. Exact formulas return a reduced `{num, den}` record;
  square-root formulas return a number. A zero denominator is an error.
- `nameI64` accepts only `bigint` integers and returns the same type as `nameRatio`.
  Each input integer or ratio part must fit a signed 64-bit integer. Exact outputs
  have up to 128-bit parts. A rounded form refuses an integer such as 2^53 + 1
  that cannot be represented exactly as a JavaScript number.

```js
console.log(m.f64.mach(6, 2));
console.log(m.f64.machF32(1, 3));
console.log(m.f64.machI64(6n, 2n));
console.log(m.f64.machRatio({num: 1n, den: 3n}, 2n));
console.log(m.f64.froudeRatio(3n, 2n, {num: 9n, den: 2n}));
```

Printed result:

```text
3
0.3333333432674408
{ num: 3n, den: 1n }
{ num: 1n, den: 6n }
1
```

The shared index marks `knudsenRatio` and `knudsenI64` unavailable because its
formula parser treats the parameter `lambda` as a keyword. `piValueRatio`,
`piValueI64`, `prototypeValueRatio` and `prototypeValueI64` are absent in the index:
the ratio generator cannot yet handle their fraction and value lists.
`piValueF32` and `prototypeValueF32` accept the same structured arguments as
their plain functions and use the existing single-precision bindings. The ratio
suffix forms for these list inputs have no implementation in the shared index.
Other functions without real parameters keep their existing types and have no
number suffix. A dimension has seven integer `exponents` in M L T I Theta N J
order. Existing fraction and dimension operations keep their safe integer input
limit of 53 bits. Lists hold at most 16777216 values.

## Measured inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/numbers-with-an-uncertainty.md) has one worked example, warnings, unavailable outputs and correlated inputs.

The scalar functions also take `{ value, stdDev }` records in place of numbers. The argument order is the same:

```js
import {load} from "@ricemath/dimensional";

const m = await load();
console.log(m.f64.mach(6, 2));
const r = m.f64.mach({value: 6, stdDev: 0.3}, {value: 2, stdDev: 0.1});
console.log(r.value, r.stdDev, r.gradient);
```

Plain calls do not change: their signatures, types, errors, result bits and speed stay as they are, and a plain call never looks at a record.

The inputs are independent: the variance is the sum of the squared gradient entries times the squared deviations. A deviation of 0 means an exact input. For correlated inputs, take `gradient` from the result and apply your own covariance matrix. The result has `value`, `stdDev`, `gradient` and `warnings`. A `near_limit` warning also goes to `console.warn`. An output that has no linear uncertainty is `null` and its reason is in `unavailable`. A negative, infinite or NaN `stdDev` throws a `DimensionalError`, and so does an Uncertain object, because passing it would risk losing its correlations.

## Accuracy

The library was compared with independent calculations. For float results, the check used the Python package mpmath at high precision, and a second check used logarithmic products. A third check used the Python packages fluids, numpy and scipy. Exact results were compared with Python fractions and integer determinants. The comparison has 660 rows for each float type and 501 exact rows. The text notation and the catalog have no independent package check.

The largest error found is 0.8936 for `f64` and 1.022 for `f32`. The unit of this error is `eps * |correct result| + tiny`, where `eps` is the smallest step of the float type. These are measured errors for the rows that were compared, not a promise for all inputs. Exact results are compared without rounding.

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

### JavaScript 0.1.1, 2026-12-12

- The npm package `@ricemath/dimensional` makes the library available to JavaScript
  and TypeScript through WebAssembly.
- The wrapper provides dimensional analysis and named comparison numbers, with typed errors.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-dimensional/issues).

## Technical notes

- One module instance belongs to one thread. Do not share it.
- The wrapper has no import, no dependency and no network access.
- The file `dimensional.d.ts` in the package declares every function.
- The binary interface of the module is in [docs/wasm.md](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/wasm.md).
- Licence: MIT OR Apache-2.0, at your option. The package has the files `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
