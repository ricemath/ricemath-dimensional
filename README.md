# ricemath-dimensional

This Rust crate does dimensional analysis for engineers and scientists.
It finds Buckingham pi (π) groups with exact rational Gauss-Jordan elimination.
It also calculates named dimensionless numbers, for example Reynolds, Prandtl and Nusselt.

- `no_std`: disable the default `std` feature.
- No allocation: the crate uses caller buffers and fixed arrays.
- No unsafe code.
- All 24 numeric functions accept `f32` and `f64`.
- Same result bits on every platform: all float math uses `libm`.

## Install

```sh
cargo add ricemath-dimensional
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-dimensional = "0.1"
```

For `no_std`, use `ricemath-dimensional = { version = "0.1", default-features = false }`.

## Example

This example calculates a Reynolds number.
The numbers are test numbers, not material property data.
The body runs in a test that returns `Result<(), ricemath_dimensional::Error>`:

```rust
use ricemath_dimensional::{find, reynolds};
// Test numbers in SI units; these are not material property data.
let density = 2.0_f64; // kg/m^3
let speed = 3.0; // m/s
let length = 4.0; // m
let viscosity = 2.0; // Pa s
let re = reynolds(density, speed, length, viscosity)?;
assert!((re - 12.0).abs() < 1e-12);
assert_eq!(find("Re")?.function, "reynolds");
Ok(())
```

## What you can calculate

Use the [guide index and question-to-function map](docs/guide/index.md) to find a function.

- [Find Buckingham pi groups from repeating variables](docs/guide/buckingham-pi-groups.md).
- [Compute dimension matrix rank and integer nullspace](docs/guide/dimension-matrix-rank-and-nullspace.md).
- [Format and parse SI base dimensions](docs/guide/format-and-parse-dimensions.md).
- [Compute Reynolds, Mach, Froude and fluid force numbers](docs/guide/reynolds-mach-and-flow-numbers.md).
- [Compute heat transfer and convection numbers](docs/guide/heat-transfer-and-convection-numbers.md).
- [Compute mass transfer dimensionless numbers](docs/guide/mass-transfer-dimensionless-numbers.md).
- [Look up dimensionless number definitions and factors](docs/guide/lookup-dimensionless-number-definitions.md).

## Find a function by quantity

The table shows all 33 free functions of [the crate root](src/lib.rs).
Numeric named-number results are dimensionless (unit 1).
Use one coherent unit system. The table gives SI examples.
The crate does not convert units. It does not supply property data or correlations.
`Dimension` keeps integer exponents in the order M, L, T, I, Θ, N, J. It keeps no numerical values in kg, m or s.

| Function | Returns (units) | Main inputs (SI units) | Note |
|---|---|---|---|
| `catalog` | catalog entries (definitions, no units) | none | 23 named numbers; Reynolds has two input forms. |
| `find` | catalog entry (definition, no units) | symbol (text, case-sensitive) | Exact symbol lookup; unknown symbols are errors. |
| `rank` | rank (count, unit 1) | variable dimensions (SI base exponents) | Exact rational Gauss-Jordan elimination. |
| `product_dimension` | product dimension (SI base exponents) | variable dimensions; integer powers (unit 1) | Checked integer exponent sums. |
| `nullspace_basis` | group count; integer exponents (unit 1) | variable dimensions; caller-owned integer output | Writes primitive integer nullspace vectors. |
| `default_repeating` | repeating count; indices (unit 1) | variable dimensions; caller-owned index output | Writes the first independent columns. |
| `pi_groups` | group count; rational exponents (unit 1) | variable dimensions; repeating indices; rational output | Buckingham pi theorem with chosen repeating variables. |
| `format_dimension` | dimension text (no physical units) | dimension (SI base exponents); UTF-8 byte buffer | Writes to caller buffer; dimensionless is 1. |
| `parse_dimension` | dimension (SI base exponents) | dimension text, e.g. M L^-1 T^-2 | Accepts Θ or Theta for temperature. |
| `reynolds` | Reynolds number (unit 1) | rho (kg/m³), v (m/s), l (m), mu (Pa s) | Scaled product of powers. |
| `reynolds_kinematic` | Reynolds number (unit 1) | v (m/s), l (m), nu (m²/s) | Scaled product of powers. |
| `mach` | Mach number (unit 1) | v, c (m/s) | Scaled product of powers. |
| `froude` | Froude number (unit 1) | v (m/s), g (m/s²), l (m) | Square root of the scaled quotient. |
| `euler` | Euler number (unit 1) | dp (Pa), rho (kg/m³), v (m/s) | Scaled product of powers. |
| `strouhal` | Strouhal number (unit 1) | f (Hz), l (m), v (m/s) | Scaled product of powers. |
| `knudsen` | Knudsen number (unit 1) | lambda, l (m) | Scaled product of powers. |
| `weber` | Weber number (unit 1) | rho (kg/m³), v (m/s), l (m), sigma (N/m) | Scaled product of powers. |
| `capillary` | Capillary number (unit 1) | mu (Pa s), v (m/s), sigma (N/m) | Scaled product of powers. |
| `bond` | Bond number (unit 1) | drho (kg/m³), g (m/s²), l (m), sigma (N/m) | Scaled product of powers. |
| `schmidt` | Schmidt number (unit 1) | nu, d (m²/s) | Scaled product of powers. |
| `sherwood` | Sherwood number (unit 1) | hm (m/s), l (m), d (m²/s) | Scaled product of powers. |
| `lewis` | Lewis number (unit 1) | alpha, d (m²/s) | Scaled product of powers. |
| `mass_peclet` | Mass transfer Peclet number (unit 1) | v (m/s), l (m), d (m²/s) | Scaled product of powers. |
| `prandtl` | Prandtl number (unit 1) | cp (J/(kg K)), mu (Pa s), k (W/(m K)) | Scaled product of powers. |
| `nusselt` | Nusselt number (unit 1) | h (W/(m² K)), l (m), fluid k (W/(m K)) | Scaled product of powers. |
| `biot` | Biot number (unit 1) | h (W/(m² K)), l (m), solid k (W/(m K)) | Scaled product of powers. |
| `peclet` | Heat transfer Peclet number (unit 1) | v (m/s), l (m), alpha (m²/s) | Scaled product of powers. |
| `stanton` | Stanton number (unit 1) | h (W/(m² K)), rho (kg/m³), v (m/s), cp (J/(kg K)) | Scaled product of powers. |
| `fourier` | Fourier number (unit 1) | alpha (m²/s), t (s), l (m) | Scaled product of powers. |
| `grashof` | Grashof number (unit 1) | g (m/s²), beta (K^-1), dt (K), l (m), nu (m²/s) | Scaled product of powers. |
| `rayleigh` | Rayleigh number (unit 1) | g (m/s²), beta (K^-1), dt (K), l (m), nu, alpha (m²/s) | Scaled product of powers. |
| `richardson` | Richardson number (unit 1) | g (m/s²), beta (K^-1), dt (K), l (m), v (m/s) | Scaled product of powers. |
| `eckert` | Eckert number (unit 1) | v (m/s), cp (J/(kg K)), dt (K) | Scaled product of powers. |

## Handle errors and choose inputs

Every fallible function returns `Result<_, Error>`. `Error` is non-exhaustive:

- `Error::InvalidInput { name, reason }` identifies the first invalid argument in signature order. NaN and infinity are invalid. Malformed dimension text, unknown catalog symbols, invalid repeating sets and short output buffers also give this error.
- `Error::NoValue { reason }` tells that a float result is not finite in the selected type, or that an exact result is outside its integer range. Parsing a sum of dimension exponents can give this error.

Lengths, properties, gravity and denominator speeds must be positive.
Numerator speeds, frequency, time and transfer coefficients can be zero.
Pressure, density and temperature differences and expansion coefficients can have either sign.
`eckert` requires a nonzero `dt`.
Each [specification](spec/) gives the exact rules in argument order.
Matrix functions accept 1 to 16 variables. Each base exponent has a magnitude of at most 16.
Output slices must have space for the result.
Repeating indices must be distinct, in range and independent. Their count must equal the rank.

## Choose the number type

The 24 numeric functions accept `f32` and `f64` through the sealed `Float` trait.
Choose the type with a suffix, for example `2.0_f32` or `2.0_f64`.
A result can overflow one type and fit the other.

## Check accuracy and validation coverage

The [validation report](docs/validation-report.json) records 660 rows for each float type, with 311 error rows each.
It also records 501 exact rows, with 194 error rows.
Route O uses mpmath for floats and Python Fraction for exact results.
Route S checks them with logarithmic products or integer determinants.
Route X has 315 f64, 329 f32 and 196 exact rows from fluids, numpy and scipy.
Text notation and catalog rows have no independent package check.
Route P checks properties and identities in Rust tests. The report does not count these tests.
The largest reported O error is 0.8936 for f64 and 1.022 for f32, in units of `eps * |oracle| + tiny`.
These are measured fixture errors, not general relative-error guarantees.
Exact results compare without rounding.
Run `nice -n 10 tools/gate.sh` to replay the validation and to check examples, lints, docs and host `no_std` tests.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (`python/`, package `pyrmathdimensional`). Status: complete, not yet published. See [docs/python.md](docs/python.md).

The package `python/pyrmathdimensional` calls the C library through `ctypes`, with the standard library only.
The PyPI package is `pyrmathdimensional`, a platform wheel that holds the C library; see [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library (`capi/`) over the Rust crate. It uses `unsafe` only at the C boundary. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper (`wasm/`) over the C ABI. Status: partial. Install it from npm with `npm install @ricemath/dimensional`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (`go/`, package `dimensional`). Status: complete, not yet published. Install: `go get ricemath.com/dimensional@latest`. Documentation: https://pkg.go.dev/ricemath.com/dimensional. See also [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a complete port for Perl (`perl/`). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel (`excel/`) over the WebAssembly module. Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel on 64-bit Windows desktop (`excel-xll/`). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (`matlab/`). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record these mathematical sources with `read: none` and `locator: missing`:

- E. Buckingham's pi theorem and dimensional analysis, in textbook form.
- Gauss-Jordan elimination over rational numbers and Hadamard's determinant bound, in textbook linear algebra.
- SI base dimension symbols from the BIPM SI Brochure, as commonly known; no source text was read.
- Definitions of named numbers from fluid mechanics, heat and mass transfer: Incropera and DeWitt, *Fundamentals of Heat and Mass Transfer*; Bird, Stewart and Lightfoot, *Transport Phenomena*. No source text was read.

[Provenance](PROVENANCE.md) and [NOTICE](NOTICE) record the validation packages and their licences.
This page states no equation, page or standard number beyond the recorded citations.

Licence: MIT OR Apache-2.0, as stated in [Cargo.toml](Cargo.toml); see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
