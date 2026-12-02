package dimensional

// Prandtl computes dimensionless Pr = cp mu / k; SI units: cp J/(kg K), mu Pa s, k W/(m K).
// ErrInvalidInput names the first nonfinite input or bound violation (cp, mu, k <= 0). ErrNoValue means the result overflows the chosen float type.
func Prandtl[T Float](cp T, mu T, k T) (T, error) {
	return flowForce([]T{cp, mu, k}, []string{"cp", "mu", "k"}, []rule{positive, positive, positive}, []T{cp, mu}, []T{k}, false)
}

// Nusselt computes dimensionless Nu = h l / k; SI units: h W/(m² K), l m, k W/(m K).
// ErrInvalidInput names the first nonfinite input or bound violation (l, k <= 0; h < 0). ErrNoValue means the result overflows the chosen float type.
func Nusselt[T Float](h T, l T, k T) (T, error) {
	return flowForce([]T{h, l, k}, []string{"h", "l", "k"}, []rule{nonNegative, positive, positive}, []T{h, l}, []T{k}, false)
}

// Biot computes dimensionless Bi = h l / k; SI units: h W/(m² K), l m, k W/(m K).
// ErrInvalidInput names the first nonfinite input or bound violation (l, k <= 0; h < 0). ErrNoValue means the result overflows the chosen float type.
func Biot[T Float](h T, l T, k T) (T, error) {
	return flowForce([]T{h, l, k}, []string{"h", "l", "k"}, []rule{nonNegative, positive, positive}, []T{h, l}, []T{k}, false)
}

// Peclet computes dimensionless Pe = v l / alpha; SI units: v m/s, l m, alpha m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (l, alpha <= 0; v < 0). ErrNoValue means the result overflows the chosen float type.
func Peclet[T Float](v T, l T, alpha T) (T, error) {
	return flowForce([]T{v, l, alpha}, []string{"v", "l", "alpha"}, []rule{nonNegative, positive, positive}, []T{v, l}, []T{alpha}, false)
}

// Stanton computes dimensionless St = h / (rho v cp); SI units: h W/(m² K), rho kg/m³, v m/s, cp J/(kg K).
// ErrInvalidInput names the first nonfinite input or bound violation (rho, v, cp <= 0; h < 0). ErrNoValue means the result overflows the chosen float type.
func Stanton[T Float](h T, rho T, v T, cp T) (T, error) {
	return flowForce([]T{h, rho, v, cp}, []string{"h", "rho", "v", "cp"}, []rule{nonNegative, positive, positive, positive}, []T{h}, []T{rho, v, cp}, false)
}

// Fourier computes dimensionless Fo = alpha t / l²; SI units: alpha m²/s, t s, l m.
// ErrInvalidInput names the first nonfinite input or bound violation (alpha, l <= 0; t < 0). ErrNoValue means the result overflows the chosen float type.
func Fourier[T Float](alpha T, t T, l T) (T, error) {
	return flowForce([]T{alpha, t, l}, []string{"alpha", "t", "l"}, []rule{positive, nonNegative, positive}, []T{alpha, t}, []T{l, l}, false)
}

// Jakob computes dimensionless Ja = cp dt / h_fg; SI units: cp J/(kg K), dt K, h_fg J/kg.
// ErrInvalidInput names the first nonfinite input or bound violation (cp, h_fg <= 0; dt not finite). ErrNoValue means the result overflows the chosen float type.
func Jakob[T Float](cp T, dt T, hFg T) (T, error) {
	return flowForce([]T{cp, dt, hFg}, []string{"cp", "dt", "h_fg"}, []rule{positive, finiteRule, positive}, []T{cp, dt}, []T{hFg}, false)
}

// Stefan computes dimensionless Ste = cp dt / l_f; SI units: cp J/(kg K), dt K, l_f J/kg.
// ErrInvalidInput names the first nonfinite input or bound violation (cp, l_f <= 0; dt not finite). ErrNoValue means the result overflows the chosen float type.
func Stefan[T Float](cp T, dt T, lf T) (T, error) {
	return flowForce([]T{cp, dt, lf}, []string{"cp", "dt", "l_f"}, []rule{positive, finiteRule, positive}, []T{cp, dt}, []T{lf}, false)
}

// Graetz computes dimensionless Gz = v d² / (x alpha); SI units: v m/s, d m, x m, alpha m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (d, x, alpha <= 0; v < 0). ErrNoValue means the result overflows the chosen float type.
func Graetz[T Float](v T, d T, x T, alpha T) (T, error) {
	return flowForce([]T{v, d, x, alpha}, []string{"v", "d", "x", "alpha"}, []rule{nonNegative, positive, positive, positive}, []T{v, d, d}, []T{x, alpha}, false)
}

// Boiling computes dimensionless Bo = q / (mass_flux h_fg); SI units: q W/m², mass_flux kg/(m² s), h_fg J/kg.
// ErrInvalidInput names the first nonfinite input or bound violation (mass_flux, h_fg <= 0; q < 0). ErrNoValue means the result overflows the chosen float type.
func Boiling[T Float](q T, massFlux T, hFg T) (T, error) {
	return flowForce([]T{q, massFlux, hFg}, []string{"q", "mass_flux", "h_fg"}, []rule{nonNegative, positive, positive}, []T{q}, []T{massFlux, hFg}, false)
}
