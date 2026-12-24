package dimensional

// Uncertainty forms of eckert, hartmann and thiele_modulus, the last in-scope functions; they share the engine in uncertain_product.go.

var eckertProduct = product{names: []string{"v", "cp", "dt"}, powers: []int{4, -2, -2}, limits: "NPZ"}

// EckertU propagates independent input standard deviations through Eckert; one Measured per input in plain-call order.
// The nominal value is the plain result; a two-sigma interval that reaches dt = 0 is an UnavailableError, as in Rust.
func EckertU[T Float](v, cp, dt Measured[T]) Result[T] {
	vs := []T{v.Value, cp.Value, dt.Value}
	return smoothU(eckertProduct, func() (T, error) { return Eckert(vs[0], vs[1], vs[2]) }, vs, []T{v.StdDev, cp.StdDev, dt.StdDev})
}

// EckertPropagate propagates correlated deviations through Eckert; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func EckertPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(eckertProduct, func() (T, error) { return Eckert(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var hartmannProduct = product{names: []string{"b", "l", "sigma_e", "mu"}, powers: []int{2, 2, 1, -1}, limits: "NPNP"}

// HartmannU propagates independent input standard deviations through Hartmann; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func HartmannU[T Float](b, l, sigmaE, mu Measured[T]) Result[T] {
	vs := []T{b.Value, l.Value, sigmaE.Value, mu.Value}
	return smoothU(hartmannProduct, func() (T, error) { return Hartmann(vs[0], vs[1], vs[2], vs[3]) }, vs, []T{b.StdDev, l.StdDev, sigmaE.StdDev, mu.StdDev})
}

// HartmannPropagate propagates correlated deviations through Hartmann; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func HartmannPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(hartmannProduct, func() (T, error) { return Hartmann(values[0], values[1], values[2], values[3]) }, values, stdDev, correlation)
}

var thieleModulusProduct = product{names: []string{"l", "k", "d"}, powers: []int{2, 1, -1}, limits: "NNP"}

// ThieleModulusU propagates independent input standard deviations through ThieleModulus; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func ThieleModulusU[T Float](l, k, d Measured[T]) Result[T] {
	vs := []T{l.Value, k.Value, d.Value}
	return smoothU(thieleModulusProduct, func() (T, error) { return ThieleModulus(vs[0], vs[1], vs[2]) }, vs, []T{l.StdDev, k.StdDev, d.StdDev})
}

// ThieleModulusPropagate propagates correlated deviations through ThieleModulus; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func ThieleModulusPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(thieleModulusProduct, func() (T, error) { return ThieleModulus(values[0], values[1], values[2]) }, values, stdDev, correlation)
}
