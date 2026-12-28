# dimensional, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

PLACEHOLDER-INTRO

<!-- functions: begin (written by tools/gen_swift.py, do not edit) -->
## Function table

| Function | Inputs with units | Result with unit | Forms |
| --- | --- | --- | --- |
| `reynolds` | `rho` (kg/m³), `v` (m/s), `l` (m), `mu` (Pa s) | The reynolds value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `reynoldsKinematic` | `v` (m/s), `l` (m), `nu` (m²/s) | The reynolds kinematic value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `mach` | `v` (m/s), `c` (m/s) | The mach value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `froude` | `v` (m/s), `g` (m/s²), `l` (m) | The froude value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `euler` | `dp` (Pa), `rho` (kg/m³), `v` (m/s) | The euler value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `strouhal` | `f` (Hz), `l` (m), `v` (m/s) | The strouhal value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `knudsen` | `lambda` (m), `l` (m) | The knudsen value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `weber` | `rho` (kg/m³), `v` (m/s), `l` (m), `sigma` (N/m) | The weber value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `capillary` | `mu` (Pa s), `v` (m/s), `sigma` (N/m) | The capillary value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `bond` | `drho` (kg/m³), `g` (m/s²), `l` (m), `sigma` (N/m) | The bond value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `archimedes` | `rho` (kg/m³), `drho` (kg/m³), `g` (m/s²), `l` (m), `mu` (Pa s) | The archimedes value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `galilei` | `g` (m/s²), `l` (m), `nu` (m²/s) | The galilei value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `morton` | `g` (m/s²), `mu` (Pa s), `drho` (kg/m³), `rho` (kg/m³), `sigma` (N/m) | The morton value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `ohnesorge` | `mu` (Pa s), `rho` (kg/m³), `sigma` (N/m), `l` (m) | The ohnesorge value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `dean` | `rho` (kg/m³), `v` (m/s), `d` (m), `mu` (Pa s), `dc` (m) | The dean value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `rossby` | `v` (m/s), `f` (rad/s), `l` (m) | The rossby value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `ekman` | `nu` (m²/s), `f` (rad/s), `l` (m) | The ekman value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `cauchy` | `rho` (kg/m³), `v` (m/s), `k_bulk` (Pa) | The cauchy value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `stokesNumber` | `tau` (s), `v` (m/s), `l` (m) | The stokes number value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `hartmann` | `b` (T), `l` (m), `sigma_e` (S/m), `mu` (Pa s) | The hartmann value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `schmidt` | `nu` (m²/s), `d` (m²/s) | The schmidt value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `sherwood` | `hm` (m/s), `l` (m), `d` (m²/s) | The sherwood value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `lewis` | `alpha` (m²/s), `d` (m²/s) | The lewis value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `massPeclet` | `v` (m/s), `l` (m), `d` (m²/s) | The mass peclet value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `damkohler` | `k` (1/s), `l` (m), `v` (m/s) | The damkohler value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `thieleModulus` | `l` (m), `k` (1/s), `d` (m²/s) | The thiele modulus value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `massStanton` | `hm` (m/s), `v` (m/s) | The mass stanton value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `massBiot` | `hm` (m/s), `l` (m), `d` (m²/s) | The mass biot value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `prandtl` | `cp` (J/(kg K), `mu` (Pa s), `k` (W/(m K) | The prandtl value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `nusselt` | `h` (W/(m² K), `l` (m), `k` (W/(m K) | The nusselt value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `biot` | `h` (W/(m² K), `l` (m), `k` (W/(m K) | The biot value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `peclet` | `v` (m/s), `l` (m), `alpha` (m²/s) | The peclet value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `stanton` | `h` (W/(m² K), `rho` (kg/m³), `v` (m/s), `cp` (J/(kg K) | The stanton value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `fourier` | `alpha` (m²/s), `t` (s), `l` (m) | The fourier value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `jakob` | `cp` (J/(kg K), `dt` (K), `h_fg` (J/kg) | The jakob value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `stefan` | `cp` (J/(kg K), `dt` (K), `l_f` (J/kg) | The stefan value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `graetz` | `v` (m/s), `d` (m), `x` (m), `alpha` (m²/s) | The graetz value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `boiling` | `q` (W/m²), `mass_flux` (kg/(m² s), `h_fg` (J/kg) | The boiling value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `grashof` | `g` (m/s²), `beta` (1/K), `dt` (K), `l` (m), `nu` (m²/s) | The grashof value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `rayleigh` | `g` (m/s²), `beta` (1/K), `dt` (K), `l` (m), `nu` (m²/s), `alpha` (m²/s) | The rayleigh value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `richardson` | `g` (m/s²), `beta` (1/K), `dt` (K), `l` (m), `v` (m/s) | The richardson value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `eckert` | `v` (m/s), `cp` (J/(kg K), `dt` (K) | The eckert value (unit 1) | Double, Float, Measured, MeasuredFloat, arrays and correlation |
| `rank` | `vars` (unit 1) | The rank (unit 1), from 0 to 7 | one form |
| `productDimension` | `vars` (unit 1), `exponents` (unit 1) | The dimension of the product | Double |
| `nullspaceBasis` | `vars` (unit 1), `out` (unit 1) | The number of rows written | Double |
| `defaultRepeating` | `vars` (unit 1), `out` (unit 1) | The count written | Double |
| `repeatingByPreference` | `vars` (unit 1), `order` (unit 1), `out` (unit 1) | The count written | Double |
| `isRepeatingSet` | `vars` (unit 1), `repeating` (unit 1) | True for an independent set of rank variables | Double |
| `piGroups` | `vars` (unit 1), `repeating` (unit 1), `out` (unit 1) | The number of groups written | Double |
| `piValue` | `group` (unit 1), `values` (coherent units matching the group) | The group value (unit 1 for powers that cancel the input dimensions) | Double, Float |
| `prototypeValue` | `group` (unit 1), `model` (coherent units), `prototype` (same coherent units), `unknown` (unit 1) | The unknown prototype measurement, in the same unit as that model entry | Double, Float |
| `formatDimension` | `d` (unit 1), `buf` (bytes) | Text borrowed from the buffer, such as `M L^-1 T^-2` | Double |
| `parseDimension` | `text` (no physical units) | The parsed dimension | Double |
| `catalog` | none | A borrowed list of 23 named definitions, including factor dimensions and powers | one form |
| `find` | `symbol` (text, no physical units) | A borrowed definition with its name, calculation function and factors | one form |
| `reynoldsPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `reynoldsKinematicPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `machPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, c. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `froudePropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, g, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `eulerPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `strouhalPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: f, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `knudsenPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: lambda, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `weberPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `capillaryPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, v, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `bondPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `grashofPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `rayleighPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `richardsonPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `eckertPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, cp. Smooth zero crossings of signed inputs need no warning. Eckert is unavailable when the two-sigma interval for dt reaches zero | Double |
| `archimedesPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, g, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `galileiPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `mortonPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, mu, rho, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `ohnesorgePropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, rho, sigma, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `deanPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, d, mu, dc. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `rossbyPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `ekmanPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `cauchyPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, k_bulk. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `stokesNumberPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: tau, v, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `hartmannPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: b, l, sigma_e, mu. Smooth zero crossings of signed inputs need no warning. It is unavailable when sigma_e is 0 and has a deviation: the slope is vertical there. There are no formula jumps or corners in the valid domain | Double |
| `prandtlPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, mu, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `nusseltPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `biotPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `pecletPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `stantonPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, rho, v, cp. There are no formula jumps or corners in the valid domain | Double |
| `fourierPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, t, l. There are no formula jumps or corners in the valid domain | Double |
| `jakobPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, h_fg. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `stefanPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, l_f. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain | Double |
| `graetzPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, d, x, alpha. There are no formula jumps or corners in the valid domain | Double |
| `boilingPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: q, mass_flux, h_fg. There are no formula jumps or corners in the valid domain | Double |
| `schmidtPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, d. There are no formula jumps or corners in the valid domain | Double |
| `sherwoodPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain | Double |
| `lewisPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, d. There are no formula jumps or corners in the valid domain | Double |
| `massPecletPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, d. There are no formula jumps or corners in the valid domain | Double |
| `damkohlerPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: k, l, v. There are no formula jumps or corners in the valid domain | Double |
| `thieleModulusPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: l, k, d. At k = 0 the slope is infinite: the output is unavailable when k has a standard deviation above 0, and the reason names k. There are no formula jumps in the valid domain | Double |
| `massStantonPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, v. There are no formula jumps or corners in the valid domain | Double |
| `massBiotPropagate` | none | Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain | Double |

## Functions that Swift does not have

| C function | Reason |
| --- | --- |
| `rm_dimensional_note_text` | a note is a Swift value with a kind and the position of the input |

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

### reynoldsPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### reynoldsKinematicPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds kinematic number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### machPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mach number.

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, c. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### froudePropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the froude number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, g, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### eulerPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the euler number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### strouhalPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the strouhal number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: f, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### knudsenPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the knudsen number.

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: lambda, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### weberPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the weber number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### capillaryPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the capillary number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, v, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### bondPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the bond number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### grashofPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the grashof number.

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### rayleighPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rayleigh number.

**Inputs:** Arrays of 6 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### richardsonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the richardson number.

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### eckertPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the eckert number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, cp. Smooth zero crossings of signed inputs need no warning. Eckert is unavailable when the two-sigma interval for dt reaches zero.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### archimedesPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the archimedes number.

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, g, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### galileiPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the galilei number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### mortonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the morton number.

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, mu, rho, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### ohnesorgePropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ohnesorge number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, rho, sigma, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### deanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the dean number.

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, d, mu, dc. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### rossbyPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rossby number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### ekmanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ekman number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### cauchyPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the cauchy number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, k_bulk. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### stokesNumberPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stokes number number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: tau, v, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### hartmannPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the hartmann number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: b, l, sigma_e, mu. Smooth zero crossings of signed inputs need no warning. It is unavailable when sigma_e is 0 and has a deviation: the slope is vertical there. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### prandtlPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the prandtl number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, mu, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### nusseltPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the nusselt number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### biotPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the biot number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### pecletPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the peclet number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### stantonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stanton number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, rho, v, cp. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### fourierPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the fourier number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, t, l. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### jakobPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the jakob number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, h_fg. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### stefanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stefan number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, l_f. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### graetzPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the graetz number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, d, x, alpha. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### boilingPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the boiling number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: q, mass_flux, h_fg. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### schmidtPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the schmidt number.

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### sherwoodPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the sherwood number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### lewisPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the lewis number.

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### massPecletPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass peclet number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### damkohlerPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the damkohler number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: k, l, v. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### thieleModulusPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the thiele modulus number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: l, k, d. At k = 0 the slope is infinite: the output is unavailable when k has a standard deviation above 0, and the reason names k. There are no formula jumps in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### massStantonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass stanton number.

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, v. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### massBiotPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass biot number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

<!-- functions: end -->

## Release notes

PLACEHOLDER-NOTES

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
