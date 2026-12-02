package dimensional

// Strouhal computes dimensionless Sr = f l / v.
// Use coherent units, for example SI: f Hz, l m, v m/s.
// ErrInvalidInput names the first nonfinite input or bound violation (l, v <= 0; f < 0).
// ErrNoValue means the result overflows the chosen float type.
func Strouhal[T Float](f T, l T, v T) (T, error) {
	return flowForce([]T{f, l, v}, []string{"f", "l", "v"}, []rule{nonNegative, positive, positive}, []T{f, l}, []T{v}, false)
}

// Knudsen computes dimensionless Kn = lambda / l.
// Use coherent units, for example SI: lambda and l m.
// ErrInvalidInput names the first nonfinite input or bound violation (lambda, l <= 0).
// ErrNoValue means the result overflows the chosen float type.
func Knudsen[T Float](lambda T, l T) (T, error) {
	return flowForce([]T{lambda, l}, []string{"lambda", "l"}, []rule{positive, positive}, []T{lambda}, []T{l}, false)
}

// Weber computes dimensionless We = rho v² l / sigma.
// Use coherent units, for example SI: rho kg/m³, v m/s, l m, sigma N/m.
// ErrInvalidInput names the first nonfinite input or bound violation (rho, l, sigma <= 0; v < 0).
// ErrNoValue means the result overflows the chosen float type.
func Weber[T Float](rho T, v T, l T, sigma T) (T, error) {
	return flowForce([]T{rho, v, l, sigma}, []string{"rho", "v", "l", "sigma"}, []rule{positive, nonNegative, positive, positive}, []T{rho, v, v, l}, []T{sigma}, false)
}

// Capillary computes dimensionless Ca = mu v / sigma.
// Use coherent units, for example SI: mu Pa s, v m/s, sigma N/m.
// ErrInvalidInput names the first nonfinite input or bound violation (mu, sigma <= 0; v < 0).
// ErrNoValue means the result overflows the chosen float type.
func Capillary[T Float](mu T, v T, sigma T) (T, error) {
	return flowForce([]T{mu, v, sigma}, []string{"mu", "v", "sigma"}, []rule{positive, nonNegative, positive}, []T{mu, v}, []T{sigma}, false)
}

// Bond computes dimensionless Bo = drho g l² / sigma.
// Use coherent units, for example SI: drho kg/m³, g m/s², l m, sigma N/m.
// ErrInvalidInput names the first nonfinite input or bound violation (g, l, sigma <= 0).
// ErrNoValue means the result overflows the chosen float type.
func Bond[T Float](drho T, g T, l T, sigma T) (T, error) {
	return flowForce([]T{drho, g, l, sigma}, []string{"drho", "g", "l", "sigma"}, []rule{finiteRule, positive, positive, positive}, []T{drho, g, l, l}, []T{sigma}, false)
}

// Archimedes computes dimensionless Ar = rho drho g l³ / mu².
// Use coherent units, for example SI: rho and drho kg/m³, g m/s², l m, mu Pa s.
// ErrInvalidInput names the first nonfinite input or bound violation (rho, g, l, mu <= 0).
// ErrNoValue means the result overflows the chosen float type.
func Archimedes[T Float](rho T, drho T, g T, l T, mu T) (T, error) {
	return flowForce([]T{rho, drho, g, l, mu}, []string{"rho", "drho", "g", "l", "mu"}, []rule{positive, finiteRule, positive, positive, positive}, []T{rho, drho, g, l, l, l}, []T{mu, mu}, false)
}

// Galilei computes dimensionless Ga = g l³ / nu².
// Use coherent units, for example SI: g m/s², l m, nu m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (g, l, nu <= 0).
// ErrNoValue means the result overflows the chosen float type.
func Galilei[T Float](g T, l T, nu T) (T, error) {
	return flowForce([]T{g, l, nu}, []string{"g", "l", "nu"}, []rule{positive, positive, positive}, []T{g, l, l, l}, []T{nu, nu}, false)
}

// Morton computes dimensionless Mo = g mu⁴ drho / (rho² sigma³).
// Use coherent units, for example SI: g m/s², mu Pa s, drho and rho kg/m³, sigma N/m.
// ErrInvalidInput names the first nonfinite input or bound violation (g, rho, sigma <= 0; mu < 0).
// ErrNoValue means the result overflows the chosen float type.
func Morton[T Float](g T, mu T, drho T, rho T, sigma T) (T, error) {
	return flowForce([]T{g, mu, drho, rho, sigma}, []string{"g", "mu", "drho", "rho", "sigma"}, []rule{positive, nonNegative, finiteRule, positive, positive}, []T{g, mu, mu, mu, mu, drho}, []T{rho, rho, sigma, sigma, sigma}, false)
}

// Ohnesorge computes dimensionless Oh = mu / sqrt(rho sigma l).
// Use coherent units, for example SI: mu Pa s, rho kg/m³, sigma N/m, l m.
// ErrInvalidInput names the first nonfinite input or bound violation (rho, sigma, l <= 0; mu < 0).
// ErrNoValue means the result overflows the chosen float type.
func Ohnesorge[T Float](mu T, rho T, sigma T, l T) (T, error) {
	return flowForce([]T{mu, rho, sigma, l}, []string{"mu", "rho", "sigma", "l"}, []rule{nonNegative, positive, positive, positive}, []T{mu, mu}, []T{rho, sigma, l}, true)
}

// Dean computes dimensionless De = (rho v d / mu) sqrt(d / dc).
// Use coherent units, for example SI: rho kg/m³, v m/s, d and dc m, mu Pa s.
// ErrInvalidInput names the first nonfinite input or bound violation (rho, d, mu, dc <= 0; v < 0).
// ErrNoValue means the result overflows the chosen float type.
func Dean[T Float](rho T, v T, d T, mu T, dc T) (T, error) {
	return flowForce([]T{rho, v, d, mu, dc}, []string{"rho", "v", "d", "mu", "dc"}, []rule{positive, nonNegative, positive, positive, positive}, []T{rho, rho, v, v, d, d, d}, []T{mu, mu, dc}, true)
}

// Rossby computes dimensionless Ro = v / (f l).
// Use coherent units, for example SI: v m/s, f s⁻¹, l m.
// ErrInvalidInput names the first nonfinite input or bound violation (f, l <= 0; v < 0).
// ErrNoValue means the result overflows the chosen float type.
func Rossby[T Float](v T, f T, l T) (T, error) {
	return flowForce([]T{v, f, l}, []string{"v", "f", "l"}, []rule{nonNegative, positive, positive}, []T{v}, []T{f, l}, false)
}

// Ekman computes dimensionless Ek = nu / (f l²).
// Use coherent units, for example SI: nu m²/s, f s⁻¹, l m.
// ErrInvalidInput names the first nonfinite input or bound violation (f, l <= 0; nu < 0).
// ErrNoValue means the result overflows the chosen float type.
func Ekman[T Float](nu T, f T, l T) (T, error) {
	return flowForce([]T{nu, f, l}, []string{"nu", "f", "l"}, []rule{nonNegative, positive, positive}, []T{nu}, []T{f, l, l}, false)
}

// Cauchy computes dimensionless Cy = rho v² / kBulk.
// Use coherent units, for example SI: rho kg/m³, v m/s, kBulk Pa.
// ErrInvalidInput names the first nonfinite input or bound violation (rho, k_bulk <= 0; v < 0).
// ErrNoValue means the result overflows the chosen float type.
func Cauchy[T Float](rho T, v T, kBulk T) (T, error) {
	return flowForce([]T{rho, v, kBulk}, []string{"rho", "v", "k_bulk"}, []rule{positive, nonNegative, positive}, []T{rho, v, v}, []T{kBulk}, false)
}

// StokesNumber computes dimensionless Stk = tau v / l.
// Use coherent units, for example SI: tau s, v m/s, l m.
// ErrInvalidInput names the first nonfinite input or bound violation (l <= 0; tau, v < 0).
// ErrNoValue means the result overflows the chosen float type.
func StokesNumber[T Float](tau T, v T, l T) (T, error) {
	return flowForce([]T{tau, v, l}, []string{"tau", "v", "l"}, []rule{nonNegative, nonNegative, positive}, []T{tau, v}, []T{l}, false)
}

// Hartmann computes dimensionless Ha = b l sqrt(sigmaE / mu).
// Use coherent units, for example SI: b tesla, l m, sigmaE S/m, mu Pa s.
// ErrInvalidInput names the first nonfinite input or bound violation (l, mu <= 0; b, sigma_e < 0).
// ErrNoValue means the result overflows the chosen float type.
func Hartmann[T Float](b T, l T, sigmaE T, mu T) (T, error) {
	return flowForce([]T{b, l, sigmaE, mu}, []string{"b", "l", "sigma_e", "mu"}, []rule{nonNegative, positive, nonNegative, positive}, []T{b, b, l, l, sigmaE}, []T{mu}, true)
}
