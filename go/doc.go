// Package dimensional calculates with dimensions and dimensionless numbers.
// It ports the Rust crate ricemath-dimensional of this repository. It covers
// dimensional analysis, exact dimension matrices, Buckingham pi groups, and
// named dimensionless numbers such as the Reynolds number and the Prandtl
// number.
//
// Quantities use one coherent system of units, such as SI. The package
// defines no unit conversions, no material properties and no correlations.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Types
//
// [Float] is the type set of float32, float64 and the named types with one of
// them as underlying type. [Dimension] holds seven integer base exponents.
// [Rational] is an exact fraction. [Echelon] is an exact reduced row echelon
// form. [Number] and [Factor] describe the named numbers of the [Catalog].
//
// # Errors
//
// A function that can fail returns a value and an error. Check the error
// before you use the value. [ErrInvalidInput] and [ErrNoValue] are sentinel
// errors: use errors.Is to classify an error. Use errors.As with
// [*InvalidInputError] or [*NoValueError] to read its fields.
//
// # Examples
//
// The examples of this package are in the file example_test.go. They show
// the catalog, the Reynolds number, the Prandtl number, the rank of a
// dimension matrix and the error style. [Version] is the version of the Rust
// crate that this package ports.
package dimensional
