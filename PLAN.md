# PLAN: ricemath-dimensional

Status: all rows of release 0.1 (section "Rows") are done. The owner decides and then publishes
(`docs/release-checklist-0.1.md`). Nothing is published; the crate has `publish = false`.

Plan row: MEAS-3 (`ricemathplan/domains/meas-uncertainty-units.md`): "Buckingham π groups from a
dimension matrix (rational nullspace), named dimensionless numbers catalog (Re, Pr, Nu, Gr, Ma, Bi, ...)
with definitions"; source "textbooks; uses `linalg-small`"; size S; note "Esoteric-useful, education".

## Why the crate is still worth it (the plan note: esoteric; overlap with `uom` and `linalg-small`)

1. No Rust crate gives Buckingham pi groups; `uom` checks units at compile time but finds no groups.
2. Exact rational arithmetic with a proved no-overflow bound: the groups are exact, not float nullspaces.
3. `no_std`, `f32` and `f64`, no allocation, the same bits on every platform: for WASM calculators,
   teaching pages, embedded tools and bindings; the 24 named numbers survive extreme factors in `f32`.
4. Every function is checked by two oracle routes and an independent package (fluids, numpy, scipy).
5. Clean provenance: written from the mathematics; no units library read. A private elimination is used
   in place of `linalg-small` (a private git dependency cannot be fetched by the offline gate).

## Scope of release 0.1 (decisions the owner can change)

| Module | Functions | Row |
|---|---|---|
| `dimension` | type `Dimension` (7 SI base exponents, `i32`), constants, `product`, `quotient`, `power` | seed |
| `rational` | type `Rational` (`i64`, reduced, checked) | seed |
| `matrix` | type `Echelon`; `rank`, `product_dimension` | seed |
| `flow` | `reynolds`, `reynolds_kinematic`, `mach`, `froude`, `euler` | seed |
| `nullspace` | `nullspace_basis` | NULLSPACE-BASIS |
| `pi` | `default_repeating`, `pi_groups` | PI-GROUPS |
| `notation` | `format_dimension`, `parse_dimension` | DIMENSION-NOTATION |
| `catalog` | types `Number`, `Factor`; `catalog`, `find` | NUMBER-CATALOG |
| `forces`, `mass` | `strouhal`, `knudsen`, `weber`, `capillary`, `bond`; `schmidt`, `sherwood`, `lewis`, `mass_peclet` | FLUID-FORCES-AND-MASS-TRANSFER |
| `heat`, `convection` | `prandtl`, `nusselt`, `biot`, `peclet`, `stanton`, `fourier`; `grashof`, `rayleigh`, `richardson`, `eckert` | HEAT-TRANSFER-AND-CONVECTION |

Scope cuts: unit conversion and unit systems (use `uom`; plan row MEAS-2), rational exponents of base
dimensions (`Dimension` exponents are integers; a pi group exponent may be rational), more than 16
variables, a search for "nice" repeating sets, similarity scaling of model tests, correlations (for
example Nusselt correlations: they belong in the heat transfer crates), property data. All later work.

## Design points

- G1. Float: the sealed trait `Float` (`src/float.rs`) for `f32` and `f64`; `sqrt`, `frexp` and `ldexp`
  through `libm`, so results are the same bits on every platform.
- G2. `Dimension { exponents: [i32; 7] }` in the order `M, L, T, I, Θ, N, J` (SI base quantities). The
  operations are checked (`Error::NoValue` when an exponent leaves `i32`). A temperature difference has the
  dimension `Θ`.
- G3. Errors: `Error::InvalidInput { name, reason }` (the first bad argument in the order of the
  signature) and `Error::NoValue` (a float result that is not finite in the type, or an exact result
  that does not fit in its integer type). `#[non_exhaustive]`. `#![forbid(unsafe_code)]`; `no_std`
  without the default feature `std`; no allocation (caller slices and fixed arrays).
- G4. Input rules of the float arguments (`crate::error::Rule`): `P` finite and greater than 0
  (properties, lengths, `g`, speeds in a denominator), `N` finite and not negative (speeds in a numerator,
  coefficients, time, frequency), `F` finite with any sign (differences: `dp`, `dt`, `drho`; the expansion
  coefficient `beta`); `eckert` adds "dt not 0". The value 0 of a numerator factor gives exact 0.
- G5. The scaled product of powers (`src/scaled.rs`): mantissa in `[0.5, 1)` and a binary exponent, one
  rounding per factor, no intermediate overflow or underflow; Froude by the square root of the scaled
  quotient. The plain product overflows `f32` (and `f64`) for large factors and underflows for small
  factors while the value is a normal number: the fixtures hold such rows and reject the plain form.
- G6. Exact part: Gauss-Jordan elimination over `Rational` (`i64`, `i128` steps, one fused step
  `a - f p`). Input rule: 1 to 16 variables, every exponent `|e| <= 16`. Then every entry of every step is
  a quotient of two minors of at most 7 rows, so numerator and denominator are at most
  `(16 sqrt 7)^7 < 2^38` (Hadamard's bound); the `i128` fused step needs at most `3 * 38 + 2` bits. No
  overflow is possible inside the rule; the generator records the largest entry of all its eliminations
  (header of `exact.tsv`).
- G7. Text form of a dimension: symbols `M L T I Θ N J` (alias `Theta`), `^` and a signed decimal `i32`
  exponent, separators space, `*` and `·`, `1` for dimensionless; the grammar is in `src/notation.rs`.
- G8. Results that are unique are compared exactly: the reduced row echelon form, the rank, the
  nullspace basis (one primitive integer vector per free column, free entry positive), the pi groups of a
  given repeating set (the exponents are unique), the pivot columns as the default repeating set.

## Fixture layout

Float files (`values.tsv` f64, `values_f32.tsv` f32): columns `function, args, error, o, scale, k, x,
mono, group`; `args` are the arguments in the order of the signature, exact values of the type.

`exact.tsv`: columns `function, args, error, value, x`; one file for both float types.

| Function | args | value |
|---|---|---|
| `rank` | `n`, then the 7 exponents of each variable | the rank |
| `product_dimension` | as `rank`, then the `n` exponents | the 7 exponents of the result |
| `nullspace_basis` | as `rank`, then `out.len()` | `k`, then the `n` entries of each of the `k` vectors |
| `default_repeating` | as `rank`, then `out.len()` | `r`, then the `r` indices |
| `pi_groups` | as `rank`, then `repeating.len()`, the indices, `out.len()` | `k`, then the `n` exponents of each group (`p` or `p/q`) |
| `format_dimension` | the 7 exponents, then `buf.len()` | the text |
| `parse_dimension` | the text itself | the 7 exponents |
| `catalog` | the index | `symbol|name|function|definition|denominator|factors`, factors `name:exponent:d0,...,d6` joined by `;` |
| `find` | the symbol itself | the function name |

All lists are comma-separated. The decoders are in `tests/common/mod.rs` (`ints`, `variables`, `join`).

## Sources and validation routes

- Route O (float): mpmath at 60 digits of the defining product. Route S: `exp(sum e ln|x|)` with the sign
  at 100 digits; the generator stops when O and S differ by more than `1e-45` relative.
- Route O (exact): Gauss-Jordan over Python `Fraction`. Route S: Bareiss integer determinants, greedy
  column bases by minors and Cramer's rule; the generator stops on any difference. The catalog is checked
  against the function table of the oracle (factors and powers) and for dimensionless products.
- Route X: the Python package `fluids` 1.3.1 (`fluids.core`) for the named numbers, kept where it agrees
  within `1e-9` relative (rows where fluids has another form, for example a fixed `g` in `Bond`, have no
  `x`); `numpy.linalg.matrix_rank`, `scipy.linalg.null_space` and numpy `int64` products for the exact
  part. No independent package gives the text form or the catalog: those rows have no `x`.
- Route P: the column `mono` (the value rises with its first numerator factor) and the property tests of
  each test file (dimensionless products, permutations, exact powers of two, identities between numbers).
- The bound of a float row: `|y - o| <= k (eps scale + tiny)`, `scale = |o|`, `k` the smallest power of two
  at least 4 times the largest error of the float mirror of the scaled method (`tools/oracle/mirror.py`),
  at least 16 (today 16 for every function and type).
- Hard cases with rows: factors whose plain product overflows or underflows `f32` and `f64` while the value
  is moderate (found by a seeded search; the header counts the rows that reject the plain form); an
  overflow of the value (`NoValue`); a value below `1e-25`; a zero factor (exact 0); every input rule;
  rank 0, 1, 2 to 7, 16 variables, exponents of 16 and 17 (InvalidInput); fractional pi exponents
  (`L^2` as repeating variable gives exponent 1/2); dependent or short repeating sets; the extremes of
  `i32` in the text form; a sum of exponents beyond `i32` (`NoValue`).
- f32 rule: an argument not finite in f32 is `InvalidInput`; a result not finite in f32 is `NoValue`.

## Accuracy table

From `docs/validation-report.json`: the largest route O error of each function and type, in units of
`eps * |o| + tiny` of its fixture row (the bound of a row is `k` of these units). `exact`: the results
are compared as exact values.

| Function | f64 | f32 |
|---|---|---|
| `catalog` | exact | exact |
| `find` | exact | exact |
| `rank` | exact | exact |
| `product_dimension` | exact | exact |
| `nullspace_basis` | exact | exact |
| `default_repeating` | exact | exact |
| `pi_groups` | exact | exact |
| `format_dimension` | exact | exact |
| `parse_dimension` | exact | exact |
| `reynolds` | 7.947e-1 | 3.629e-1 |
| `reynolds_kinematic` | 8.773e-1 | 3.883e-1 |
| `mach` | 0.000e0 | 2.475e-1 |
| `froude` | 0.000e0 | 5.825e-1 |
| `euler` | 5.625e-1 | 4.986e-1 |
| `strouhal` | 7.500e-1 | 1.875e-1 |
| `knudsen` | 0.000e0 | 3.020e-1 |
| `weber` | 0.000e0 | 3.687e-1 |
| `capillary` | 8.936e-1 | 5.030e-1 |
| `bond` | 5.099e-1 | 6.865e-1 |
| `schmidt` | 0.000e0 | 4.613e-1 |
| `sherwood` | 0.000e0 | 4.906e-1 |
| `lewis` | 0.000e0 | 1.107e-1 |
| `mass_peclet` | 0.000e0 | 3.369e-1 |
| `prandtl` | 8.308e-1 | 4.101e-1 |
| `nusselt` | 0.000e0 | 2.517e-1 |
| `biot` | 0.000e0 | 3.906e-1 |
| `peclet` | 0.000e0 | 2.646e-1 |
| `stanton` | 0.000e0 | 3.203e-1 |
| `fourier` | 7.284e-1 | 1.110e-1 |
| `grashof` | 7.336e-1 | 1.022e0 |
| `rayleigh` | 5.323e-1 | 6.498e-1 |
| `richardson` | 0.000e0 | 5.389e-1 |
| `eckert` | 5.035e-1 | 2.747e-1 |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions come from a float mirror of the stated method in the generator, not from the code of the row. If
a row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in
the commit message: the function, the fixture rows (arguments), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

Key prefix `DIMEN-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `matrix`, `flow`, oracle, fixtures, stubs, specs, gate | - |
| NULLSPACE-BASIS | `nullspace` | - |
| PI-GROUPS | `pi` | - |
| DIMENSION-NOTATION | `notation` | - |
| NUMBER-CATALOG | `catalog` | - |
| FLUID-FORCES-AND-MASS-TRANSFER | `forces`, `mass` | - |
| HEAT-TRANSFER-AND-CONVECTION | `heat`, `convection` | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -8 | C library `capi/`: 33 public functions (the 24 float functions in f64 and f32), the echelon form and the checked arithmetic, with stateless error codes, error details, generated header, no_std build, fixture replay, thread test, C smoke test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| DIMEN-WASM-1 to -5 | WebAssembly module `wasm/` over the C library code, JavaScript wrapper `wasm/js/`, fixture replay under Node, `docs/wasm.md` with a gated Node example | C-LIBRARY-1 to -8 |
| DIMEN-PYTHON-1 to -4 | Python package `python/ricemath_dimensional` (ctypes over the C library), fixture replay with equal bits, thread test, `docs/python.md` with a checked example | DIMEN-WASM-1 to -5 |

The six function rows edit disjoint files and run in parallel. Only the seed and the report row edit
`src/lib.rs` and `tools/gate.sh`; only the seed and the release row edit `Cargo.toml`, `README.md`,
`CHANGELOG.md` and `PLAN.md`.

## Later, not in 0.1

Similarity scaling (model to prototype); a choice of repeating variables by preference; more named numbers
(Archimedes, Galilei, Morton, Dean, Damköhler, Graetz, Jakob, Stefan, ...); rational exponents of base
dimensions; unit systems and conversion (with `uom`, plan row MEAS-2); a Python package, calculator pages,
other languages; the platform matrix.

## Not measured or not done in the seed

- No book or paper was read: every citation is `read: none` with locator `missing`.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests
  prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`).
- sympy (system Python) was not used: the oracle environment has no sympy; route S of the exact part is
  the integer determinant route instead.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.
