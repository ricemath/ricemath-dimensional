package dimensional

import "math"

// UnavailableError reports a result whose linear uncertainty cannot be supplied.
type UnavailableError struct {
	// Reason names the input when a slope is unavailable.
	Reason string
}

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// product is the shared definition of a monomial formula. Powers are twice the
// mathematical exponents, which allows Froude's half powers. Limits use 'P'
// (positive), 'N' (not negative), 'F' (free) or 'Z' (nonzero pole).
type product struct {
	names  []string
	powers []int
	limits string
}

// monomial scales each factor to avoid intermediate overflow, also for zero nominal inputs.
func monomial(values []float64, powers []int, coefficient float64) float64 {
	mantissa, exponent := coefficient, 0
	for i, value := range values {
		power := powers[i]
		if power == 0 {
			continue
		}
		if value == 0 && power > 0 {
			return 0
		}
		fraction, binary := math.Frexp(value)
		mantissa *= math.Pow(math.Abs(fraction), float64(power)/2)
		if value < 0 && power%4 != 0 {
			mantissa = -mantissa
		}
		var shift int
		mantissa, shift = math.Frexp(mantissa)
		exponent += binary*power + 2*shift
	}
	if exponent%2 != 0 {
		mantissa *= math.Sqrt2
	}
	half := exponent / 2
	if exponent%2 != 0 && exponent < 0 {
		half-- // floor division, as the Rust div_euclid
	}
	return math.Ldexp(mantissa, half)
}

// correlationFactor is a Cholesky factor with a roundoff allowance, so a singular
// positive semidefinite matrix is accepted. A nil matrix means independent inputs.
func correlationFactor[T Float](m [][]T, n int) ([][]float64, error) {
	bad := &BadCorrelationError{Reason: "must be finite, symmetric, unit diagonal and positive semidefinite"}
	if m != nil {
		if len(m) != n {
			return nil, bad
		}
		for _, row := range m {
			if len(row) != n {
				return nil, bad
			}
		}
	}
	a := make([][]float64, n)
	for i := range a {
		a[i] = make([]float64, n)
		for j := range a[i] {
			if m == nil {
				if i == j {
					a[i][j] = 1
				}
				continue
			}
			v := m[i][j]
			if !isFinite(v) || abs(v) > 1 || (i == j && v != 1) || v != m[j][i] {
				return nil, bad
			}
			a[i][j] = float64(v)
		}
	}
	const tol = 32 * 0x1p-52
	lower := make([][]float64, n)
	for i := range lower {
		lower[i] = make([]float64, n)
		for j := 0; j <= i; j++ {
			residual := a[i][j]
			for k := 0; k < j; k++ {
				residual -= lower[i][k] * lower[j][k]
			}
			pivot := lower[j][j]
			switch {
			case i == j:
				if residual < -tol {
					return nil, bad
				}
				lower[i][j] = math.Sqrt(math.Max(residual, 0))
			case pivot > 0:
				lower[i][j] = residual / pivot
			case math.Abs(residual) > tol:
				return nil, bad
			}
		}
	}
	return lower, nil
}

// evaluate propagates the deviations through the monomial. With full false the
// slope of an exact input is skipped and left zero.
func evaluate[T Float](p product, value T, values, deviations []T, correlation [][]T, full bool) Result[T] {
	fail := func(err error) Result[T] { return Result[T]{Err: err} }
	n := len(p.names)
	if len(values) != n || len(deviations) != n {
		return fail(&InvalidInputError{Name: "values", Reason: "must have one entry per input"})
	}
	lower, err := correlationFactor(correlation, n)
	if err != nil {
		return fail(err)
	}
	gradient := make([]T, n)
	weighted := make([]float64, n)
	wide := make([]float64, n)
	for i, v := range values {
		wide[i] = float64(v)
	}
	var warning *Warning
	for i, x := range wide {
		name := p.names[i]
		if err := checkStdDev(deviations[i], name); err != nil {
			return fail(err)
		}
		u := float64(deviations[i])
		near := u > 0 && math.Abs(x)/2 <= u
		if near && p.limits[i] == 'Z' {
			return fail(&UnavailableError{Reason: "dt: uncertainty crosses the excluded zero pole"})
		}
		if warning == nil && near && p.limits[i] != 'F' {
			warning = &Warning{Kind: "near_limit", Input: name}
		}
		if !full && u == 0 {
			continue
		}
		powers := append([]int(nil), p.powers...)
		coefficient := float64(powers[i]) / 2
		powers[i] -= 2
		slope := monomial(wide, powers, coefficient)
		gradient[i] = T(slope)
		if math.IsNaN(slope) || math.IsInf(slope, 0) || (full && !isFinite(gradient[i])) {
			return fail(&UnavailableError{Reason: name})
		}
		weighted[i] = slope * u
		if math.IsInf(weighted[i], 0) {
			return fail(&UnavailableError{Reason: "standard deviation exceeds the finite range"})
		}
	}
	scale := 0.0
	for _, w := range weighted {
		scale = math.Max(scale, math.Abs(w))
	}
	projections := make([]float64, n)
	for i, row := range lower {
		for j, c := range row {
			if scale > 0 {
				projections[j] += c * (weighted[i] / scale)
			}
		}
	}
	sd := 0.0
	for _, q := range projections {
		sd = math.Hypot(sd, q)
	}
	out := T(sd * scale)
	if !isFinite(out) {
		return fail(&UnavailableError{Reason: "standard deviation exceeds the finite range"})
	}
	return Result[T]{Value: value, StdDev: out, Gradient: gradient, Warning: warning}
}

// smoothU runs the plain call, then propagates independent deviations.
func smoothU[T Float](p product, plain func() (T, error), values, deviations []T) Result[T] {
	value, err := plain()
	if err != nil {
		return Result[T]{Err: err}
	}
	r := evaluate(p, value, values, deviations, nil, false)
	r.Gradient = nil
	return r
}

// smoothPropagate runs the plain call, then propagates correlated deviations and the full gradient.
func smoothPropagate[T Float](p product, plain func() (T, error), values, deviations []T, correlation [][]T) Result[T] {
	if len(values) != len(p.names) {
		return Result[T]{Err: &InvalidInputError{Name: "values", Reason: "must have one entry per input"}}
	}
	value, err := plain()
	if err != nil {
		return Result[T]{Err: err}
	}
	return evaluate(p, value, values, deviations, correlation, true)
}
