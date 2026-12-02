package dimensional

import (
	"math"
	"slices"
)

// NullspaceBasis writes primitive integer vectors v satisfying vars*v=0, one
// per free column in order, with positive free entry. Powers are unitless.
// ErrInvalidInput names vars for its matrix rule, then out if too few rows or
// a used row holds fewer than 16 entries. Each used row's first 16 entries are
// overwritten, including zero padding; remaining rows and entries stay intact.
// ErrNoValue means checked integer normalization overflowed.
func NullspaceBasis(vars []Dimension, out [][]int64) (int, error) {
	if err := checkVariables(vars); err != nil {
		return 0, err
	}
	e, err := NewEchelon(vars)
	if err != nil {
		return 0, err
	}
	count := len(vars) - e.rank
	if len(out) < count {
		return 0, &InvalidInputError{Name: "out", Reason: "must hold vars.len() - rank vectors"}
	}
	for _, row := range out[:count] {
		if len(row) < MaxVariables {
			return 0, &InvalidInputError{Name: "out", Reason: "each vector must hold 16 entries"}
		}
	}
	written := 0
	for column := range vars {
		if slices.Contains(e.pivots[:e.rank], column) {
			continue
		}
		vector, err := primitiveForColumn(e, column)
		if err != nil {
			return 0, err
		}
		copy(out[written], vector[:])
		written++
	}
	return count, nil
}

func primitiveForColumn(e Echelon, free int) ([MaxVariables]int64, error) {
	var values [MaxVariables]Rational
	for i := range values {
		values[i] = RationalFromInt(0)
	}
	values[free] = RationalFromInt(1)
	for row, pivot := range e.pivots[:e.rank] {
		v, err := e.Entry(row, free).CheckedNeg()
		if err != nil {
			return [MaxVariables]int64{}, err
		}
		values[pivot] = v
	}
	return primitiveIntegers(values, e.variables)
}

func primitiveIntegers(values [MaxVariables]Rational, width int) ([MaxVariables]int64, error) {
	var out [MaxVariables]int64
	multiple := int64(1)
	for _, v := range values[:width] {
		value, err := checkedLCM(multiple, v.Denom())
		if err != nil {
			return out, err
		}
		multiple = value
	}
	divisor := int64(0)
	for i, v := range values[:width] {
		factor := multiple / v.Denom()
		n := v.Numer()
		if n > math.MaxInt64/factor || n < math.MinInt64/factor {
			return out, tooLarge()
		}
		out[i] = n * factor
		value, err := checkedGCD(divisor, out[i])
		if err != nil {
			return out, err
		}
		divisor = value
	}
	if divisor == 0 {
		return out, tooLarge()
	}
	for i := range width {
		out[i] /= divisor
	}
	return out, nil
}

func checkedGCD(a, b int64) (int64, error) {
	if a == math.MinInt64 || b == math.MinInt64 {
		return 0, tooLarge()
	}
	if a < 0 {
		a = -a
	}
	if b < 0 {
		b = -b
	}
	for b != 0 {
		a, b = b, a%b
	}
	return a, nil
}

func checkedLCM(a, b int64) (int64, error) {
	if a == 0 || b == 0 {
		return 0, nil
	}
	divisor, err := checkedGCD(a, b)
	if err != nil {
		return 0, err
	}
	if a < 0 {
		a = -a
	}
	if b < 0 {
		b = -b
	}
	left := a / divisor
	if left > math.MaxInt64/b {
		return 0, tooLarge()
	}
	return left * b, nil
}
