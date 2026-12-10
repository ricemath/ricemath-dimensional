package dimensional

// Version is the version of the Rust crate that this package ports.
const Version = "0.1.1"

// Float permits the two supported floating-point types and their named forms.
type Float interface {
	~float32 | ~float64
}
