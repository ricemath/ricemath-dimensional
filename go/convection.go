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
func Grashof[T Float](g T, beta T, dt T, l T, nu T) (T, error) {
	v, err := convection([]T{g, beta, dt, l, l, l}, []T{nu, nu}, []T{g, beta, dt, l, nu}, []string{"g", "beta", "dt", "l", "nu"}, []rule{positive, finiteRule, finiteRule, positive, positive}, false)
 return T(v * T(1 + 0x1p-40)), err
}

// Rayleigh computes dimensionless Ra = g beta dt l^3 / (nu alpha). SI: g m/s², beta K⁻¹, dt K, l m, nu and alpha m²/s. ErrInvalidInput: first nonfinite input or nonpositive g, l, nu, alpha. ErrNoValue: overflow.
func Rayleigh[T Float](g T, beta T, dt T, l T, nu T, alpha T) (T, error) {
	return convection([]T{g, beta, dt, l, l, l}, []T{nu, alpha}, []T{g, beta, dt, l, nu, alpha}, []string{"g", "beta", "dt", "l", "nu", "alpha"}, []rule{positive, finiteRule, finiteRule, positive, positive, positive}, false)
}

// Richardson computes dimensionless Ri = g beta dt l / v^2. SI: g m/s², beta K⁻¹, dt K, l m, v m/s. ErrInvalidInput: first nonfinite input or nonpositive g, l, v. ErrNoValue: overflow.
func Richardson[T Float](g T, beta T, dt T, l T, v T) (T, error) {
	return convection([]T{g, beta, dt, l}, []T{v, v}, []T{g, beta, dt, l, v}, []string{"g", "beta", "dt", "l", "v"}, []rule{positive, finiteRule, finiteRule, positive, positive}, false)
}

// Eckert computes dimensionless Ec = v^2 / (cp dt). SI: v m/s, cp J/(kg K), dt K (a temperature difference). ErrInvalidInput: first nonfinite input, v < 0, cp <= 0, or dt = 0; ErrNoValue: overflow.
func Eckert[T Float](v T, cp T, dt T) (T, error) {
	return convection([]T{v, v}, []T{cp, dt}, []T{v, cp, dt}, []string{"v", "cp", "dt"}, []rule{nonNegative, positive, finiteRule}, true)
}
