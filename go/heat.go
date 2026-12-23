package dimensional

// Prandtl computes dimensionless Pr = cp mu / k; SI units: cp J/(kg K), mu Pa s, k W/(m K).
// ErrInvalidInput names the first nonfinite input or bound violation (cp, mu, k <= 0). ErrNoValue means the result overflows the chosen float type.
func Prandtl[T Float](cp, mu, k T) (T, error) {
	return flowForce([]T{cp, mu, k}, []string{"cp", "mu", "k"}, []rule{positive, positive, positive}, []T{cp, mu}, []T{k}, false)
}

// Nusselt computes dimensionless Nu = h l / k; SI units: h W/(m² K), l m, k W/(m K).
// ErrInvalidInput names the first nonfinite input or bound violation (l, k <= 0; h < 0). ErrNoValue means the result overflows the chosen float type.
func Nusselt[T Float](h, l, k T) (T, error) {
	return flowForce([]T{h, l, k}, []string{"h", "l", "k"}, []rule{nonNegative, positive, positive}, []T{h, l}, []T{k}, false)
}

// Biot computes dimensionless Bi = h l / k; SI units: h W/(m² K), l m, k W/(m K).
// ErrInvalidInput names the first nonfinite input or bound violation (l, k <= 0; h < 0). ErrNoValue means the result overflows the chosen float type.
func Biot[T Float](h, l, k T) (T, error) {
	return flowForce([]T{h, l, k}, []string{"h", "l", "k"}, []rule{nonNegative, positive, positive}, []T{h, l}, []T{k}, false)
}

// Peclet computes dimensionless Pe = v l / alpha; SI units: v m/s, l m, alpha m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (l, alpha <= 0; v < 0). ErrNoValue means the result overflows the chosen float type.
func Peclet[T Float](v, l, alpha T) (T, error) {
	return flowForce([]T{v, l, alpha}, []string{"v", "l", "alpha"}, []rule{nonNegative, positive, positive}, []T{v, l}, []T{alpha}, false)
}

// Stanton computes dimensionless St = h / (rho v cp); SI units: h W/(m² K), rho kg/m³, v m/s, cp J/(kg K).
// ErrInvalidInput names the first nonfinite input or bound violation (rho, v, cp <= 0; h < 0). ErrNoValue means the result overflows the chosen float type.
func Stanton[T Float](h, rho, v, cp T) (T, error) {
	return flowForce([]T{h, rho, v, cp}, []string{"h", "rho", "v", "cp"}, []rule{nonNegative, positive, positive, positive}, []T{h}, []T{rho, v, cp}, false)
}

// Fourier computes dimensionless Fo = alpha t / l²; SI units: alpha m²/s, t s, l m.
// ErrInvalidInput names the first nonfinite input or bound violation (alpha, l <= 0; t < 0). ErrNoValue means the result overflows the chosen float type.
func Fourier[T Float](alpha, t, l T) (T, error) {
	return flowForce([]T{alpha, t, l}, []string{"alpha", "t", "l"}, []rule{positive, nonNegative, positive}, []T{alpha, t}, []T{l, l}, false)
}

// Jakob computes dimensionless Ja = cp dt / h_fg; SI units: cp J/(kg K), dt K, h_fg J/kg.
// ErrInvalidInput names the first nonfinite input or bound violation (cp, h_fg <= 0; dt not finite). ErrNoValue means the result overflows the chosen float type.
func Jakob[T Float](cp, dt, hFg T) (T, error) {
	return flowForce([]T{cp, dt, hFg}, []string{"cp", "dt", "h_fg"}, []rule{positive, finiteRule, positive}, []T{cp, dt}, []T{hFg}, false)
}

// Stefan computes dimensionless Ste = cp dt / l_f; SI units: cp J/(kg K), dt K, l_f J/kg.
// ErrInvalidInput names the first nonfinite input or bound violation (cp, l_f <= 0; dt not finite). ErrNoValue means the result overflows the chosen float type.
func Stefan[T Float](cp, dt, lf T) (T, error) {
	return flowForce([]T{cp, dt, lf}, []string{"cp", "dt", "l_f"}, []rule{positive, finiteRule, positive}, []T{cp, dt}, []T{lf}, false)
}

// Graetz computes dimensionless Gz = v d² / (x alpha); SI units: v m/s, d m, x m, alpha m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (d, x, alpha <= 0; v < 0). ErrNoValue means the result overflows the chosen float type.
func Graetz[T Float](v, d, x, alpha T) (T, error) {
	return flowForce([]T{v, d, x, alpha}, []string{"v", "d", "x", "alpha"}, []rule{nonNegative, positive, positive, positive}, []T{v, d, d}, []T{x, alpha}, false)
}

// Boiling computes dimensionless Bo = q / (mass_flux h_fg); SI units: q W/m², mass_flux kg/(m² s), h_fg J/kg.
// ErrInvalidInput names the first nonfinite input or bound violation (mass_flux, h_fg <= 0; q < 0). ErrNoValue means the result overflows the chosen float type.
func Boiling[T Float](q, massFlux, hFg T) (T, error) {
	return flowForce([]T{q, massFlux, hFg}, []string{"q", "mass_flux", "h_fg"}, []rule{nonNegative, positive, positive}, []T{q}, []T{massFlux, hFg}, false)
}

// Uncertainty forms (U and Propagate) share the engine in uncertain_product.go.

var prandtlProduct = product{names: []string{"cp", "mu", "k"}, powers: []int{2, 2, -2}, limits: "PPP"}

// PrandtlU propagates independent input standard deviations through Prandtl; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func PrandtlU[T Float](cp, mu, k Measured[T]) Result[T] {
	vs := []T{cp.Value, mu.Value, k.Value}
	return smoothU(prandtlProduct, func() (T, error) { return Prandtl(vs[0], vs[1], vs[2]) }, vs, []T{cp.StdDev, mu.StdDev, k.StdDev})
}

// PrandtlPropagate propagates correlated deviations through Prandtl; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func PrandtlPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(prandtlProduct, func() (T, error) { return Prandtl(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var nusseltProduct = product{names: []string{"h", "l", "k"}, powers: []int{2, 2, -2}, limits: "NPP"}

// NusseltU propagates independent input standard deviations through Nusselt; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func NusseltU[T Float](h, l, k Measured[T]) Result[T] {
	vs := []T{h.Value, l.Value, k.Value}
	return smoothU(nusseltProduct, func() (T, error) { return Nusselt(vs[0], vs[1], vs[2]) }, vs, []T{h.StdDev, l.StdDev, k.StdDev})
}

// NusseltPropagate propagates correlated deviations through Nusselt; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func NusseltPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(nusseltProduct, func() (T, error) { return Nusselt(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var biotProduct = product{names: []string{"h", "l", "k"}, powers: []int{2, 2, -2}, limits: "NPP"}

// BiotU propagates independent input standard deviations through Biot; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func BiotU[T Float](h, l, k Measured[T]) Result[T] {
	vs := []T{h.Value, l.Value, k.Value}
	return smoothU(biotProduct, func() (T, error) { return Biot(vs[0], vs[1], vs[2]) }, vs, []T{h.StdDev, l.StdDev, k.StdDev})
}

// BiotPropagate propagates correlated deviations through Biot; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func BiotPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(biotProduct, func() (T, error) { return Biot(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var pecletProduct = product{names: []string{"v", "l", "alpha"}, powers: []int{2, 2, -2}, limits: "NPP"}

// PecletU propagates independent input standard deviations through Peclet; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func PecletU[T Float](v, l, alpha Measured[T]) Result[T] {
	vs := []T{v.Value, l.Value, alpha.Value}
	return smoothU(pecletProduct, func() (T, error) { return Peclet(vs[0], vs[1], vs[2]) }, vs, []T{v.StdDev, l.StdDev, alpha.StdDev})
}

// PecletPropagate propagates correlated deviations through Peclet; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func PecletPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(pecletProduct, func() (T, error) { return Peclet(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var stantonProduct = product{names: []string{"h", "rho", "v", "cp"}, powers: []int{2, -2, -2, -2}, limits: "NPPP"}

// StantonU propagates independent input standard deviations through Stanton; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func StantonU[T Float](h, rho, v, cp Measured[T]) Result[T] {
	vs := []T{h.Value, rho.Value, v.Value, cp.Value}
	return smoothU(stantonProduct, func() (T, error) { return Stanton(vs[0], vs[1], vs[2], vs[3]) }, vs, []T{h.StdDev, rho.StdDev, v.StdDev, cp.StdDev})
}

// StantonPropagate propagates correlated deviations through Stanton; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func StantonPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(stantonProduct, func() (T, error) { return Stanton(values[0], values[1], values[2], values[3]) }, values, stdDev, correlation)
}

var fourierProduct = product{names: []string{"alpha", "t", "l"}, powers: []int{2, 2, -4}, limits: "PNP"}

// FourierU propagates independent input standard deviations through Fourier; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func FourierU[T Float](alpha, t, l Measured[T]) Result[T] {
	vs := []T{alpha.Value, t.Value, l.Value}
	return smoothU(fourierProduct, func() (T, error) { return Fourier(vs[0], vs[1], vs[2]) }, vs, []T{alpha.StdDev, t.StdDev, l.StdDev})
}

// FourierPropagate propagates correlated deviations through Fourier; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func FourierPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(fourierProduct, func() (T, error) { return Fourier(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var jakobProduct = product{names: []string{"cp", "dt", "h_fg"}, powers: []int{2, 2, -2}, limits: "PFP"}

// JakobU propagates independent input standard deviations through Jakob; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func JakobU[T Float](cp, dt, hFg Measured[T]) Result[T] {
	vs := []T{cp.Value, dt.Value, hFg.Value}
	return smoothU(jakobProduct, func() (T, error) { return Jakob(vs[0], vs[1], vs[2]) }, vs, []T{cp.StdDev, dt.StdDev, hFg.StdDev})
}

// JakobPropagate propagates correlated deviations through Jakob; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func JakobPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(jakobProduct, func() (T, error) { return Jakob(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var stefanProduct = product{names: []string{"cp", "dt", "l_f"}, powers: []int{2, 2, -2}, limits: "PFP"}

// StefanU propagates independent input standard deviations through Stefan; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func StefanU[T Float](cp, dt, lF Measured[T]) Result[T] {
	vs := []T{cp.Value, dt.Value, lF.Value}
	return smoothU(stefanProduct, func() (T, error) { return Stefan(vs[0], vs[1], vs[2]) }, vs, []T{cp.StdDev, dt.StdDev, lF.StdDev})
}

// StefanPropagate propagates correlated deviations through Stefan; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func StefanPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(stefanProduct, func() (T, error) { return Stefan(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var graetzProduct = product{names: []string{"v", "d", "x", "alpha"}, powers: []int{2, 4, -2, -2}, limits: "NPPP"}

// GraetzU propagates independent input standard deviations through Graetz; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func GraetzU[T Float](v, d, x, alpha Measured[T]) Result[T] {
	vs := []T{v.Value, d.Value, x.Value, alpha.Value}
	return smoothU(graetzProduct, func() (T, error) { return Graetz(vs[0], vs[1], vs[2], vs[3]) }, vs, []T{v.StdDev, d.StdDev, x.StdDev, alpha.StdDev})
}

// GraetzPropagate propagates correlated deviations through Graetz; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func GraetzPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(graetzProduct, func() (T, error) { return Graetz(values[0], values[1], values[2], values[3]) }, values, stdDev, correlation)
}

var boilingProduct = product{names: []string{"q", "mass_flux", "h_fg"}, powers: []int{2, -2, -2}, limits: "NPP"}

// BoilingU propagates independent input standard deviations through Boiling; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func BoilingU[T Float](q, massFlux, hFg Measured[T]) Result[T] {
	vs := []T{q.Value, massFlux.Value, hFg.Value}
	return smoothU(boilingProduct, func() (T, error) { return Boiling(vs[0], vs[1], vs[2]) }, vs, []T{q.StdDev, massFlux.StdDev, hFg.StdDev})
}

// BoilingPropagate propagates correlated deviations through Boiling; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func BoilingPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(boilingProduct, func() (T, error) { return Boiling(values[0], values[1], values[2]) }, values, stdDev, correlation)
}
