# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` builds a WebAssembly module with a plain C ABI: no wasm-bindgen and no
import. It uses the code and the detail struct of the C library `capi/`. The package `@ricemath/dimensional` is on npm.

## Argument errors

For numeric domain errors, the first invalid argument in signature order is reported,
even when a numerator is zero. All arguments must pass validation before evaluation.
An argument that becomes nonfinite after conversion to `f32` gives `InvalidInput`
(`invalid_input` in the C status). A result overflow with valid finite inputs gives
`NoValue` (`no_value` in the C status).

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | The crate, the call exports, the calls of `catalog`, `convection`, `flow` and `forces` | done |
| 2 | The other calls | done |
| 3 | The JavaScript wrapper | done |
| 4 | The gate step with the types check and the fixture replay | done |
| 5 | The document and the example | done |

## Install from npm

Run `npm install @ricemath/dimensional`. Use Node 22 or later. The package is an ES module only.
The npm page is https://www.npmjs.com/package/@ricemath/dimensional.

## Build

`rustup target add wasm32-unknown-unknown` is an owner step. Then run
`cargo build --release --target wasm32-unknown-unknown -p ricemath-dimensional-wasm`. The module is
`target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm`.

## Use from Node

Read the `.wasm` file, pass the bytes to `load` from `wasm/js/dimensional.js`, then call a member of
`f64` or `f32`. An error throws a `DimensionalError`. See `## Example`.

## Rules

- One instance belongs to one thread; do not share it.
- The module has no import list: `load` gives it an empty import object.
- `f32` members round each argument to f32 and widen the result to f64.
- A list has at most 16777216 values; an integer wider than 53 bits is not an input.
- A panic is a `WebAssembly.RuntimeError`.
- The package `wasm/js/package.json` is `@ricemath/dimensional` on npm.

## Module ABI

Build: `cargo build --release --target wasm32-unknown-unknown -p ricemath-dimensional-wasm`.

### Exports

| Export | Meaning |
| --- | --- |
| `rm_dimensional_wasm_args(count) -> u32` | Sizes the argument list to `count` f64 values (all 0) and gives its address; 0 if `count` is above 16777216. |
| `rm_dimensional_wasm_call(function) -> i32` | Calls function number `function` in f64; gives the status. |
| `rm_dimensional_wasm_call_f32(function) -> i32` | The same, but each argument is rounded to f32 first and the result is widened to f64. |
| `rm_dimensional_wasm_result_ptr() -> u32` | Address of the result list. |
| `rm_dimensional_wasm_result_len() -> u32` | Count of f64 values in the result list. |
| `rm_dimensional_wasm_error_ptr() -> u32` | Address of the detail struct of the last call. |
| `rm_dimensional_wasm_function_count() -> u32` | Count of function numbers. |
| `rm_dimensional_wasm_function_name(function) -> u32` | Address of a 0-ended name; 0 if unknown. |
| `rm_dimensional_wasm_status_name(status) -> u32` | Address of a 0-ended status name; 0 if unknown. |
| `rm_dimensional_wasm_version() -> u32` | Address of the 0-ended version text. |

### Call order

1. `args(count)`, then write the f64 values at the address (read the memory buffer again after
   each call: it can grow).
2. `call(function)` or `call_f32(function)`; the status is the return value.
3. On status 0 read `result_len` values at `result_ptr`. Else read the detail struct at `error_ptr`.

A call clears the result list and the detail struct first. The state belongs to one thread.

### Record layout

The detail struct is `RmDimensionalErrorDetail` of the C library (see `c-api.md`), 208 bytes: `code`
i32 at 0, `set` u32 at 4, `expected`, `found`, `index` u64 at 8, 16, 24, `expected_value` and
`found_value` f64 at 32 and 40, `field` 32 bytes at 48, `reason` 128 bytes at 80. A text is UTF-8,
0-ended.

### Status codes

| Status | Name | Meaning |
| --- | --- | --- |
| 0 | `ok` | Success. |
| 1 | `invalid_input` | A core error; the position of the argument is in the code as in the C library. |
| 2 | `no_value` | The arguments are valid, but there is no value. |
| 3 | `null_pointer` | Not used by the module. |
| 4 | `panic` | Not used by the module. |
| 5 | `unknown_error` | An error that this version does not know. |
| 100 | `bad_call` | A wrong count, an unknown number, a function of a later part, or a list above 16777216 values. The result list is empty and `reason` of the detail struct says why. |

A core error has the code `kind + 256 * (position + 1)`, as in the C library.

An integer wider than 53 bits travels as its bit pattern in an f64 slot (`f64::from_bits`); the
wrapper of part 3 gives a `BigInt` for it.

### Function numbers

The numbers 0 to 42 follow the export lines of `capi/src/lib.rs`; 43 to 52 are the forces functions
and 53 to 64 other functions that the C library does not export. The arguments are in the order of the Rust function. This part
makes the calls marked here; the others give status 100 until part 2.

| Number | Name | Arguments | Result | Part |
| --- | --- | --- | --- | --- |
| 0 | `reynolds` | rho, v, l, mu | 1 value | 1 |
| 1 | `reynolds_kinematic` | v, l, nu | 1 value | 1 |
| 2 | `mach` | v, c | 1 value | 1 |
| 3 | `froude` | v, g, l | 1 value | 1 |
| 4 | `euler` | dp, rho, v | 1 value | 1 |
| 5 | `strouhal` | f, l, v | 1 value | 1 |
| 6 | `knudsen` | lambda, l | 1 value | 1 |
| 7 | `weber` | rho, v, l, sigma | 1 value | 1 |
| 8 | `capillary` | mu, v, sigma | 1 value | 1 |
| 9 | `bond` | drho, g, l, sigma | 1 value | 1 |
| 10 | `prandtl` | cp, mu, k | 1 value | 2 |
| 11 | `nusselt` | h, l, k | 1 value | 2 |
| 12 | `biot` | h, l, k | 1 value | 2 |
| 13 | `peclet` | v, l, alpha | 1 value | 2 |
| 14 | `stanton` | h, rho, v, cp | 1 value | 2 |
| 15 | `fourier` | alpha, t, l | 1 value | 2 |
| 16 | `schmidt` | nu, d | 1 value | 2 |
| 17 | `sherwood` | hm, l, d | 1 value | 2 |
| 18 | `lewis` | alpha, d | 1 value | 2 |
| 19 | `mass_peclet` | v, l, d | 1 value | 2 |
| 20 | `grashof` | g, beta, dt, l, nu | 1 value | 1 |
| 21 | `rayleigh` | g, beta, dt, l, nu, alpha | 1 value | 1 |
| 22 | `richardson` | g, beta, dt, l, v | 1 value | 1 |
| 23 | `eckert` | v, cp, dt | 1 value | 1 |
| 24 | `echelon_form` | not yet made | not yet made | 2 |
| 25 | `rank` | n dimensions, 7 exponents each | 1 value | 2 |
| 26 | `product_dimension` | n, 7 n exponents, n integers | 7 exponents | 2 |
| 27 | `nullspace_basis` | n dimensions, 7 exponents each | rows of n integers | 2 |
| 28 | `default_repeating` | n dimensions, 7 exponents each | the indices | 2 |
| 29 | `pi_groups` | n, 7 n exponents, the repeating indices | for each group n pairs (numerator, denominator) | 2 |
| 30 to 38 | `dimension_product` to `rational_checked_neg` | not yet made | not yet made | 2 |
| 39 | `format_dimension` | 7 exponents, the buffer size | the bytes of the text | 2 |
| 40 | `parse_dimension` | the bytes of the text | 7 exponents | 2 |
| 41 | `find` | the symbol, one byte in each value | 1 value: the index in the catalog | 1 |
| 42 | `catalog` | none | 1 value: the count of entries | 1 |
| 43 | `archimedes` | rho, drho, g, l, mu | 1 value | 1 |
| 44 | `galilei` | g, l, nu | 1 value | 1 |
| 45 | `morton` | g, mu, drho, rho, sigma | 1 value | 1 |
| 46 | `ohnesorge` | mu, rho, sigma, l | 1 value | 1 |
| 47 | `dean` | rho, v, d, mu, dc | 1 value | 1 |
| 48 | `rossby` | v, f, l | 1 value | 1 |
| 49 | `ekman` | nu, f, l | 1 value | 1 |
| 50 | `cauchy` | rho, v, k_bulk | 1 value | 1 |
| 51 | `stokes_number` | tau, v, l | 1 value | 1 |
| 52 | `hartmann` | b, l, sigma_e, mu | 1 value | 1 |
| 53 | `jakob` | cp, dt, h_fg | 1 value | 2 |
| 54 | `stefan` | cp, dt, l_f | 1 value | 2 |
| 55 | `graetz` | v, d, x, alpha | 1 value | 2 |
| 56 | `boiling` | q, mass_flux, h_fg | 1 value | 2 |
| 57 | `damkohler` | k, l, v | 1 value | 2 |
| 58 | `thiele_modulus` | l, k, d | 1 value | 2 |
| 59 | `mass_stanton` | hm, v | 1 value | 2 |
| 60 | `mass_biot` | hm, l, d | 1 value | 2 |
| 61 | `repeating_by_preference` | n, 7 n exponents, n order indices | the indices | 2 |
| 62 | `is_repeating_set` | n, 7 n exponents, the repeating indices | 1 or 0 | 2 |
| 63 | `pi_value` | k, k pairs (numerator, denominator), k values | 1 value | 2 |
| 64 | `prototype_value` | k, k pairs, k model values, k prototype values, the unknown index | 1 value | 2 |

The numbers 53 to 64 are the functions of the heat, mass, pi and matrix modules that the C library
does not export. An integer argument is an f64 with an integer value (at most 2^53). A result integer
fits 32 bits, else the status is 100.

## JavaScript wrapper

`wasm/js/dimensional.js` is an ES module for Node 22 and browsers. Its runtime exports are `STATUS` (frozen C kinds plus `BAD_CALL: 100`), `DimensionalError`,
and `load(source)`. `load` accepts an ArrayBuffer, a typed array (only its selected bytes), or a WebAssembly.Module. It returns exactly `version`, `exports`
(the raw module exports), `functionNames`, `f64`, and `f32`. The caller supplies bytes; the wrapper has no imports, dependencies, or network access.

Each precision has `call(name, args)` for the flat ABI above; it returns a frozen numeric array. Names are looked up in the module's `functionNames`, never in a
fixed table of numbers. Named members below accept positional arguments in the ABI order. Scalar members return numbers. For list calls, pass dimensions as
`{exponents: [M, L, T, I, Theta, N, J]}` objects and variable sets as arrays of those objects; omit the ABI count prefixes. Pass rational groups as arrays of
`{num, den}` objects (safe integer numbers or BigInts). Integer inputs must fit the safe integer range. `formatDimension(d, bufferSize)` returns text;
`parseDimension(text)` returns a dimension. `find(symbol)` returns the catalog index; `catalog()` returns its count. `isRepeatingSet` returns boolean.
`nullspaceBasis` and `piGroups` return arrays of rows; pi rationals have BigInt `num` and `den`. Result records use Rust C struct field names and are frozen,
including nested arrays and records. `defaultRepeating` and `repeatingByPreference` return index arrays. All arithmetic runs in the module. The ten reserved
calls (`echelonForm`, dimension arithmetic, and rational arithmetic) currently throw status 100, as the module does. Their declarations describe the
corresponding result types. The wrapper refreshes memory views after export calls, so memory growth does not detach its next view.

The member table below maps camelCase members to module names. Argument names are in the ABI table above and in the single member table in `dimensional.js`;
`dimensional.d.ts` declares every member.

| Member | Module name |
| --- | --- |
| `reynolds` | `reynolds` |
| `reynoldsKinematic` | `reynolds_kinematic` |
| `mach` | `mach` |
| `froude` | `froude` |
| `euler` | `euler` |
| `strouhal` | `strouhal` |
| `knudsen` | `knudsen` |
| `weber` | `weber` |
| `capillary` | `capillary` |
| `bond` | `bond` |
| `prandtl` | `prandtl` |
| `nusselt` | `nusselt` |
| `biot` | `biot` |
| `peclet` | `peclet` |
| `stanton` | `stanton` |
| `fourier` | `fourier` |
| `schmidt` | `schmidt` |
| `sherwood` | `sherwood` |
| `lewis` | `lewis` |
| `massPeclet` | `mass_peclet` |
| `grashof` | `grashof` |
| `rayleigh` | `rayleigh` |
| `richardson` | `richardson` |
| `eckert` | `eckert` |
| `echelonForm` | `echelon_form` |
| `rank` | `rank` |
| `productDimension` | `product_dimension` |
| `nullspaceBasis` | `nullspace_basis` |
| `defaultRepeating` | `default_repeating` |
| `piGroups` | `pi_groups` |
| `dimensionProduct` | `dimension_product` |
| `dimensionQuotient` | `dimension_quotient` |
| `dimensionPower` | `dimension_power` |
| `rationalNew` | `rational_new` |
| `rationalCheckedAdd` | `rational_checked_add` |
| `rationalCheckedSub` | `rational_checked_sub` |
| `rationalCheckedMul` | `rational_checked_mul` |
| `rationalCheckedDiv` | `rational_checked_div` |
| `rationalCheckedNeg` | `rational_checked_neg` |
| `formatDimension` | `format_dimension` |
| `parseDimension` | `parse_dimension` |
| `find` | `find` |
| `catalog` | `catalog` |
| `archimedes` | `archimedes` |
| `galilei` | `galilei` |
| `morton` | `morton` |
| `ohnesorge` | `ohnesorge` |
| `dean` | `dean` |
| `rossby` | `rossby` |
| `ekman` | `ekman` |
| `cauchy` | `cauchy` |
| `stokesNumber` | `stokes_number` |
| `hartmann` | `hartmann` |
| `jakob` | `jakob` |
| `stefan` | `stefan` |
| `graetz` | `graetz` |
| `boiling` | `boiling` |
| `damkohler` | `damkohler` |
| `thieleModulus` | `thiele_modulus` |
| `massStanton` | `mass_stanton` |
| `massBiot` | `mass_biot` |
| `repeatingByPreference` | `repeating_by_preference` |
| `isRepeatingSet` | `is_repeating_set` |
| `piValue` | `pi_value` |
| `prototypeValue` | `prototype_value` |

`DimensionalError` extends Error: `status` is the full C code (including argument position),
`code` is the kind name such as `invalid_input`, `input` is the detail field, and `reason` is the
module's explanation. An unknown name throws `bad_call` with status 100 before any module call.

Run from the repository root after the build above. These checks prove the value, error, and
declaration Given/When/Then criteria, plus frozen records, both precisions, and memory growth.

```js
// node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load, DimensionalError, STATUS} from './wasm/js/dimensional.js';
const bytes = readFileSync('target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm');
const m = await load(bytes);
assert.deepEqual(Object.keys(m), ['version', 'exports', 'functionNames', 'f64', 'f32']);
assert.equal(m.f64.reynolds(2, 3, 5, 2), 15);
assert.equal(m.f32.mach(6, 2), 3);
console.log('core values:', m.f64.reynolds(2, 3, 5, 2), m.f32.mach(6, 2));
for (const f of [m.f64, m.f32]) {
  assert.throws(() => f.reynolds(1, 1, 1, 0), e => e instanceof DimensionalError
    && e.status === 1025 && e.code === 'invalid_input' && e.input === 'mu');
  assert.throws(() => f.call('unknown', []), e => e instanceof DimensionalError
    && e.status === STATUS.BAD_CALL);
  const d = f.parseDimension('L T^-1');
  assert.equal(f.formatDimension(d, 64), 'L T^-1');
  assert(Object.isFrozen(d) && Object.isFrozen(d.exponents));
  m.exports.memory.grow(1);
  assert.equal(f.mach(6, 2), 3);
}
const types = readFileSync('wasm/js/dimensional.d.ts', 'utf8');
const body = types.match(/export interface Functions \{([\s\S]*?)\n\}/)[1];
const members = [...new Set([...body.matchAll(/^  (\w+)\(/gm)].map(x => x[1]))].sort();
assert.deepEqual(members, Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f32).sort(), members);
assert.equal(members.length, 66);
console.log('errors: 1025 invalid_input mu; 100 bad_call');
console.log('declarations: 66 members match; frozen records and memory growth pass');
// JS
```

The final criterion is `nice -n 10 tools/gate.sh`: exit 0, last line `GATE GREEN`.

## Measured inputs

Each of the 42 scalar members also accepts `{value, stdDev}` records in place of numbers, in the original argument order. The wrapper tries the plain numeric path first and inspects records only when that path fails, so plain calls keep their signatures, result bits, errors and speed. The module exports one `<name>_propagate` function for each scalar function; its arguments are the `N` values and then the `N` deviations, and its results are the value, the deviation, the place of the first `near_limit` input (0 for none) and the `N` gradient entries. Status 6 is a bad deviation (the high bits name the input) and status 8 means that no linear uncertainty exists.

The result is `{value, stdDev, gradient, warnings}`. The inputs are independent, with identity correlation: the variance is the sum of the squared gradient entries times the squared deviations, in input order. A zero deviation means an exact input; a temperature deviation is the deviation of a difference. For correlated inputs, use the gradient with your own covariance. A warning `near_limit` is in `warnings` and goes to `console.warn`. An output without a linear uncertainty is `null` and its reason is in `unavailable`. An Uncertain object of another binding is rejected, because passing it would risk losing its correlations.

## Example

Run `node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm`. The gate compares the output with the block below.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2
reynolds(2, 3, 5, 2) = 15
f32 mach(6, 2) = 3
nusselt(10, 2, 4) = 5
archimedes(1000, 10, 9.81, 0.5, 0.001) = 12262500000
format L T^-1
error: status 1025, code invalid_input, input mu, reason must be finite and greater than 0
```
