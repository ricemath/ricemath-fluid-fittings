/* Uncertain propagation glue (capi/include/ricemath_fluid_fittings_uncertain.h). */
#include <R.h>
#include <Rinternals.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_fluidfittings.h"

static int32_t whole(SEXP x) {
    double v = Rf_asReal(x);
    if (!(v >= -2147483648.0 && v <= 2147483647.0)) {
        return -1;
    }
    return (int32_t)v;
}

/* ---- Uncertain propagation: one entry for every _propagate function. ---- */
#include "ricemath_fluid_fittings_uncertain.h"

typedef int32_t (*propagate_fn)(const double *, const double *, const double *, double *, double *,
                                int32_t *, double *, rm_fluidfittings_error_detail *);

#define PROP(name) { #name, rm_fluidfittings_##name##_propagate }
static const struct { const char *name; propagate_fn fn; } props[] = {
    PROP(change_k_basis), PROP(pressure_drop), PROP(k_from_pressure_drop),
    PROP(orifice_expansibility), PROP(orifice_pressure_loss), PROP(orifice_loss_coefficient),
    PROP(orifice_quarter_circle_coefficient), PROP(orifice_coefficient_from_loss),
    PROP(bend_rounded), PROP(bend_miter), PROP(contraction_sudden), PROP(contraction_rounded),
    PROP(contraction_conical), PROP(contraction_beveled), PROP(diffuser_conical),
    PROP(diffuser_curved), PROP(diffuser_pipe_reducer), PROP(entrance_rounded),
    PROP(entrance_angled), PROP(entrance_beveled), PROP(entrance_beveled_orifice),
    PROP(entrance_distance), PROP(expansion_sudden), PROP(isa_1932_nozzle_coefficient),
    PROP(long_radius_nozzle_coefficient), PROP(venturi_nozzle_coefficient),
    PROP(nozzle_expansibility), PROP(cv_to_kv), PROP(kv_to_cv), PROP(k_to_kv), PROP(kv_to_k),
    PROP(k_to_cv), PROP(cv_to_k),
};

/* list(status, value, std_dev, note, gradient, field, reason). sel is the meter or taps code. */
SEXP ffit_propagate(SEXP name, SEXP value, SEXP sd, SEXP corr, SEXP sel) {
    const char *fname = CHAR(STRING_ELT(name, 0));
    R_xlen_t n = XLENGTH(value);
    double out = 0.0, std = 0.0;
    int32_t note = 0, status = -1;
    double *grad = (double *)R_alloc((size_t)n, sizeof(double));
    const double *c = XLENGTH(corr) == 0 ? NULL : REAL(corr);
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    for (R_xlen_t i = 0; i < n; i++) {
        grad[i] = 0.0;
    }
    if (strcmp(fname, "mass_flow") == 0) {
        status = rm_fluidfittings_mass_flow_propagate(whole(sel), REAL(value), REAL(sd), c, &out,
                                                      &std, &note, grad, &err);
    } else if (strcmp(fname, "differential_pressure") == 0) {
        status = rm_fluidfittings_differential_pressure_propagate(whole(sel), REAL(value), REAL(sd),
                                                                  c, &out, &std, &note, grad, &err);
    } else if (strcmp(fname, "orifice_coefficient") == 0) {
        status = rm_fluidfittings_orifice_coefficient_propagate(REAL(value), REAL(sd), whole(sel), c,
                                                                &out, &std, &note, grad, &err);
    } else {
        for (size_t i = 0; i < sizeof props / sizeof props[0]; i++) {
            if (strcmp(props[i].name, fname) == 0) {
                status = props[i].fn(REAL(value), REAL(sd), c, &out, &std, &note, grad, &err);
                break;
            }
        }
    }
    SEXP res = PROTECT(Rf_allocVector(VECSXP, 7));
    SEXP g = PROTECT(Rf_allocVector(REALSXP, n));
    for (R_xlen_t i = 0; i < n; i++) {
        REAL(g)[i] = grad[i];
    }
    SET_VECTOR_ELT(res, 0, Rf_ScalarInteger((int)status));
    SET_VECTOR_ELT(res, 1, Rf_ScalarReal(out));
    SET_VECTOR_ELT(res, 2, Rf_ScalarReal(std));
    SET_VECTOR_ELT(res, 3, Rf_ScalarInteger((int)note));
    SET_VECTOR_ELT(res, 4, g);
    SET_VECTOR_ELT(res, 5, Rf_mkString(status == 0 ? "" : err.field));
    SET_VECTOR_ELT(res, 6, Rf_mkString(status == 0 ? "" : err.reason));
    UNPROTECT(2);
    return res;
}
