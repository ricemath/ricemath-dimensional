package dimensional

func checkConvection[T Float](values []T, names []string, rules []rule) error {
	for i, v := range values {
		if _, e := check(names[i], v, rules[i]); e != nil {
			return e
		}
	}
	return nil
}

// Grashof computes dimensionless Gr = g beta dt l^3 / nu^2.
// SI inputs: g m/s², beta K⁻¹, dt K, l m, nu m²/s.
// ErrInvalidInput names the first nonfinite input or nonpositive g, l, nu;
// ErrNoValue means result overflow. beta and dt allow either sign and zero.
func Grashof[T Float](g T, beta T, dt T, l T, nu T) (T, error) {
	if e := checkConvection([]T{g, beta, dt, l, nu}, []string{"g", "beta", "dt", "l", "nu"}, []rule{positive, finiteRule, finiteRule, positive, positive}); e != nil {
		return 0, e
	}
	return ratio([]T{g, beta, dt, l, l, l}, []T{nu, nu})
}

// Rayleigh computes dimensionless Ra = g beta dt l^3 / (nu alpha).
// SI inputs: g m/s², beta K⁻¹, dt K, l m, nu and alpha m²/s.
// ErrInvalidInput names the first nonfinite input or nonpositive g, l, nu, alpha;
// ErrNoValue means result overflow. beta and dt allow either sign and zero.
func Rayleigh[T Float](g T, beta T, dt T, l T, nu T, alpha T) (T, error) {
	if e := checkConvection([]T{g, beta, dt, l, nu, alpha}, []string{"g", "beta", "dt", "l", "nu", "alpha"}, []rule{positive, finiteRule, finiteRule, positive, positive, positive}); e != nil {
		return 0, e
	}
	return ratio([]T{g, beta, dt, l, l, l}, []T{nu, alpha})
}

// Richardson computes dimensionless Ri = g beta dt l / v^2.
// SI inputs: g m/s², beta K⁻¹, dt K, l m, v m/s.
// ErrInvalidInput names the first nonfinite input or nonpositive g, l, v;
// ErrNoValue means result overflow. beta and dt allow either sign and zero.
func Richardson[T Float](g T, beta T, dt T, l T, v T) (T, error) {
	if e := checkConvection([]T{g, beta, dt, l, v}, []string{"g", "beta", "dt", "l", "v"}, []rule{positive, finiteRule, finiteRule, positive, positive}); e != nil {
		return 0, e
	}
	return ratio([]T{g, beta, dt, l}, []T{v, v})
}

// Eckert computes dimensionless Ec = v^2 / (cp dt).
// SI inputs: v m/s, cp J/(kg K), dt K (a temperature difference).
// ErrInvalidInput names the first nonfinite input, v < 0, cp <= 0, or dt = 0;
// ErrNoValue means result overflow. dt allows either nonzero sign.
func Eckert[T Float](v T, cp T, dt T) (T, error) {
	if e := checkConvection([]T{v, cp, dt}, []string{"v", "cp", "dt"}, []rule{nonNegative, positive, finiteRule}); e != nil {
		return 0, e
	}
	if abs(dt) <= 0 {
		return 0, &InvalidInputError{Name: "dt", Reason: "must not be 0"}
	}
	return ratio([]T{v, v}, []T{cp, dt})
}
