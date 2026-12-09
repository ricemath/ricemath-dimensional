# @ricemath/dimensional

This package does dimensional analysis and calculates named dimensionless numbers (Reynolds, Mach, Nusselt and others). Every number comes from the packaged `.wasm` file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/dimensional
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import {load, DimensionalError} from "@ricemath/dimensional";

const m = await load();
console.log(m.f64.reynolds(2, 3, 5, 2));
// prints: 15
console.log(m.f32.mach(6, 2));
// prints: 3
console.log(m.f64.nusselt(10, 2, 4));
// prints: 5
try {
  m.f64.reynolds(1, 1, 1, 0);
} catch (e) {
  if (e instanceof DimensionalError) console.log(e.status, e.code, e.input);
}
// prints: 1025 invalid_input mu
```

## Example (browser)

`load()` with no argument loads `dimensional.wasm` from the folder of `dimensional.js`.
A bundler can move the `.wasm` file. Then give `load` the bytes or a compiled `WebAssembly.Module`.

```js
import {load} from "@ricemath/dimensional";

const bytes = await (await fetch("/assets/dimensional.wasm")).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Each of `f64` and `f32` has the members below. An `f32` member rounds each argument to f32 and widens the result to f64.

| Member or group | Meaning |
| --- | --- |
| `call(name, args)` | Calls a function of the module by name with a flat list of numbers. |
| `reynolds`, `reynoldsKinematic`, `mach`, `froude`, `euler`, `strouhal`, `knudsen`, `weber`, `capillary`, `bond` | Flow and force numbers. |
| `prandtl`, `nusselt`, `biot`, `peclet`, `stanton`, `fourier` | Heat transfer numbers. |
| `schmidt`, `sherwood`, `lewis`, `massPeclet`, `massStanton`, `massBiot` | Mass transfer numbers. |
| `grashof`, `rayleigh`, `richardson`, `eckert` | Convection numbers. |
| `archimedes`, `galilei`, `morton`, `ohnesorge`, `dean`, `rossby`, `ekman`, `cauchy`, `stokesNumber`, `hartmann`, `jakob`, `stefan`, `graetz`, `boiling`, `damkohler`, `thieleModulus` | Other named numbers. |
| `rank`, `nullspaceBasis`, `defaultRepeating`, `repeatingByPreference`, `isRepeatingSet`, `piGroups`, `piValue`, `prototypeValue`, `productDimension` | Buckingham Pi analysis. |
| `parseDimension`, `formatDimension` | Convert a dimension from and to text such as `L T^-1`. |
| `find`, `catalog` | Look up a symbol in the catalog and count its entries. |
| `echelonForm`, `dimensionProduct`, `dimensionQuotient`, `dimensionPower`, `rationalNew`, `rationalCheckedAdd`, `rationalCheckedSub`, `rationalCheckedMul`, `rationalCheckedDiv`, `rationalCheckedNeg` | Declared in the types. The module reserves them: they throw status 100 today. |

The file `dimensional.d.ts` in the package declares every member.

## Errors

A failed call throws a `DimensionalError`. It has these fields:

- `status`: the full C code, with the position of the argument.
- `code`: the kind name, for example `invalid_input`.
- `input`: the name of the argument in error.
- `reason`: the explanation of the module.

The status codes are in `STATUS`: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
An unknown function name throws `bad_call` with status 100 before any call of the module.

## Numbers and accuracy

- A scalar member takes and gives a JavaScript number.
- `f32` members round each argument to f32 and widen the result to f64.
- An integer input must fit the safe integer range (at most 53 bits).
- A rational has `num` and `den`. Pi rationals have BigInt `num` and `den`.
- A list has at most 16777216 values.
- One module instance belongs to one thread. Do not share it.
- The wrapper has no import, no dependency and no network access.

## Documentation

The full API is in https://github.com/ricemath/ricemath-dimensional/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. The package has the files `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
