//go:build cgo

package dimensionalcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_dimensional_capi.a -ldl -lpthread -lm
#include "ricemath_dimensional.h"
static int32_t dispatch(int id, double *a, double *out, rm_dimensional_error_detail *d) {
 switch (id) {
 case 0: return rm_dimensional_reynolds(a[0], a[1], a[2], a[3], out, d);
 case 1: return rm_dimensional_reynolds_kinematic(a[0], a[1], a[2], out, d);
 case 2: return rm_dimensional_mach(a[0], a[1], out, d);
 case 3: return rm_dimensional_froude(a[0], a[1], a[2], out, d);
 case 4: return rm_dimensional_euler(a[0], a[1], a[2], out, d);
 case 5: return rm_dimensional_strouhal(a[0], a[1], a[2], out, d);
 case 6: return rm_dimensional_knudsen(a[0], a[1], out, d);
 case 7: return rm_dimensional_weber(a[0], a[1], a[2], a[3], out, d);
 case 8: return rm_dimensional_capillary(a[0], a[1], a[2], out, d);
 case 9: return rm_dimensional_bond(a[0], a[1], a[2], a[3], out, d);
 case 10: return rm_dimensional_prandtl(a[0], a[1], a[2], out, d);
 case 11: return rm_dimensional_nusselt(a[0], a[1], a[2], out, d);
 case 12: return rm_dimensional_biot(a[0], a[1], a[2], out, d);
 case 13: return rm_dimensional_peclet(a[0], a[1], a[2], out, d);
 case 14: return rm_dimensional_stanton(a[0], a[1], a[2], a[3], out, d);
 case 15: return rm_dimensional_fourier(a[0], a[1], a[2], out, d);
 case 16: return rm_dimensional_schmidt(a[0], a[1], out, d);
 case 17: return rm_dimensional_sherwood(a[0], a[1], a[2], out, d);
 case 18: return rm_dimensional_lewis(a[0], a[1], out, d);
 case 19: return rm_dimensional_mass_peclet(a[0], a[1], a[2], out, d);
 case 20: return rm_dimensional_grashof(a[0], a[1], a[2], a[3], a[4], out, d);
 case 21: return rm_dimensional_rayleigh(a[0], a[1], a[2], a[3], a[4], a[5], out, d);
 case 22: return rm_dimensional_richardson(a[0], a[1], a[2], a[3], a[4], out, d);
 case 23: return rm_dimensional_eckert(a[0], a[1], a[2], out, d);
 default: return RM_DIMENSIONAL_UNKNOWN_ERROR;
 }
}
static int32_t dispatch_f32(int id, float *a, float *out, rm_dimensional_error_detail *d) {
 switch (id) {
 case 0: return rm_dimensional_reynolds_f32(a[0], a[1], a[2], a[3], out, d);
 case 1: return rm_dimensional_reynolds_kinematic_f32(a[0], a[1], a[2], out, d);
 case 2: return rm_dimensional_mach_f32(a[0], a[1], out, d);
 case 3: return rm_dimensional_froude_f32(a[0], a[1], a[2], out, d);
 case 4: return rm_dimensional_euler_f32(a[0], a[1], a[2], out, d);
 case 5: return rm_dimensional_strouhal_f32(a[0], a[1], a[2], out, d);
 case 6: return rm_dimensional_knudsen_f32(a[0], a[1], out, d);
 case 7: return rm_dimensional_weber_f32(a[0], a[1], a[2], a[3], out, d);
 case 8: return rm_dimensional_capillary_f32(a[0], a[1], a[2], out, d);
 case 9: return rm_dimensional_bond_f32(a[0], a[1], a[2], a[3], out, d);
 case 10: return rm_dimensional_prandtl_f32(a[0], a[1], a[2], out, d);
 case 11: return rm_dimensional_nusselt_f32(a[0], a[1], a[2], out, d);
 case 12: return rm_dimensional_biot_f32(a[0], a[1], a[2], out, d);
 case 13: return rm_dimensional_peclet_f32(a[0], a[1], a[2], out, d);
 case 14: return rm_dimensional_stanton_f32(a[0], a[1], a[2], a[3], out, d);
 case 15: return rm_dimensional_fourier_f32(a[0], a[1], a[2], out, d);
 case 16: return rm_dimensional_schmidt_f32(a[0], a[1], out, d);
 case 17: return rm_dimensional_sherwood_f32(a[0], a[1], a[2], out, d);
 case 18: return rm_dimensional_lewis_f32(a[0], a[1], out, d);
 case 19: return rm_dimensional_mass_peclet_f32(a[0], a[1], a[2], out, d);
 case 20: return rm_dimensional_grashof_f32(a[0], a[1], a[2], a[3], a[4], out, d);
 case 21: return rm_dimensional_rayleigh_f32(a[0], a[1], a[2], a[3], a[4], a[5], out, d);
 case 22: return rm_dimensional_richardson_f32(a[0], a[1], a[2], a[3], a[4], out, d);
 case 23: return rm_dimensional_eckert_f32(a[0], a[1], a[2], out, d);
 default: return RM_DIMENSIONAL_UNKNOWN_ERROR;
 }
}
*/
import "C"

import (
	"fmt"

	d "github.com/ricemath/ricemath-dimensional-rust/go"
)

func status(code C.int32_t, detail *C.rm_dimensional_error_detail) error {
	switch C.rm_dimensional_error_kind(code) {
	case C.RM_DIMENSIONAL_OK:
		return nil
	case C.RM_DIMENSIONAL_INVALID_INPUT:
		return &d.InvalidInputError{Name: C.GoString(&detail.field[0]), Reason: C.GoString(&detail.reason[0])}
	case C.RM_DIMENSIONAL_NO_VALUE:
		return &d.NoValueError{Reason: C.GoString(&detail.reason[0])}
	default:
		return fmt.Errorf("dimensional cgo status %s (%d)", C.GoString(C.rm_dimensional_error_kind_name(code)), int32(code))
	}
}

func call64(id int, a [6]float64) (float64, error) {
	var args [6]C.double
	for i, v := range a {
		args[i] = C.double(v)
	}
	var out C.double
	var detail C.rm_dimensional_error_detail
	code := C.dispatch(C.int(id), &args[0], &out, &detail)
	return float64(out), status(code, &detail)
}

func call32(id int, a [6]float32) (float32, error) {
	var args [6]C.float
	for i, v := range a {
		args[i] = C.float(v)
	}
	var out C.float
	var detail C.rm_dimensional_error_detail
	code := C.dispatch_f32(C.int(id), &args[0], &out, &detail)
	return float32(out), status(code, &detail)
}

// Reynolds returns the Rust reynolds result in float64; input rules and errors match dimensional.Reynolds.
func Reynolds(rho, v, l, mu float64) (float64, error) { return call64(0, [6]float64{rho, v, l, mu}) }

// ReynoldsF32 returns the Rust reynolds result in float32; input rules and errors match dimensional.Reynolds.
func ReynoldsF32(rho, v, l, mu float32) (float32, error) { return call32(0, [6]float32{rho, v, l, mu}) }

// ReynoldsKinematic returns the Rust reynolds_kinematic result in float64; input rules and errors match dimensional.ReynoldsKinematic.
func ReynoldsKinematic(v, l, nu float64) (float64, error) { return call64(1, [6]float64{v, l, nu}) }

// ReynoldsKinematicF32 returns the Rust reynolds_kinematic result in float32; input rules and errors match dimensional.ReynoldsKinematic.
func ReynoldsKinematicF32(v, l, nu float32) (float32, error) { return call32(1, [6]float32{v, l, nu}) }

// Mach returns the Rust mach result in float64; input rules and errors match dimensional.Mach.
func Mach(v, c float64) (float64, error) { return call64(2, [6]float64{v, c}) }

// MachF32 returns the Rust mach result in float32; input rules and errors match dimensional.Mach.
func MachF32(v, c float32) (float32, error) { return call32(2, [6]float32{v, c}) }

// Froude returns the Rust froude result in float64; input rules and errors match dimensional.Froude.
func Froude(v, g, l float64) (float64, error) { return call64(3, [6]float64{v, g, l}) }

// FroudeF32 returns the Rust froude result in float32; input rules and errors match dimensional.Froude.
func FroudeF32(v, g, l float32) (float32, error) { return call32(3, [6]float32{v, g, l}) }

// Euler returns the Rust euler result in float64; input rules and errors match dimensional.Euler.
func Euler(dp, rho, v float64) (float64, error) { return call64(4, [6]float64{dp, rho, v}) }

// EulerF32 returns the Rust euler result in float32; input rules and errors match dimensional.Euler.
func EulerF32(dp, rho, v float32) (float32, error) { return call32(4, [6]float32{dp, rho, v}) }

// Strouhal returns the Rust strouhal result in float64; input rules and errors match dimensional.Strouhal.
func Strouhal(f, l, v float64) (float64, error) { return call64(5, [6]float64{f, l, v}) }

// StrouhalF32 returns the Rust strouhal result in float32; input rules and errors match dimensional.Strouhal.
func StrouhalF32(f, l, v float32) (float32, error) { return call32(5, [6]float32{f, l, v}) }

// Knudsen returns the Rust knudsen result in float64; input rules and errors match dimensional.Knudsen.
func Knudsen(lambda, l float64) (float64, error) { return call64(6, [6]float64{lambda, l}) }

// KnudsenF32 returns the Rust knudsen result in float32; input rules and errors match dimensional.Knudsen.
func KnudsenF32(lambda, l float32) (float32, error) { return call32(6, [6]float32{lambda, l}) }

// Weber returns the Rust weber result in float64; input rules and errors match dimensional.Weber.
func Weber(rho, v, l, sigma float64) (float64, error) { return call64(7, [6]float64{rho, v, l, sigma}) }

// WeberF32 returns the Rust weber result in float32; input rules and errors match dimensional.Weber.
func WeberF32(rho, v, l, sigma float32) (float32, error) {
	return call32(7, [6]float32{rho, v, l, sigma})
}

// Capillary returns the Rust capillary result in float64; input rules and errors match dimensional.Capillary.
func Capillary(mu, v, sigma float64) (float64, error) { return call64(8, [6]float64{mu, v, sigma}) }

// CapillaryF32 returns the Rust capillary result in float32; input rules and errors match dimensional.Capillary.
func CapillaryF32(mu, v, sigma float32) (float32, error) { return call32(8, [6]float32{mu, v, sigma}) }

// Bond returns the Rust bond result in float64; input rules and errors match dimensional.Bond.
func Bond(drho, g, l, sigma float64) (float64, error) {
	return call64(9, [6]float64{drho, g, l, sigma})
}

// BondF32 returns the Rust bond result in float32; input rules and errors match dimensional.Bond.
func BondF32(drho, g, l, sigma float32) (float32, error) {
	return call32(9, [6]float32{drho, g, l, sigma})
}

// Prandtl returns the Rust prandtl result in float64; input rules and errors match dimensional.Prandtl.
func Prandtl(cp, mu, k float64) (float64, error) { return call64(10, [6]float64{cp, mu, k}) }

// PrandtlF32 returns the Rust prandtl result in float32; input rules and errors match dimensional.Prandtl.
func PrandtlF32(cp, mu, k float32) (float32, error) { return call32(10, [6]float32{cp, mu, k}) }

// Nusselt returns the Rust nusselt result in float64; input rules and errors match dimensional.Nusselt.
func Nusselt(h, l, k float64) (float64, error) { return call64(11, [6]float64{h, l, k}) }

// NusseltF32 returns the Rust nusselt result in float32; input rules and errors match dimensional.Nusselt.
func NusseltF32(h, l, k float32) (float32, error) { return call32(11, [6]float32{h, l, k}) }

// Biot returns the Rust biot result in float64; input rules and errors match dimensional.Biot.
func Biot(h, l, k float64) (float64, error) { return call64(12, [6]float64{h, l, k}) }

// BiotF32 returns the Rust biot result in float32; input rules and errors match dimensional.Biot.
func BiotF32(h, l, k float32) (float32, error) { return call32(12, [6]float32{h, l, k}) }

// Peclet returns the Rust peclet result in float64; input rules and errors match dimensional.Peclet.
func Peclet(v, l, alpha float64) (float64, error) { return call64(13, [6]float64{v, l, alpha}) }

// PecletF32 returns the Rust peclet result in float32; input rules and errors match dimensional.Peclet.
func PecletF32(v, l, alpha float32) (float32, error) { return call32(13, [6]float32{v, l, alpha}) }

// Stanton returns the Rust stanton result in float64; input rules and errors match dimensional.Stanton.
func Stanton(h, rho, v, cp float64) (float64, error) { return call64(14, [6]float64{h, rho, v, cp}) }

// StantonF32 returns the Rust stanton result in float32; input rules and errors match dimensional.Stanton.
func StantonF32(h, rho, v, cp float32) (float32, error) { return call32(14, [6]float32{h, rho, v, cp}) }

// Fourier returns the Rust fourier result in float64; input rules and errors match dimensional.Fourier.
func Fourier(alpha, t, l float64) (float64, error) { return call64(15, [6]float64{alpha, t, l}) }

// FourierF32 returns the Rust fourier result in float32; input rules and errors match dimensional.Fourier.
func FourierF32(alpha, t, l float32) (float32, error) { return call32(15, [6]float32{alpha, t, l}) }

// Schmidt returns the Rust schmidt result in float64; input rules and errors match dimensional.Schmidt.
func Schmidt(nu, d float64) (float64, error) { return call64(16, [6]float64{nu, d}) }

// SchmidtF32 returns the Rust schmidt result in float32; input rules and errors match dimensional.Schmidt.
func SchmidtF32(nu, d float32) (float32, error) { return call32(16, [6]float32{nu, d}) }

// Sherwood returns the Rust sherwood result in float64; input rules and errors match dimensional.Sherwood.
func Sherwood(hm, l, d float64) (float64, error) { return call64(17, [6]float64{hm, l, d}) }

// SherwoodF32 returns the Rust sherwood result in float32; input rules and errors match dimensional.Sherwood.
func SherwoodF32(hm, l, d float32) (float32, error) { return call32(17, [6]float32{hm, l, d}) }

// Lewis returns the Rust lewis result in float64; input rules and errors match dimensional.Lewis.
func Lewis(alpha, d float64) (float64, error) { return call64(18, [6]float64{alpha, d}) }

// LewisF32 returns the Rust lewis result in float32; input rules and errors match dimensional.Lewis.
func LewisF32(alpha, d float32) (float32, error) { return call32(18, [6]float32{alpha, d}) }

// MassPeclet returns the Rust mass_peclet result in float64; input rules and errors match dimensional.MassPeclet.
func MassPeclet(v, l, d float64) (float64, error) { return call64(19, [6]float64{v, l, d}) }

// MassPecletF32 returns the Rust mass_peclet result in float32; input rules and errors match dimensional.MassPeclet.
func MassPecletF32(v, l, d float32) (float32, error) { return call32(19, [6]float32{v, l, d}) }

// Grashof returns the Rust grashof result in float64; input rules and errors match dimensional.Grashof.
func Grashof(g, beta, dt, l, nu float64) (float64, error) {
	return call64(20, [6]float64{g, beta, dt, l, nu})
}

// GrashofF32 returns the Rust grashof result in float32; input rules and errors match dimensional.Grashof.
func GrashofF32(g, beta, dt, l, nu float32) (float32, error) {
	return call32(20, [6]float32{g, beta, dt, l, nu})
}

// Rayleigh returns the Rust rayleigh result in float64; input rules and errors match dimensional.Rayleigh.
func Rayleigh(g, beta, dt, l, nu, alpha float64) (float64, error) {
	return call64(21, [6]float64{g, beta, dt, l, nu, alpha})
}

// RayleighF32 returns the Rust rayleigh result in float32; input rules and errors match dimensional.Rayleigh.
func RayleighF32(g, beta, dt, l, nu, alpha float32) (float32, error) {
	return call32(21, [6]float32{g, beta, dt, l, nu, alpha})
}

// Richardson returns the Rust richardson result in float64; input rules and errors match dimensional.Richardson.
func Richardson(g, beta, dt, l, v float64) (float64, error) {
	return call64(22, [6]float64{g, beta, dt, l, v})
}

// RichardsonF32 returns the Rust richardson result in float32; input rules and errors match dimensional.Richardson.
func RichardsonF32(g, beta, dt, l, v float32) (float32, error) {
	return call32(22, [6]float32{g, beta, dt, l, v})
}

// Eckert returns the Rust eckert result in float64; input rules and errors match dimensional.Eckert.
func Eckert(v, cp, dt float64) (float64, error) { return call64(23, [6]float64{v, cp, dt}) }

// EckertF32 returns the Rust eckert result in float32; input rules and errors match dimensional.Eckert.
func EckertF32(v, cp, dt float32) (float32, error) { return call32(23, [6]float32{v, cp, dt}) }

// Dimension holds SI base exponents in the order M L T I Theta N J.
type Dimension d.Dimension

// NewDimension constructs a dimension without fallible arithmetic.
func NewDimension(m, l, t, i, theta, n, j int32) Dimension {
	return Dimension(d.NewDimension(m, l, t, i, theta, n, j))
}

// IsDimensionless reports whether all exponents are zero.
func (v Dimension) IsDimensionless() bool { return v == (Dimension{}) }

func cdim(v Dimension) C.rm_dimensional_dimension {
	var out C.rm_dimensional_dimension
	for i, x := range v.Exponents {
		out.exponents[i] = C.int32_t(x)
	}
	return out
}

func dimension(v C.rm_dimensional_dimension) Dimension {
	var out Dimension
	for i, x := range v.exponents {
		out.Exponents[i] = int32(x)
	}
	return out
}

// Product returns the checked Rust product of dimensions.
func (v Dimension) Product(b Dimension) (Dimension, error) {
	a, other := cdim(v), cdim(b)
	var out C.rm_dimensional_dimension
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_dimension_product(&a, &other, &out, &detail)
	return dimension(out), status(code, &detail)
}

// Quotient returns the checked Rust quotient of dimensions.
func (v Dimension) Quotient(b Dimension) (Dimension, error) {
	a, other := cdim(v), cdim(b)
	var out C.rm_dimensional_dimension
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_dimension_quotient(&a, &other, &out, &detail)
	return dimension(out), status(code, &detail)
}

// Power returns the checked Rust integer power of a dimension.
func (v Dimension) Power(k int32) (Dimension, error) {
	a := cdim(v)
	var out C.rm_dimensional_dimension
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_dimension_power(&a, C.int32_t(k), &out, &detail)
	return dimension(out), status(code, &detail)
}

// Rational stores a reduced fraction returned by Rust; construct it with NewRational.
type Rational struct{ value C.rm_dimensional_rational }

// NewRational reduces a fraction; a zero divisor is invalid input.
func NewRational(num, den int64) (Rational, error) {
	var out Rational
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_rational_new(C.int64_t(num), C.int64_t(den), &out.value, &detail)
	return out, status(code, &detail)
}

// RationalFromInt constructs an integer fraction.
func RationalFromInt(n int64) Rational {
	return Rational{C.rm_dimensional_rational{num: C.int64_t(n), den: 1}}
}

// Numer returns the numerator.
func (r Rational) Numer() int64 { return int64(r.value.num) }

// Denom returns the denominator.
func (r Rational) Denom() int64 { return int64(r.value.den) }

// IsZero reports whether the numerator is zero.
func (r Rational) IsZero() bool { return r.Numer() == 0 }

// IsInteger reports whether the denominator is one.
func (r Rational) IsInteger() bool { return r.Denom() == 1 }

// String formats the fraction.
func (r Rational) String() string {
	if r.IsInteger() {
		return fmt.Sprint(r.Numer())
	}
	return fmt.Sprintf("%d/%d", r.Numer(), r.Denom())
}

// CheckedAdd returns the checked Rust rational result.
func (r Rational) CheckedAdd(b Rational) (Rational, error) {
	var out Rational
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_rational_checked_add(&r.value, &b.value, &out.value, &detail)
	return out, status(code, &detail)
}

// CheckedSub returns the checked Rust rational result.
func (r Rational) CheckedSub(b Rational) (Rational, error) {
	var out Rational
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_rational_checked_sub(&r.value, &b.value, &out.value, &detail)
	return out, status(code, &detail)
}

// CheckedMul returns the checked Rust rational result.
func (r Rational) CheckedMul(b Rational) (Rational, error) {
	var out Rational
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_rational_checked_mul(&r.value, &b.value, &out.value, &detail)
	return out, status(code, &detail)
}

// CheckedDiv returns the checked Rust rational result.
func (r Rational) CheckedDiv(b Rational) (Rational, error) {
	var out Rational
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_rational_checked_div(&r.value, &b.value, &out.value, &detail)
	return out, status(code, &detail)
}

// CheckedNeg returns the checked Rust rational result.
func (r Rational) CheckedNeg() (Rational, error) {
	var out Rational
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_rational_checked_neg(&r.value, &out.value, &detail)
	return out, status(code, &detail)
}

// MaxVariables is the maximum matrix column count.
const MaxVariables = 16

// MaxExponent is the maximum matrix input exponent magnitude.
const MaxExponent = 16

func nonnull[T any](n int) []T { return make([]T, max(1, n)) }
func cvars(vars []Dimension) []C.rm_dimensional_dimension {
	out := nonnull[C.rm_dimensional_dimension](len(vars))
	for i, v := range vars {
		out[i] = cdim(v)
	}
	return out
}

// Echelon holds Rust's exact reduced matrix.
type Echelon struct{ value C.rm_dimensional_echelon }

// NewEchelon computes the exact reduced row echelon form.
func NewEchelon(vars []Dimension) (Echelon, error) {
	a := cvars(vars)
	var out Echelon
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_echelon_form(&a[0], C.size_t(len(vars)), &out.value, &detail)
	return out, status(code, &detail)
}

// Rank returns the number of pivots.
func (e Echelon) Rank() int { return int(e.value.rank) }

// Variables returns the column count.
func (e Echelon) Variables() int { return int(e.value.variables) }

// Pivots returns a copy of the pivot indices.
func (e Echelon) Pivots() []int {
	out := make([]int, e.Rank())
	for i := range out {
		out[i] = int(e.value.pivots[i])
	}
	return out
}

// Entry returns a coefficient, or zero outside the stored matrix.
func (e Echelon) Entry(row, column int) Rational {
	if row < 0 || row >= 7 || column < 0 || column >= 16 {
		return RationalFromInt(0)
	}
	return Rational{e.value.entries[row][column]}
}

// Rank computes the exact dimension matrix rank.
func Rank(vars []Dimension) (int, error) {
	a := cvars(vars)
	var out C.size_t
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_rank(&a[0], C.size_t(len(vars)), &out, &detail)
	return int(out), status(code, &detail)
}

// ProductDimension computes the checked product of integer powers of dimensions.
func ProductDimension(vars []Dimension, exponents []int64) (Dimension, error) {
	a := cvars(vars)
	powers := nonnull[C.int64_t](len(exponents))
	for i, v := range exponents {
		powers[i] = C.int64_t(v)
	}
	var out C.rm_dimensional_dimension
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_product_dimension(&a[0], C.size_t(len(vars)), &powers[0], C.size_t(len(exponents)), &out, &detail)
	return dimension(out), status(code, &detail)
}

// DefaultRepeating writes the first independent column indices; unused output stays intact.
func DefaultRepeating(vars []Dimension, out []int) (int, error) {
	a := cvars(vars)
	indices := nonnull[C.size_t](len(out))
	var count C.size_t
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_default_repeating(&a[0], C.size_t(len(vars)), &indices[0], C.size_t(len(out)), &count, &detail)
	if err := status(code, &detail); err != nil {
		return 0, err
	}
	for i := range int(count) {
		out[i] = int(indices[i])
	}
	return int(count), nil
}

func checkRows[T any](out [][]T, count int) error {
	for _, row := range out[:count] {
		if len(row) < MaxVariables {
			return &d.InvalidInputError{Name: "out", Reason: "each row must hold 16 entries"}
		}
	}
	return nil
}

// NullspaceBasis writes primitive integer nullspace vectors; unused output stays intact.
func NullspaceBasis(vars []Dimension, out [][]int64) (int, error) {
	a := cvars(vars)
	rows := nonnull[[16]C.int64_t](len(out))
	var count C.size_t
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_nullspace_basis(&a[0], C.size_t(len(vars)), &rows[0], C.size_t(len(out)), &count, &detail)
	if err := status(code, &detail); err != nil {
		return 0, err
	}
	if err := checkRows(out, int(count)); err != nil {
		return 0, err
	}
	for i := range int(count) {
		for j, v := range rows[i] {
			out[i][j] = int64(v)
		}
	}
	return int(count), nil
}

// PiGroups writes rational exponents for the requested repeating set.
func PiGroups(vars []Dimension, repeating []int, out [][]Rational) (int, error) {
	a := cvars(vars)
	indices := nonnull[C.size_t](len(repeating))
	for i, v := range repeating {
		indices[i] = C.size_t(v)
	}
	rows := nonnull[[16]C.rm_dimensional_rational](len(out))
	var count C.size_t
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_pi_groups(&a[0], C.size_t(len(vars)), &indices[0], C.size_t(len(repeating)), &rows[0], C.size_t(len(out)), &count, &detail)
	if err := status(code, &detail); err != nil {
		return 0, err
	}
	if err := checkRows(out, int(count)); err != nil {
		return 0, err
	}
	for i := range int(count) {
		for j, v := range rows[i] {
			out[i][j] = Rational{v}
		}
	}
	return int(count), nil
}

func chars(text string) []C.char {
	out := nonnull[C.char](len(text))
	for i := range len(text) {
		out[i] = C.char(text[i])
	}
	return out
}

// FormatDimension writes dimension notation to buf, including its final zero byte.
func FormatDimension(v Dimension, buf []uint8) (string, error) {
	a := cdim(v)
	out := nonnull[C.char](len(buf))
	var count C.size_t
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_format_dimension(&a, &out[0], C.size_t(len(buf)), &count, &detail)
	if err := status(code, &detail); err != nil {
		return "", err
	}
	for i := range int(count) + 1 {
		buf[i] = byte(out[i])
	}
	return C.GoStringN(&out[0], C.int(count)), nil
}

// ParseDimension parses UTF-8 dimension notation.
func ParseDimension(text string) (Dimension, error) {
	a := chars(text)
	var out C.rm_dimensional_dimension
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_parse_dimension(&a[0], C.size_t(len(text)), &out, &detail)
	return dimension(out), status(code, &detail)
}

// Factor describes one factor in a named dimensionless number.
type Factor = d.Factor

// Number describes a named dimensionless number.
type Number = d.Number

func number(v *C.rm_dimensional_number) Number {
	out := Number{Symbol: C.GoString(&v.symbol[0]), Name: C.GoString(&v.name[0]), Function: C.GoString(&v.function[0]), Definition: C.GoString(&v.definition[0]), Denominator: int32(v.denominator), Factors: make([]Factor, int(v.factor_count))}
	for i := range out.Factors {
		f := &v.factors[i]
		out.Factors[i] = Factor{Name: C.GoString(&f.name[0]), Dimension: d.Dimension(dimension(f.dimension)), Exponent: int32(f.exponent)}
	}
	return out
}

// Find copies the catalog entry for symbol, or reports that it was absent.
func Find(symbol string) (Number, bool) {
	a := chars(symbol)
	var out C.rm_dimensional_number
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_find(&a[0], C.size_t(len(symbol)), &out, &detail)
	if code != 0 {
		return Number{}, false
	}
	return number(&out), true
}

// Catalog copies all definitions from the Rust catalog.
func Catalog() []Number {
	out := make([]Number, int(C.rm_dimensional_catalog_len()))
	for i := range out {
		var v C.rm_dimensional_number
		var detail C.rm_dimensional_error_detail
		code := C.rm_dimensional_catalog(C.size_t(i), &v, &detail)
		if err := status(code, &detail); err != nil {
			panic(err)
		}
		out[i] = number(&v)
	}
	return out
}
