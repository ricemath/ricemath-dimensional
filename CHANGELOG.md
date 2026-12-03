# Changelog

## Unreleased

- C library `capi/` (static and shared library, no_std build, generated header `capi/include/ricemath_dimensional.h`, 33 functions, the 24 float functions in f64 and f32, stateless error codes, caller-owned error details, not published).
- WebAssembly module `wasm/` with a JavaScript wrapper `wasm/js/` and a Node example, described in `docs/wasm.md` (not published).
- Python package `python/ricemath_dimensional` (ctypes over the C library, typed errors, thread and replay tests, example), described in `docs/python.md` (not published).

## 0.1.0 (not yet published)

Functions of release 0.1 (33):

- `matrix`: `rank`, `product_dimension`.
- `nullspace`: `nullspace_basis`.
- `pi`: `default_repeating`, `pi_groups`.
- `notation`: `format_dimension`, `parse_dimension`.
- `catalog`: `catalog`, `find` (with the types `Number` and `Factor`).
- `flow`: `reynolds`, `reynolds_kinematic`, `mach`, `froude`, `euler`.
- `forces`: `strouhal`, `knudsen`, `weber`, `capillary`, `bond`.
- `mass`: `schmidt`, `sherwood`, `lewis`, `mass_peclet`.
- `heat`: `prandtl`, `nusselt`, `biot`, `peclet`, `stanton`, `fourier`.
- `convection`: `grashof`, `rayleigh`, `richardson`, `eckert`.

Added after the seed:

- The modules `nullspace`, `pi`, `notation`, `catalog`, `forces`, `mass`, `heat` and `convection`.
- Re-exports of the functions and catalog types at the crate root.
- The validation report: `examples/validation_report.rs` replays the fixtures and writes
  `docs/validation-report.json`; the gate compares it with the committed file.

The seed:

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm `sqrt`, `frexp`, `ldexp`), `Error` with the input
  rules, the scaled product of powers, `Rational` (exact, checked), `Dimension` (7 SI base exponents) with
  its constants and checked operations.
- `matrix`: `Echelon` (exact reduced row echelon form), `rank`, `product_dimension`; `flow`: `reynolds`,
  `reynolds_kinematic`, `mach`, `froude`, `euler`; unit tests and the replay of every fixture row.
- Stub modules and specs for the other 23 functions; fixtures for all 33 functions from an mpmath and
  `Fraction` oracle with an independent second route; fixture and spec checks in the gate.
