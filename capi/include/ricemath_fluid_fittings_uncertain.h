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
/* orifice_coefficient: taps (0 corner, 1 flange, 2 D and D/2) follows std_dev. */
int32_t rm_fluidfittings_orifice_coefficient_propagate(const double *value, const double *std_dev, int32_t taps, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_fluidfittings_error_detail *detail);
/* mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. */
int32_t rm_fluidfittings_mass_flow_propagate(int32_t meter, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_differential_pressure_propagate(int32_t meter, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_fluidfittings_error_detail *detail);
#define RM_FF_PROPAGATE(name) int32_t rm_fluidfittings_##name##_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_fluidfittings_error_detail *detail)
RM_FF_PROPAGATE(orifice_expansibility);
RM_FF_PROPAGATE(orifice_pressure_loss);
RM_FF_PROPAGATE(orifice_loss_coefficient);
RM_FF_PROPAGATE(orifice_quarter_circle_coefficient);
RM_FF_PROPAGATE(orifice_coefficient_from_loss);
RM_FF_PROPAGATE(bend_rounded);
RM_FF_PROPAGATE(bend_miter);
RM_FF_PROPAGATE(contraction_sudden);
RM_FF_PROPAGATE(contraction_rounded);
RM_FF_PROPAGATE(contraction_conical);
RM_FF_PROPAGATE(contraction_beveled);
RM_FF_PROPAGATE(diffuser_conical);
RM_FF_PROPAGATE(diffuser_curved);
RM_FF_PROPAGATE(diffuser_pipe_reducer);
RM_FF_PROPAGATE(entrance_rounded);
RM_FF_PROPAGATE(entrance_angled);
RM_FF_PROPAGATE(entrance_beveled);
RM_FF_PROPAGATE(entrance_beveled_orifice);
RM_FF_PROPAGATE(entrance_distance);
RM_FF_PROPAGATE(expansion_sudden);
RM_FF_PROPAGATE(isa_1932_nozzle_coefficient);
RM_FF_PROPAGATE(long_radius_nozzle_coefficient);
RM_FF_PROPAGATE(venturi_nozzle_coefficient);
RM_FF_PROPAGATE(nozzle_expansibility);
RM_FF_PROPAGATE(cv_to_kv);
RM_FF_PROPAGATE(kv_to_cv);
RM_FF_PROPAGATE(k_to_kv);
RM_FF_PROPAGATE(kv_to_k);
RM_FF_PROPAGATE(k_to_cv);
RM_FF_PROPAGATE(cv_to_k);
#undef RM_FF_PROPAGATE
/* Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. */
int32_t rm_fluid_fittings_cv_to_kv_u(rm_measured cv, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_cv_to_kv_f32_u(rm_measured_f32 cv, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_kv_to_cv_u(rm_measured kv, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_kv_to_cv_f32_u(rm_measured_f32 kv, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_k_to_kv_u(rm_measured k, rm_measured d, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_k_to_kv_f32_u(rm_measured_f32 k, rm_measured_f32 d, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_kv_to_k_u(rm_measured kv, rm_measured d, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_kv_to_k_f32_u(rm_measured_f32 kv, rm_measured_f32 d, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_k_to_cv_u(rm_measured k, rm_measured d, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_k_to_cv_f32_u(rm_measured_f32 k, rm_measured_f32 d, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_cv_to_k_u(rm_measured cv, rm_measured d, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_cv_to_k_f32_u(rm_measured_f32 cv, rm_measured_f32 d, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_change_k_basis_u(rm_measured k1, rm_measured d1, rm_measured d2, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_change_k_basis_f32_u(rm_measured_f32 k1, rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_pressure_drop_u(rm_measured k, rm_measured rho, rm_measured v, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_pressure_drop_f32_u(rm_measured_f32 k, rm_measured_f32 rho, rm_measured_f32 v, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_k_from_pressure_drop_u(rm_measured dp, rm_measured rho, rm_measured v, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_k_from_pressure_drop_f32_u(rm_measured_f32 dp, rm_measured_f32 rho, rm_measured_f32 v, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_expansion_sudden_u(rm_measured d1, rm_measured d2, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_expansion_sudden_f32_u(rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_entrance_rounded_u(rm_measured d, rm_measured rc, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_entrance_rounded_f32_u(rm_measured_f32 d, rm_measured_f32 rc, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_entrance_angled_u(rm_measured angle, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_entrance_angled_f32_u(rm_measured_f32 angle, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_entrance_beveled_u(rm_measured d, rm_measured l, rm_measured angle, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_entrance_beveled_f32_u(rm_measured_f32 d, rm_measured_f32 l, rm_measured_f32 angle, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_entrance_beveled_orifice_u(rm_measured d, rm_measured d_o, rm_measured l, rm_measured angle, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_entrance_beveled_orifice_f32_u(rm_measured_f32 d, rm_measured_f32 d_o, rm_measured_f32 l, rm_measured_f32 angle, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_entrance_distance_u(rm_measured d, rm_measured t, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_entrance_distance_f32_u(rm_measured_f32 d, rm_measured_f32 t, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_contraction_sudden_u(rm_measured d1, rm_measured d2, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_contraction_sudden_f32_u(rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_contraction_rounded_u(rm_measured d1, rm_measured d2, rm_measured rc, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_contraction_rounded_f32_u(rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_f32 rc, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_contraction_conical_u(rm_measured d1, rm_measured d2, rm_measured angle, rm_measured fd, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_contraction_conical_f32_u(rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_f32 angle, rm_measured_f32 fd, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_contraction_beveled_u(rm_measured d1, rm_measured d2, rm_measured l, rm_measured angle, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_contraction_beveled_f32_u(rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_f32 l, rm_measured_f32 angle, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_bend_rounded_u(rm_measured d, rm_measured rc, rm_measured angle, rm_measured fd, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_bend_rounded_f32_u(rm_measured_f32 d, rm_measured_f32 rc, rm_measured_f32 angle, rm_measured_f32 fd, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_bend_miter_u(rm_measured angle, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_bend_miter_f32_u(rm_measured_f32 angle, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_diffuser_conical_u(rm_measured d1, rm_measured d2, rm_measured angle, rm_measured fd, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_diffuser_conical_f32_u(rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_f32 angle, rm_measured_f32 fd, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_diffuser_curved_u(rm_measured d1, rm_measured d2, rm_measured l, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_diffuser_curved_f32_u(rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_f32 l, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_diffuser_pipe_reducer_u(rm_measured d1, rm_measured d2, rm_measured l, rm_measured fd1, rm_measured fd2, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_diffuser_pipe_reducer_f32_u(rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_f32 l, rm_measured_f32 fd1, rm_measured_f32 fd2, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_isa_1932_nozzle_coefficient_u(rm_measured d, rm_measured d_o, rm_measured re_d, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_isa_1932_nozzle_coefficient_f32_u(rm_measured_f32 d, rm_measured_f32 d_o, rm_measured_f32 re_d, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_long_radius_nozzle_coefficient_u(rm_measured d, rm_measured d_o, rm_measured re_d, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_long_radius_nozzle_coefficient_f32_u(rm_measured_f32 d, rm_measured_f32 d_o, rm_measured_f32 re_d, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_venturi_nozzle_coefficient_u(rm_measured d, rm_measured d_o, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_venturi_nozzle_coefficient_f32_u(rm_measured_f32 d, rm_measured_f32 d_o, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_nozzle_expansibility_u(rm_measured d, rm_measured d_o, rm_measured p1, rm_measured p2, rm_measured kappa, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_nozzle_expansibility_f32_u(rm_measured_f32 d, rm_measured_f32 d_o, rm_measured_f32 p1, rm_measured_f32 p2, rm_measured_f32 kappa, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_orifice_expansibility_u(rm_measured d, rm_measured d_o, rm_measured p1, rm_measured p2, rm_measured kappa, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_orifice_expansibility_f32_u(rm_measured_f32 d, rm_measured_f32 d_o, rm_measured_f32 p1, rm_measured_f32 p2, rm_measured_f32 kappa, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_orifice_pressure_loss_u(rm_measured d, rm_measured d_o, rm_measured c, rm_measured dp, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_orifice_pressure_loss_f32_u(rm_measured_f32 d, rm_measured_f32 d_o, rm_measured_f32 c, rm_measured_f32 dp, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_orifice_loss_coefficient_u(rm_measured d, rm_measured d_o, rm_measured c, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_orifice_loss_coefficient_f32_u(rm_measured_f32 d, rm_measured_f32 d_o, rm_measured_f32 c, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_orifice_quarter_circle_coefficient_u(rm_measured d, rm_measured d_o, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_orifice_quarter_circle_coefficient_f32_u(rm_measured_f32 d, rm_measured_f32 d_o, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_orifice_coefficient_from_loss_u(rm_measured d, rm_measured d_o, rm_measured k, rm_measured_out *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluid_fittings_orifice_coefficient_from_loss_f32_u(rm_measured_f32 d, rm_measured_f32 d_o, rm_measured_f32 k, rm_measured_out_f32 *out, rm_fluidfittings_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
