package dimensional

import (
	"fmt"
	"math"
)

// Measured is a nominal value and its standard deviation, in the input's own
// units. A temperature difference keeps its difference units: the standard
// deviation is never offset or rescaled.
type Measured[T Float] struct {
	Value, StdDev T
}

// BadStdDevError reports a negative, infinite or NaN std_dev.
type BadStdDevError struct {
	// Input names the input, or is empty for a bare constructor call.
	Input string
}

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input " + e.Input + " is negative, infinite or NaN"
}

// BadCorrelationError reports an invalid correlation matrix.
type BadCorrelationError struct {
	Reason string
}

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// NewMeasured checks the standard deviation; the receiving function checks the value.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if err := checkStdDev(stdDev, ""); err != nil {
		return Measured[T]{}, err
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact marks an input as exact: its standard deviation is zero.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

func checkStdDev[T Float](s T, input string) error {
	if !isFinite(s) || s < 0 {
		return &BadStdDevError{Input: input}
	}
	return nil
}

// Warning classifies a successful result's warning.
type Warning struct {
	// Kind is "near_limit".
	Kind string
	// Input names the affected input.
	Input string
}

func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Result is a nominal result, its standard deviation and its full gradient.
// A failed calculation has a non-nil Err and zero other fields.
type Result[T Float] struct {
	Value, StdDev T
	// Gradient holds the partial derivatives in argument order, including exact inputs.
	Gradient []T
	Warning  *Warning
	Err      error
}

// String formats "value +/- std_dev", with the warning when present.
func (r Result[T]) String() string {
	if r.Err != nil {
		return "error: " + r.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	return s
}

// Range is the valid interval of an input. Open ends exclude the bound.
type Range struct {
	Lo, Hi         float64
	LoOpen, HiOpen bool
}

// Unbounded is the range of an input with no limit.
var Unbounded = Range{Lo: math.Inf(-1), Hi: math.Inf(1)}

func (r Range) contains(x float64) bool {
	if x < r.Lo || x > r.Hi || (r.LoOpen && x == r.Lo) || (r.HiOpen && x == r.Hi) {
		return false
	}
	return true
}

// Input is one measured input with its name and valid range.
type Input[T Float] struct {
	Name  string
	M     Measured[T]
	Range Range
}

// Propagate combines the gradient of a function at its nominal value with the
// input standard deviations. correlation is nil for independent inputs, else an
// n by n symmetric matrix with unit diagonal. The variance is the full double
// sum of gradient, standard deviation and correlation products.
// An out-of-range nominal input gives an InvalidInputError; an input whose
// two-standard-deviation interval leaves its range gives a near_limit Warning
// for the first such input and a nil Err.
func Propagate[T Float](value T, inputs []Input[T], gradient []T, correlation [][]T) Result[T] {
	fail := func(err error) Result[T] { return Result[T]{Err: err} }
	n := len(inputs)
	if len(gradient) != n {
		return fail(&InvalidInputError{Name: "gradient", Reason: "must have one entry per input"})
	}
	if err := checkCorrelation(correlation, n); err != nil {
		return fail(err)
	}
	var warning *Warning
	for _, in := range inputs {
		if err := checkStdDev(in.M.StdDev, in.Name); err != nil {
			return fail(err)
		}
		x := float64(in.M.Value)
		if !isFinite(in.M.Value) || !in.Range.contains(x) {
			return fail(&InvalidInputError{Name: in.Name, Reason: "is outside its valid range"})
		}
		u := float64(in.M.StdDev)
		if warning == nil && u > 0 && (x-2*u < in.Range.Lo || x+2*u > in.Range.Hi) {
			warning = &Warning{Kind: "near_limit", Input: in.Name}
		}
	}
	variance := 0.0
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			r := 0.0
			switch {
			case i == j:
				r = 1
			case correlation != nil:
				r = float64(correlation[i][j])
			}
			variance += float64(gradient[i]) * float64(inputs[i].M.StdDev) * r *
				float64(gradient[j]) * float64(inputs[j].M.StdDev)
		}
	}
	if variance < 0 {
		variance = 0
	}
	sd := T(math.Sqrt(variance))
	if !isFinite(sd) {
		return fail(&NoValueError{Reason: "standard deviation exceeds the finite range"})
	}
	return Result[T]{Value: value, StdDev: sd, Gradient: append([]T(nil), gradient...), Warning: warning}
}

func checkCorrelation[T Float](m [][]T, n int) error {
	if m == nil {
		return nil
	}
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	if len(m) != n {
		return bad("must be square with one row per input")
	}
	for i, row := range m {
		if len(row) != n {
			return bad("must be square with one row per input")
		}
		for j, v := range row {
			if !isFinite(v) || abs(v) > 1 || (i == j && v != 1) || v != m[j][i] {
				return bad("must be finite, symmetric with unit diagonal")
			}
		}
	}
	return nil
}
