# Release notes

## Unreleased

<!-- parts -->
- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation. The Languages line links to them, and the gate has a step for each language.
- C library: the shared library names itself (SONAME on Linux, install name on macOS), so a program that is linked with it starts after the library is moved to another folder. The release check runs the staged library from a folder with no build folder.
- CI: the platform jobs of `release-ci.yml` (native, musl and emulated) run all tests of the C package
  (`cargo test --release --locked -p "$LIB_CAPI_PACKAGE"`, or `cross test` in the emulated job), so
  `dimensional_measured`, `dimensional_propagate` and `replay` run on every platform. No test file of
  `capi/tests/` is left out, so the list of exceptions is empty. `capi/tests/release_ci_package.rs` fails when a
  job drops the command or a test file has no platform run. The offline run here could not start the workflow.

- Minimum Rust version: the wasm crate builds with Rust 1.85 (the `rust-version` in Cargo.toml). The gate runs `cargo check --workspace --lib` with that toolchain when it is installed (CI=true makes a missing toolchain a fault).
- Package tests: the crate package leaves out the tests that read files outside it or start another program (python3, node, git, a compiler). The gate and `release-ci.yml` run `cargo test` in the unpacked package; the other crates keep their function tests.
- Rust API change (for release 0.2.0; the package version does not change): the measured-value types
  `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are now the shared types of
  `ricemath_core::measured`, the same types as in the other ricemath libraries, and
  `ricemath_dimensional::uncertain` re-exports them (and `Fraction`, so `Measured::from_fraction` works).
  `Measured::new` now gives `ricemath_core::measured::UncertainError`; `From` of it into the local
  `UncertainError` keeps `?` working with the same texts. The `_u` and `_propagate` functions keep their
  signatures and error type. No result, warning, error text, C struct or header changes.

- Ada gate: `ada/gate.sh` puts `$HOME/.local/opt/gnatcheck/gate-bin` first on PATH when it exists, so gnatcheck
  runs (the step still prints `SKIPPED: gnatcheck` when the tool is missing). A gnatcheck exit code other than 0
  fails the gate and prints `gnatcheck.out`. The rule name is `Metrics_Cyclomatic_Complexity:20` (the old name was
  unknown). `Convection.Propagate` is split into private helpers; no result changes.

- Rust API change (for release 0.2.0; the package version does not change): the exact fraction is now the
  shared type `ricemath_core::Fraction` (crate alias `num_core`), the same type as in the other exact libraries,
  and `ricemath_dimensional::Fraction` re-exports it. `Rational` stays as a deprecated type alias.
  `Fraction::new` and the checked methods give `Option` in place of `Result`, and `numer()` and `denom()`
  give `i128`. Results of this library keep the `i64` limit: a reduced exponent that does not fit `i64` is
  still `Error::NoValue`. The C struct `rm_dimensional_rational` keeps two `int64_t`; no value, error or
  other language changes. `tools/check_core_snapshot.py` checks the vendored copy in the gate.

- CI: the GitHub `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are no longer gated on GitHub.

- C#: a `Measured` overload and a `...Propagate` method (spans and a correlation matrix) for each of the 42
  functions in scope, with the `Uncertain` result (value, std_dev, gradient, warnings). Plain calls do not change.
  `csharp/src/*.Uncertain.cs` come from `tools/csharp_uncertain_gen.py`.
- Guide: a new page, numbers with an uncertainty (`docs/guide/numbers-with-an-uncertainty.md`), with a plain and an
  uncertain call side by side. README.md and the language pages link it. `docs/pages/functions.md` gives the
  uncertain form of each function in scope.
- Excel (add-in and XLL): a `_U` twin for each of the 42 functions with measured inputs (for example
  `DIMENSIONAL.REYNOLDS_U`). It takes the inputs, then one standard deviation for each, and gives a row of
  value, std_dev and note. The plain functions do not change.
- Python: `wheels.yml` builds a source package (job `sdist`) and wheels for free-threaded Python 3.14t (job `freethreaded`); neither goes to PyPI yet.
- Ada: a coverage test in `tests/dimensional_ada.rs` (run by the gate) reads the C header and fails when a
  function with a `_u` or `_propagate` form has no measured overload in `ada/`. All 42 functions have one.
- COBOL and Fortran: `tools/gate.sh` now builds and runs the tests of `cobol/` and `fortran/`. COBOL tests
  `pi_value`, `prototype_value`, `product_dimension` and `repeating_by_preference` against the reference
  files; the Fortran module has them already, and a new replay test checks the fixtures.

- C archives: a Windows on ARM64 archive and x86-64-v3 and x86-64-v4 archives for Linux and Windows; the normal archives stay baseline.
- COBOL: the copybooks `RMUNC.cpy` and `RMUNCALL.cpy` add a `-U` paragraph for each of the 42 named
  numbers (for example `REYNOLDS-U`) and `NOTE-TEXT-U`. They pass measured values and standard deviations by
  reference to the C `_propagate` functions. The plain copybooks and calls do not change.

- C: the optional header `ricemath_dimensional_uncertain.h` adds a `_u` and a `_f32_u` function for each
  named number. Each takes measured inputs and writes a value, a standard deviation and a note. The C release
  archive holds the optional header. The plain header does not change.

- C# and .NET: the NuGet package `RiceMath.Dimensional` holds the C library for linux-x64, linux-arm64, osx-x64,
  osx-arm64 and win-x64. A tag `v*` starts its publish workflow.

- Rust: the fluid-force numbers archimedes to hartmann and the heat numbers prandtl, nusselt, biot and peclet
  accept measured numbers with an uncertainty through `_u` and `_propagate` functions. Plain calls do not change.
- Go: the forces and mass functions, except hartmann and thiele_modulus, have `U` and `Propagate` forms. Plain calls do not change.
- Additional Rust module functions compare reaction with transport, curved-pipe flow,
  rotation, magnetic effects, boiling and melting.
- Rust module functions let you choose repeating variables by preference, check a chosen
  set, calculate a pi group value and match a measurement between a model and a prototype.
- Go, C, Perl, MATLAB and Octave, and Excel interfaces are available in this repository.
  Build them from a checkout with the instructions in the corresponding language page.
  Go: install with `go get ricemath.com/dimensional@v0.1.2`, or build from a checkout.
- The shared function reference explains each function in plain words and gives its input limits.

## Rust 0.1.2 and Python 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## JavaScript 0.1.1 — 2026-12-12

- The npm package `@ricemath/dimensional` makes the library available to JavaScript
  and TypeScript through WebAssembly.
- The wrapper provides dimensional analysis and named comparison numbers, with typed errors.

## Python 0.1.1 — 2026-12-11

- The PyPI package `pyrmathdimensional` makes the library available to Python.
- The Python interface calls the C library and reports invalid inputs with typed errors.

## Rust 0.1.1 — 2026-12-08

- The `ricemath-dimensional` crate is available on crates.io as version 0.1.1.
  It provides the dimensional analysis and named numbers described below.

## Rust 0.1.0 — 2026-12-07

- Describe quantities with `Dimension`, using powers of the seven SI base quantities.
  Combine dimensions with checked products, quotients and integer powers.
- Keep fractions exact with checked `Rational` arithmetic.
- Count independent dimensions with `rank` and inspect an exact reduced matrix with `Echelon`.
- Find integer powers whose units cancel with `nullspace_basis`.
  Choose repeating variables with `default_repeating` and build groups with `pi_groups`.
- Check the dimension of a product with `product_dimension`.
- Read and write dimension text with `parse_dimension` and `format_dimension`.
- Browse named-number definitions with `catalog` and look up a symbol with `find`.
- Calculate flow numbers with `reynolds`, `reynolds_kinematic`, `mach`, `froude` and `euler`.
- Compare fluid forces with `strouhal`, `knudsen`, `weber`, `capillary` and `bond`.
- Compare substance transfer with `schmidt`, `sherwood`, `lewis` and `mass_peclet`.
- Compare heat transfer with `prandtl`, `nusselt`, `biot`, `peclet`, `stanton` and `fourier`.
- Compare heating and flow with `grashof`, `rayleigh`, `richardson` and `eckert`.
- All 24 named-number functions accept `f32` or `f64` and return input errors by argument name.
  Scaled arithmetic handles extreme factors without intermediate overflow.
- Use the crate without `std` by disabling the default feature.
  The library uses caller buffers, allocates no memory and has no unsafe code.
