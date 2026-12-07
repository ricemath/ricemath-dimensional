//go:build cgo

package dimensionalcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_dimensional_capi.a -ldl -lpthread -lm
#include "ricemath_dimensional.h"
#define FLOAT_CASES(X) \
 X(0, reynolds, a[0], a[1], a[2], a[3]) \
 X(1, reynolds_kinematic, a[0], a[1], a[2]) \
 X(2, mach, a[0], a[1]) \
 X(3, froude, a[0], a[1], a[2]) \
 X(4, euler, a[0], a[1], a[2]) \
 X(5, strouhal, a[0], a[1], a[2]) \
 X(6, knudsen, a[0], a[1]) \
 X(7, weber, a[0], a[1], a[2], a[3]) \
 X(8, capillary, a[0], a[1], a[2]) \
 X(9, bond, a[0], a[1], a[2], a[3]) \
 X(10, prandtl, a[0], a[1], a[2]) \
 X(11, nusselt, a[0], a[1], a[2]) \
 X(12, biot, a[0], a[1], a[2]) \
 X(13, peclet, a[0], a[1], a[2]) \
 X(14, stanton, a[0], a[1], a[2], a[3]) \
 X(15, fourier, a[0], a[1], a[2]) \
 X(16, schmidt, a[0], a[1]) \
 X(17, sherwood, a[0], a[1], a[2]) \
 X(18, lewis, a[0], a[1]) \
 X(19, mass_peclet, a[0], a[1], a[2]) \
 X(20, grashof, a[0], a[1], a[2], a[3], a[4]) \
 X(21, rayleigh, a[0], a[1], a[2], a[3], a[4], a[5]) \
 X(22, richardson, a[0], a[1], a[2], a[3], a[4]) \
 X(23, eckert, a[0], a[1], a[2]) \
 X(24, archimedes, a[0], a[1], a[2], a[3], a[4]) \
 X(25, galilei, a[0], a[1], a[2]) \
 X(26, morton, a[0], a[1], a[2], a[3], a[4]) \
 X(27, ohnesorge, a[0], a[1], a[2], a[3]) \
 X(28, dean, a[0], a[1], a[2], a[3], a[4]) \
 X(29, rossby, a[0], a[1], a[2]) \
 X(30, ekman, a[0], a[1], a[2]) \
 X(31, cauchy, a[0], a[1], a[2]) \
 X(32, stokes_number, a[0], a[1], a[2]) \
 X(33, hartmann, a[0], a[1], a[2], a[3]) \
 X(34, jakob, a[0], a[1], a[2]) \
 X(35, stefan, a[0], a[1], a[2]) \
 X(36, graetz, a[0], a[1], a[2], a[3]) \
 X(37, boiling, a[0], a[1], a[2]) \
 X(38, damkohler, a[0], a[1], a[2]) \
 X(39, thiele_modulus, a[0], a[1], a[2]) \
 X(40, mass_stanton, a[0], a[1]) \
 X(41, mass_biot, a[0], a[1], a[2])
#define CALL64(id, name, ...) case id: return rm_dimensional_##name(__VA_ARGS__, out, d);
#define CALL32(id, name, ...) case id: return rm_dimensional_##name##_f32(__VA_ARGS__, out, d);
static int32_t dispatch(int id, double *a, double *out, rm_dimensional_error_detail *d) {
 switch (id) { FLOAT_CASES(CALL64) default: return RM_DIMENSIONAL_UNKNOWN_ERROR; }
}
static int32_t dispatch_f32(int id, float *a, float *out, rm_dimensional_error_detail *d) {
 switch (id) { FLOAT_CASES(CALL32) default: return RM_DIMENSIONAL_UNKNOWN_ERROR; }
}
*/
import "C"

import (
	"fmt"

	dimensional "github.com/ricemath/ricemath-dimensional-rust/go"
)

func status(code C.int32_t, detail *C.rm_dimensional_error_detail) error {
	switch C.rm_dimensional_error_kind(code) {
	case C.RM_DIMENSIONAL_OK:
		return nil
	case C.RM_DIMENSIONAL_INVALID_INPUT:
		return &dimensional.InvalidInputError{Name: C.GoString(&detail.field[0]), Reason: C.GoString(&detail.reason[0])}
	case C.RM_DIMENSIONAL_NO_VALUE:
		return &dimensional.NoValueError{Reason: C.GoString(&detail.reason[0])}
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

// Archimedes returns the Rust archimedes result in float64; input rules and errors match dimensional.Archimedes.
func Archimedes(rho, drho, g, l, mu float64) (float64, error) {
	return call64(24, [6]float64{rho, drho, g, l, mu})
}

// ArchimedesF32 returns the Rust archimedes result in float32; input rules and errors match dimensional.Archimedes.
func ArchimedesF32(rho, drho, g, l, mu float32) (float32, error) {
	return call32(24, [6]float32{rho, drho, g, l, mu})
}

// Galilei returns the Rust galilei result in float64; input rules and errors match dimensional.Galilei.
func Galilei(g, l, nu float64) (float64, error) {
	return call64(25, [6]float64{g, l, nu})
}

// GalileiF32 returns the Rust galilei result in float32; input rules and errors match dimensional.Galilei.
func GalileiF32(g, l, nu float32) (float32, error) {
	return call32(25, [6]float32{g, l, nu})
}

// Morton returns the Rust morton result in float64; input rules and errors match dimensional.Morton.
func Morton(g, mu, drho, rho, sigma float64) (float64, error) {
	return call64(26, [6]float64{g, mu, drho, rho, sigma})
}

// MortonF32 returns the Rust morton result in float32; input rules and errors match dimensional.Morton.
func MortonF32(g, mu, drho, rho, sigma float32) (float32, error) {
	return call32(26, [6]float32{g, mu, drho, rho, sigma})
}

// Ohnesorge returns the Rust ohnesorge result in float64; input rules and errors match dimensional.Ohnesorge.
func Ohnesorge(mu, rho, sigma, l float64) (float64, error) {
	return call64(27, [6]float64{mu, rho, sigma, l})
}

// OhnesorgeF32 returns the Rust ohnesorge result in float32; input rules and errors match dimensional.Ohnesorge.
func OhnesorgeF32(mu, rho, sigma, l float32) (float32, error) {
	return call32(27, [6]float32{mu, rho, sigma, l})
}

// Dean returns the Rust dean result in float64; input rules and errors match dimensional.Dean.
func Dean(rho, v, d, mu, dc float64) (float64, error) {
	return call64(28, [6]float64{rho, v, d, mu, dc})
}

// DeanF32 returns the Rust dean result in float32; input rules and errors match dimensional.Dean.
func DeanF32(rho, v, d, mu, dc float32) (float32, error) {
	return call32(28, [6]float32{rho, v, d, mu, dc})
}

// Rossby returns the Rust rossby result in float64; input rules and errors match dimensional.Rossby.
func Rossby(v, f, l float64) (float64, error) {
	return call64(29, [6]float64{v, f, l})
}

// RossbyF32 returns the Rust rossby result in float32; input rules and errors match dimensional.Rossby.
func RossbyF32(v, f, l float32) (float32, error) {
	return call32(29, [6]float32{v, f, l})
}

// Ekman returns the Rust ekman result in float64; input rules and errors match dimensional.Ekman.
func Ekman(nu, f, l float64) (float64, error) {
	return call64(30, [6]float64{nu, f, l})
}

// EkmanF32 returns the Rust ekman result in float32; input rules and errors match dimensional.Ekman.
func EkmanF32(nu, f, l float32) (float32, error) {
	return call32(30, [6]float32{nu, f, l})
}

// Cauchy returns the Rust cauchy result in float64; input rules and errors match dimensional.Cauchy.
func Cauchy(rho, v, kBulk float64) (float64, error) {
	return call64(31, [6]float64{rho, v, kBulk})
}

// CauchyF32 returns the Rust cauchy result in float32; input rules and errors match dimensional.Cauchy.
func CauchyF32(rho, v, kBulk float32) (float32, error) {
	return call32(31, [6]float32{rho, v, kBulk})
}

// StokesNumber returns the Rust stokes_number result in float64; input rules and errors match dimensional.StokesNumber.
func StokesNumber(tau, v, l float64) (float64, error) {
	return call64(32, [6]float64{tau, v, l})
}

// StokesNumberF32 returns the Rust stokes_number result in float32; input rules and errors match dimensional.StokesNumber.
func StokesNumberF32(tau, v, l float32) (float32, error) {
	return call32(32, [6]float32{tau, v, l})
}

// Hartmann returns the Rust hartmann result in float64; input rules and errors match dimensional.Hartmann.
func Hartmann(b, l, sigmaE, mu float64) (float64, error) {
	return call64(33, [6]float64{b, l, sigmaE, mu})
}

// HartmannF32 returns the Rust hartmann result in float32; input rules and errors match dimensional.Hartmann.
func HartmannF32(b, l, sigmaE, mu float32) (float32, error) {
	return call32(33, [6]float32{b, l, sigmaE, mu})
}

// Jakob returns the Rust jakob result in float64; input rules and errors match dimensional.Jakob.
func Jakob(cp, dt, hFg float64) (float64, error) {
	return call64(34, [6]float64{cp, dt, hFg})
}

// JakobF32 returns the Rust jakob result in float32; input rules and errors match dimensional.Jakob.
func JakobF32(cp, dt, hFg float32) (float32, error) {
	return call32(34, [6]float32{cp, dt, hFg})
}

// Stefan returns the Rust stefan result in float64; input rules and errors match dimensional.Stefan.
func Stefan(cp, dt, lf float64) (float64, error) {
	return call64(35, [6]float64{cp, dt, lf})
}

// StefanF32 returns the Rust stefan result in float32; input rules and errors match dimensional.Stefan.
func StefanF32(cp, dt, lf float32) (float32, error) {
	return call32(35, [6]float32{cp, dt, lf})
}

// Graetz returns the Rust graetz result in float64; input rules and errors match dimensional.Graetz.
func Graetz(v, d, x, alpha float64) (float64, error) {
	return call64(36, [6]float64{v, d, x, alpha})
}

// GraetzF32 returns the Rust graetz result in float32; input rules and errors match dimensional.Graetz.
func GraetzF32(v, d, x, alpha float32) (float32, error) {
	return call32(36, [6]float32{v, d, x, alpha})
}

// Boiling returns the Rust boiling result in float64; input rules and errors match dimensional.Boiling.
func Boiling(q, massFlux, hFg float64) (float64, error) {
	return call64(37, [6]float64{q, massFlux, hFg})
}

// BoilingF32 returns the Rust boiling result in float32; input rules and errors match dimensional.Boiling.
func BoilingF32(q, massFlux, hFg float32) (float32, error) {
	return call32(37, [6]float32{q, massFlux, hFg})
}

// Damkohler returns the Rust damkohler result in float64; input rules and errors match dimensional.Damkohler.
func Damkohler(k, l, v float64) (float64, error) {
	return call64(38, [6]float64{k, l, v})
}

// DamkohlerF32 returns the Rust damkohler result in float32; input rules and errors match dimensional.Damkohler.
func DamkohlerF32(k, l, v float32) (float32, error) {
	return call32(38, [6]float32{k, l, v})
}

// ThieleModulus returns the Rust thiele_modulus result in float64; input rules and errors match dimensional.ThieleModulus.
func ThieleModulus(l, k, d float64) (float64, error) {
	return call64(39, [6]float64{l, k, d})
}

// ThieleModulusF32 returns the Rust thiele_modulus result in float32; input rules and errors match dimensional.ThieleModulus.
func ThieleModulusF32(l, k, d float32) (float32, error) {
	return call32(39, [6]float32{l, k, d})
}

// MassStanton returns the Rust mass_stanton result in float64; input rules and errors match dimensional.MassStanton.
func MassStanton(hm, v float64) (float64, error) {
	return call64(40, [6]float64{hm, v})
}

// MassStantonF32 returns the Rust mass_stanton result in float32; input rules and errors match dimensional.MassStanton.
func MassStantonF32(hm, v float32) (float32, error) {
	return call32(40, [6]float32{hm, v})
}

// MassBiot returns the Rust mass_biot result in float64; input rules and errors match dimensional.MassBiot.
func MassBiot(hm, l, d float64) (float64, error) {
	return call64(41, [6]float64{hm, l, d})
}

// MassBiotF32 returns the Rust mass_biot result in float32; input rules and errors match dimensional.MassBiot.
func MassBiotF32(hm, l, d float32) (float32, error) {
	return call32(41, [6]float32{hm, l, d})
}

// PiValue evaluates the Rust pi_value result in float64; input rules and errors match dimensional.PiValue.
func PiValue(group []Rational, values []float64) (float64, error) {
	g := crationals(group)
	v := nonnull[C.double](len(values))
	for i, x := range values {
		v[i] = C.double(x)
	}
	var out C.double
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_pi_value(&g[0], C.size_t(len(group)), &v[0], C.size_t(len(values)), &out, &detail)
	return float64(out), status(code, &detail)
}

// PiValueF32 evaluates the Rust pi_value result in float32; input rules and errors match dimensional.PiValue.
func PiValueF32(group []Rational, values []float32) (float32, error) {
	g := crationals(group)
	v := nonnull[C.float](len(values))
	for i, x := range values {
		v[i] = C.float(x)
	}
	var out C.float
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_pi_value_f32(&g[0], C.size_t(len(group)), &v[0], C.size_t(len(values)), &out, &detail)
	return float32(out), status(code, &detail)
}

// PrototypeValue solves the Rust prototype_value result in float64; input rules and errors match dimensional.PrototypeValue.
func PrototypeValue(group []Rational, model, prototype []float64, unknown int) (float64, error) {
	g := crationals(group)
	m := nonnull[C.double](len(model))
	for i, x := range model {
		m[i] = C.double(x)
	}
	p := nonnull[C.double](len(prototype))
	for i, x := range prototype {
		p[i] = C.double(x)
	}
	var out C.double
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_prototype_value(&g[0], C.size_t(len(group)), &m[0], C.size_t(len(model)), &p[0], C.size_t(len(prototype)), C.size_t(unknown), &out, &detail)
	return float64(out), status(code, &detail)
}

// PrototypeValueF32 solves the Rust prototype_value result in float32; input rules and errors match dimensional.PrototypeValue.
func PrototypeValueF32(group []Rational, model, prototype []float32, unknown int) (float32, error) {
	g := crationals(group)
	m := nonnull[C.float](len(model))
	for i, x := range model {
		m[i] = C.float(x)
	}
	p := nonnull[C.float](len(prototype))
	for i, x := range prototype {
		p[i] = C.float(x)
	}
	var out C.float
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_prototype_value_f32(&g[0], C.size_t(len(group)), &m[0], C.size_t(len(model)), &p[0], C.size_t(len(prototype)), C.size_t(unknown), &out, &detail)
	return float32(out), status(code, &detail)
}

// Dimension is the pure Go dimension type, shared by the C-backed functions.
type Dimension = dimensional.Dimension

// Rational is the pure Go rational type, shared by the C-backed functions.
type Rational = dimensional.Rational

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

func rational(v C.rm_dimensional_rational) Rational {
	out, err := dimensional.NewRational(int64(v.num), int64(v.den))
	if err != nil {
		panic(err)
	}
	return out
}

// MaxVariables is the maximum matrix column count.
const MaxVariables = 16

func nonnull[T any](n int) []T { return make([]T, max(1, n)) }
func cvars(vars []Dimension) []C.rm_dimensional_dimension {
	out := nonnull[C.rm_dimensional_dimension](len(vars))
	for i, v := range vars {
		out[i] = cdim(v)
	}
	return out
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
	statusErr := status(code, &detail)
	if statusErr != nil {
		return 0, statusErr
	}
	for i := range int(count) {
		out[i] = int(indices[i])
	}
	return int(count), nil
}

func checkRows[T any](out [][]T, count int) error {
	for _, row := range out[:count] {
		if len(row) < MaxVariables {
			return &dimensional.InvalidInputError{Name: "out", Reason: "each row must hold 16 entries"}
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
	statusErr := status(code, &detail)
	if statusErr != nil {
		return 0, statusErr
	}
	rowsErr := checkRows(out, int(count))
	if rowsErr != nil {
		return 0, rowsErr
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
	statusErr := status(code, &detail)
	if statusErr != nil {
		return 0, statusErr
	}
	rowsErr := checkRows(out, int(count))
	if rowsErr != nil {
		return 0, rowsErr
	}
	for i := range int(count) {
		for j, v := range rows[i] {
			out[i][j] = rational(v)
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

// FormatDimension writes dimension notation to buf without a terminator, matching pure Go.
func FormatDimension(v Dimension, buf []uint8) (string, error) {
	a := cdim(v)
	out := nonnull[C.char](len(buf) + 1)
	var count C.size_t
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_format_dimension(&a, &out[0], C.size_t(len(buf)+1), &count, &detail)
	if err := status(code, &detail); err != nil {
		return "", err
	}
	for i := range int(count) {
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
type Factor = dimensional.Factor

// Number describes a named dimensionless number.
type Number = dimensional.Number

func number(v *C.rm_dimensional_number) Number {
	out := Number{Symbol: C.GoString(&v.symbol[0]), Name: C.GoString(&v.name[0]), Function: C.GoString(&v.function[0]), Definition: C.GoString(&v.definition[0]), Denominator: int32(v.denominator), Factors: make([]Factor, int(v.factor_count))}
	for i := range out.Factors {
		f := &v.factors[i]
		out.Factors[i] = Factor{Name: C.GoString(&f.name[0]), Dimension: dimensional.Dimension(dimension(f.dimension)), Exponent: int32(f.exponent)}
	}
	return out
}

// Find copies the catalog entry for symbol, or reports that it was absent.
func Find(symbol string) (*Number, error) {
	a := chars(symbol)
	var out C.rm_dimensional_number
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_find(&a[0], C.size_t(len(symbol)), &out, &detail)
	if err := status(code, &detail); err != nil {
		return nil, err
	}
	entry := number(&out)
	return &entry, nil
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

func crationals(group []Rational) []C.rm_dimensional_rational {
	out := nonnull[C.rm_dimensional_rational](len(group))
	for i, r := range group {
		out[i] = C.rm_dimensional_rational{num: C.int64_t(r.Numer()), den: C.int64_t(r.Denom())}
	}
	return out
}

func csizes(values []int) []C.size_t {
	out := nonnull[C.size_t](len(values))
	for i, v := range values {
		out[i] = C.size_t(v)
	}
	return out
}

// RepeatingByPreference writes r independent indices in order, r=rank(vars); errors match dimensional.RepeatingByPreference.
func RepeatingByPreference(vars []Dimension, order, out []int) (int, error) {
	a := cvars(vars)
	o := csizes(order)
	indices := nonnull[C.size_t](len(out))
	var count C.size_t
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_repeating_by_preference(&a[0], C.size_t(len(vars)), &o[0], C.size_t(len(order)), &indices[0], C.size_t(len(out)), &count, &detail)
	if err := status(code, &detail); err != nil {
		return 0, err
	}
	for i := range int(count) {
		out[i] = int(indices[i])
	}
	return int(count), nil
}

// IsRepeatingSet tests whether repeating is a spanning independent set; errors match dimensional.IsRepeatingSet.
func IsRepeatingSet(vars []Dimension, repeating []int) (bool, error) {
	a := cvars(vars)
	r := csizes(repeating)
	var out C.size_t
	var detail C.rm_dimensional_error_detail
	code := C.rm_dimensional_is_repeating_set(&a[0], C.size_t(len(vars)), &r[0], C.size_t(len(repeating)), &out, &detail)
	if err := status(code, &detail); err != nil {
		return false, err
	}
	return out != 0, nil
}
