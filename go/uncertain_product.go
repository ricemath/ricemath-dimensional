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
	if m != nil && len(m) != n {
		return nil, bad
	}
	a := make([][]float64, n)
	for i := range a {
		a[i] = make([]float64, n)
		if len(m) != 0 && len(m[i]) != n {
			return nil, bad
		}
		if m == nil {
			a[i][i] = 1
		}
		for j := 0; m != nil && j < n; j++ {
			if len(m[j]) != n || !isFinite(m[i][j]) || abs(m[i][j]) > 1 || (i == j && m[i][j] != 1) || m[i][j] != m[j][i] {
				return nil, bad
			}
			a[i][j] = float64(m[i][j])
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
			entry, ok := cholesky(residual, lower[j][j], i == j, tol)
			if !ok {
				return nil, bad
			}
			lower[i][j] = entry
		}
	}
	return lower, nil
}

// cholesky returns one factor entry; a zero pivot needs a zero residual.
func cholesky(residual, pivot float64, diagonal bool, tol float64) (float64, bool) {
	switch {
	case diagonal:
		return math.Sqrt(math.Max(residual, 0)), residual >= -tol
	case pivot > 0:
		return residual / pivot, true
	}
	return 0, math.Abs(residual) <= tol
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
	for i := range wide {
		w, err := inputSlope(p, i, wide, deviations[i], full)
		if err != nil {
			return fail(err)
		}
		if warning == nil {
			warning = w.warning
		}
		gradient[i], weighted[i] = T(w.slope), w.weight
		if full && !isFinite(gradient[i]) {
			return fail(&UnavailableError{Reason: p.names[i]})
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

// slopeOf is the slope and weighted deviation of one input, with its near_limit warning.
type slopeOf struct {
	slope, weight float64
	warning       *Warning
}

// inputSlope checks the deviation of input i and returns its slope, weight and warning.
func inputSlope[T Float](p product, i int, wide []float64, deviation T, full bool) (slopeOf, error) {
	name := p.names[i]
	if err := checkStdDev(deviation, name); err != nil {
		return slopeOf{}, err
	}
	u := float64(deviation)
	var out slopeOf
	if near := u > 0 && math.Abs(wide[i])/2 <= u; near && p.limits[i] == 'Z' {
		return slopeOf{}, &UnavailableError{Reason: "dt: uncertainty crosses the excluded zero pole"}
	} else if near && p.limits[i] != 'F' {
		out.warning = &Warning{Kind: "near_limit", Input: name}
	}
	if !full && u == 0 {
		return out, nil
	}
	powers := append([]int(nil), p.powers...)
	coefficient := float64(powers[i]) / 2
	powers[i] -= 2
	out.slope = monomial(wide, powers, coefficient)
	if math.IsNaN(out.slope) || math.IsInf(out.slope, 0) {
		return slopeOf{}, &UnavailableError{Reason: name}
	}
	out.weight = out.slope * u
	if math.IsInf(out.weight, 0) {
		return slopeOf{}, &UnavailableError{Reason: "standard deviation exceeds the finite range"}
	}
	return out, nil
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
