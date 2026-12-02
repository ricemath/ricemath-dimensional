package dimensional

// Schmidt computes dimensionless Sc = nu / d; SI units: nu m²/s, d m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (nu, d <= 0). ErrNoValue means the result overflows the chosen float type.
func Schmidt[T Float](nu T, d T) (T, error) {
	return flowForce([]T{nu, d}, []string{"nu", "d"}, []rule{positive, positive}, []T{nu}, []T{d}, false)
}

// Sherwood computes dimensionless Sh = hm l / d; SI units: hm m/s, l m, d m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (l, d <= 0; hm < 0). ErrNoValue means the result overflows the chosen float type.
func Sherwood[T Float](hm T, l T, d T) (T, error) {
	return flowForce([]T{hm, l, d}, []string{"hm", "l", "d"}, []rule{nonNegative, positive, positive}, []T{hm, l}, []T{d}, false)
}

// Lewis computes dimensionless Le = alpha / d; SI units: alpha m²/s, d m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (alpha, d <= 0). ErrNoValue means the result overflows the chosen float type.
func Lewis[T Float](alpha T, d T) (T, error) {
	return flowForce([]T{alpha, d}, []string{"alpha", "d"}, []rule{positive, positive}, []T{alpha}, []T{d}, false)
}

// MassPeclet computes dimensionless Pe_m = v l / d; SI units: v m/s, l m, d m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (l, d <= 0; v < 0). ErrNoValue means the result overflows the chosen float type.
func MassPeclet[T Float](v T, l T, d T) (T, error) {
	return flowForce([]T{v, l, d}, []string{"v", "l", "d"}, []rule{nonNegative, positive, positive}, []T{v, l}, []T{d}, false)
}

// Damkohler computes dimensionless Da = k l / v; SI units: k 1/s, l m, v m/s.
// ErrInvalidInput names the first nonfinite input or bound violation (l, v <= 0; k < 0). ErrNoValue means the result overflows the chosen float type.
func Damkohler[T Float](k T, l T, v T) (T, error) {
	return flowForce([]T{k, l, v}, []string{"k", "l", "v"}, []rule{nonNegative, positive, positive}, []T{k, l}, []T{v}, false)
}

// ThieleModulus computes dimensionless phi = sqrt(l² k / d); SI units: l m, k 1/s, d m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (d <= 0; l, k < 0). ErrNoValue means the result overflows the chosen float type.
func ThieleModulus[T Float](l T, k T, d T) (T, error) {
	return flowForce([]T{l, k, d}, []string{"l", "k", "d"}, []rule{nonNegative, nonNegative, positive}, []T{l, l, k}, []T{d}, true)
}

// MassStanton computes dimensionless St_m = hm / v; SI units: hm m/s, v m/s.
// ErrInvalidInput names the first nonfinite input or bound violation (v <= 0; hm < 0). ErrNoValue means the result overflows the chosen float type.
func MassStanton[T Float](hm T, v T) (T, error) {
	return flowForce([]T{hm, v}, []string{"hm", "v"}, []rule{nonNegative, positive}, []T{hm}, []T{v}, false)
}

// MassBiot computes dimensionless Bi_m = hm l / d; SI units: hm m/s, l m, d m²/s.
// ErrInvalidInput names the first nonfinite input or bound violation (l, d <= 0; hm < 0). ErrNoValue means the result overflows the chosen float type.
func MassBiot[T Float](hm T, l T, d T) (T, error) {
	return flowForce([]T{hm, l, d}, []string{"hm", "l", "d"}, []rule{nonNegative, positive, positive}, []T{hm, l}, []T{d}, false)
}
