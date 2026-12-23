# dimensional, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/dimensional.svg)](https://pkg.go.dev/ricemath.com/dimensional)

This library helps you compare measurements in a calculation. It finds combinations that give the same answer when you change the units. For example, you can compare flow in a small test pipe with flow in a larger pipe. You supply measurements such as speed, pipe width and the fluid's resistance to flow. The library gives you numbers that help you compare the two flows. Engineers, scientists and students can use it in their own programs.

This package is the Go version of the library. It is pure Go. It defines no unit conversions and no material properties.

## Install

`go get` does not work yet, because this package has no release. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-dimensional.git
cd ricemath-dimensional/go
go test ./...
```

To use the package in your own module, add the checkout to a Go workspace:

```sh
go mod edit -require ricemath.com/dimensional@v0.0.0
go work init . /path/to/ricemath-dimensional/go
```

- Use Go 1.24 or later.
- The package works on every platform that Go supports. It is pure Go. It needs no cgo and no other module.
- The import line is:

```go
import dimensional "ricemath.com/dimensional"
```

## Quick start

This program gets a result. It prints the first named number of the catalog.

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

This program shows an error. A viscosity of 0 is not valid, so `Reynolds` returns an error. The program tests the error with `errors.As` and `errors.Is`.

```go
package main

import (
	"errors"
	"fmt"

	dimensional "ricemath.com/dimensional"
)

func main() {
	_, err := dimensional.Reynolds(2.0, 3.0, 4.0, 0.0)
	var invalid *dimensional.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Println("invalid input:", invalid.Name, "-", invalid.Reason)
	}
	fmt.Println(errors.Is(err, dimensional.ErrInvalidInput))
}
```

```text
invalid input: mu - must be finite and greater than 0
true
```

## Functions

The table is an index. Each name links to its section.

| Group | Functions |
|---|---|
| Flow | [`Reynolds`](#reynolds), [`ReynoldsKinematic`](#reynoldskinematic), [`Mach`](#mach), [`Froude`](#froude), [`Euler`](#euler) |
| Forces and motion | [`Strouhal`](#strouhal), [`Knudsen`](#knudsen), [`Weber`](#weber), [`Capillary`](#capillary), [`Bond`](#bond), [`Archimedes`](#archimedes), [`Galilei`](#galilei), [`Morton`](#morton), [`Ohnesorge`](#ohnesorge), [`Dean`](#dean), [`Rossby`](#rossby), [`Ekman`](#ekman), [`Cauchy`](#cauchy), [`StokesNumber`](#stokesnumber), [`Hartmann`](#hartmann) |
| Substance transfer and reaction | [`Schmidt`](#schmidt), [`Sherwood`](#sherwood), [`Lewis`](#lewis), [`MassPeclet`](#masspeclet), [`Damkohler`](#damkohler), [`ThieleModulus`](#thielemodulus), [`MassStanton`](#massstanton), [`MassBiot`](#massbiot) |
| Heat transfer | [`Prandtl`](#prandtl), [`Nusselt`](#nusselt), [`Biot`](#biot), [`Peclet`](#peclet), [`Stanton`](#stanton), [`Fourier`](#fourier), [`Jakob`](#jakob), [`Stefan`](#stefan), [`Graetz`](#graetz), [`Boiling`](#boiling) |
| Motion caused by heating | [`Grashof`](#grashof), [`Rayleigh`](#rayleigh), [`Richardson`](#richardson), [`Eckert`](#eckert) |
| Dimensions | [`NewDimension`](#newdimension), [`Dimension.IsDimensionless`](#dimensionisdimensionless), [`Dimension.Product`](#dimensionproduct), [`Dimension.Quotient`](#dimensionquotient), [`Dimension.Power`](#dimensionpower) |
| Exact fractions | [`RationalFromInt`](#rationalfromint), [`NewRational`](#newrational), [`Rational.Numer`](#rationalnumer), [`Rational.Denom`](#rationaldenom), [`Rational.IsZero`](#rationaliszero), [`Rational.IsInteger`](#rationalisinteger), [`Rational.CheckedAdd`](#rationalcheckedadd), [`Rational.CheckedSub`](#rationalcheckedsub), [`Rational.CheckedMul`](#rationalcheckedmul), [`Rational.CheckedDiv`](#rationalcheckeddiv), [`Rational.CheckedNeg`](#rationalcheckedneg) |
| Matrices and groups | [`NewEchelon`](#newechelon), [`Rank`](#rank), [`Echelon.Rank`](#echelonrank), [`Echelon.Variables`](#echelonvariables), [`Echelon.Pivots`](#echelonpivots), [`Echelon.Entry`](#echelonentry), [`ProductDimension`](#productdimension), [`NullspaceBasis`](#nullspacebasis), [`DefaultRepeating`](#defaultrepeating), [`RepeatingByPreference`](#repeatingbypreference), [`IsRepeatingSet`](#isrepeatingset), [`PiGroups`](#pigroups), [`PiValue`](#pivalue), [`PrototypeValue`](#prototypevalue) |
| Dimension text and definitions | [`FormatDimension`](#formatdimension), [`ParseDimension`](#parsedimension), [`Catalog`](#catalog), [`Find`](#find) |

### `Reynolds`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

- **Call:** `func Reynolds[T Float](rho, v, l, mu T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T` | kg/m³ | density | finite, greater than 0 |
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `mu` | `T` | Pa s | dynamic viscosity | finite, greater than 0 |
- **Result:** `T, error`. The reynolds value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Reynolds(2.0, 3.0, 4.0, 2.0)
fmt.Println(value, err)
```

```text
12 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `ReynoldsKinematic`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

- **Call:** `func ReynoldsKinematic[T Float](v, l, nu T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `nu` | `T` | m²/s | kinematic viscosity | finite, greater than 0 |
- **Result:** `T, error`. The reynolds kinematic value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.ReynoldsKinematic(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Mach`

- **In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

- **Call:** `func Mach[T Float](v, c T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `c` | `T` | m/s | speed of sound | finite, greater than 0 |
- **Result:** `T, error`. The mach value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Mach(2.0, 3.0)
fmt.Println(value, err)
```

```text
0.6666666666666666 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Froude`

- **In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

- **Call:** `func Froude[T Float](v, g, l T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `g` | `T` | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
- **Result:** `T, error`. The froude value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Froude(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
0.5773502691896257 <nil>
```

- **Method:** Uses scaled products and a square root.

### `Euler`

- **In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

- **Call:** `func Euler[T Float](dp, rho, v T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp` | `T` | Pa | signed pressure difference | finite, any sign |
  | `rho` | `T` | kg/m³ | density | finite, greater than 0 |
  | `v` | `T` | m/s | flow speed | finite, greater than 0 |
- **Result:** `T, error`. The euler value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Euler(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
0.041666666666666664 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Strouhal`

- **In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

- **Call:** `func Strouhal[T Float](f, l, v T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `T` | Hz | frequency | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `v` | `T` | m/s | flow speed | finite, greater than 0 |
- **Result:** `T, error`. The strouhal value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Strouhal(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Knudsen`

- **In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

- **Call:** `func Knudsen[T Float](lambda, l T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | m | mean distance between molecular collisions | finite, greater than 0 |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
- **Result:** `T, error`. The knudsen value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Knudsen(2.0, 3.0)
fmt.Println(value, err)
```

```text
0.6666666666666666 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Weber`

- **In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

- **Call:** `func Weber[T Float](rho, v, l, sigma T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T` | kg/m³ | density | finite, greater than 0 |
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `sigma` | `T` | N/m | surface tension | finite, greater than 0 |
- **Result:** `T, error`. The weber value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Weber(2.0, 3.0, 4.0, 2.0)
fmt.Println(value, err)
```

```text
36 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Capillary`

- **In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

- **Call:** `func Capillary[T Float](mu, v, sigma T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mu` | `T` | Pa s | dynamic viscosity | finite, greater than 0 |
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `sigma` | `T` | N/m | surface tension | finite, greater than 0 |
- **Result:** `T, error`. The capillary value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Capillary(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Bond`

- **In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

- **Call:** `func Bond[T Float](drho, g, l, sigma T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `drho` | `T` | kg/m³ | signed density difference | finite, any sign |
  | `g` | `T` | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `sigma` | `T` | N/m | surface tension | finite, greater than 0 |
- **Result:** `T, error`. The bond value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Bond(2.0, 3.0, 4.0, 2.0)
fmt.Println(value, err)
```

```text
48 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Archimedes`

- **In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

- **Call:** `func Archimedes[T Float](rho, drho, g, l, mu T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T` | kg/m³ | density | finite, greater than 0 |
  | `drho` | `T` | kg/m³ | signed density difference | finite, any sign |
  | `g` | `T` | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `mu` | `T` | Pa s | dynamic viscosity | finite, greater than 0 |
- **Result:** `T, error`. The archimedes value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Archimedes(2.0, 3.0, 4.0, 2.0, 5.0)
fmt.Println(value, err)
```

```text
7.68 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Galilei`

- **In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

- **Call:** `func Galilei[T Float](g, l, nu T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `T` | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `nu` | `T` | m²/s | kinematic viscosity | finite, greater than 0 |
- **Result:** `T, error`. The galilei value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Galilei(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
3.375 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Morton`

- **In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

- **Call:** `func Morton[T Float](g, mu, drho, rho, sigma T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `T` | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `mu` | `T` | Pa s | dynamic viscosity | finite, 0 or greater |
  | `drho` | `T` | kg/m³ | signed density difference | finite, any sign |
  | `rho` | `T` | kg/m³ | density | finite, greater than 0 |
  | `sigma` | `T` | N/m | surface tension | finite, greater than 0 |
- **Result:** `T, error`. The morton value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Morton(2.0, 3.0, 4.0, 2.0, 5.0)
fmt.Println(value, err)
```

```text
1.2959999999999998 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Ohnesorge`

- **In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

- **Call:** `func Ohnesorge[T Float](mu, rho, sigma, l T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mu` | `T` | Pa s | dynamic viscosity | finite, 0 or greater |
  | `rho` | `T` | kg/m³ | density | finite, greater than 0 |
  | `sigma` | `T` | N/m | surface tension | finite, greater than 0 |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
- **Result:** `T, error`. The ohnesorge value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Ohnesorge(2.0, 3.0, 4.0, 2.0)
fmt.Println(value, err)
```

```text
0.408248290463863 <nil>
```

- **Method:** Uses scaled products and a square root.

### `Dean`

- **In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

- **Call:** `func Dean[T Float](rho, v, d, mu, dc T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T` | kg/m³ | density | finite, greater than 0 |
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `d` | `T` | m | pipe diameter | finite, greater than 0 |
  | `mu` | `T` | Pa s | dynamic viscosity | finite, greater than 0 |
  | `dc` | `T` | m | coil diameter | finite, greater than 0 |
- **Result:** `T, error`. The dean value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Dean(2.0, 3.0, 4.0, 2.0, 5.0)
fmt.Println(value, err)
```

```text
10.73312629199899 <nil>
```

- **Method:** Uses scaled products and a square root.

### `Rossby`

- **In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

- **Call:** `func Rossby[T Float](v, f, l T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `f` | `T` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
- **Result:** `T, error`. The rossby value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Rossby(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
0.16666666666666666 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Ekman`

- **In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

- **Call:** `func Ekman[T Float](nu, f, l T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `T` | m²/s | kinematic viscosity | finite, 0 or greater |
  | `f` | `T` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
- **Result:** `T, error`. The ekman value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Ekman(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
0.041666666666666664 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Cauchy`

- **In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

- **Call:** `func Cauchy[T Float](rho, v, kBulk T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T` | kg/m³ | density | finite, greater than 0 |
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `k_bulk` | `T` | Pa | bulk modulus | finite, greater than 0 |
- **Result:** `T, error`. The cauchy value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Cauchy(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
4.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `StokesNumber`

- **In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

- **Call:** `func StokesNumber[T Float](tau, v, l T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `T` | s | particle relaxation time | finite, 0 or greater |
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
- **Result:** `T, error`. The stokes number value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.StokesNumber(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Hartmann`

- **In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

- **Call:** `func Hartmann[T Float](b, l, sigmaE, mu T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | `T` | T | magnetic flux density | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `sigma_e` | `T` | S/m | electrical conductivity | finite, 0 or greater |
  | `mu` | `T` | Pa s | dynamic viscosity | finite, greater than 0 |
- **Result:** `T, error`. The hartmann value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Hartmann(2.0, 3.0, 4.0, 2.0)
fmt.Println(value, err)
```

```text
8.48528137423857 <nil>
```

- **Method:** Uses scaled products and a square root.

### `Schmidt`

- **In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

- **Call:** `func Schmidt[T Float](nu, d T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `T` | m²/s | kinematic viscosity | finite, greater than 0 |
  | `d` | `T` | m²/s | mass diffusivity | finite, greater than 0 |
- **Result:** `T, error`. The schmidt value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Schmidt(2.0, 3.0)
fmt.Println(value, err)
```

```text
0.6666666666666666 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Sherwood`

- **In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

- **Call:** `func Sherwood[T Float](hm, l, d T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hm` | `T` | m/s | mass transfer coefficient | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `d` | `T` | m²/s | mass diffusivity | finite, greater than 0 |
- **Result:** `T, error`. The sherwood value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Sherwood(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Lewis`

- **In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

- **Call:** `func Lewis[T Float](alpha, d T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | m²/s | thermal diffusivity | finite, greater than 0 |
  | `d` | `T` | m²/s | mass diffusivity | finite, greater than 0 |
- **Result:** `T, error`. The lewis value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Lewis(2.0, 3.0)
fmt.Println(value, err)
```

```text
0.6666666666666666 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `MassPeclet`

- **In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

- **Call:** `func MassPeclet[T Float](v, l, d T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `d` | `T` | m²/s | mass diffusivity | finite, greater than 0 |
- **Result:** `T, error`. The mass peclet value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.MassPeclet(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Damkohler`

- **In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

- **Call:** `func Damkohler[T Float](k, l, v T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `T` | 1/s | first-order reaction rate constant | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `v` | `T` | m/s | flow speed | finite, greater than 0 |
- **Result:** `T, error`. The damkohler value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Damkohler(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `ThieleModulus`

- **In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

- **Call:** `func ThieleModulus[T Float](l, k, d T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | `T` | m | characteristic length | finite, 0 or greater |
  | `k` | `T` | 1/s | first-order reaction rate constant | finite, 0 or greater |
  | `d` | `T` | m²/s | effective diffusivity inside the material | finite, greater than 0 |
- **Result:** `T, error`. The thiele modulus value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.ThieleModulus(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.7320508075688772 <nil>
```

- **Method:** Uses scaled products and a square root.

### `MassStanton`

- **In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

- **Call:** `func MassStanton[T Float](hm, v T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hm` | `T` | m/s | mass transfer coefficient | finite, 0 or greater |
  | `v` | `T` | m/s | flow speed | finite, greater than 0 |
- **Result:** `T, error`. The mass stanton value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.MassStanton(2.0, 3.0)
fmt.Println(value, err)
```

```text
0.6666666666666666 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `MassBiot`

- **In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

- **Call:** `func MassBiot[T Float](hm, l, d T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hm` | `T` | m/s | mass transfer coefficient | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `d` | `T` | m²/s | diffusivity inside the solid | finite, greater than 0 |
- **Result:** `T, error`. The mass biot value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.MassBiot(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Prandtl`

- **In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

- **Call:** `func Prandtl[T Float](cp, mu, k T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cp` | `T` | J/(kg K) | specific heat capacity | finite, greater than 0 |
  | `mu` | `T` | Pa s | dynamic viscosity | finite, greater than 0 |
  | `k` | `T` | W/(m K) | thermal conductivity | finite, greater than 0 |
- **Result:** `T, error`. The prandtl value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Prandtl(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Nusselt`

- **In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

- **Call:** `func Nusselt[T Float](h, l, k T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | `T` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `k` | `T` | W/(m K) | thermal conductivity of the fluid | finite, greater than 0 |
- **Result:** `T, error`. The nusselt value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Nusselt(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Biot`

- **In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

- **Call:** `func Biot[T Float](h, l, k T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | `T` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `k` | `T` | W/(m K) | thermal conductivity of the solid | finite, greater than 0 |
- **Result:** `T, error`. The biot value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Biot(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Peclet`

- **In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

- **Call:** `func Peclet[T Float](v, l, alpha T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `alpha` | `T` | m²/s | thermal diffusivity | finite, greater than 0 |
- **Result:** `T, error`. The peclet value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Peclet(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Stanton`

- **In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

- **Call:** `func Stanton[T Float](h, rho, v, cp T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | `T` | W/(m² K) | heat transfer coefficient | finite, 0 or greater |
  | `rho` | `T` | kg/m³ | density | finite, greater than 0 |
  | `v` | `T` | m/s | flow speed | finite, greater than 0 |
  | `cp` | `T` | J/(kg K) | specific heat capacity | finite, greater than 0 |
- **Result:** `T, error`. The stanton value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Stanton(2.0, 3.0, 4.0, 2.0)
fmt.Println(value, err)
```

```text
0.08333333333333333 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Fourier`

- **In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

- **Call:** `func Fourier[T Float](alpha, t, l T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | m²/s | thermal diffusivity | finite, greater than 0 |
  | `t` | `T` | s | elapsed time | finite, 0 or greater |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
- **Result:** `T, error`. The fourier value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Fourier(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
0.375 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Jakob`

- **In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

- **Call:** `func Jakob[T Float](cp, dt, hFg T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cp` | `T` | J/(kg K) | specific heat capacity | finite, greater than 0 |
  | `dt` | `T` | K | wall temperature minus saturation temperature | finite, any sign |
  | `h_fg` | `T` | J/kg | latent heat of vaporization | finite, greater than 0 |
- **Result:** `T, error`. The jakob value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Jakob(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Stefan`

- **In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

- **Call:** `func Stefan[T Float](cp, dt, lf T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cp` | `T` | J/(kg K) | specific heat capacity | finite, greater than 0 |
  | `dt` | `T` | K | signed temperature difference | finite, any sign |
  | `l_f` | `T` | J/kg | latent heat of melting | finite, greater than 0 |
- **Result:** `T, error`. The stefan value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Stefan(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
1.5 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Graetz`

- **In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

- **Call:** `func Graetz[T Float](v, d, x, alpha T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `d` | `T` | m | pipe diameter | finite, greater than 0 |
  | `x` | `T` | m | distance from the entrance | finite, greater than 0 |
  | `alpha` | `T` | m²/s | thermal diffusivity | finite, greater than 0 |
- **Result:** `T, error`. The graetz value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Graetz(2.0, 3.0, 4.0, 2.0)
fmt.Println(value, err)
```

```text
2.25 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Boiling`

- **In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

- **Call:** `func Boiling[T Float](q, massFlux, hFg T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `T` | W/m² | heat flux at the surface | finite, 0 or greater |
  | `mass_flux` | `T` | kg/(m² s) | mass flow per area | finite, greater than 0 |
  | `h_fg` | `T` | J/kg | latent heat of vaporization | finite, greater than 0 |
- **Result:** `T, error`. The boiling value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Boiling(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
0.16666666666666666 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Grashof`

- **In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

- **Call:** `func Grashof[T Float](g, beta, dt, l, nu T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `T` | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `beta` | `T` | 1/K | thermal expansion coefficient | finite, any sign |
  | `dt` | `T` | K | signed temperature difference | finite, any sign |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `nu` | `T` | m²/s | kinematic viscosity | finite, greater than 0 |
- **Result:** `T, error`. The grashof value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Grashof(2.0, 3.0, 4.0, 2.0, 5.0)
fmt.Println(value, err)
```

```text
7.68 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Rayleigh`

- **In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

- **Call:** `func Rayleigh[T Float](g, beta, dt, l, nu, alpha T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `T` | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `beta` | `T` | 1/K | thermal expansion coefficient | finite, any sign |
  | `dt` | `T` | K | signed temperature difference | finite, any sign |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `nu` | `T` | m²/s | kinematic viscosity | finite, greater than 0 |
  | `alpha` | `T` | m²/s | thermal diffusivity | finite, greater than 0 |
- **Result:** `T, error`. The rayleigh value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Rayleigh(2.0, 3.0, 4.0, 2.0, 5.0, 6.0)
fmt.Println(value, err)
```

```text
6.3999999999999995 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Richardson`

- **In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

- **Call:** `func Richardson[T Float](g, beta, dt, l, v T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `T` | m/s² | acceleration due to gravity | finite, greater than 0 |
  | `beta` | `T` | 1/K | thermal expansion coefficient | finite, any sign |
  | `dt` | `T` | K | signed temperature difference | finite, any sign |
  | `l` | `T` | m | characteristic length | finite, greater than 0 |
  | `v` | `T` | m/s | flow speed | finite, greater than 0 |
- **Result:** `T, error`. The richardson value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Richardson(2.0, 3.0, 4.0, 2.0, 5.0)
fmt.Println(value, err)
```

```text
1.92 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `Eckert`

- **In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

- **Call:** `func Eckert[T Float](v, cp, dt T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `T` | m/s | flow speed | finite, 0 or greater |
  | `cp` | `T` | J/(kg K) | specific heat capacity | finite, greater than 0 |
  | `dt` | `T` | K | signed temperature difference | finite, any sign, but not 0 |
- **Result:** `T, error`. The eckert value (unit 1).
- **Errors:** An input breaks its listed rule, or the result overflows the chosen float type.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
value, err := dimensional.Eckert(2.0, 3.0, 4.0)
fmt.Println(value, err)
```

```text
0.3333333333333333 <nil>
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.

### `NewDimension`

- **In plain words:** Records which kinds of measurement a quantity contains. Use it to describe a quantity before you combine it with others.

- **Call:** `func NewDimension(m, l, t, i, theta, n, j int32) Dimension`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m`, `l`, `t`, `i`, `theta`, `n`, `j` | `int32` | unit 1 | powers of mass, length, time, current, temperature, amount of substance and luminous intensity | each accepts every `i32` value |
- **Result:** `Dimension`. A dimension with these seven powers.
- **Errors:** None. This function never fails.
- **Example:**

```go
d := dimensional.NewDimension(1, -1, -2, 0, 0, 0, 0)
fmt.Println(d)
```

```text
{[1 -1 -2 0 0 0 0]}
```

- **Method:** Stores the seven integer exponents in order.

### `Dimension.IsDimensionless`

- **In plain words:** Checks whether all measurement kinds cancel. Use it to check the dimension of a ratio or product.

- **Call:** `func (d Dimension) IsDimensionless() bool`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any dimension, with every `i32` exponent allowed | none stated |
- **Result:** `bool`. True if every exponent is zero; false otherwise.
- **Errors:** None. This function never fails.
- **Example:**

```go
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
fmt.Println(speed.IsDimensionless())
```

```text
false
```

- **Method:** Tests each exponent for zero.

### `Dimension.Product`

- **In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

- **Call:** `func (d Dimension) Product(other Dimension) (Dimension, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self`, `other` | `see call` | unit 1 | dimensions | each exponent accepts every `i32` value |
- **Result:** `Dimension, error`. The resulting dimension.
- **Errors:** An output exponent is outside the `i32` range.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
fmt.Println(length.Product(time))
```

```text
{[0 1 1 0 0 0 0]} <nil>
```

- **Method:** It adds corresponding exponents with checked integer arithmetic.

### `Dimension.Quotient`

- **In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

- **Call:** `func (d Dimension) Quotient(other Dimension) (Dimension, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self`, `other` | `see call` | unit 1 | dimensions | each exponent accepts every `i32` value |
- **Result:** `Dimension, error`. The resulting dimension.
- **Errors:** An output exponent is outside the `i32` range.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
fmt.Println(length.Quotient(time))
```

```text
{[0 1 -1 0 0 0 0]} <nil>
```

- **Method:** It subtracts corresponding exponents with checked integer arithmetic.

### `Dimension.Power`

- **In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

- **Call:** `func (d Dimension) Power(k int32) (Dimension, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any dimension | none stated |
  | `k` | `int32` | unit 1 | the power | every `i32` value is allowed |
- **Result:** `Dimension, error`. The resulting dimension.
- **Errors:** An output exponent is outside the `i32` range.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
fmt.Println(length.Power(2))
```

```text
{[0 2 0 0 0 0 0]} <nil>
```

- **Method:** Multiplies each exponent by the given integer with checked arithmetic.

### `RationalFromInt`

- **In plain words:** Stores a whole number as an exact fraction. Use it when a later calculation needs fractions.

- **Call:** `func RationalFromInt(n int64) Rational`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int64` | unit 1 | every `i64` value | none stated |
- **Result:** `Rational`. The fraction with numerator `n` and denominator 1.
- **Errors:** None. This function never fails.
- **Example:**

```go
fmt.Println(dimensional.RationalFromInt(3))
```

```text
3
```

- **Method:** Stores the integer over one.

### `NewRational`

- **In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

- **Call:** `func NewRational(num, den int64) (Rational, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `num` | `int64` | unit 1 | numerator | every `i64` value |
  | `den` | `int64` | unit 1 | denominator | every nonzero `i64` value |
- **Result:** `Rational, error`. A reduced fraction with a positive denominator.
- **Errors:** The denominator is zero, or a reduced numerator or positive denominator does not fit in `i64`.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
fmt.Println(dimensional.NewRational(6, 4))
```

```text
3/2 <nil>
```

- **Method:** Divides by the greatest common divisor and makes the denominator positive.

### `Rational.Numer`

- **In plain words:** Reads the top number of an exact fraction. Use it to inspect or print the fraction.

- **Call:** `func (r Rational) Numer() int64`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
- **Result:** `int64`. The signed numerator (`i64`, unit 1).
- **Errors:** None. This function never fails.
- **Example:**

```go
r, _ := dimensional.NewRational(6, 4)
fmt.Println(r.Numer())
```

```text
3
```

- **Method:** Reads or tests the stored reduced numerator or denominator.

### `Rational.Denom`

- **In plain words:** Reads the bottom number of an exact fraction. Use it to inspect or print the fraction.

- **Call:** `func (r Rational) Denom() int64`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
- **Result:** `int64`. The positive denominator (`i64`, unit 1).
- **Errors:** None. This function never fails.
- **Example:**

```go
r, _ := dimensional.NewRational(6, 4)
fmt.Println(r.Denom())
```

```text
2
```

- **Method:** Reads or tests the stored reduced numerator or denominator.

### `Rational.IsZero`

- **In plain words:** Checks whether an exact fraction is zero. Use it before division or when testing a result.

- **Call:** `func (r Rational) IsZero() bool`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
- **Result:** `bool`. True if the numerator is zero; false otherwise.
- **Errors:** None. This function never fails.
- **Example:**

```go
r, _ := dimensional.NewRational(6, 4)
fmt.Println(r.IsZero())
```

```text
false
```

- **Method:** Reads or tests the stored reduced numerator or denominator.

### `Rational.IsInteger`

- **In plain words:** Checks whether an exact fraction is a whole number. Use it before treating a fraction as an integer.

- **Call:** `func (r Rational) IsInteger() bool`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
- **Result:** `bool`. True if the denominator is one; false otherwise.
- **Errors:** None. This function never fails.
- **Example:**

```go
r, _ := dimensional.NewRational(6, 4)
fmt.Println(r.IsInteger())
```

```text
false
```

- **Method:** Reads or tests the stored reduced numerator or denominator.

### `Rational.CheckedAdd`

- **In plain words:** Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `func (r Rational) CheckedAdd(other Rational) (Rational, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
  | `other` | `Rational` | unit 1 | any `Rational` value | none stated |
- **Result:** `Rational, error`. The exact sum of `self` and `other` (unit 1).
- **Errors:** the reduced result does not fit in `i64`.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
a, _ := dimensional.NewRational(1, 2)
b, _ := dimensional.NewRational(1, 3)
fmt.Println(a.CheckedAdd(b))
```

```text
5/6 <nil>
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `Rational.CheckedSub`

- **In plain words:** Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `func (r Rational) CheckedSub(other Rational) (Rational, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
  | `other` | `Rational` | unit 1 | any `Rational` value | none stated |
- **Result:** `Rational, error`. The exact difference, `self` minus `other` (unit 1).
- **Errors:** the reduced result does not fit in `i64`.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
a, _ := dimensional.NewRational(1, 2)
b, _ := dimensional.NewRational(1, 3)
fmt.Println(a.CheckedSub(b))
```

```text
1/6 <nil>
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `Rational.CheckedMul`

- **In plain words:** Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `func (r Rational) CheckedMul(other Rational) (Rational, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
  | `other` | `Rational` | unit 1 | any `Rational` value | none stated |
- **Result:** `Rational, error`. The exact product of `self` and `other` (unit 1).
- **Errors:** the reduced result does not fit in `i64`.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
a, _ := dimensional.NewRational(1, 2)
b, _ := dimensional.NewRational(1, 3)
fmt.Println(a.CheckedMul(b))
```

```text
1/6 <nil>
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `Rational.CheckedDiv`

- **In plain words:** Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.

- **Call:** `func (r Rational) CheckedDiv(other Rational) (Rational, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
  | `other` | `Rational` | unit 1 | any `Rational` value | must be nonzero |
- **Result:** `Rational, error`. The exact quotient, `self` divided by `other` (unit 1).
- **Errors:** The divisor is zero, or the reduced result does not fit in `i64`.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
a, _ := dimensional.NewRational(1, 2)
b, _ := dimensional.NewRational(1, 3)
fmt.Println(a.CheckedDiv(b))
```

```text
3/2 <nil>
```

- **Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### `Rational.CheckedNeg`

- **In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

- **Call:** `func (r Rational) CheckedNeg() (Rational, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any `Rational` value | its numerator is `i64` and its positive denominator is `i64` |
- **Result:** `Rational, error`. The fraction with the opposite sign (unit 1).
- **Errors:** The numerator is `i64::MIN`.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
a, _ := dimensional.NewRational(1, 2)
fmt.Println(a.CheckedNeg())
```

```text
-1/2 <nil>
```

- **Method:** Negates the numerator in wider integer arithmetic and reduces the result.

### `NewEchelon`

- **In plain words:** Builds a reduced table of measurement kinds. Use it to inspect which measurements add independent information.

- **Call:** `func NewEchelon(vars []Dimension) (Echelon, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | `[]Dimension` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
- **Result:** `Echelon, error`. An exact reduced matrix with seven rows.
- **Errors:** The variable list breaks its listed limits.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
e, err := dimensional.NewEchelon(vars)
fmt.Println(e.Rank(), err)
```

```text
2 <nil>
```

- **Method:** Uses exact rational row reduction.

### `Rank`

- **In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

- **Call:** `func Rank(vars []Dimension) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | `[]Dimension` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
- **Result:** `int, error`. The rank (unit 1), from 0 to 7; the group count is the variable count minus rank.
- **Errors:** The variable list breaks its listed limits.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
fmt.Println(dimensional.Rank(vars))
```

```text
2 <nil>
```

- **Method:** Uses exact rational row reduction.

### `Echelon.Rank`

- **In plain words:** Counts the independent columns in a reduced table. Use it after you have built the table.

- **Call:** `func (e Echelon) Rank() int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any matrix made by `Echelon::new` | none stated |
- **Result:** `int`. The rank (unit 1), from 0 to 7.
- **Errors:** None. This function never fails.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
e, _ := dimensional.NewEchelon(vars)
fmt.Println(e.Rank())
```

```text
2
```

- **Method:** Reads the stored matrix metadata.

### `Echelon.Variables`

- **In plain words:** Counts all input measurements in a reduced table. Use it to know how many columns you can read.

- **Call:** `func (e Echelon) Variables() int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any matrix made by `Echelon::new` | none stated |
- **Result:** `int`. The column count (unit 1), from 1 to 16.
- **Errors:** None. This function never fails.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
e, _ := dimensional.NewEchelon(vars)
fmt.Println(e.Variables())
```

```text
3
```

- **Method:** Reads the stored matrix metadata.

### `Echelon.Pivots`

- **In plain words:** Shows which input measurements supply independent information. Use their positions to choose repeating variables.

- **Call:** `func (e Echelon) Pivots() []int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any matrix made by `Echelon::new` | none stated |
- **Result:** `[]int`. A borrowed list of rank column indices (unit 1), in increasing order.
- **Errors:** None. This function never fails.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
e, _ := dimensional.NewEchelon(vars)
fmt.Println(e.Pivots())
```

```text
[0 1]
```

- **Method:** Reads the stored matrix metadata.

### `Echelon.Entry`

- **In plain words:** Reads one exact value from a reduced table. Use it to inspect a relationship between measurements.

- **Call:** `func (e Echelon) Entry(row, column int) Rational`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `see call` | unit 1 | any reduced matrix | none stated |
  | `row`, `column` | `int` | unit 1 | any `usize` indices | active rows are 0 to 6 and active columns are 0 to the variable count minus 1 |
- **Result:** `Rational`. The exact fraction at that position (unit 1); zero outside the stored table of 7 rows and 16 columns.
- **Errors:** None. This function never fails.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
e, _ := dimensional.NewEchelon(vars)
fmt.Println(e.Entry(0, 2))
```

```text
1
```

- **Method:** Reads the stored entry with bounds checks.

### `ProductDimension`

- **In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

- **Call:** `func ProductDimension(vars []Dimension, exponents []int64) (Dimension, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | `[]Dimension` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `exponents` | `[]int64` | unit 1 | one `i64` power for each variable | every `i64` value is allowed |
- **Result:** `Dimension, error`. The dimension of the product.
- **Errors:** The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
fmt.Println(dimensional.ProductDimension(vars, []int64{1, -1, 1}))
```

```text
{[0 2 -2 0 0 0 0]} <nil>
```

- **Method:** Sums the weighted dimension exponents in wider integer arithmetic.

### `NullspaceBasis`

- **In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

- **Call:** `func NullspaceBasis(vars []Dimension, out [][]int64) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | `[]Dimension` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `out` | `[][]int64` | unit 1 | output rows of 16 `i64` entries | at least variable count minus rank rows |
- **Result:** `int, error`. The number of rows written; each row holds integer powers, with unused entries zero and later rows unchanged.
- **Errors:** The variables are invalid, output space is short, or an exact result exceeds its integer range.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
out := [][]int64{make([]int64, 16)}
n, err := dimensional.NullspaceBasis(vars, out)
fmt.Println(n, err, out[0][:3])
```

```text
1 <nil> [-1 1 1]
```

- **Method:** Reduces the matrix and makes each free-column vector a primitive integer vector.

### `DefaultRepeating`

- **In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

- **Call:** `func DefaultRepeating(vars []Dimension, out []int) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | `[]Dimension` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `out` | `[]int` | unit 1 | an index buffer with at least rank entries | none stated |
- **Result:** `int, error`. The count written; the first independent variable indices, in input order; later entries are unchanged.
- **Errors:** The variables are invalid or output space is short.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
out := make([]int, 2)
n, err := dimensional.DefaultRepeating(vars, out)
fmt.Println(n, err, out[:n])
```

```text
2 <nil> [0 1]
```

- **Method:** Uses exact rational row reduction.

### `RepeatingByPreference`

- **In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

- **Call:** `func RepeatingByPreference(vars []Dimension, order, out []int) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | `[]Dimension` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `order` | `[]int` | unit 1 | every variable index exactly once, in preference order | none stated |
  | `out` | `[]int` | unit 1 | an index buffer with at least rank entries | none stated |
- **Result:** `int, error`. The count written; independent variable indices in preference order, with later entries unchanged.
- **Errors:** The variables are invalid, order is not a permutation, or output space is short.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
out := make([]int, 2)
n, err := dimensional.RepeatingByPreference(vars, []int{2, 1, 0}, out)
fmt.Println(n, err, out[:n])
```

```text
2 <nil> [2 1]
```

- **Method:** Uses exact rational row reduction.

### `IsRepeatingSet`

- **In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

- **Call:** `func IsRepeatingSet(vars []Dimension, repeating []int) (bool, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | `[]Dimension` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `repeating` | `[]int` | unit 1 | distinct indices, each less than the variable count | none stated |
- **Result:** `bool, error`. True for an independent set of rank variables; false for dependent sets or a wrong count.
- **Errors:** The variables are invalid or an index is repeated or outside the variable list.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
fmt.Println(dimensional.IsRepeatingSet(vars, []int{0, 1}))
```

```text
true <nil>
```

- **Method:** Uses exact rational row reduction.

### `PiGroups`

- **In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

- **Call:** `func PiGroups(vars []Dimension, repeating []int, out [][]Rational) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vars` | `[]Dimension` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
  | `repeating` | `[]int` | unit 1 | rank distinct valid variable indices | their dimensions must be independent |
  | `out` | `[][]Rational` | unit 1 | rows of 16 rational powers | at least variable count minus rank rows |
- **Result:** `int, error`. The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and later rows unchanged.
- **Errors:** The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
length := dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0)
time := dimensional.NewDimension(0, 0, 1, 0, 0, 0, 0)
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
vars := []dimensional.Dimension{length, time, speed}
out := [][]dimensional.Rational{make([]dimensional.Rational, 16)}
n, err := dimensional.PiGroups(vars, []int{0, 1}, out)
fmt.Println(n, err, out[0][:3])
```

```text
1 <nil> [-1 1 1]
```

- **Method:** Uses exact rational row reduction.

### `PiValue`

- **In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

- **Call:** `func PiValue[T Float](group []Rational, values []T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `group` | `[]Rational` | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
  | `values` | `[]T` | coherent units matching the group | one finite, positive value for each power | none stated |
- **Result:** `T, error`. The group value (unit 1 for powers that cancel the input dimensions).
- **Errors:** The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
group := []dimensional.Rational{dimensional.RationalFromInt(1), dimensional.RationalFromInt(-1), dimensional.RationalFromInt(-1)}
fmt.Println(dimensional.PiValue(group, []float64{8, 2, 4}))
```

```text
1 <nil>
```

- **Method:** Uses scaled products and a square root for half-integer powers.

### `PrototypeValue`

- **In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

- **Call:** `func PrototypeValue[T Float](group []Rational, model, prototype []T, unknown int) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `group` | `[]Rational` | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
  | `model` | `[]T` | coherent units | one finite, positive measurement per power | none stated |
  | `prototype` | `[]T` | same coherent units | one finite, positive measurement per power, including a positive placeholder at the unknown position | none stated |
  | `unknown` | `int` | unit 1 | a valid group index whose power is 1 or -1 | none stated |
- **Result:** `T, error`. The unknown prototype measurement, in the same unit as that model entry.
- **Errors:** The group, model, prototype or unknown breaks its listed rules, or the result overflows.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Single precision:** the function is generic. Pass `float32` values to get a `float32` result. Do not mix the two types in one call.
- **Example:**

```go
group := []dimensional.Rational{dimensional.RationalFromInt(1), dimensional.RationalFromInt(-1), dimensional.RationalFromInt(-1)}
fmt.Println(dimensional.PrototypeValue(group, []float64{8, 2, 4}, []float64{8, 1, 8}, 1))
```

```text
1 <nil>
```

- **Method:** Solves the equal group values with scaled products and a square root.

### `FormatDimension`

- **In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

- **Call:** `func FormatDimension(d Dimension, buf []uint8) (string, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `Dimension` | unit 1 | any dimension with `i32` exponents | none stated |
  | `buf` | `[]uint8` | bytes | a writable buffer large enough for the complete UTF-8 text | none stated |
- **Result:** `string, error`. Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units.
- **Errors:** The buffer is too short.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
speed := dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0)
buf := make([]uint8, 64)
fmt.Println(dimensional.FormatDimension(speed, buf))
```

```text
L T^-1 <nil>
```

- **Method:** Writes nonzero powers in base-quantity order.

### `ParseDimension`

- **In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

- **Call:** `func ParseDimension(text string) (Dimension, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | `string` | no physical units | `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^` | `Theta` also means `Θ`; separators are spaces, `*` or `·` |
- **Result:** `Dimension, error`. The parsed dimension; repeated symbols have their powers added.
- **Errors:** The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
fmt.Println(dimensional.ParseDimension("M L^-1 T^-2"))
```

```text
{[1 -1 -2 0 0 0 0]} <nil>
```

- **Method:** Splits symbols and powers, then adds matching exponents with checked arithmetic.

### `Catalog`

- **In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

- **Call:** `func Catalog() []Number`
- **Inputs:**

  None.
- **Result:** `[]Number`. A borrowed list of 23 named definitions, including factor dimensions and powers; Reynolds has two calculation forms.
- **Errors:** None. This function never fails.
- **Example:**

```go
numbers := dimensional.Catalog()
fmt.Println(len(numbers), numbers[0].Symbol)
```

```text
23 Re
```

- **Method:** Returns a fixed table of definitions.

### `Find`

- **In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

- **Call:** `func Find(symbol string) (*Number, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `symbol` | `string` | text, no physical units | an exact catalog symbol such as `Re` | case and spaces matter |
- **Result:** `*Number, error`. A borrowed definition with its name, calculation function and factors.
- **Errors:** The symbol is not in the catalog.
  - `*dimensional.InvalidInputError` when an input breaks its rule. Correct the argument that its `Name` field gives. `errors.Is(err, dimensional.ErrInvalidInput)` is true.
  - `*dimensional.NoValueError` when the inputs are valid but the result cannot be shown in the type. Use smaller values. `errors.Is(err, dimensional.ErrNoValue)` is true.
- **Example:**

```go
number, err := dimensional.Find("Re")
fmt.Println(number.Name, err)
```

```text
Reynolds number <nil>
```

- **Method:** Searches the fixed table for an exact symbol match.

Not in this language: Float::to_f64, Float::abs, Float::sqrt, Float::frexp, Float::ldexp, Float::is_finite, reynolds_u, reynolds_propagate, reynolds_kinematic_u, reynolds_kinematic_propagate, mach_u, mach_propagate, froude_u, froude_propagate, euler_u, euler_propagate, strouhal_u, strouhal_propagate, knudsen_u, knudsen_propagate, weber_u, weber_propagate, capillary_u, capillary_propagate, bond_u, bond_propagate, grashof_u, grashof_propagate, rayleigh_u, rayleigh_propagate, richardson_u, richardson_propagate, eckert_u, eckert_propagate, archimedes_u, archimedes_propagate, galilei_u, galilei_propagate, morton_u, morton_propagate, ohnesorge_u, ohnesorge_propagate, dean_u, dean_propagate, rossby_u, rossby_propagate, ekman_u, ekman_propagate, cauchy_u, cauchy_propagate, stokes_number_u, stokes_number_propagate, hartmann_u, hartmann_propagate, prandtl_u, prandtl_propagate, nusselt_u, nusselt_propagate, biot_u, biot_propagate, peclet_u, peclet_propagate, stanton_u, stanton_propagate, fourier_u, fourier_propagate, jakob_u, jakob_propagate, stefan_u, stefan_propagate, graetz_u, graetz_propagate, boiling_u, boiling_propagate, schmidt_u, schmidt_propagate, sherwood_u, sherwood_propagate, lewis_u, lewis_propagate, mass_peclet_u, mass_peclet_propagate, damkohler_u, damkohler_propagate, thiele_modulus_u, thiele_modulus_propagate, mass_stanton_u, mass_stanton_propagate, mass_biot_u, mass_biot_propagate

## Errors

A function that can fail returns `(value, error)`. Check the error before you use the value.

- `ErrInvalidInput` and `ErrNoValue` are sentinel errors. Use `errors.Is` to classify an error.
- `*InvalidInputError` has the fields `Name` and `Reason`. It reports the first invalid argument. `Name` is the argument name. `Reason` tells why it is not valid.
- `*NoValueError` has the field `Reason`. It reports valid inputs with a result that the type cannot show.
- Use `errors.As` with `*InvalidInputError` or `*NoValueError` to read the fields. The second quick start program shows this.

## Number types

- `Float` is the type set of `float32`, `float64` and named types that have one of them as base type. A generic function with `[T Float]` gives a result of the type of its arguments.
- `Dimension` holds seven integer powers: mass, length, time, current, temperature, amount of substance and luminous intensity.
- `Rational` is an exact fraction with `int64` parts. Its parts are always reduced.
- `Echelon` is an exact reduced row echelon form of a dimension matrix.
- `Number` and `Factor` describe the named numbers of `Catalog`. Their definitions are:

```go
type Factor struct {
	Name      string
	Dimension Dimension
	Exponent  int32
}

type Number struct {
	Symbol, Name, Function, Definition string
	Denominator                        int32
	Factors                            []Factor
}
```

- `Version` is the version of the Rust crate that this package ports.

## Accuracy

The tests compare every function with reference values from independent calculations. A result must be inside the allowed error of its reference row. Exact fraction and dimension results must be equal. The largest difference that the Rust validation report shows is 0.894 for `float64` and 1.02 for `float32`. These numbers are in units of the machine epsilon times the size of the reference value, plus the smallest normal value of the type. These tests cover the reference rows only. They do not set a bound for every input. A Go result can differ from the Rust result in the last bits. Go results are not guaranteed to be bit-identical to Rust.

## Release notes

Newest first. This page lists only what a Go user can see.

- **Unreleased:** The Go package is available in this repository. It has no release yet, and `go get` does not work yet. Build it from a checkout, as the Install section shows.
  - It has the named flow, force, heat transfer, mass transfer and convection numbers, with `Catalog` and `Find`.
  - It has `Rank`, `ProductDimension`, `NullspaceBasis`, `FormatDimension` and `ParseDimension`.
  - It has `DefaultRepeating`, `RepeatingByPreference`, `IsRepeatingSet`, `PiGroups`, `PiValue` and `PrototypeValue`.
  - The function reference of this page explains each function in plain words and gives its input limits.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-dimensional/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-dimensional/issues).

## Technical notes

- Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. The Go change list is [go/CHANGELOG.md](https://github.com/ricemath/ricemath-dimensional/blob/main/go/CHANGELOG.md).
- API reference: https://pkg.go.dev/ricemath.com/dimensional
- Maintainer guide: https://github.com/ricemath/ricemath-dimensional/blob/main/docs/go.md
- Licence: MIT OR Apache-2.0.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
