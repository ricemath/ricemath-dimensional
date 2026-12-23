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
#ifdef __cplusplus
}
#endif
#endif
