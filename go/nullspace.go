package dimensional

import (
	"math"
	"math/big"
	"slices"
)

// NullspaceBasis writes primitive unitless vectors v with vars*v=0, positive at each free column.
// ErrInvalidInput checks vars then out (needs n-rank rows of 16 entries).
// Used rows get 16 entries; tails stay intact. Integer overflow gives ErrNoValue.
func NullspaceBasis(vars []Dimension, out [][]int64) (int, error) {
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
	var out [MaxVariables]int64
	values := make([]Rational, e.rank+1)
	values[e.rank] = RationalFromInt(1)
	multiple := int64(1)
	for row := range e.rank {
		v := e.Entry(row, free)
		values[row] = Rational{num: -v.Numer(), den: v.Denom()}
		var err error
		multiple, err = checkedLCM(multiple, v.Denom())
		if err != nil {
			return out, err
		}
	}
	divisor := int64(0)
	for i, v := range values {
		n := new(big.Int).Mul(big.NewInt(v.Numer()), big.NewInt(multiple/v.Denom()))
		if !n.IsInt64() {
			return out, tooLarge()
		}
		column := free
		if i < e.rank {
			column = e.pivots[i]
		}
		out[column] = n.Int64()
		var err error
		divisor, err = checkedGCD(divisor, out[column])
		if err != nil {
			return out, err
		}
	}
	for i := range out {
		out[i] /= divisor
	}
	return out, nil
}

func checkedGCD(a, b int64) (int64, error) {
	if a == math.MinInt64 || b == math.MinInt64 {
		return 0, tooLarge()
	}
	return new(big.Int).GCD(nil, nil, big.NewInt(a), big.NewInt(b)).Int64(), nil
}

func checkedLCM(a, b int64) (int64, error) {
	if a == 0 || b == 0 {
		return 0, nil
	}
	divisor, err := checkedGCD(a, b)
	if err != nil {
		return 0, err
	}
	value := new(big.Int).Mul(big.NewInt(a/divisor), big.NewInt(b))
	value.Abs(value)
	if !value.IsInt64() {
		return 0, tooLarge()
	}
	return value.Int64(), nil
}
