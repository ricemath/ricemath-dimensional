package dimensional

import "math"

func saturateExponent(e int64) int {
	return int(max(int64(math.MinInt32), min(int64(math.MaxInt32), e)))
}

// scaled preserves a binary mantissa and exponent, rounding once per factor.
func scaled[T Float](num, den []T) (mantissa T, exponent int) {
	m, e := T(1), 0
	for _, x := range num {
		fx, ex := frexp(x)
		mm, em := frexp(T(m * fx))
		m = mm
		e = saturateExponent(int64(saturateExponent(int64(e)+int64(ex))) + int64(em))
	}
	for _, x := range den {
		fx, ex := frexp(x)
		mm, em := frexp(T(m / fx))
		m = mm
		e = saturateExponent(int64(saturateExponent(int64(e)+int64(em))) - int64(ex))
	}
	return m, e
}

func ratio[T Float](num, den []T) (T, error) { m, e := scaled(num, den); return finite(ldexp(m, e)) }

func sqrtRatio[T Float](num, den []T) (T, error) {
	m, e := scaled(num, den)
	if e%2 != 0 {
		m = T(m * 2)
		e--
	}
	return finite(ldexp(sqrt(m), e/2))
}
