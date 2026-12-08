# ricemath-dimensional

Rust dimensional analysis for engineers and scientists: compute Buckingham pi (π) groups by exact rational Gauss-Jordan elimination and named dimensionless numbers such as Reynolds, Prandtl and Nusselt.

## What you can compute

Use the [guide index and question-to-function map](docs/guide/index.md) to choose a function.

- [Find Buckingham pi groups from repeating variables](docs/guide/buckingham-pi-groups.md).
- [Compute dimension matrix rank and integer nullspace](docs/guide/dimension-matrix-rank-and-nullspace.md).
- [Format and parse SI base dimensions](docs/guide/format-and-parse-dimensions.md).
- [Compute Reynolds, Mach, Froude and fluid force numbers](docs/guide/reynolds-mach-and-flow-numbers.md).
- [Compute heat transfer and convection numbers](docs/guide/heat-transfer-and-convection-numbers.md).
- [Compute mass transfer dimensionless numbers](docs/guide/mass-transfer-dimensionless-numbers.md).
- [Look up dimensionless number definitions and factors](docs/guide/lookup-dimensionless-number-definitions.md).

## Install and compute a Reynolds number

Release 0.1.0 is prepared for the owner's publication decision; it is not published on crates.io.
After publication, add this dependency to your Cargo.toml:

```toml
[dependencies]
ricemath-dimensional = "0.1.0"
```

Until then, use a local checkout with `ricemath-dimensional = { path = "../ricemath-dimensional" }`.
The quick start uses test numbers, not material property data. Its body runs in a test that returns `Result<(), ricemath_dimensional::Error>`:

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

## Find a function by quantity

All 33 free functions re-exported by [the crate root](src/lib.rs) appear below.
Numeric named-number results are dimensionless (unit 1). Use one coherent unit system;
the table gives SI examples. The crate does not convert units or supply property data or correlations.
`Dimension` stores integer exponents in the order M, L, T, I, Θ, N, J, not numerical values in kg, m or s.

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

- `Error::InvalidInput { name, reason }` identifies the first invalid argument in signature order. NaN and infinity are invalid. Malformed dimension text, unknown catalog symbols, invalid repeating sets and short output buffers also return this error.
- `Error::NoValue { reason }` reports a floating result that is not finite in the selected type, or an exact result outside its integer range. Parsing a sum of dimension exponents can return this error.

Lengths, properties, gravity and denominator speeds must be positive. Numerator speeds,
frequency, time and transfer coefficients may be zero. Pressure, density and temperature
differences and expansion coefficients may have either sign; `eckert` requires nonzero `dt`.
Each [specification](spec/) gives the exact rules in argument order.
Matrix functions accept 1 to 16 variables with base exponents of magnitude at most 16.
Output slices must fit the result. Repeating indices must be distinct, in range and independent,
with their count equal to the rank.

All 24 numeric functions accept `f32` and `f64` through the sealed `Float` trait.
Choose the type with a suffix such as `2.0_f32` or `2.0_f64`; a result may overflow one type but fit the other.
Disable the default `std` feature for `no_std`:
`ricemath-dimensional = { version = "0.1.0", default-features = false }` after publication.
The crate allocates nothing and uses caller buffers and fixed arrays. Float math uses `libm`.

## Check accuracy and validation coverage

The committed [validation report](docs/validation-report.json) records 660 rows per float type, including 311 error rows each, and 501 exact rows, including 194 error rows.
Route O uses mpmath for floats and Python Fraction for exact results; route S checks them with logarithmic products or integer determinants.
Route X has 315 f64, 329 f32 and 196 exact rows from fluids, numpy and scipy; text notation and catalog rows have no independent package check.
Route P checks properties and identities in Rust tests; the report does not count those tests.
The largest reported O error is 0.8936 for f64 and 1.022 for f32, in units of `eps * |oracle| + tiny`; these are measured fixture errors, not general relative-error guarantees. Exact results compare without rounding.
Run `nice -n 10 tools/gate.sh` to replay validation and check examples, lints, docs and host `no_std` tests.

## C library

The C library `capi/` gives C callers the functions and results of the Rust crate.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `dimensional`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The workspace member `wasm/` builds a WebAssembly module with a plain C ABI, and `wasm/js/` has a JavaScript wrapper for Node.
It is not published; see [docs/wasm.md](docs/wasm.md).

## Python

The package `python/pyrmathdimensional` calls the C library through `ctypes`, with the standard library only.
The PyPI package is `pyrmathdimensional`, a platform wheel that holds the C library; see [docs/python.md](docs/python.md).

- Pure-Perl port: [docs/perl.md](docs/perl.md).
- MATLAB/Octave functions: [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
## Trace definitions and citations

The [specifications](spec/) record these mathematical sources with `read: none` and `locator: missing`:

- E. Buckingham's pi theorem and dimensional analysis, in textbook form.
- Gauss-Jordan elimination over rational numbers and Hadamard's determinant bound, in textbook linear algebra.
- SI base dimension symbols from the BIPM SI Brochure, as commonly known; no source text was read.
- Definitions of named numbers from fluid mechanics, heat and mass transfer: Incropera and DeWitt, *Fundamentals of Heat and Mass Transfer*; Bird, Stewart and Lightfoot, *Transport Phenomena*. No source text was read.

[Provenance](PROVENANCE.md) and [NOTICE](NOTICE) record the validation packages and their licences.
No equation, page or standard number is asserted here beyond the repository's recorded citations.

Licence: MIT OR Apache-2.0, as stated in [Cargo.toml](Cargo.toml); see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
