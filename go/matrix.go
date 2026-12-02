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
	rows            [7][MaxVariables]Rational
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
	for i := range out.rows {
		for j := range out.rows[i] {
			out.rows[i][j] = RationalFromInt(0)
		}
	}
	for j, d := range vars {
		for i, e := range d.Exponents {
			out.rows[i][j] = RationalFromInt(int64(e))
		}
	}
	for column := range vars {
		if out.rank == 7 {
			break
		}
		if err := out.eliminate(column); err != nil {
			return Echelon{}, err
		}
	}
	return out, nil
}

func (e *Echelon) eliminate(column int) error {
	r, pivot := e.rank, e.rank
	for pivot < 7 && e.rows[pivot][column].IsZero() {
		pivot++
	}
	if pivot == 7 {
		return nil
	}
	e.rows[r], e.rows[pivot] = e.rows[pivot], e.rows[r]
	divisor := e.rows[r][column]
	for j, v := range e.rows[r] {
		value, err := v.CheckedDiv(divisor)
		if err != nil {
			return err
		}
		e.rows[r][j] = value
	}
	for i := range e.rows {
		if i == r || e.rows[i][column].IsZero() {
			continue
		}
		factor := e.rows[i][column]
		for j, v := range e.rows[i] {
			value, err := v.subMul(factor, e.rows[r][j])
			if err != nil {
				return err
			}
			e.rows[i][j] = value
		}
	}
	e.pivots[r] = column
	e.rank++
	return nil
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
	return e.rows[row][column]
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
		if !sum.IsInt64() {
			return Dimension{}, tooLarge()
		}
		value := sum.Int64()
		if value < math.MinInt32 || value > math.MaxInt32 {
			return Dimension{}, tooLarge()
		}
		out.Exponents[i] = int32(value)
	}
	return out, nil
}
