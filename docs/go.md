# Go library

`go/` is the pure Go port of the Rust crate, with package name `dimensional`. It uses the standard library only. Version v0.1.2 is on proxy.golang.org: install it with `go get ricemath.com/dimensional@v0.1.2`, or build it from a checkout. All example and test numbers are test numbers, not fluid or material property data.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, float helpers, errors and fixture reader | Done |
| 2 | Dimensions, rationals and dimension matrices | Done |
| 3 | Notation and catalog | Done |
| 4 | Flow and force numbers | Done |
| 5 | Heat and mass transfer numbers | Done |
| 6 | Convection and nullspace | Done |
| 7 | Repeating sets, pi groups and similarity | Done |
| 8 | User guide and checked examples | Done |
| 9 | cgo package | Done |

## Use

The module path is `ricemath.com/dimensional`. Use Go 1.24 or newer. There are no third-party module dependencies. Install it from the module proxy:

```sh
go get ricemath.com/dimensional@latest
```

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md).

Import `"ricemath.com/dimensional"` as `dimensional`; the examples also import `"errors"` and `"fmt"`.

Calls use the package name, for example `dimensional.Reynolds(998.2, 1.5, 0.05, 0.001002)`. Fallible functions return `(value, error)`; check the error before using the value.

## API

The type set `Float` accepts `float32`, `float64` and named types with either underlying type. Generic numeric functions infer the type from their arguments; use `Reynolds[float32]` or `Reynolds[float64]` to choose it explicitly. All named-number results and `PiValue` are dimensionless (unit 1). `PrototypeValue` returns the units of the unknown quantity. Use one coherent unit system, such as SI, throughout a call and across model and prototype values. The package supplies no unit conversions, property data or correlations. Parameter units and input rules are in the Go function comments.

Each Rust free function maps to the Go name beside it (pairs read left to right).

| Module | Rust → Go |
|---|---|
| `catalog` | `catalog` → `Catalog`; `find` → `Find` |
| `convection` | `grashof` → `Grashof`; `rayleigh` → `Rayleigh`; `richardson` → `Richardson`; `eckert` → `Eckert` |
| `flow` | `reynolds` → `Reynolds`; `reynolds_kinematic` → `ReynoldsKinematic`; `mach` → `Mach`; `froude` → `Froude`; `euler` → `Euler` |
| `forces` | `strouhal` → `Strouhal`; `knudsen` → `Knudsen`; `weber` → `Weber`; `capillary` → `Capillary`; `bond` → `Bond`; `archimedes` → `Archimedes`; `galilei` → `Galilei`; `morton` → `Morton`; `ohnesorge` → `Ohnesorge`; `dean` → `Dean`; `rossby` → `Rossby`; `ekman` → `Ekman`; `cauchy` → `Cauchy`; `stokes_number` → `StokesNumber`; `hartmann` → `Hartmann` |
| `heat` | `prandtl` → `Prandtl`; `nusselt` → `Nusselt`; `biot` → `Biot`; `peclet` → `Peclet`; `stanton` → `Stanton`; `fourier` → `Fourier`; `jakob` → `Jakob`; `stefan` → `Stefan`; `graetz` → `Graetz`; `boiling` → `Boiling` |
| `mass` | `schmidt` → `Schmidt`; `sherwood` → `Sherwood`; `lewis` → `Lewis`; `mass_peclet` → `MassPeclet`; `damkohler` → `Damkohler`; `thiele_modulus` → `ThieleModulus`; `mass_stanton` → `MassStanton`; `mass_biot` → `MassBiot` |
| `matrix` | `rank` → `Rank`; `product_dimension` → `ProductDimension` |
| `nullspace` | `nullspace_basis` → `NullspaceBasis` |
| `notation` | `format_dimension` → `FormatDimension`; `parse_dimension` → `ParseDimension` |
| `pi` | `default_repeating` → `DefaultRepeating`; `repeating_by_preference` → `RepeatingByPreference`; `is_repeating_set` → `IsRepeatingSet`; `pi_groups` → `PiGroups`; `pi_value` → `PiValue`; `prototype_value` → `PrototypeValue` |

Types, methods, constants and error variants:

| Rust item | Go item or construction |
|---|---|
| `Float` | `Float` type set; Rust float trait methods are internal Go helpers |
| `Dimension` | `Dimension`, with `Exponents [7]int32` |
| `Dimension::new`; `Dimension::is_dimensionless`; `Dimension::product`; `Dimension::quotient`; `Dimension::power` | `NewDimension`; `Dimension.IsDimensionless`; `Dimension.Product`; `Dimension.Quotient`; `Dimension.Power` |
| `Rational` | `Rational`, private reduced `int64` numerator and positive denominator |
| `Rational::new`; `Rational::from_int`; `Rational::numer`, `Rational::denom`; `Rational::is_zero`, `Rational::is_integer`; `Rational::checked_add`, `Rational::checked_sub`; `Rational::checked_mul`, `Rational::checked_div`; `Rational::checked_neg` | `NewRational`; `RationalFromInt`; `Rational.Numer`, `Rational.Denom`; `Rational.IsZero`, `Rational.IsInteger`; `Rational.CheckedAdd`, `Rational.CheckedSub`; `Rational.CheckedMul`, `Rational.CheckedDiv`; `Rational.CheckedNeg` |
| `Echelon` | `Echelon`, exact reduced row echelon form |
| `Echelon::new`; `Echelon::rank`, `Echelon::variables`; `Echelon::pivots`, `Echelon::entry` | `NewEchelon`; `Echelon.Rank`, `Echelon.Variables`; `Echelon.Pivots`, `Echelon.Entry` |
| `Number`, `Factor` | `Number`, `Factor`; exported fields use Go capitalization |
| `Error` | Go `error` interface, with the two concrete types below |
| `Error::InvalidInput { name, reason }` | `ErrInvalidInput`, `*InvalidInputError { Name, Reason }` |
| `Error::NoValue { reason }` | `ErrNoValue`, `*NoValueError { Reason }` |
| `MAX_VARIABLES`, `MAX_EXPONENT` | `MaxVariables`, `MaxExponent` (both 16) |
| `BASE_COUNT`, `BASE_SYMBOLS` | Seven exponents in order M, L, T, I, Θ, N, J; no exported Go constants |
| `Dimension::DIMENSIONLESS` | `Dimension{}` |
| `Rational::ZERO`, `Rational::ONE` | `RationalFromInt(0)`, `RationalFromInt(1)` |
| Named `Dimension` constants | Construct with `NewDimension`; no exported Go constants |
| Rust crate version | `Version` |
| Rational text formatting | `Rational.String` |

`Dimension` stores integer base exponents, not measurement values. Its zero value is dimensionless. Construct `Rational` with `NewRational` or `RationalFromInt`; its zero value is not a valid fraction. Rationals, ranks and indices are unitless. Matrix inputs contain 1 to 16 variables with each exponent in [-16, 16]. `NullspaceBasis` and `PiGroups` use caller-owned output rows of at least `MaxVariables` entries; slice lengths, not capacities, determine available space. Only the returned number of rows or indices is meaningful. `FormatDimension` uses a caller-owned byte buffer and returns the written text; `ParseDimension` accepts Θ and its ASCII alias Theta. `Catalog` and `Find` return shared metadata: treat the slice, pointers and factors as read-only. Catalog symbols are case-sensitive.

## Errors

`ErrInvalidInput` and `ErrNoValue` are sentinel errors. Use `errors.Is` to classify an error, including one wrapped with `fmt.Errorf("context: %w", err)`. Use `errors.As` with a `*InvalidInputError` or `*NoValueError` variable to read its fields. `InvalidInputError` reports the first invalid argument in signature order. `NoValueError` reports valid inputs whose result is not representable. No error is stored between calls.

The concrete types preserve the Rust `Display` texts:

| Type | `Error()` text |
|---|---|
| `*InvalidInputError` | `invalid input {name}: {reason}` |
| `*NoValueError` | `no value: {reason}` |

For example, a nonfinite float result has reason `the result is not a finite value of the type`; an exact overflow has reason `an exact result does not fit in its integer type`. The checked error example below demonstrates both `errors.Is` and `errors.As`.

## Results and bits

The Go functions take the steps of the Rust code, including scaled products that avoid intermediate overflow and underflow. Go's `math` algorithms for transcendental functions differ from the Rust `libm` algorithms, and Go computes the `float32` versions in `float64` before converting to `float32`. A Go result can therefore differ from Rust in the last bits: results are not guaranteed to be bit-identical to Rust.

The Go tests hold every replayed result within its fixture row's tolerance, using the same bounds as the Rust tests: `abs(y - o) <= k * (eps * scale + tiny)`. Here `eps` is machine epsilon of the target type, `tiny` is its smallest normal value, and `scale` and `k` come from the row. This is a tested fixture bound, not a bound for every possible input. Exact rational and dimension results compare exactly. Products that feed a sum are written `T(x*y) + z`, so no architecture fuses them into an FMA (fused multiply-add); the conversion requires rounding the product.

## Tests

Go tests replay `tests/fixtures/values.tsv`, `values_f32.tsv` and `exact.tsv`. They also replay the additional generated tables in `tests/data/`: `forces2.tsv`, `forces2_f32.tsv`, `forces3.tsv`, `forces3_f32.tsv`, `heat2.tsv`, `heat2_f32.tsv`, `mass2.tsv`, `mass2_f32.tsv`, `repeating.tsv`, `similarity.tsv` and `similarity_f32.tsv`. Fixtures are generated by the repository's oracle tools; never edit reference values by hand.

From the repository root, run `nice -n 10 tools/gate.sh` for the complete gate.

The Go steps of the gate run the following commands from `go/` (formatters scan `go` from the repository root). `golangci-lint` uses `go/.golangci.yml`. Missing optional tools produce a `SKIPPED` message.

```sh
go build ./...
go vet ./...
gofumpt -l go
goimports -l go
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  os=${pair%/*}; arch=${pair#*/}
  CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The gate sets `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=`. Without a C compiler, it runs tests without the race detector using `CGO_ENABLED=0 go test -count=1 ./...` and the same benchmark command with cgo disabled. Cross builds include big-endian linux/s390x.

To check just this guide and its five examples:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

`TestDocsGoHoldsTheExample` compares the marked example bodies and output with this document and identifies a changed output line. `TestDocsGoNamesEveryFunction` checks all 55 free functions against the existing Rust-to-Go test map.

## Example

The complete examples are in [go/example_test.go](../go/example_test.go). They use the first successful rows for catalog and rank in `exact.tsv`, the first successful Reynolds and Prandtl rows in `values.tsv`, and the first Reynolds `NoValue` row. Float output uses 10 significant digits. The two marked bodies below run inside the external test package `dimensional_test`, with the imports of `dimensional`, `fmt` and `errors` shown above. Put each body inside your own function after importing these packages.

```go
number := dimensional.Catalog()[0]
fmt.Printf("%s: %s; %s; %s\n", number.Symbol, number.Name, number.Function, number.Definition)
```

```go
// Test numbers from the first Reynolds NoValue row; all inputs are valid.
_, err := dimensional.Reynolds(1.0695798916933321e+304, 1.607262910779401e+301, 0.05, 0.001002)
fmt.Printf("no value: %t\n", errors.Is(err, dimensional.ErrNoValue))
var detail *dimensional.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("reason: %s\n", detail.Reason)
}
```

The combined output of these two marked examples is:

<!-- expected output of go/example_test.go -->
```text
Re: Reynolds number; reynolds; rho v l / mu
no value: true
reason: the result is not a finite value of the type
```

## Uncertainty

Each in-scope function has two more forms, `<Name>U` and `<Name>Propagate`. They take measured inputs in the same order as the plain call. The plain call is unchanged: its signature, its result bits and its errors stay as they are, and a plain call never reads a standard deviation. The two calls side by side, with test numbers:

```go
// Plain call: one number per input.
re, err := dimensional.Reynolds(998.2, 1.5, 0.05, 0.001002)

// Measured call: the same order, one Measured value per input.
r := dimensional.ReynoldsU(
	dimensional.Measured[float64]{Value: 998.2, StdDev: 0.5},
	dimensional.Measured[float64]{Value: 1.5, StdDev: 0.01},
	dimensional.Exact(0.05),
	dimensional.Exact(0.001002),
)
// r.Value has the bits of re. r.StdDev is the propagated deviation, r.Warning a near_limit note and r.Err any error.
```

`<Name>Propagate` takes slices of values and standard deviations and an optional correlation matrix (nil means independent inputs), and returns the full gradient in `Result.Gradient`. An interval of two standard deviations that reaches a domain limit gives a `near_limit` warning. For `Eckert`, an interval that reaches `dt = 0` gives an `UnavailableError`. Errors can be read with `errors.As`.

## cgo package

The optional import path is `ricemath.com/dimensional/cgo`, with package name `dimensionalcgo`. Build the Rust static library from the repository root first:

```sh
cargo build --release -p ricemath-dimensional-capi
```

Then build with cgo enabled and a C compiler available. The package links `target/release/libricemath_dimensional_capi.a` through the checked-in C header. The supplied linker flags target native Linux builds. With `CGO_ENABLED=0`, only the package documentation builds; no cgo functions are available.

The 24 named-number functions declared by the C header return Rust results through the C library. Their ordinary names accept `float64`; names ending in `F32` accept `float32`. The exact functions `Rank`, `ProductDimension`, `NullspaceBasis`, `DefaultRepeating`, `PiGroups`, `FormatDimension`, `ParseDimension`, `Catalog` and `Find` also call C. `Dimension`, `Rational`, `Number` and `Factor` alias the pure Go types; methods on those types still use pure Go. Functions absent from the C header remain in the pure Go package; the cgo package comment lists them.

Every fallible call owns its error record. Invalid input and unrepresentable results return the pure Go `InvalidInputError` and `NoValueError` types, including the core input name and reason where applicable. Other C failures name their status. Agreement tests replay both float fixture files against their oracle bounds and compare error kinds and input names. In the recorded run, 349 successful rows in each precision had identical Go and Rust result bits.

One benchmark run on an Intel Xeon E5-2650 v4 used `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/` with `GOMAXPROCS=2`. `DefaultRepeating` uses the first successful row of `exact.tsv`; `Catalog` has no arguments and returns all definitions. These single-iteration measurements include initial-call costs and are not stable performance estimates.

| Benchmark | ns/op |
|---|---:|
| BenchmarkDefaultRepeatingGo | 249060 |
| BenchmarkDefaultRepeatingCgo | 33533 |
| BenchmarkCatalogGo | 451 |
| BenchmarkCatalogCgo | 102590 |

Choose pure Go by default for portable builds, the full API and no native build prerequisite. Choose cgo when the functions exposed by the C header and their Rust results are required. Catalog calls through cgo copy the C metadata into Go values; the pure Go catalog returns its shared read-only slice, which explains their different costs.
