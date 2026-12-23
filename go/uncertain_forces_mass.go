package dimensional

// Uncertainty forms (U and Propagate) of the forces and mass functions share the engine in uncertain_product.go.

var archimedesProduct = product{names: []string{"rho", "drho", "g", "l", "mu"}, powers: []int{2, 2, 2, 6, -4}, limits: "PFPPP"}

// ArchimedesU propagates independent input standard deviations through Archimedes; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func ArchimedesU[T Float](rho, drho, g, l, mu Measured[T]) Result[T] {
	vs := []T{rho.Value, drho.Value, g.Value, l.Value, mu.Value}
	return smoothU(archimedesProduct, func() (T, error) { return Archimedes(vs[0], vs[1], vs[2], vs[3], vs[4]) }, vs, []T{rho.StdDev, drho.StdDev, g.StdDev, l.StdDev, mu.StdDev})
}

// ArchimedesPropagate propagates correlated deviations through Archimedes; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func ArchimedesPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(archimedesProduct, func() (T, error) { return Archimedes(values[0], values[1], values[2], values[3], values[4]) }, values, stdDev, correlation)
}

var bondProduct = product{names: []string{"drho", "g", "l", "sigma"}, powers: []int{2, 2, 4, -2}, limits: "FPPP"}

// BondU propagates independent input standard deviations through Bond; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func BondU[T Float](drho, g, l, sigma Measured[T]) Result[T] {
	vs := []T{drho.Value, g.Value, l.Value, sigma.Value}
	return smoothU(bondProduct, func() (T, error) { return Bond(vs[0], vs[1], vs[2], vs[3]) }, vs, []T{drho.StdDev, g.StdDev, l.StdDev, sigma.StdDev})
}

// BondPropagate propagates correlated deviations through Bond; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func BondPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(bondProduct, func() (T, error) { return Bond(values[0], values[1], values[2], values[3]) }, values, stdDev, correlation)
}

var capillaryProduct = product{names: []string{"mu", "v", "sigma"}, powers: []int{2, 2, -2}, limits: "PNP"}

// CapillaryU propagates independent input standard deviations through Capillary; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func CapillaryU[T Float](mu, v, sigma Measured[T]) Result[T] {
	vs := []T{mu.Value, v.Value, sigma.Value}
	return smoothU(capillaryProduct, func() (T, error) { return Capillary(vs[0], vs[1], vs[2]) }, vs, []T{mu.StdDev, v.StdDev, sigma.StdDev})
}

// CapillaryPropagate propagates correlated deviations through Capillary; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func CapillaryPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(capillaryProduct, func() (T, error) { return Capillary(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var cauchyProduct = product{names: []string{"rho", "v", "k_bulk"}, powers: []int{2, 4, -2}, limits: "PNP"}

// CauchyU propagates independent input standard deviations through Cauchy; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func CauchyU[T Float](rho, v, kBulk Measured[T]) Result[T] {
	vs := []T{rho.Value, v.Value, kBulk.Value}
	return smoothU(cauchyProduct, func() (T, error) { return Cauchy(vs[0], vs[1], vs[2]) }, vs, []T{rho.StdDev, v.StdDev, kBulk.StdDev})
}

// CauchyPropagate propagates correlated deviations through Cauchy; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func CauchyPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(cauchyProduct, func() (T, error) { return Cauchy(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var deanProduct = product{names: []string{"rho", "v", "d", "mu", "dc"}, powers: []int{2, 2, 3, -2, -1}, limits: "PNPPP"}

// DeanU propagates independent input standard deviations through Dean; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func DeanU[T Float](rho, v, d, mu, dc Measured[T]) Result[T] {
	vs := []T{rho.Value, v.Value, d.Value, mu.Value, dc.Value}
	return smoothU(deanProduct, func() (T, error) { return Dean(vs[0], vs[1], vs[2], vs[3], vs[4]) }, vs, []T{rho.StdDev, v.StdDev, d.StdDev, mu.StdDev, dc.StdDev})
}

// DeanPropagate propagates correlated deviations through Dean; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func DeanPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(deanProduct, func() (T, error) { return Dean(values[0], values[1], values[2], values[3], values[4]) }, values, stdDev, correlation)
}

var ekmanProduct = product{names: []string{"nu", "f", "l"}, powers: []int{2, -2, -4}, limits: "NPP"}

// EkmanU propagates independent input standard deviations through Ekman; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func EkmanU[T Float](nu, f, l Measured[T]) Result[T] {
	vs := []T{nu.Value, f.Value, l.Value}
	return smoothU(ekmanProduct, func() (T, error) { return Ekman(vs[0], vs[1], vs[2]) }, vs, []T{nu.StdDev, f.StdDev, l.StdDev})
}

// EkmanPropagate propagates correlated deviations through Ekman; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func EkmanPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(ekmanProduct, func() (T, error) { return Ekman(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var galileiProduct = product{names: []string{"g", "l", "nu"}, powers: []int{2, 6, -4}, limits: "PPP"}

// GalileiU propagates independent input standard deviations through Galilei; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func GalileiU[T Float](g, l, nu Measured[T]) Result[T] {
	vs := []T{g.Value, l.Value, nu.Value}
	return smoothU(galileiProduct, func() (T, error) { return Galilei(vs[0], vs[1], vs[2]) }, vs, []T{g.StdDev, l.StdDev, nu.StdDev})
}

// GalileiPropagate propagates correlated deviations through Galilei; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func GalileiPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(galileiProduct, func() (T, error) { return Galilei(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var knudsenProduct = product{names: []string{"lambda", "l"}, powers: []int{2, -2}, limits: "PP"}

// KnudsenU propagates independent input standard deviations through Knudsen; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func KnudsenU[T Float](lambda, l Measured[T]) Result[T] {
	vs := []T{lambda.Value, l.Value}
	return smoothU(knudsenProduct, func() (T, error) { return Knudsen(vs[0], vs[1]) }, vs, []T{lambda.StdDev, l.StdDev})
}

// KnudsenPropagate propagates correlated deviations through Knudsen; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func KnudsenPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(knudsenProduct, func() (T, error) { return Knudsen(values[0], values[1]) }, values, stdDev, correlation)
}

var mortonProduct = product{names: []string{"g", "mu", "drho", "rho", "sigma"}, powers: []int{2, 8, 2, -4, -6}, limits: "PNFPP"}

// MortonU propagates independent input standard deviations through Morton; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func MortonU[T Float](g, mu, drho, rho, sigma Measured[T]) Result[T] {
	vs := []T{g.Value, mu.Value, drho.Value, rho.Value, sigma.Value}
	return smoothU(mortonProduct, func() (T, error) { return Morton(vs[0], vs[1], vs[2], vs[3], vs[4]) }, vs, []T{g.StdDev, mu.StdDev, drho.StdDev, rho.StdDev, sigma.StdDev})
}

// MortonPropagate propagates correlated deviations through Morton; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func MortonPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(mortonProduct, func() (T, error) { return Morton(values[0], values[1], values[2], values[3], values[4]) }, values, stdDev, correlation)
}

var ohnesorgeProduct = product{names: []string{"mu", "rho", "sigma", "l"}, powers: []int{2, -1, -1, -1}, limits: "NPPP"}

// OhnesorgeU propagates independent input standard deviations through Ohnesorge; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func OhnesorgeU[T Float](mu, rho, sigma, l Measured[T]) Result[T] {
	vs := []T{mu.Value, rho.Value, sigma.Value, l.Value}
	return smoothU(ohnesorgeProduct, func() (T, error) { return Ohnesorge(vs[0], vs[1], vs[2], vs[3]) }, vs, []T{mu.StdDev, rho.StdDev, sigma.StdDev, l.StdDev})
}

// OhnesorgePropagate propagates correlated deviations through Ohnesorge; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func OhnesorgePropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(ohnesorgeProduct, func() (T, error) { return Ohnesorge(values[0], values[1], values[2], values[3]) }, values, stdDev, correlation)
}

var rossbyProduct = product{names: []string{"v", "f", "l"}, powers: []int{2, -2, -2}, limits: "NPP"}

// RossbyU propagates independent input standard deviations through Rossby; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func RossbyU[T Float](v, f, l Measured[T]) Result[T] {
	vs := []T{v.Value, f.Value, l.Value}
	return smoothU(rossbyProduct, func() (T, error) { return Rossby(vs[0], vs[1], vs[2]) }, vs, []T{v.StdDev, f.StdDev, l.StdDev})
}

// RossbyPropagate propagates correlated deviations through Rossby; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func RossbyPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(rossbyProduct, func() (T, error) { return Rossby(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var stokesNumberProduct = product{names: []string{"tau", "v", "l"}, powers: []int{2, 2, -2}, limits: "NNP"}

// StokesNumberU propagates independent input standard deviations through StokesNumber; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func StokesNumberU[T Float](tau, v, l Measured[T]) Result[T] {
	vs := []T{tau.Value, v.Value, l.Value}
	return smoothU(stokesNumberProduct, func() (T, error) { return StokesNumber(vs[0], vs[1], vs[2]) }, vs, []T{tau.StdDev, v.StdDev, l.StdDev})
}

// StokesNumberPropagate propagates correlated deviations through StokesNumber; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func StokesNumberPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(stokesNumberProduct, func() (T, error) { return StokesNumber(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var strouhalProduct = product{names: []string{"f", "l", "v"}, powers: []int{2, 2, -2}, limits: "NPP"}

// StrouhalU propagates independent input standard deviations through Strouhal; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func StrouhalU[T Float](f, l, v Measured[T]) Result[T] {
	vs := []T{f.Value, l.Value, v.Value}
	return smoothU(strouhalProduct, func() (T, error) { return Strouhal(vs[0], vs[1], vs[2]) }, vs, []T{f.StdDev, l.StdDev, v.StdDev})
}

// StrouhalPropagate propagates correlated deviations through Strouhal; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func StrouhalPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(strouhalProduct, func() (T, error) { return Strouhal(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var weberProduct = product{names: []string{"rho", "v", "l", "sigma"}, powers: []int{2, 4, 2, -2}, limits: "PNPP"}

// WeberU propagates independent input standard deviations through Weber; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func WeberU[T Float](rho, v, l, sigma Measured[T]) Result[T] {
	vs := []T{rho.Value, v.Value, l.Value, sigma.Value}
	return smoothU(weberProduct, func() (T, error) { return Weber(vs[0], vs[1], vs[2], vs[3]) }, vs, []T{rho.StdDev, v.StdDev, l.StdDev, sigma.StdDev})
}

// WeberPropagate propagates correlated deviations through Weber; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func WeberPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(weberProduct, func() (T, error) { return Weber(values[0], values[1], values[2], values[3]) }, values, stdDev, correlation)
}

var damkohlerProduct = product{names: []string{"k", "l", "v"}, powers: []int{2, 2, -2}, limits: "NPP"}

// DamkohlerU propagates independent input standard deviations through Damkohler; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func DamkohlerU[T Float](k, l, v Measured[T]) Result[T] {
	vs := []T{k.Value, l.Value, v.Value}
	return smoothU(damkohlerProduct, func() (T, error) { return Damkohler(vs[0], vs[1], vs[2]) }, vs, []T{k.StdDev, l.StdDev, v.StdDev})
}

// DamkohlerPropagate propagates correlated deviations through Damkohler; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func DamkohlerPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(damkohlerProduct, func() (T, error) { return Damkohler(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var lewisProduct = product{names: []string{"alpha", "d"}, powers: []int{2, -2}, limits: "PP"}

// LewisU propagates independent input standard deviations through Lewis; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func LewisU[T Float](alpha, d Measured[T]) Result[T] {
	vs := []T{alpha.Value, d.Value}
	return smoothU(lewisProduct, func() (T, error) { return Lewis(vs[0], vs[1]) }, vs, []T{alpha.StdDev, d.StdDev})
}

// LewisPropagate propagates correlated deviations through Lewis; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func LewisPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(lewisProduct, func() (T, error) { return Lewis(values[0], values[1]) }, values, stdDev, correlation)
}

var massBiotProduct = product{names: []string{"hm", "l", "d"}, powers: []int{2, 2, -2}, limits: "NPP"}

// MassBiotU propagates independent input standard deviations through MassBiot; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func MassBiotU[T Float](hm, l, d Measured[T]) Result[T] {
	vs := []T{hm.Value, l.Value, d.Value}
	return smoothU(massBiotProduct, func() (T, error) { return MassBiot(vs[0], vs[1], vs[2]) }, vs, []T{hm.StdDev, l.StdDev, d.StdDev})
}

// MassBiotPropagate propagates correlated deviations through MassBiot; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func MassBiotPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(massBiotProduct, func() (T, error) { return MassBiot(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var massPecletProduct = product{names: []string{"v", "l", "d"}, powers: []int{2, 2, -2}, limits: "NPP"}

// MassPecletU propagates independent input standard deviations through MassPeclet; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func MassPecletU[T Float](v, l, d Measured[T]) Result[T] {
	vs := []T{v.Value, l.Value, d.Value}
	return smoothU(massPecletProduct, func() (T, error) { return MassPeclet(vs[0], vs[1], vs[2]) }, vs, []T{v.StdDev, l.StdDev, d.StdDev})
}

// MassPecletPropagate propagates correlated deviations through MassPeclet; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func MassPecletPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(massPecletProduct, func() (T, error) { return MassPeclet(values[0], values[1], values[2]) }, values, stdDev, correlation)
}

var massStantonProduct = product{names: []string{"hm", "v"}, powers: []int{2, -2}, limits: "NP"}

// MassStantonU propagates independent input standard deviations through MassStanton; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func MassStantonU[T Float](hm, v Measured[T]) Result[T] {
	vs := []T{hm.Value, v.Value}
	return smoothU(massStantonProduct, func() (T, error) { return MassStanton(vs[0], vs[1]) }, vs, []T{hm.StdDev, v.StdDev})
}

// MassStantonPropagate propagates correlated deviations through MassStanton; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func MassStantonPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(massStantonProduct, func() (T, error) { return MassStanton(values[0], values[1]) }, values, stdDev, correlation)
}

var schmidtProduct = product{names: []string{"nu", "d"}, powers: []int{2, -2}, limits: "PP"}

// SchmidtU propagates independent input standard deviations through Schmidt; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func SchmidtU[T Float](nu, d Measured[T]) Result[T] {
	vs := []T{nu.Value, d.Value}
	return smoothU(schmidtProduct, func() (T, error) { return Schmidt(vs[0], vs[1]) }, vs, []T{nu.StdDev, d.StdDev})
}

// SchmidtPropagate propagates correlated deviations through Schmidt; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func SchmidtPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(schmidtProduct, func() (T, error) { return Schmidt(values[0], values[1]) }, values, stdDev, correlation)
}

var sherwoodProduct = product{names: []string{"hm", "l", "d"}, powers: []int{2, 2, -2}, limits: "NPP"}

// SherwoodU propagates independent input standard deviations through Sherwood; one Measured per input in plain-call order.
// The nominal value is the plain result; plain errors are returned in Err.
func SherwoodU[T Float](hm, l, d Measured[T]) Result[T] {
	vs := []T{hm.Value, l.Value, d.Value}
	return smoothU(sherwoodProduct, func() (T, error) { return Sherwood(vs[0], vs[1], vs[2]) }, vs, []T{hm.StdDev, l.StdDev, d.StdDev})
}

// SherwoodPropagate propagates correlated deviations through Sherwood; slices follow plain-call order and a nil correlation means independent inputs.
// The gradient in the result is complete, including exact inputs.
func SherwoodPropagate[T Float](values, stdDev []T, correlation [][]T) Result[T] {
	return smoothPropagate(sherwoodProduct, func() (T, error) { return Sherwood(values[0], values[1], values[2]) }, values, stdDev, correlation)
}
