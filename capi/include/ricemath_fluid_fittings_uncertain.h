/* Optional uncertainty types and note interface of the fluid fittings C library.
 * The plain header is unchanged and needs none of this file.
 *
 * Frozen layouts (equal in each ricemath library):
 *   rm_measured         { double value, std_dev; }               16 bytes, offsets 0, 8
 *   rm_measured_out     { double value, std_dev; int32_t note; } 24 bytes, offsets 0, 8, 16
 *   rm_measured_f32     { float value, std_dev; }                 8 bytes, offsets 0, 4
 *   rm_measured_out_f32 { float value, std_dev; int32_t note; }  12 bytes, offsets 0, 4, 8
 * Each type has its own guard, so a second header may define the same type.
 *
 * note: a caller must inspect it. 0 is nothing to report; else
 * kind + 256 * (k + 1), k the 0-based input position, or kind alone for a
 * seam with no named input. Kind 1 near_limit; kind 2 unavailable (value and
 * std_dev are NaN). A call with a note returns status 0.
 * rm_fluid_fittings_note_text returns a static text and must not be freed.
 */
#ifndef RICEMATH_FLUID_FITTINGS_UNCERTAIN_H
#define RICEMATH_FLUID_FITTINGS_UNCERTAIN_H
#include <stdint.h>
#include "ricemath_fluidfittings.h"
#ifdef __cplusplus
extern "C" {
#endif
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
#define RM_FLUID_FITTINGS_NOTE_NEAR_LIMIT 1 /* Kind: an input is near a limit. */
#define RM_FLUID_FITTINGS_NOTE_UNAVAILABLE 2 /* Kind: no value; value and std_dev are NaN. */
/* The static text of a note (0 gives "no issue"). */
const char *rm_fluid_fittings_note_text(int32_t note);
/* Correlated propagation. value and std_dev hold the real inputs in the order of the plain call;
 * corr is row-major n by n, or NULL for the identity; out_grad is NULL or the gradient
 * (outputs by inputs, also for exact inputs). Output buffers are unchanged on error. */
int32_t rm_fluidfittings_change_k_basis_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_pressure_drop_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_k_from_pressure_drop_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_fluidfittings_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
