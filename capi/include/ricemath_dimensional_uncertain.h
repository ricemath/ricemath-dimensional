/* Optional uncertainty types for the dimensional C interface. Written by hand.
 * The plain header ricemath_dimensional.h is unchanged and does not include
 * this file; a plain-only caller sees no uncertainty declaration.
 */
#ifndef RICEMATH_DIMENSIONAL_UNCERTAIN_H
#define RICEMATH_DIMENSIONAL_UNCERTAIN_H
#include <stddef.h>
#include <stdint.h>
#include "ricemath_dimensional.h"

/* Frozen layout. The measured structs have the same layout as the pilot
 * libraries (psychro, beams), so a value can pass between libraries. Each
 * pair has its own guard, shared with the other headers that declare it:
 * the double pair uses RM_MEASURED_TYPES_DEFINED and the float pair uses
 * RM_MEASURED_F32_TYPES_DEFINED. Do not change a field, its type or its order.
 *   rm_measured:         double value, double std_dev
 *   rm_measured_out:     double value, double std_dev, int32_t note (last)
 *   rm_measured_f32:     float value, float std_dev
 *   rm_measured_out_f32: float value, float std_dev, int32_t note (last)
 * An input std_dev must be finite and not negative; exact input has std_dev 0.
 *
 * The caller must inspect note after every call that writes an output struct.
 * A zero note means no report. Otherwise note = kind + 256 * (position + 1),
 * with a zero-based input position. Kind 1 is near_limit: an input's
 * two-standard-deviation interval reaches a domain boundary. Kind 2 is
 * unavailable: no linear uncertainty exists, so std_dev is not a usable value.
 * A nonzero note is not an error: value is still the plain result.
 */
#ifndef RM_MEASURED_TYPES_DEFINED
#define RM_MEASURED_TYPES_DEFINED
typedef struct rm_measured { double value; double std_dev; } rm_measured;
typedef struct rm_measured_out { double value; double std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_TYPES_DEFINED
#define RM_MEASURED_F32_TYPES_DEFINED
typedef struct rm_measured_f32 { float value; float std_dev; } rm_measured_f32;
typedef struct rm_measured_out_f32 { float value; float std_dev; int32_t note; } rm_measured_out_f32;
#endif

/* New error kinds, added to codes 1 to 5 of the plain header. */
#define RM_DIMENSIONAL_BAD_STD_DEV 6
#define RM_DIMENSIONAL_BAD_CORRELATION 7
#define RM_DIMENSIONAL_UNAVAILABLE 8

#define RM_DIMENSIONAL_NOTE_NONE 0
#define RM_DIMENSIONAL_NOTE_NEAR_LIMIT 1
#define RM_DIMENSIONAL_NOTE_UNAVAILABLE 2

/* The kind of a note: 0, 1 or 2. */
#define RM_DIMENSIONAL_NOTE_KIND(note) ((int32_t)((note) % 256))
/* The zero-based input position of a note, or -1 when it names no input. */
#define RM_DIMENSIONAL_NOTE_INPUT(note) ((int32_t)((note) / 256) - 1)

/* The static text of the kind of a note; never free it. Unknown kinds give
 * "unknown". Defined here, so no library symbol is needed. */
static inline const char *rm_dimensional_note_text(int32_t note)
{
    switch (RM_DIMENSIONAL_NOTE_KIND(note)) {
    case 0: return "none";
    case 1: return "near_limit";
    case 2: return "unavailable";
    default: return "unknown";
    }
}
/* Propagation. Each function reads the n plain inputs of its plain twin from
 * value and std_dev (plain order), and corr: NULL for independent inputs, or an
 * n by n row-major correlation matrix (unit diagonal, symmetric, positive
 * semidefinite). It writes the nominal result (the plain bits), its standard
 * deviation and a note. out_grad may be NULL; else it receives the n partial
 * derivatives in plain order, also for exact inputs. A failed call writes no
 * result buffer. The error detail is last and may be NULL. A deviation error is
 * code 6 at std_dev, a matrix error code 7 at corr, an unavailable slope code 8,
 * and a plain error keeps its plain code. Pointers must not overlap. */
#ifdef __cplusplus
extern "C" {
#endif
int32_t rm_dimensional_reynolds_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_reynolds_kinematic_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mach_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_froude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_euler_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_strouhal_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_knudsen_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_weber_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_capillary_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_bond_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_prandtl_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_nusselt_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_biot_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_peclet_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_stanton_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_fourier_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_schmidt_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_sherwood_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_lewis_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mass_peclet_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_grashof_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_rayleigh_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_richardson_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_eckert_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_archimedes_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_galilei_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_morton_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_ohnesorge_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_dean_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_rossby_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_ekman_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_cauchy_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_stokes_number_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_hartmann_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_jakob_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_stefan_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_graetz_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_boiling_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_damkohler_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_thiele_modulus_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mass_stanton_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mass_biot_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dimensional_error_detail *detail);
/* Measured calls. Each function replaces every real input of its plain twin
 * with a measured struct (by value, in plain order) and writes one measured
 * output struct; the error detail is last and may be NULL. The _u form takes
 * double, the _f32_u form float. The output nominal value has the plain bits.
 * Inspect note after every call. A failed call leaves out unchanged: a bad
 * deviation is code 6 at the input's position (field std_dev), a plain error
 * keeps its plain code, and a jump of the only output is code 8. out must not
 * be NULL (code 3). */
int32_t rm_dimensional_reynolds_u(rm_measured rho, rm_measured v, rm_measured l, rm_measured mu, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_reynolds_f32_u(rm_measured_f32 rho, rm_measured_f32 v, rm_measured_f32 l, rm_measured_f32 mu, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_reynolds_kinematic_u(rm_measured v, rm_measured l, rm_measured nu, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_reynolds_kinematic_f32_u(rm_measured_f32 v, rm_measured_f32 l, rm_measured_f32 nu, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mach_u(rm_measured v, rm_measured c, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mach_f32_u(rm_measured_f32 v, rm_measured_f32 c, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_froude_u(rm_measured v, rm_measured g, rm_measured l, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_froude_f32_u(rm_measured_f32 v, rm_measured_f32 g, rm_measured_f32 l, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_euler_u(rm_measured dp, rm_measured rho, rm_measured v, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_euler_f32_u(rm_measured_f32 dp, rm_measured_f32 rho, rm_measured_f32 v, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_strouhal_u(rm_measured f, rm_measured l, rm_measured v, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_strouhal_f32_u(rm_measured_f32 f, rm_measured_f32 l, rm_measured_f32 v, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_knudsen_u(rm_measured lambda, rm_measured l, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_knudsen_f32_u(rm_measured_f32 lambda, rm_measured_f32 l, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_weber_u(rm_measured rho, rm_measured v, rm_measured l, rm_measured sigma, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_weber_f32_u(rm_measured_f32 rho, rm_measured_f32 v, rm_measured_f32 l, rm_measured_f32 sigma, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_capillary_u(rm_measured mu, rm_measured v, rm_measured sigma, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_capillary_f32_u(rm_measured_f32 mu, rm_measured_f32 v, rm_measured_f32 sigma, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_bond_u(rm_measured drho, rm_measured g, rm_measured l, rm_measured sigma, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_bond_f32_u(rm_measured_f32 drho, rm_measured_f32 g, rm_measured_f32 l, rm_measured_f32 sigma, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_prandtl_u(rm_measured cp, rm_measured mu, rm_measured k, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_prandtl_f32_u(rm_measured_f32 cp, rm_measured_f32 mu, rm_measured_f32 k, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_nusselt_u(rm_measured h, rm_measured l, rm_measured k, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_nusselt_f32_u(rm_measured_f32 h, rm_measured_f32 l, rm_measured_f32 k, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_biot_u(rm_measured h, rm_measured l, rm_measured k, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_biot_f32_u(rm_measured_f32 h, rm_measured_f32 l, rm_measured_f32 k, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_peclet_u(rm_measured v, rm_measured l, rm_measured alpha, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_peclet_f32_u(rm_measured_f32 v, rm_measured_f32 l, rm_measured_f32 alpha, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_stanton_u(rm_measured h, rm_measured rho, rm_measured v, rm_measured cp, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_stanton_f32_u(rm_measured_f32 h, rm_measured_f32 rho, rm_measured_f32 v, rm_measured_f32 cp, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_fourier_u(rm_measured alpha, rm_measured t, rm_measured l, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_fourier_f32_u(rm_measured_f32 alpha, rm_measured_f32 t, rm_measured_f32 l, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_schmidt_u(rm_measured nu, rm_measured d, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_schmidt_f32_u(rm_measured_f32 nu, rm_measured_f32 d, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_sherwood_u(rm_measured hm, rm_measured l, rm_measured d, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_sherwood_f32_u(rm_measured_f32 hm, rm_measured_f32 l, rm_measured_f32 d, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_lewis_u(rm_measured alpha, rm_measured d, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_lewis_f32_u(rm_measured_f32 alpha, rm_measured_f32 d, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mass_peclet_u(rm_measured v, rm_measured l, rm_measured d, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mass_peclet_f32_u(rm_measured_f32 v, rm_measured_f32 l, rm_measured_f32 d, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_grashof_u(rm_measured g, rm_measured beta, rm_measured dt, rm_measured l, rm_measured nu, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_grashof_f32_u(rm_measured_f32 g, rm_measured_f32 beta, rm_measured_f32 dt, rm_measured_f32 l, rm_measured_f32 nu, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_rayleigh_u(rm_measured g, rm_measured beta, rm_measured dt, rm_measured l, rm_measured nu, rm_measured alpha, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_rayleigh_f32_u(rm_measured_f32 g, rm_measured_f32 beta, rm_measured_f32 dt, rm_measured_f32 l, rm_measured_f32 nu, rm_measured_f32 alpha, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_richardson_u(rm_measured g, rm_measured beta, rm_measured dt, rm_measured l, rm_measured v, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_richardson_f32_u(rm_measured_f32 g, rm_measured_f32 beta, rm_measured_f32 dt, rm_measured_f32 l, rm_measured_f32 v, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_eckert_u(rm_measured v, rm_measured cp, rm_measured dt, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_eckert_f32_u(rm_measured_f32 v, rm_measured_f32 cp, rm_measured_f32 dt, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_archimedes_u(rm_measured rho, rm_measured drho, rm_measured g, rm_measured l, rm_measured mu, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_archimedes_f32_u(rm_measured_f32 rho, rm_measured_f32 drho, rm_measured_f32 g, rm_measured_f32 l, rm_measured_f32 mu, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_galilei_u(rm_measured g, rm_measured l, rm_measured nu, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_galilei_f32_u(rm_measured_f32 g, rm_measured_f32 l, rm_measured_f32 nu, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_morton_u(rm_measured g, rm_measured mu, rm_measured drho, rm_measured rho, rm_measured sigma, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_morton_f32_u(rm_measured_f32 g, rm_measured_f32 mu, rm_measured_f32 drho, rm_measured_f32 rho, rm_measured_f32 sigma, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_ohnesorge_u(rm_measured mu, rm_measured rho, rm_measured sigma, rm_measured l, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_ohnesorge_f32_u(rm_measured_f32 mu, rm_measured_f32 rho, rm_measured_f32 sigma, rm_measured_f32 l, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_dean_u(rm_measured rho, rm_measured v, rm_measured d, rm_measured mu, rm_measured dc, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_dean_f32_u(rm_measured_f32 rho, rm_measured_f32 v, rm_measured_f32 d, rm_measured_f32 mu, rm_measured_f32 dc, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_rossby_u(rm_measured v, rm_measured f, rm_measured l, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_rossby_f32_u(rm_measured_f32 v, rm_measured_f32 f, rm_measured_f32 l, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_ekman_u(rm_measured nu, rm_measured f, rm_measured l, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_ekman_f32_u(rm_measured_f32 nu, rm_measured_f32 f, rm_measured_f32 l, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_cauchy_u(rm_measured rho, rm_measured v, rm_measured k_bulk, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_cauchy_f32_u(rm_measured_f32 rho, rm_measured_f32 v, rm_measured_f32 k_bulk, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_stokes_number_u(rm_measured tau, rm_measured v, rm_measured l, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_stokes_number_f32_u(rm_measured_f32 tau, rm_measured_f32 v, rm_measured_f32 l, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_hartmann_u(rm_measured b, rm_measured l, rm_measured sigma_e, rm_measured mu, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_hartmann_f32_u(rm_measured_f32 b, rm_measured_f32 l, rm_measured_f32 sigma_e, rm_measured_f32 mu, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_jakob_u(rm_measured cp, rm_measured dt, rm_measured h_fg, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_jakob_f32_u(rm_measured_f32 cp, rm_measured_f32 dt, rm_measured_f32 h_fg, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_stefan_u(rm_measured cp, rm_measured dt, rm_measured l_f, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_stefan_f32_u(rm_measured_f32 cp, rm_measured_f32 dt, rm_measured_f32 l_f, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_graetz_u(rm_measured v, rm_measured d, rm_measured x, rm_measured alpha, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_graetz_f32_u(rm_measured_f32 v, rm_measured_f32 d, rm_measured_f32 x, rm_measured_f32 alpha, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_boiling_u(rm_measured q, rm_measured mass_flux, rm_measured h_fg, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_boiling_f32_u(rm_measured_f32 q, rm_measured_f32 mass_flux, rm_measured_f32 h_fg, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_damkohler_u(rm_measured k, rm_measured l, rm_measured v, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_damkohler_f32_u(rm_measured_f32 k, rm_measured_f32 l, rm_measured_f32 v, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_thiele_modulus_u(rm_measured l, rm_measured k, rm_measured d, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_thiele_modulus_f32_u(rm_measured_f32 l, rm_measured_f32 k, rm_measured_f32 d, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mass_stanton_u(rm_measured hm, rm_measured v, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mass_stanton_f32_u(rm_measured_f32 hm, rm_measured_f32 v, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mass_biot_u(rm_measured hm, rm_measured l, rm_measured d, rm_measured_out *out, rm_dimensional_error_detail *detail);
int32_t rm_dimensional_mass_biot_f32_u(rm_measured_f32 hm, rm_measured_f32 l, rm_measured_f32 d, rm_measured_out_f32 *out, rm_dimensional_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
