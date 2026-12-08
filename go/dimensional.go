// Package dimensional ports the Rust crate ricemath-dimensional in this repository:
// dimensional analysis, exact dimension matrices, Buckingham pi groups, and named
// dimensionless numbers. Quantities use one coherent system of units, such as SI;
// the package defines no unit conversions or material properties.
package dimensional

// Version is the version of the Rust crate that this package ports.
const Version = "0.1.1"

// Float permits the two supported floating-point types and their named forms.
type Float interface {
	~float32 | ~float64
}
