package dimensional

import (
	"math"
	"math/big"
	"slices"
)

// MaxVariables is the dimension matrix column limit, a unitless count of 16.
const MaxVariables = 16

// MaxExponent is the maximum absolute input exponent, a unitless bound of 16.
const MaxExponent = 16

func checkVariables(vars []Dimension) error {
	if len(vars) == 0 || len(vars) > MaxVariables {
		return &InvalidInputError{Name: "vars", Reason: "must hold 1 to 16 variables"}
	}
	for _, d := range vars {
		for _, e := range d.Exponents {
			if e < -MaxExponent || e > MaxExponent {
				return &InvalidInputError{Name: "vars", Reason: "an exponent is larger than 16 in magnitude"}
			}
		}
	}
	return nil
}

// Echelon holds the exact reduced row echelon form of the 7-by-n dimension
// matrix. Entries and pivot indices are unitless; construct with NewEchelon.
type Echelon struct {
	rows            [7][MaxVariables]big.Rat
	pivots          [7]int
	rank, variables int
}

// NewEchelon computes RREF(vars) by Gauss-Jordan elimination in column order.
// Entries are unitless. ErrInvalidInput (vars) means the count is outside 1..16
// or an exponent exceeds 16 in magnitude; exact elimination cannot overflow.
func NewEchelon(vars []Dimension) (Echelon, error) {
	if err := checkVariables(vars); err != nil {
		return Echelon{}, err
	}
	out := Echelon{variables: len(vars)}
	for j, d := range vars {
		for i, e := range d.Exponents {
			out.rows[i][j].SetInt64(int64(e))
		}
	}
	for column := 0; column < len(vars) && out.rank < 7; column++ {
		out.eliminate(column)
	}
	return out, nil
}

// Input bounds keep every reduced numerator and denominator below 2^38.
func (e *Echelon) eliminate(column int) {
	r, pivot := e.rank, e.rank
	for pivot < 7 && e.rows[pivot][column].Sign() == 0 {
		pivot++
	}
	if pivot == 7 {
		return
	}
	e.rows[r], e.rows[pivot] = e.rows[pivot], e.rows[r]
	divisor := new(big.Rat).Set(&e.rows[r][column])
	for j := range e.rows[r] {
		e.rows[r][j].Quo(&e.rows[r][j], divisor)
	}
	for i := range e.rows {
		if i == r {
			continue
		}
		factor := new(big.Rat).Set(&e.rows[i][column])
		for j := range e.rows[i] {
			term := new(big.Rat).Mul(factor, &e.rows[r][j])
			e.rows[i][j].Sub(&e.rows[i][j], term)
		}
	}
	e.pivots[r] = column
	e.rank++
}

// Rank returns the unitless pivot count of this matrix; it cannot fail.
func (e Echelon) Rank() int { return e.rank }

// Variables returns the unitless column count n; it cannot fail.
func (e Echelon) Variables() int { return e.variables }

// Pivots returns the first independent column indices in increasing order.
// These unitless indices are a copy; the method cannot fail.
func (e Echelon) Pivots() []int { return slices.Clone(e.pivots[:e.rank]) }

// Entry returns the unitless RREF coefficient at row, column, or zero outside
// the matrix storage (7 rows and 16 columns); it cannot fail.
func (e Echelon) Entry(row, column int) Rational {
	if row < 0 || row >= 7 || column < 0 || column >= MaxVariables {
		return RationalFromInt(0)
	}
	v := &e.rows[row][column]
	return Rational{num: v.Num().Int64(), den: v.Denom().Int64()}
}

// Rank computes the unitless number of independent columns of vars.
// ErrInvalidInput (vars) means the count is outside 1..16 or |exponent| > 16.
func Rank(vars []Dimension) (int, error) {
	e, err := NewEchelon(vars)
	return e.Rank(), err
}

// ProductDimension returns prod(vars[j]^exponents[j]) by exact exponent sums.
// The result describes units; powers are unitless. ErrInvalidInput names vars
// for its matrix rule, then exponents for a length mismatch. ErrNoValue means
// a final exponent exceeds int32; intermediate cancellation is exact.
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
		if !sum.IsInt64() || sum.Int64() < math.MinInt32 || sum.Int64() > math.MaxInt32 {
			return Dimension{}, tooLarge()
		}
		out.Exponents[i] = int32(sum.Int64())
	}
	return out, nil
}
