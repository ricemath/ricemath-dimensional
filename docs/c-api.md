# C library

`capi/` is a thin layer over the Rust crate, with no formula of its own.
Each result is that of the Rust function; each float has the same bits.
It uses stack arrays, no allocation and no state. Nothing is published. All example and test numbers are test numbers, not property data.

## Build and link
Build the static and shared libraries and generate or check the header:

```sh
cargo build --release -p ricemath-dimensional-capi
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

`tools/gen_capi.py` generates `capi/include/ricemath_dimensional.h`.
On Linux, compile a caller `prog.c` against either library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_dimensional_capi.a -ldl -lpthread -lm
./a.out
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_dimensional_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

The gate builds the no_std static library with this command (target must be installed):

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-dimensional-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

It has its own panic handler that loops. Firmware links one Rust static library only.

## Names, arrays and structs
`rm_dimensional_<function>` uses f64 (`double`); `_f32` uses f32 (`float`).
Exact functions have one form. See the [generated header](../capi/include/ricemath_dimensional.h)
for all parameter lists and constants. Slices are a pointer and a `size_t` length.
Use coherent units; no unit conversion or fluid or material property data is provided. Float input rules are those of the corresponding Rust function and [spec](../spec/).

| Struct (`rm_dimensional_` prefix) | Layout and meaning |
|---|---|
| `dimension` | `int32_t exponents[7]`; size 28; order M L T I Theta N J |
| `rational` | `int64_t num, den`; size 16; offsets 0, 8; results reduced, denominator positive |
| `echelon` | rational `entries[7][16]`, `int32_t pivots[7], rank, variables`; size 1832; offsets 0, 1792, 1820, 1824 |
| `factor` | dimension, `int32_t exponent`, `char name[8]`; size 40; offsets 0, 28, 32 |
| `number` | `symbol[8], name[32], function[16], definition[32]`, `int32_t denominator, factor_count`, `factors[6]`; size 336; offsets 0, 8, 40, 56, 88, 92, 96 |

Matrix functions accept 1 to 16 variables, each base exponent at most 16 in magnitude.
Output rows have 16 entries; out_len is capacity in rows and out_count is the number of rows written.
For nullspace and pi outputs, the first `vars_len` entries of each row are the exponents.
Echelon rows are base quantities and columns are variables; unused entries are 0/1.
Only the first `rank` pivot indices are used. Repeating indices must be distinct, in range and independent, and their count must equal the rank.
Text input is UTF-8 bytes and a length; text output includes a final 0 byte.
RM_DIMENSIONAL_TEXT_SIZE is always enough for a dimension text.
`text_len` excludes the final 0 byte. Returned strings are static and must not be freed.
Catalog symbols are case-sensitive. Factor powers are `exponent / denominator`;
unused factors are zero. A catalog entry that does not fit the struct gives code 5.

## Functions
Names below omit `rm_dimensional_`. The 42 named-number functions have both forms.

| Core module | Float functions → dimensionless result |
|---|---|
| `flow` | `reynolds`, `reynolds_kinematic` → Reynolds; `mach` → Mach; `froude` → Froude; `euler` → Euler |
| `forces` | `strouhal` → Strouhal; `knudsen` → Knudsen; `weber` → Weber; `capillary` → Capillary; `bond` → Bond; `archimedes`, `galilei`, `morton`, `ohnesorge`, `dean`, `rossby`, `ekman`, `cauchy`, `stokes_number`, `hartmann` |
| `heat` | `prandtl` → Prandtl; `nusselt` → Nusselt; `biot` → Biot; `peclet` → thermal Peclet; `stanton` → Stanton; `fourier` → Fourier; `jakob` → Jakob; `stefan` → Stefan; `graetz` → Graetz; `boiling` → boiling |
| `mass` | `schmidt` → Schmidt; `sherwood` → Sherwood; `lewis` → Lewis; `mass_peclet` → mass Peclet; `damkohler` → Damkohler; `thiele_modulus` → Thiele modulus; `mass_stanton` → mass Stanton; `mass_biot` → mass Biot |
| `convection` | `grashof` → Grashof; `rayleigh` → Rayleigh; `richardson` → Richardson; `eckert` → Eckert |

These 22 exact functions include the additional echelon and checked arithmetic adapters:

| Core module | Exact functions → result |
|---|---|
| `matrix` | `echelon_form` → reduced matrix; `rank` → rank; `product_dimension` → dimension |
| `nullspace` | `nullspace_basis` → primitive integer vectors, free entry positive, and count |
| `pi` | `default_repeating` → first independent column indices and count; `pi_groups` → rational exponent rows and count; `repeating_by_preference` → preferred independent indices and count; `is_repeating_set` → size_t 0 or 1 |
| `dimension` | `dimension_product`, `dimension_quotient`, `dimension_power` → dimension |
| `rational` | `rational_new`, `rational_checked_add`, `rational_checked_sub`, `rational_checked_mul`, `rational_checked_div`, `rational_checked_neg` → reduced fraction |
| `notation` | `format_dimension` → text and byte length; `parse_dimension` → dimension |
| `catalog` | `catalog`, `find` → number; `catalog_len` → count (no error code) |

`pi_value(group, group_len, values, values_len, out, detail)` and
`prototype_value(group, group_len, model, model_len, prototype, prototype_len, unknown, out, detail)`
have f64 and f32 forms. Groups are rational arrays; float vectors have separate lengths.

`error_kind` gives the low byte, `error_kind_name` its static name, and `version` a static version string.
The C interface omits Rust traits, generic type parameters, iterator and slice accessors,
constructors and dimension constants: use the concrete structs and stack arrays instead.
It exposes no Rust `Result`, borrowed `Number`/`Factor` or error enum; C receives copied values and codes.
## Errors and calls
Codes: 0 on success; otherwise kind + 256 * (position + 1), with a zero-based
C parameter position, or kind alone when no parameter applies.
For example, `reynolds` with zero `mu` gives 1025 = 1 + 256 * (3 + 1).

| Kind | Name |
|---|---|
| 0 | `ok` |
| 1 | `invalid_input` |
| 2 | `no_value` |
| 3 | `null_pointer` |
| 4 | `panic` |
| 5 | `unknown_error` |

Other low bytes give the name `unknown`. Lookup uses the parameter with the same name as the core error. The core
divisor belongs to den of rm_dimensional_rational_new and b of
rm_dimensional_rational_checked_div. A zero den in an input struct belongs
to that struct's pointer parameter.

| Core error name | C parameter |
|---|---|
| Same name | Parameter with the same name |
| `divisor` in `rational_new` | `den` |
| `divisor` in `rational_checked_div` | `b` |
| Zero `den` in an input struct | That struct's pointer parameter |
| No matching parameter or no field | Kind alone |

### Caller-owned error details
`rm_dimensional_error_detail` has size 208; offsets of `code, set, expected, found, index, expected_value, found_value, field, reason` are 0, 4, 8, 16, 24, 32, 40, 48, 80.
`RM_DIMENSIONAL_DETAIL_*` set bits are EXPECTED=1, FOUND=2, INDEX=4, EXPECTED_VALUE=8, FOUND_VALUE=16; no error of this crate sets one now.
A null detail is allowed. Otherwise the struct is written once for every
outcome: all zero on success; else code, core field name and reason.
The `field` is the core name (for example `divisor`); the code gives the C argument. `reason` is UTF-8 text ending in 0.
Use one detail struct for each call in progress, with no overlap with any
other argument. The same struct type serves double and float calls.

Outputs other than detail are written only on code 0. Each pointer argument
except detail must be non-null, even for length 0; the first null wins.
Pointers must be aligned and valid for the stated access.
No state is stored: calls with separate outputs can run concurrently on any
thread. Returned strings are static and must not be freed.
With `std`, caught panics give code 4; panic aborts cannot be caught.
Without `std`, the firmware panic handler loops. The core functions return errors and do not panic.
Only the C boundary uses `unsafe`; the Rust core forbids unsafe code.

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
The gate links it with both libraries and compares both outputs with this block.

<!-- expected output of capi/examples/example.c -->
```text
Re: 74715.5688622755
Re f32: 74715.6
rank: 2
repeating: 0 2
pi: -1/2 1/1 0/1
nullspace: 2 -1 0 1
pressure: M L^-1 T^-2
catalog: Reynolds number; reynolds; rho v l / mu
error: 1025; kind 1; invalid_input; position 3; field mu
```
