# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` builds a WebAssembly module with a plain C ABI: no wasm-bindgen and no
import. It uses the code and the detail struct of the C library `capi/`. The module is not published.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | The crate, the call exports, the calls of `catalog`, `convection`, `flow` and `forces` | done |
| 2 | The other calls | open |
| 3 | The JavaScript wrapper | open |
| 4 | The gate step with the types check and the fixture replay | open |
| 5 | The document and the example | open |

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
