package dimensional

import (
	"math"
	"math/big"
	"slices"
)

// MaxVariables is the unitless column count limit.
const MaxVariables = 16

// MaxExponent is the unitless input exponent magnitude limit.
const MaxExponent = 16

func checkVariables(vars []Dimension) error {
	if len(vars) == 0 || len(vars) > MaxVariables {
		return &InvalidInputError{Name: "vars", Reason: "must hold 1 to 16 variables"}
	}
	for _, d := range vars {
		if slices.Min(d.Exponents[:]) < -MaxExponent || slices.Max(d.Exponents[:]) > MaxExponent {
			return &InvalidInputError{Name: "vars", Reason: "an exponent is larger than 16 in magnitude"}
		}
	}
	return nil
}

// Echelon holds the unitless exact RREF of the 7-by-n dimension matrix.
type Echelon struct {
	*echelonData
	rank, variables int
}

// The matrix and pivots are initialized once and remain immutable after construction.
type echelonData struct {
	rows   [7][MaxVariables]big.Rat
	pivots [7]int
}

// NewEchelon computes unitless RREF(vars); ErrInvalidInput names vars for count outside 1..16 or |exponent| > 16.
func NewEchelon(vars []Dimension) (Echelon, error) {
	if err := checkVariables(vars); err != nil {
		return Echelon{}, err
	}
	out := Echelon{echelonData: new(echelonData), variables: len(vars)}
	for j, d := range vars {
		for i, e := range d.Exponents {
			out.rows[i][j].SetInt64(int64(e))
		}
	}
	for column := 0; column < len(vars) && out.rank < 7; column++ {
		r, pivot := out.rank, out.rank
		for pivot < 7 && out.rows[pivot][column].Sign() == 0 {
			pivot++
		}
		if pivot == 7 {
			continue
		}
		out.rows[r], out.rows[pivot] = out.rows[pivot], out.rows[r]
		divisor := new(big.Rat).Set(&out.rows[r][column])
		for j := range out.rows[r] {
			out.rows[r][j].Quo(&out.rows[r][j], divisor)
		}
		for i := range out.rows {
			if i == r {
				continue
			}
			factor := new(big.Rat).Set(&out.rows[i][column])
			for j := range out.rows[i] {
				term := new(big.Rat).Mul(factor, &out.rows[r][j])
				out.rows[i][j].Sub(&out.rows[i][j], term)
			}
		}
		out.pivots[r] = column
		out.rank++
	}
	return out, nil
}

// Rank returns the unitless pivot count of this matrix; it cannot fail.
func (e Echelon) Rank() int { return e.rank }

// Variables returns the unitless column count n; it cannot fail.
func (e Echelon) Variables() int { return e.variables }

// Pivots copies the increasing unitless independent column indices; it cannot fail.
func (e Echelon) Pivots() []int {
	if e.echelonData == nil {
		return []int{}
	}
	return slices.Clone(e.pivots[:e.rank])
}

// Entry returns a unitless RREF coefficient, or zero outside 7-by-16 storage; it cannot fail.
func (e Echelon) Entry(row, column int) Rational {
	if e.echelonData == nil || row < 0 || row >= 7 || column < 0 || column >= MaxVariables {
		return RationalFromInt(0)
	}
	v := &e.rows[row][column]
	return Rational{num: v.Num().Int64(), den: v.Denom().Int64()}
}

// Rank counts independent columns (unitless); ErrInvalidInput names vars for the matrix rule.
func Rank(vars []Dimension) (int, error) {
	e, err := NewEchelon(vars)
	return e.Rank(), err
}

// ProductDimension computes units prod(vars[j]^exponents[j]); ErrInvalidInput checks vars then exponent count; overflow gives ErrNoValue.
func ProductDimension(vars []Dimension, exponents []int64) (Dimension, error) {
	if err := checkVariables(vars); err != nil {
		return Dimension{}, err
	}
	if len(exponents) != len(vars) {
		return Dimension{}, &InvalidInputError{Name: "exponents", Reason: "must have one exponent per variable"}
	}
	var out Dimension
	for i := range out.Exponents {
		sum := new(big.Int)
		for j, d := range vars {
			term := new(big.Int).Mul(big.NewInt(exponents[j]), big.NewInt(int64(d.Exponents[i])))
			sum.Add(sum, term)
		}
		value := sum.Int64()
		if !sum.IsInt64() || value < math.MinInt32 || value > math.MaxInt32 {
			return Dimension{}, tooLarge()
		}
		out.Exponents[i] = int32(value)
	}
	return out, nil
}
