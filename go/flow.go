package dimensional

// flowForce checks every input before evaluating the scaled factors in their listed order.
func flowForce[T Float](values []T, names []string, rules []rule, num, den []T, root bool) (T, error) {
	for i, value := range values {
		if _, err := check(names[i], value, rules[i]); err != nil {
			return 0, err
		}
	}
	if root {
		return sqrtRatio(num, den)
	}
	return ratio(num, den)
}

// Reynolds computes dimensionless Re = rho v l / mu; SI units: rho kg/m³, v m/s, l m, mu Pa s.
// ErrInvalidInput names the first nonfinite input or bound violation (rho, l, mu <= 0; v < 0). ErrNoValue means the result overflows the chosen float type.
func Reynolds[T Float](rho, v, l, mu T) (T, error) {
	return flowForce([]T{rho, v, l, mu}, []string{"rho", "v", "l", "mu"}, []rule{positive, nonNegative, positive, positive}, []T{rho, v, l}, []T{mu}, false)
}

// ReynoldsKinematic computes dimensionless Re = v l / nu; SI units: v m/s, l m, nu m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (l, nu <= 0; v < 0). ErrNoValue means the result overflows the chosen float type.
func ReynoldsKinematic[T Float](v, l, nu T) (T, error) {
	return flowForce([]T{v, l, nu}, []string{"v", "l", "nu"}, []rule{nonNegative, positive, positive}, []T{v, l}, []T{nu}, false)
}

// Mach computes dimensionless Ma = v / c; SI units: v and c m/s.
// ErrInvalidInput names the first nonfinite input or bound violation (c <= 0; v < 0). ErrNoValue means the result overflows the chosen float type.
func Mach[T Float](v, c T) (T, error) {
	return flowForce([]T{v, c}, []string{"v", "c"}, []rule{nonNegative, positive}, []T{v}, []T{c}, false)
}

// Froude computes dimensionless Fr = v / sqrt(g l); SI units: v m/s, g m/s², l m.
// ErrInvalidInput names the first nonfinite input or bound violation (g, l <= 0; v < 0). ErrNoValue means the result overflows the chosen float type.
func Froude[T Float](v, g, l T) (T, error) {
	return flowForce([]T{v, g, l}, []string{"v", "g", "l"}, []rule{nonNegative, positive, positive}, []T{v, v}, []T{g, l}, true)
}

// Euler computes dimensionless Eu = dp / (rho v²); SI units: dp Pa, rho kg/m³, v m/s.
// ErrInvalidInput names the first nonfinite input or bound violation (rho, v <= 0). ErrNoValue means the result overflows the chosen float type.
func Euler[T Float](dp, rho, v T) (T, error) {
	return flowForce([]T{dp, rho, v}, []string{"dp", "rho", "v"}, []rule{finiteRule, positive, positive}, []T{dp}, []T{rho, v, v}, false)
}

// Uncertainty forms (U and Propagate) share the engine in uncertain_product.go.

var reynoldsProduct = product{names: []string{"rho", "v", "l", "mu"}, powers: []int{2, 2, 2, -2}, limits: "PNPP"}

// ReynoldsU propagates independent input standard deviations through Reynolds; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func ReynoldsU[T Float](rho, v, l, mu Measured[T]) Result[T] {
	vs := []T{rho.Value, v.Value, l.Value, mu.Value}
	return smoothU(reynoldsProduct, func() (T, error) { return Reynolds(vs[0], vs[1], vs[2], vs[3]) }, vs, []T{rho.StdDev, v.StdDev, l.StdDev, mu.StdDev})
}

// ReynoldsPropagate propagates correlated deviations through Reynolds; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func ReynoldsPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(reynoldsProduct, func() (T, error) { return Reynolds(values[0], values[1], values[2], values[3]) }, values, stdDev, correlation)
}

var reynoldsKinematicProduct = product{names: []string{"v", "l", "nu"}, powers: []int{2, 2, -2}, limits: "NPP"}

// ReynoldsKinematicU propagates independent input standard deviations through ReynoldsKinematic; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func ReynoldsKinematicU[T Float](v, l, nu Measured[T]) Result[T] {
	vs := []T{v.Value, l.Value, nu.Value}
	return smoothU(reynoldsKinematicProduct, func() (T, error) { return ReynoldsKinematic(vs[0], vs[1], vs[2]) }, vs, []T{v.StdDev, l.StdDev, nu.StdDev})
}

// ReynoldsKinematicPropagate propagates correlated deviations through ReynoldsKinematic; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func ReynoldsKinematicPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(reynoldsKinematicProduct, func() (T, error) { return ReynoldsKinematic(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var machProduct = product{names: []string{"v", "c"}, powers: []int{2, -2}, limits: "NP"}

// MachU propagates independent input standard deviations through Mach; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func MachU[T Float](v, c Measured[T]) Result[T] {
	vs := []T{v.Value, c.Value}
	return smoothU(machProduct, func() (T, error) { return Mach(vs[0], vs[1]) }, vs, []T{v.StdDev, c.StdDev})
}

// MachPropagate propagates correlated deviations through Mach; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func MachPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(machProduct, func() (T, error) { return Mach(values[0], values[1]) }, values, stdDev, correlation)
}

var froudeProduct = product{names: []string{"v", "g", "l"}, powers: []int{2, -1, -1}, limits: "NPP"}

// FroudeU propagates independent input standard deviations through Froude; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func FroudeU[T Float](v, g, l Measured[T]) Result[T] {
	vs := []T{v.Value, g.Value, l.Value}
	return smoothU(froudeProduct, func() (T, error) { return Froude(vs[0], vs[1], vs[2]) }, vs, []T{v.StdDev, g.StdDev, l.StdDev})
}

// FroudePropagate propagates correlated deviations through Froude; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func FroudePropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(froudeProduct, func() (T, error) { return Froude(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var eulerProduct = product{names: []string{"dp", "rho", "v"}, powers: []int{2, -2, -4}, limits: "FPP"}

// EulerU propagates independent input standard deviations through Euler; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func EulerU[T Float](dp, rho, v Measured[T]) Result[T] {
	vs := []T{dp.Value, rho.Value, v.Value}
	return smoothU(eulerProduct, func() (T, error) { return Euler(vs[0], vs[1], vs[2]) }, vs, []T{dp.StdDev, rho.StdDev, v.StdDev})
}

// EulerPropagate propagates correlated deviations through Euler; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func EulerPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(eulerProduct, func() (T, error) { return Euler(values[0], values[1], values[2]) }, values, stdDev, correlation)
}
