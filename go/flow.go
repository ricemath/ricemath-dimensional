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

// Reynolds computes dimensionless Re = rho v l / mu.
// Use coherent units, for example SI: rho kg/m³, v m/s, l m, mu Pa s.
// ErrInvalidInput names the first nonfinite input or bound violation (rho, l, mu <= 0; v < 0).
// ErrNoValue means the result overflows the chosen float type.
func Reynolds[T Float](rho T, v T, l T, mu T) (T, error) {
	return flowForce([]T{rho, v, l, mu}, []string{"rho", "v", "l", "mu"}, []rule{positive, nonNegative, positive, positive}, []T{rho, v, l}, []T{mu}, false)
}

// ReynoldsKinematic computes dimensionless Re = v l / nu.
// Use coherent units, for example SI: v m/s, l m, nu m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (l, nu <= 0; v < 0).
// ErrNoValue means the result overflows the chosen float type.
func ReynoldsKinematic[T Float](v T, l T, nu T) (T, error) {
	return flowForce([]T{v, l, nu}, []string{"v", "l", "nu"}, []rule{nonNegative, positive, positive}, []T{v, l}, []T{nu}, false)
}

// Mach computes dimensionless Ma = v / c.
// Use coherent units, for example SI: v and c m/s.
// ErrInvalidInput names the first nonfinite input or bound violation (c <= 0; v < 0).
// ErrNoValue means the result overflows the chosen float type.
func Mach[T Float](v T, c T) (T, error) {
	return flowForce([]T{v, c}, []string{"v", "c"}, []rule{nonNegative, positive}, []T{v}, []T{c}, false)
}

// Froude computes dimensionless Fr = v / sqrt(g l).
// Use coherent units, for example SI: v m/s, g m/s², l m.
// ErrInvalidInput names the first nonfinite input or bound violation (g, l <= 0; v < 0).
// ErrNoValue means the result overflows the chosen float type.
func Froude[T Float](v T, g T, l T) (T, error) {
	return flowForce([]T{v, g, l}, []string{"v", "g", "l"}, []rule{nonNegative, positive, positive}, []T{v, v}, []T{g, l}, true)
}

// Euler computes dimensionless Eu = dp / (rho v²).
// Use coherent units, for example SI: dp Pa, rho kg/m³, v m/s.
// ErrInvalidInput names the first nonfinite input or bound violation (rho, v <= 0).
// ErrNoValue means the result overflows the chosen float type.
func Euler[T Float](dp T, rho T, v T) (T, error) {
	return flowForce([]T{dp, rho, v}, []string{"dp", "rho", "v"}, []rule{finiteRule, positive, positive}, []T{dp}, []T{rho, v, v}, false)
}
