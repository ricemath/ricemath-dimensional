package dimensional

func convection[T Float](num, den, values []T, names []string, rules []rule, nonzero bool) (T, error) {
	for i, v := range values {
		if _, e := check(names[i], v, rules[i]); e != nil {
			return 0, e
		}
	}
	if nonzero && abs(values[2]) <= 0 {
		return 0, &InvalidInputError{Name: "dt", Reason: "must not be 0"}
	}
	return ratio(num, den)
}

// Grashof computes dimensionless Gr = g beta dt l^3 / nu^2. SI: g m/s², beta K⁻¹, dt K, l m, nu m²/s. ErrInvalidInput: first nonfinite input or nonpositive g, l, nu. ErrNoValue: overflow.
func Grashof[T Float](g, beta, dt, l, nu T) (T, error) {
	return convection([]T{g, beta, dt, l, l, l}, []T{nu, nu}, []T{g, beta, dt, l, nu}, []string{"g", "beta", "dt", "l", "nu"}, []rule{positive, finiteRule, finiteRule, positive, positive}, false)
}

// Rayleigh computes dimensionless Ra = g beta dt l^3 / (nu alpha). SI: g m/s², beta K⁻¹, dt K, l m, nu and alpha m²/s. ErrInvalidInput: first nonfinite input or nonpositive g, l, nu, alpha. ErrNoValue: overflow.
func Rayleigh[T Float](g, beta, dt, l, nu, alpha T) (T, error) {
	return convection([]T{g, beta, dt, l, l, l}, []T{nu, alpha}, []T{g, beta, dt, l, nu, alpha}, []string{"g", "beta", "dt", "l", "nu", "alpha"}, []rule{positive, finiteRule, finiteRule, positive, positive, positive}, false)
}

// Richardson computes dimensionless Ri = g beta dt l / v^2. SI: g m/s², beta K⁻¹, dt K, l m, v m/s. ErrInvalidInput: first nonfinite input or nonpositive g, l, v. ErrNoValue: overflow.
func Richardson[T Float](g, beta, dt, l, v T) (T, error) {
	return convection([]T{g, beta, dt, l}, []T{v, v}, []T{g, beta, dt, l, v}, []string{"g", "beta", "dt", "l", "v"}, []rule{positive, finiteRule, finiteRule, positive, positive}, false)
}

// Eckert computes dimensionless Ec = v^2 / (cp dt). SI: v m/s, cp J/(kg K), dt K (a temperature difference). ErrInvalidInput: first nonfinite input, v < 0, cp <= 0, or dt = 0; ErrNoValue: overflow.
func Eckert[T Float](v, cp, dt T) (T, error) {
	return convection([]T{v, v}, []T{cp, dt}, []T{v, cp, dt}, []string{"v", "cp", "dt"}, []rule{nonNegative, positive, finiteRule}, true)
}

// Uncertainty forms (U and Propagate) share the engine in uncertain_product.go.

var grashofProduct = product{names: []string{"g", "beta", "dt", "l", "nu"}, powers: []int{2, 2, 2, 6, -4}, limits: "PFFPP"}

// GrashofU propagates independent input standard deviations through Grashof; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func GrashofU[T Float](g, beta, dt, l, nu Measured[T]) Result[T] {
	vs := []T{g.Value, beta.Value, dt.Value, l.Value, nu.Value}
	return smoothU(grashofProduct, func() (T, error) { return Grashof(vs[0], vs[1], vs[2], vs[3], vs[4]) }, vs, []T{g.StdDev, beta.StdDev, dt.StdDev, l.StdDev, nu.StdDev})
}

// GrashofPropagate propagates correlated deviations through Grashof; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func GrashofPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(grashofProduct, func() (T, error) { return Grashof(values[0], values[1], values[2], values[3], values[4]) }, values, stdDev, correlation)
}

var rayleighProduct = product{names: []string{"g", "beta", "dt", "l", "nu", "alpha"}, powers: []int{2, 2, 2, 6, -2, -2}, limits: "PFFPPP"}

// RayleighU propagates independent input standard deviations through Rayleigh; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func RayleighU[T Float](g, beta, dt, l, nu, alpha Measured[T]) Result[T] {
	vs := []T{g.Value, beta.Value, dt.Value, l.Value, nu.Value, alpha.Value}
	return smoothU(rayleighProduct, func() (T, error) { return Rayleigh(vs[0], vs[1], vs[2], vs[3], vs[4], vs[5]) }, vs, []T{g.StdDev, beta.StdDev, dt.StdDev, l.StdDev, nu.StdDev, alpha.StdDev})
}

// RayleighPropagate propagates correlated deviations through Rayleigh; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func RayleighPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(rayleighProduct, func() (T, error) { return Rayleigh(values[0], values[1], values[2], values[3], values[4], values[5]) }, values, stdDev, correlation)
}

var richardsonProduct = product{names: []string{"g", "beta", "dt", "l", "v"}, powers: []int{2, 2, 2, 2, -4}, limits: "PFFPP"}

// RichardsonU propagates independent input standard deviations through Richardson; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func RichardsonU[T Float](g, beta, dt, l, v Measured[T]) Result[T] {
	vs := []T{g.Value, beta.Value, dt.Value, l.Value, v.Value}
	return smoothU(richardsonProduct, func() (T, error) { return Richardson(vs[0], vs[1], vs[2], vs[3], vs[4]) }, vs, []T{g.StdDev, beta.StdDev, dt.StdDev, l.StdDev, v.StdDev})
}

// RichardsonPropagate propagates correlated deviations through Richardson; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func RichardsonPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(richardsonProduct, func() (T, error) { return Richardson(values[0], values[1], values[2], values[3], values[4]) }, values, stdDev, correlation)
}
