package dimensional

import "math"

// Abs and Frexp are exact, including float32; Ldexp rounds to the target type.
// Sqrt uses Go math rather than libm: float32 uses a float64 computation followed
// by conversion. These algorithms agree within the Rust fixture tolerances;
// no general bit-for-bit libm guarantee is made for the rounded operations.
func is32[T Float]() bool { return T(1)+T(1.0/(1<<24)) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](1.0 / (1 << 23))
	}
	return fromF64[T](1.0 / (1 << 52))
}
func fromF64[T Float](v float64) T { return T(v) }
func isFinite[T Float](x T) bool   { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func frexp[T Float](x T) (mantissa T, exponent int) {
	m, e := math.Frexp(float64(x))
	return T(m), e
}
func ldexp[T Float](x T, e int) T { return T(math.Ldexp(float64(x), e)) }

type rule uint8

const (
	positive rule = iota
	nonNegative
	finiteRule
)

func check[T Float](name string, v T, r rule) (T, error) {
	ok, reason := isFinite(v), "must be finite"
	switch r {
	case positive:
		ok = ok && v > 0
		reason = "must be finite and greater than 0"
	case nonNegative:
		ok = ok && v >= 0
		reason = "must be finite and not negative"
	case finiteRule:
	}
	if !ok {
		return 0, &InvalidInputError{Name: name, Reason: reason}
	}
	return v, nil
}

func finite[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}

func tooLarge() error {
	return &NoValueError{Reason: "an exact result does not fit in its integer type"}
}
