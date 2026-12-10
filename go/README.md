# dimensional

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/dimensional.svg)](https://pkg.go.dev/ricemath.com/dimensional)

This package calculates dimensional analysis: exact dimension matrices, Buckingham pi groups and named dimensionless numbers. It is a port of the Rust crate of this repository. It defines no unit conversions and no material properties.

## Install

```sh
go get ricemath.com/dimensional@latest
```

Use Go 1.24 or later. The package is pure Go. It needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	dimensional "ricemath.com/dimensional"
)

func main() {
	number := dimensional.Catalog()[0]
	fmt.Printf("%s: %s; %s; %s\n", number.Symbol, number.Name, number.Function, number.Definition)
}
```

```text
Re: Reynolds number; reynolds; rho v l / mu
```

## Functions

| Name | Use |
|---|---|
| `Catalog`, `Find` | The named dimensionless numbers and their lookup by symbol |
| `Reynolds`, `ReynoldsKinematic`, `Mach`, `Froude`, `Euler` | Flow numbers |
| `Strouhal`, `Knudsen`, `Weber`, `Capillary`, `Bond`, `Archimedes`, `Galilei`, `Morton`, `Ohnesorge`, `Dean`, `Rossby`, `Ekman`, `Cauchy`, `StokesNumber`, `Hartmann` | Force numbers |
| `Prandtl`, `Nusselt`, `Biot`, `Peclet`, `Stanton`, `Fourier`, `Jakob`, `Stefan`, `Graetz`, `Boiling` | Heat transfer numbers |
| `Schmidt`, `Sherwood`, `Lewis`, `MassPeclet`, `Damkohler`, `ThieleModulus`, `MassStanton`, `MassBiot` | Mass transfer numbers |
| `Grashof`, `Rayleigh`, `Richardson`, `Eckert` | Convection numbers |
| `Rank`, `ProductDimension`, `NullspaceBasis` | Exact dimension matrix functions |
| `FormatDimension`, `ParseDimension` | Text form of a dimension |
| `DefaultRepeating`, `RepeatingByPreference`, `IsRepeatingSet`, `PiGroups`, `PiValue`, `PrototypeValue` | Repeating sets, pi groups and similarity |
| `Dimension`, `Rational`, `Echelon`, `Number`, `Factor` | Types |
| `Float` | Type set of `float32`, `float64` and named types of them |
| `Version` | Version of the Rust crate that this package ports |

## Errors

A function that can fail returns `(value, error)`. Check the error before you use the value. `ErrInvalidInput` and `ErrNoValue` are sentinel errors. Use `errors.Is` to classify an error. Use `errors.As` with `*InvalidInputError` or `*NoValueError` to read its fields. `InvalidInputError` reports the first invalid argument. `NoValueError` reports valid inputs with a result that the type cannot represent.

## Accuracy

A Go result can differ from the Rust result in the last bits. Go results are not guaranteed to be bit-identical to Rust. The tests hold every replayed result within the tolerance of its fixture row. Exact rational and dimension results compare exactly. This is a tested fixture bound, not a bound for every input.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/dimensional
- https://github.com/ricemath/ricemath-dimensional/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
