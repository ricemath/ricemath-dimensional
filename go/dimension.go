package dimensional

import "math"

// Dimension represents M^e0 L^e1 T^e2 I^e3 Θ^e4 N^e5 J^e6; exponents have no units.
// Its zero value is dimensionless; every int32 exponent is valid.
type Dimension struct {
	// Exponents are powers of mass, length, time, current, temperature, amount,
	// and luminous intensity, in that order; they carry no measurement units.
	Exponents [7]int32
}

// NewDimension constructs M^m L^l T^t I^i Θ^theta N^n J^j; exponents are
// dimensionless integers. All int32 values are valid; it cannot fail.
func NewDimension(m, l, t, i, theta, n, j int32) Dimension {
	return Dimension{Exponents: [7]int32{m, l, t, i, theta, n, j}}
}

// IsDimensionless reports whether all unitless exponents are zero; it cannot fail.
func (d Dimension) IsDimensionless() bool { return d == (Dimension{}) }

// Product adds unitless exponents for d*other; ErrNoValue means an int32 overflow.
func (d Dimension) Product(other Dimension) (Dimension, error) {
	return d.zipWith(other, func(a, b int64) int64 { return a + b })
}

// Quotient subtracts unitless exponents for d/other; ErrNoValue means an int32 overflow.
func (d Dimension) Quotient(other Dimension) (Dimension, error) {
	return d.zipWith(other, func(a, b int64) int64 { return a - b })
}

// Power multiplies unitless exponents by k for d^k; ErrNoValue means an int32 overflow.
func (d Dimension) Power(k int32) (Dimension, error) {
	return d.zipWith(Dimension{}, func(a, _ int64) int64 { return a * int64(k) })
}

func (d Dimension) zipWith(other Dimension, f func(int64, int64) int64) (Dimension, error) {
	var out Dimension
	for i, a := range d.Exponents {
		v := f(int64(a), int64(other.Exponents[i]))
		if v < math.MinInt32 || v > math.MaxInt32 {
			return Dimension{}, tooLarge()
		}
		out.Exponents[i] = int32(v)
	}
	return out, nil
}
