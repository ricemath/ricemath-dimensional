# Excel add-in

## Status

Nothing is published: no AppSource listing and no npm package. The Office.js add-in is local
and private. The XLL chain follows this Office.js chain; this document covers Office.js.

## Functions

Use the namespace `DIMENSIONAL`, for example `=DIMENSIONAL.REYNOLDS(2,3,4,2)`.
Every numeric call uses double precision (`f64`) only. There is no `f32` selector.
Supply one coherent unit system: the SI units below describe the arguments, but the add-in
converts no units and supplies no material properties or correlations. All example numbers are
test numbers. Named-number results are dimensionless; `PROTOTYPE_VALUE` returns the unknown's unit.

Arguments appear in call order. A matrix argument is an Excel range or array constant. Each row
of `vars` describes one variable using seven exponents in the order M, L, T, I, Θ, N, J;
these exponents are unitless. A dimension analysis range has 1–16 rows and integer exponents
within ±16. Other matrix shapes and ranges are stated per function below. Lists of indices or
values are flattened row by row. Indices are zero-based. Safe integers have magnitude at most
9007199254740991; i32 ranges from -2147483648 to 2147483647.

| Excel name | Arguments: units and ranges | Rust function |
| --- | --- | --- |
| `DIMENSIONAL.CATALOG` | None. | `catalog` |
| `DIMENSIONAL.FIND` | `symbol`: Case-sensitive catalog symbol (unitless; exact match, including spaces). | `find` |
| `DIMENSIONAL.GRASHOF` | `g`: Gravity (m/s²; finite, greater than 0).; `beta`: Expansion coefficient (K⁻¹; finite, any sign or zero).; `dt`: Temperature difference (K; finite, any sign or zero).; `l`: Length (m; finite, greater than 0).; `nu`: Kinematic viscosity (m²/s; finite, greater than 0). | `grashof` |
| `DIMENSIONAL.RAYLEIGH` | `g`: Gravity (m/s²; finite, greater than 0).; `beta`: Expansion coefficient (K⁻¹; finite, any sign or zero).; `dt`: Temperature difference (K; finite, any sign or zero).; `l`: Length (m; finite, greater than 0).; `nu`: Kinematic viscosity (m²/s; finite, greater than 0).; `alpha`: Thermal diffusivity (m²/s; finite, greater than 0). | `rayleigh` |
| `DIMENSIONAL.RICHARDSON` | `g`: Gravity (m/s²; finite, greater than 0).; `beta`: Expansion coefficient (K⁻¹; finite, any sign or zero).; `dt`: Temperature difference (K; finite, any sign or zero).; `l`: Length (m; finite, greater than 0).; `v`: Speed (m/s; finite, greater than 0). | `richardson` |
| `DIMENSIONAL.ECKERT` | `v`: Speed (m/s; finite, not negative).; `cp`: Specific heat (J/(kg K); finite, greater than 0).; `dt`: Temperature difference (K; finite, any sign, not 0). | `eckert` |
| `DIMENSIONAL.REYNOLDS` | `rho`: Density (kg/m³; finite, greater than 0).; `v`: Speed (m/s; finite, not negative).; `l`: Length (m; finite, greater than 0).; `mu`: Dynamic viscosity (Pa s; finite, greater than 0). | `reynolds` |
| `DIMENSIONAL.REYNOLDS_KINEMATIC` | `v`: Speed (m/s; finite, not negative).; `l`: Length (m; finite, greater than 0).; `nu`: Kinematic viscosity (m²/s; finite, greater than 0). | `reynolds_kinematic` |
| `DIMENSIONAL.MACH` | `v`: Speed (m/s; finite, not negative).; `c`: Sound speed (m/s; finite, greater than 0). | `mach` |
| `DIMENSIONAL.FROUDE` | `v`: Speed (m/s; finite, not negative).; `g`: Gravity (m/s²; finite, greater than 0).; `l`: Length (m; finite, greater than 0). | `froude` |
| `DIMENSIONAL.EULER` | `dp`: Pressure difference (Pa; finite, any sign or zero).; `rho`: Density (kg/m³; finite, greater than 0).; `v`: Speed (m/s; finite, greater than 0). | `euler` |
| `DIMENSIONAL.STROUHAL` | `f`: Oscillation frequency (Hz; finite, not negative).; `l`: Length (m; finite, greater than 0).; `v`: Speed (m/s; finite, greater than 0). | `strouhal` |
| `DIMENSIONAL.KNUDSEN` | `lambda`: Mean free path (m; finite, greater than 0).; `l`: Length (m; finite, greater than 0). | `knudsen` |
| `DIMENSIONAL.WEBER` | `rho`: Density (kg/m³; finite, greater than 0).; `v`: Speed (m/s; finite, not negative).; `l`: Length (m; finite, greater than 0).; `sigma`: Surface tension (N/m; finite, greater than 0). | `weber` |
| `DIMENSIONAL.CAPILLARY` | `mu`: Dynamic viscosity (Pa s; finite, greater than 0).; `v`: Speed (m/s; finite, not negative).; `sigma`: Surface tension (N/m; finite, greater than 0). | `capillary` |
| `DIMENSIONAL.BOND` | `drho`: Density difference (kg/m³; finite, any sign or zero).; `g`: Gravity (m/s²; finite, greater than 0).; `l`: Length (m; finite, greater than 0).; `sigma`: Surface tension (N/m; finite, greater than 0). | `bond` |
| `DIMENSIONAL.ARCHIMEDES` | `rho`: Density (kg/m³; finite, greater than 0).; `drho`: Density difference (kg/m³; finite, any sign or zero).; `g`: Gravity (m/s²; finite, greater than 0).; `l`: Length (m; finite, greater than 0).; `mu`: Dynamic viscosity (Pa s; finite, greater than 0). | `archimedes` |
| `DIMENSIONAL.GALILEI` | `g`: Gravity (m/s²; finite, greater than 0).; `l`: Length (m; finite, greater than 0).; `nu`: Kinematic viscosity (m²/s; finite, greater than 0). | `galilei` |
| `DIMENSIONAL.MORTON` | `g`: Gravity (m/s²; finite, greater than 0).; `mu`: Dynamic viscosity (Pa s; finite, not negative).; `drho`: Density difference (kg/m³; finite, any sign or zero).; `rho`: Density (kg/m³; finite, greater than 0).; `sigma`: Surface tension (N/m; finite, greater than 0). | `morton` |
| `DIMENSIONAL.OHNESORGE` | `mu`: Dynamic viscosity (Pa s; finite, not negative).; `rho`: Density (kg/m³; finite, greater than 0).; `sigma`: Surface tension (N/m; finite, greater than 0).; `l`: Length (m; finite, greater than 0). | `ohnesorge` |
| `DIMENSIONAL.DEAN` | `rho`: Density (kg/m³; finite, greater than 0).; `v`: Speed (m/s; finite, not negative).; `d`: Pipe diameter (m; finite, greater than 0).; `mu`: Dynamic viscosity (Pa s; finite, greater than 0).; `dc`: Coil diameter (m; finite, greater than 0). | `dean` |
| `DIMENSIONAL.ROSSBY` | `v`: Speed (m/s; finite, not negative).; `f`: Coriolis parameter (rad/s; finite, greater than 0).; `l`: Length (m; finite, greater than 0). | `rossby` |
| `DIMENSIONAL.EKMAN` | `nu`: Kinematic viscosity (m²/s; finite, not negative).; `f`: Coriolis parameter (rad/s; finite, greater than 0).; `l`: Length (m; finite, greater than 0). | `ekman` |
| `DIMENSIONAL.CAUCHY` | `rho`: Density (kg/m³; finite, greater than 0).; `v`: Speed (m/s; finite, not negative).; `k_bulk`: Bulk modulus (Pa; finite, greater than 0). | `cauchy` |
| `DIMENSIONAL.STOKES_NUMBER` | `tau`: Particle relaxation time (s; finite, not negative).; `v`: Speed (m/s; finite, not negative).; `l`: Length (m; finite, greater than 0). | `stokes_number` |
| `DIMENSIONAL.HARTMANN` | `b`: Magnetic flux density (T; finite, not negative).; `l`: Length (m; finite, greater than 0).; `sigma_e`: Electrical conductivity (S/m; finite, not negative).; `mu`: Dynamic viscosity (Pa s; finite, greater than 0). | `hartmann` |
| `DIMENSIONAL.PRANDTL` | `cp`: Specific heat (J/(kg K); finite, greater than 0).; `mu`: Dynamic viscosity (Pa s; finite, greater than 0).; `k`: Thermal conductivity (W/(m K); finite, greater than 0). | `prandtl` |
| `DIMENSIONAL.NUSSELT` | `h`: Heat transfer coefficient (W/(m² K); finite, not negative).; `l`: Length (m; finite, greater than 0).; `k`: Thermal conductivity (W/(m K); finite, greater than 0). | `nusselt` |
| `DIMENSIONAL.BIOT` | `h`: Heat transfer coefficient (W/(m² K); finite, not negative).; `l`: Length (m; finite, greater than 0).; `k`: Thermal conductivity (W/(m K); finite, greater than 0). | `biot` |
| `DIMENSIONAL.PECLET` | `v`: Speed (m/s; finite, not negative).; `l`: Length (m; finite, greater than 0).; `alpha`: Thermal diffusivity (m²/s; finite, greater than 0). | `peclet` |
| `DIMENSIONAL.STANTON` | `h`: Heat transfer coefficient (W/(m² K)); finite, not negative.; `rho`: Density (kg/m³); finite, greater than 0.; `v`: Speed (m/s); finite, greater than 0.; `cp`: Specific heat (J/(kg K)); finite, greater than 0. | `stanton` |
| `DIMENSIONAL.FOURIER` | `alpha`: Thermal diffusivity (m²/s); finite, greater than 0.; `t`: Time (s); finite, not negative.; `l`: Length (m); finite, greater than 0. | `fourier` |
| `DIMENSIONAL.JAKOB` | `cp`: Specific heat (J/(kg K)); finite, greater than 0.; `dt`: Temperature difference (K); finite, any sign.; `h_fg`: Vaporization latent heat (J/kg); finite, greater than 0. | `jakob` |
| `DIMENSIONAL.STEFAN` | `cp`: Specific heat (J/(kg K)); finite, greater than 0.; `dt`: Temperature difference (K); finite, any sign.; `l_f`: Melting latent heat (J/kg); finite, greater than 0. | `stefan` |
| `DIMENSIONAL.GRAETZ` | `v`: Speed (m/s); finite, not negative.; `d`: Diameter (m); finite, greater than 0.; `x`: Entrance distance (m); finite, greater than 0.; `alpha`: Thermal diffusivity (m²/s); finite, greater than 0. | `graetz` |
| `DIMENSIONAL.BOILING` | `q`: Heat flux (W/m²); finite, not negative.; `mass_flux`: Mass flux (kg/(m² s)); finite, greater than 0.; `h_fg`: Vaporization latent heat (J/kg); finite, greater than 0. | `boiling` |
| `DIMENSIONAL.SCHMIDT` | `nu`: Kinematic viscosity (m²/s); finite, greater than 0.; `d`: Diffusivity (m²/s); finite, greater than 0. | `schmidt` |
| `DIMENSIONAL.SHERWOOD` | `hm`: Mass transfer coefficient (m/s); finite, not negative.; `l`: Length (m); finite, greater than 0.; `d`: Diffusivity (m²/s); finite, greater than 0. | `sherwood` |
| `DIMENSIONAL.LEWIS` | `alpha`: Thermal diffusivity (m²/s); finite, greater than 0.; `d`: Diffusivity (m²/s); finite, greater than 0. | `lewis` |
| `DIMENSIONAL.MASS_PECLET` | `v`: Speed (m/s); finite, not negative.; `l`: Length (m); finite, greater than 0.; `d`: Diffusivity (m²/s); finite, greater than 0. | `mass_peclet` |
| `DIMENSIONAL.DAMKOHLER` | `k`: Reaction rate (s⁻¹); finite, not negative.; `l`: Length (m); finite, greater than 0.; `v`: Speed (m/s); finite, greater than 0. | `damkohler` |
| `DIMENSIONAL.THIELE_MODULUS` | `l`: Length (m); finite, not negative.; `k`: Reaction rate (s⁻¹); finite, not negative.; `d`: Diffusivity (m²/s); finite, greater than 0. | `thiele_modulus` |
| `DIMENSIONAL.MASS_STANTON` | `hm`: Mass transfer coefficient (m/s); finite, not negative.; `v`: Speed (m/s); finite, greater than 0. | `mass_stanton` |
| `DIMENSIONAL.MASS_BIOT` | `hm`: Mass transfer coefficient (m/s); finite, not negative.; `l`: Length (m); finite, greater than 0.; `d`: Diffusivity (m²/s); finite, greater than 0. | `mass_biot` |
| `DIMENSIONAL.RANK` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16). | `rank` |
| `DIMENSIONAL.PRODUCT_DIMENSION` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).; `exponents`: Integer powers (unitless; safe integers), one per variable, row by row. | `product_dimension` |
| `DIMENSIONAL.FORMAT_DIMENSION` | `d`: One row of seven i32 exponents, M, L, T, I, Θ, N, J (unitless).; `buf`: UTF-8 byte capacity (unitless nonnegative integer); must fit text. | `format_dimension` |
| `DIMENSIONAL.PARSE_DIMENSION` | `text`: Dimension grammar M L T I Θ N J, alias Theta, signed i32 powers (unitless). | `parse_dimension` |
| `DIMENSIONAL.NULLSPACE_BASIS` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16). | `nullspace_basis` |
| `DIMENSIONAL.DEFAULT_REPEATING` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16). | `default_repeating` |
| `DIMENSIONAL.REPEATING_BY_PREFERENCE` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).; `order`: Permutation of zero-based variable indices (unitless integers), row by row. | `repeating_by_preference` |
| `DIMENSIONAL.IS_REPEATING_SET` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).; `repeating`: Distinct zero-based indices below variable count (unitless integers), row by row. | `is_repeating_set` |
| `DIMENSIONAL.PI_GROUPS` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).; `repeating`: Independent rank-size set of distinct zero-based variable indices (unitless integers). | `pi_groups` |
| `DIMENSIONAL.PI_VALUE` | `group`: 1–16 numerator, denominator pairs; half-integers within ±16 (unitless).; `values`: Positive finite coherent values in group order, row by row. | `pi_value` |
| `DIMENSIONAL.PROTOTYPE_VALUE` | `group`: 1–16 numerator, denominator pairs; half-integers within ±16 (unitless).; `model`: Positive finite coherent model values in group order, row by row.; `prototype`: Positive finite prototype values in group order, row by row.; `unknown`: Zero-based integer index of exponent 1 or -1 (unitless). | `prototype_value` |

`CATALOG` returns the count of named numbers; `FIND` returns the zero-based catalog index.
`RANK` returns a scalar rank, `IS_REPEATING_SET` a boolean and `FORMAT_DIMENSION` text.
`PARSE_DIMENSION` and `PRODUCT_DIMENSION` spill a row of seven integer exponents.
`NULLSPACE_BASIS` spills one integer exponent vector per row; repeating-set selectors spill a
column of indices. `PI_GROUPS` spills one row per group, alternating numerator and denominator
for each variable. `PI_VALUE` and `PROTOTYPE_VALUE` take one numerator/denominator pair per row;
their accepted exponents are integers or half-integers within ±16. Input values must be positive
and finite. For `PROTOTYPE_VALUE`, the unknown position still needs a positive placeholder.
Reserve enough empty worksheet cells for spilled arrays.

## Errors

| Engine error | Excel cell | Meaning |
| --- | --- | --- |
| `invalid_input` | `#NUM!` | The first invalid argument in signature order, including nonfinite inputs or a core range violation. |
| `no_value` | `#NUM!` | Valid arguments, but a result is outside the supported numeric range. |
| Other `DimensionalError`, including `bad_call` | `#VALUE!` | Malformed wrapper arguments, such as a dimension row without seven exponents. |

Hover over an error cell to see its message. The message retains the engine code, input field
when present, and reason: for example `invalid_input (mu): must be finite and greater than 0`.
The Node example prints the cell code followed by that hover message. `#N/A` is available in the
Office error factory but is not selected by the current engine mapping. Unrelated JavaScript
exceptions are rethrown rather than translated to a dimensional error.

## How it works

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

## Build and sideload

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

## Lint and tests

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

## Example

Run from the repository root:
`node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_dimensional_wasm.wasm`.
The first argument is the wasm module path. Five formulas cover different Rust modules, followed
by a `#NUM!` cell with its hover message and a `#VALUE!` cell. Values show 12 significant digits.
The test compares output line by line, reports the first changed line, and checks the source block.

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
