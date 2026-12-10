// Package dimensionalcgo calls the Rust dimensional analysis library through its
// C ABI. It requires cgo, a C compiler, and the release static library built by
// cargo build --release -p ricemath-dimensional-capi. The pure Go package
// dimensional is the default for portable builds without a native toolchain.
//
// This package covers the C header's 24 float functions (float64 and F32 forms),
// dimension matrix rank and products, nullspace, pi groups, notation and catalog.
// Dimension and Rational alias the pure Go types; their methods use pure Go.
// Each call owns its error record; errors use dimensional's error types.
// Without cgo, or without the build tag ricemath_capi, only this documentation file is built.
//
// This package is for tests in a clone of the repository. Build the C library
// first with cargo build --release of the capi crate, as tools/gate.sh does.
// Then run go test -tags ricemath_capi ./cgo/... in the folder go/. It does
// not work from the module cache.
//
// Rust functions absent from the C header remain available only in pure Go:
// Archimedes, Galilei, Morton, Ohnesorge, Dean, Rossby, Ekman, Cauchy,
// StokesNumber, Hartmann, Jakob, Stefan, Graetz, Boiling, Damkohler,
// ThieleModulus, MassStanton, MassBiot, RepeatingByPreference, IsRepeatingSet,
// PiValue and PrototypeValue.
package dimensionalcgo
