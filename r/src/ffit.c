/* .Call wrappers for the C library (capi/include/ricemath_fluidfittings.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_fluidfittings.h"

static double num(SEXP x) {
    return Rf_asReal(x);
}

static int32_t whole(SEXP x) {
    double v = Rf_asReal(x);
    if (!(v >= -2147483648.0 && v <= 2147483647.0)) {
        return -1;
    }
    return (int32_t)v;
}

/* Build list(status, value, field, reason) for the R side. */
static SEXP finish(int32_t status, double out, const rm_fluidfittings_error_detail *d) {
    SEXP res = PROTECT(Rf_allocVector(VECSXP, 4));
    SET_VECTOR_ELT(res, 0, Rf_ScalarInteger((int)status));
    SET_VECTOR_ELT(res, 1, Rf_ScalarReal(status == 0 ? out : NA_REAL));
    SET_VECTOR_ELT(res, 2, Rf_mkString(status == 0 ? "" : d->field));
    SET_VECTOR_ELT(res, 3, Rf_mkString(status == 0 ? "" : d->reason));
    UNPROTECT(1);
    return res;
}

SEXP ffit_kind_name(SEXP code) {
    return Rf_mkString(rm_fluidfittings_error_kind_name(whole(code)));
}

SEXP ffit_core_version(void) {
    return Rf_mkString(rm_fluidfittings_version());
}

SEXP ffit_cv_to_kv(SEXP cv) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_cv_to_kv(num(cv), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_kv_to_cv(SEXP kv) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_kv_to_cv(num(kv), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_k_to_kv(SEXP k, SEXP d) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_k_to_kv(num(k), num(d), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_kv_to_k(SEXP kv, SEXP d) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_kv_to_k(num(kv), num(d), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_k_to_cv(SEXP k, SEXP d) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_k_to_cv(num(k), num(d), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_cv_to_k(SEXP cv, SEXP d) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_cv_to_k(num(cv), num(d), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_change_k_basis(SEXP k1, SEXP d1, SEXP d2) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_change_k_basis(num(k1), num(d1), num(d2), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_pressure_drop(SEXP k, SEXP rho, SEXP v) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_pressure_drop(num(k), num(rho), num(v), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_k_from_pressure_drop(SEXP dp, SEXP rho, SEXP v) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_k_from_pressure_drop(num(dp), num(rho), num(v), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_expansion_sudden(SEXP d1, SEXP d2) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_expansion_sudden(num(d1), num(d2), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_entrance_sharp() {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_entrance_sharp(&out, &err);
    return finish(status, out, &err);
}

SEXP ffit_exit_normal() {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_exit_normal(&out, &err);
    return finish(status, out, &err);
}

SEXP ffit_entrance_rounded(SEXP d, SEXP rc) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_entrance_rounded(num(d), num(rc), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_entrance_angled(SEXP angle) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_entrance_angled(num(angle), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_entrance_beveled(SEXP d, SEXP l, SEXP angle) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_entrance_beveled(num(d), num(l), num(angle), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_entrance_distance(SEXP d, SEXP t) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_entrance_distance(num(d), num(t), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_contraction_sudden(SEXP d1, SEXP d2) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_contraction_sudden(num(d1), num(d2), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_contraction_rounded(SEXP d1, SEXP d2, SEXP rc) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_contraction_rounded(num(d1), num(d2), num(rc), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_contraction_conical(SEXP d1, SEXP d2, SEXP angle, SEXP fd) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_contraction_conical(num(d1), num(d2), num(angle), num(fd), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_diffuser_conical(SEXP d1, SEXP d2, SEXP angle, SEXP fd) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_diffuser_conical(num(d1), num(d2), num(angle), num(fd), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_bend_rounded(SEXP d, SEXP rc, SEXP angle, SEXP fd) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_bend_rounded(num(d), num(rc), num(angle), num(fd), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_bend_miter(SEXP angle) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_bend_miter(num(angle), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_orifice_expansibility(SEXP d, SEXP d_o, SEXP p1, SEXP p2, SEXP kappa) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_orifice_expansibility(num(d), num(d_o), num(p1), num(p2), num(kappa), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_orifice_pressure_loss(SEXP d, SEXP d_o, SEXP c, SEXP dp) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_orifice_pressure_loss(num(d), num(d_o), num(c), num(dp), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_orifice_loss_coefficient(SEXP d, SEXP d_o, SEXP c) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_orifice_loss_coefficient(num(d), num(d_o), num(c), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_isa_1932_nozzle_coefficient(SEXP d, SEXP d_o, SEXP re_d) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_isa_1932_nozzle_coefficient(num(d), num(d_o), num(re_d), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_long_radius_nozzle_coefficient(SEXP d, SEXP d_o, SEXP re_d) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_long_radius_nozzle_coefficient(num(d), num(d_o), num(re_d), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_venturi_nozzle_coefficient(SEXP d, SEXP d_o) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_venturi_nozzle_coefficient(num(d), num(d_o), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_nozzle_expansibility(SEXP d, SEXP d_o, SEXP p1, SEXP p2, SEXP kappa) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_nozzle_expansibility(num(d), num(d_o), num(p1), num(p2), num(kappa), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_orifice_coefficient(SEXP d, SEXP d_o, SEXP re_d, SEXP taps) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_orifice_coefficient(num(d), num(d_o), num(re_d), whole(taps), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_mass_flow(SEXP meter, SEXP d, SEXP d_o, SEXP dp, SEXP rho, SEXP mu, SEXP epsilon) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_mass_flow(whole(meter), num(d), num(d_o), num(dp), num(rho), num(mu), num(epsilon), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_differential_pressure(SEXP meter, SEXP d, SEXP d_o, SEXP qm, SEXP rho, SEXP mu, SEXP epsilon) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_differential_pressure(whole(meter), num(d), num(d_o), num(qm), num(rho), num(mu), num(epsilon), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_contraction_beveled(SEXP d1, SEXP d2, SEXP l, SEXP angle) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_contraction_beveled(num(d1), num(d2), num(l), num(angle), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_diffuser_curved(SEXP d1, SEXP d2, SEXP l) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_diffuser_curved(num(d1), num(d2), num(l), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_diffuser_pipe_reducer(SEXP d1, SEXP d2, SEXP l, SEXP fd1, SEXP fd2) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_diffuser_pipe_reducer(num(d1), num(d2), num(l), num(fd1), num(fd2), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_entrance_beveled_orifice(SEXP d, SEXP d_o, SEXP l, SEXP angle) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_entrance_beveled_orifice(num(d), num(d_o), num(l), num(angle), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_orifice_quarter_circle_coefficient(SEXP d, SEXP d_o) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_orifice_quarter_circle_coefficient(num(d), num(d_o), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_orifice_coefficient_from_loss(SEXP d, SEXP d_o, SEXP k) {
    double out = 0.0;
    rm_fluidfittings_error_detail err;
    memset(&err, 0, sizeof err);
    int32_t status = rm_fluidfittings_orifice_coefficient_from_loss(num(d), num(d_o), num(k), &out, &err);
    return finish(status, out, &err);
}

SEXP ffit_propagate(SEXP, SEXP, SEXP, SEXP, SEXP);

static const R_CallMethodDef calls[] = {
    {"ffit_kind_name", (DL_FUNC)&ffit_kind_name, 1},
    {"ffit_core_version", (DL_FUNC)&ffit_core_version, 0},
    {"ffit_cv_to_kv", (DL_FUNC)&ffit_cv_to_kv, 1},
    {"ffit_kv_to_cv", (DL_FUNC)&ffit_kv_to_cv, 1},
    {"ffit_k_to_kv", (DL_FUNC)&ffit_k_to_kv, 2},
    {"ffit_kv_to_k", (DL_FUNC)&ffit_kv_to_k, 2},
    {"ffit_k_to_cv", (DL_FUNC)&ffit_k_to_cv, 2},
    {"ffit_cv_to_k", (DL_FUNC)&ffit_cv_to_k, 2},
    {"ffit_change_k_basis", (DL_FUNC)&ffit_change_k_basis, 3},
    {"ffit_pressure_drop", (DL_FUNC)&ffit_pressure_drop, 3},
    {"ffit_k_from_pressure_drop", (DL_FUNC)&ffit_k_from_pressure_drop, 3},
    {"ffit_expansion_sudden", (DL_FUNC)&ffit_expansion_sudden, 2},
    {"ffit_entrance_sharp", (DL_FUNC)&ffit_entrance_sharp, 0},
    {"ffit_exit_normal", (DL_FUNC)&ffit_exit_normal, 0},
    {"ffit_entrance_rounded", (DL_FUNC)&ffit_entrance_rounded, 2},
    {"ffit_entrance_angled", (DL_FUNC)&ffit_entrance_angled, 1},
    {"ffit_entrance_beveled", (DL_FUNC)&ffit_entrance_beveled, 3},
    {"ffit_entrance_distance", (DL_FUNC)&ffit_entrance_distance, 2},
    {"ffit_contraction_sudden", (DL_FUNC)&ffit_contraction_sudden, 2},
    {"ffit_contraction_rounded", (DL_FUNC)&ffit_contraction_rounded, 3},
    {"ffit_contraction_conical", (DL_FUNC)&ffit_contraction_conical, 4},
    {"ffit_diffuser_conical", (DL_FUNC)&ffit_diffuser_conical, 4},
    {"ffit_bend_rounded", (DL_FUNC)&ffit_bend_rounded, 4},
    {"ffit_bend_miter", (DL_FUNC)&ffit_bend_miter, 1},
    {"ffit_orifice_expansibility", (DL_FUNC)&ffit_orifice_expansibility, 5},
    {"ffit_orifice_pressure_loss", (DL_FUNC)&ffit_orifice_pressure_loss, 4},
    {"ffit_orifice_loss_coefficient", (DL_FUNC)&ffit_orifice_loss_coefficient, 3},
    {"ffit_isa_1932_nozzle_coefficient", (DL_FUNC)&ffit_isa_1932_nozzle_coefficient, 3},
    {"ffit_long_radius_nozzle_coefficient", (DL_FUNC)&ffit_long_radius_nozzle_coefficient, 3},
    {"ffit_venturi_nozzle_coefficient", (DL_FUNC)&ffit_venturi_nozzle_coefficient, 2},
    {"ffit_nozzle_expansibility", (DL_FUNC)&ffit_nozzle_expansibility, 5},
    {"ffit_orifice_coefficient", (DL_FUNC)&ffit_orifice_coefficient, 4},
    {"ffit_mass_flow", (DL_FUNC)&ffit_mass_flow, 7},
    {"ffit_differential_pressure", (DL_FUNC)&ffit_differential_pressure, 7},
    {"ffit_contraction_beveled", (DL_FUNC)&ffit_contraction_beveled, 4},
    {"ffit_diffuser_curved", (DL_FUNC)&ffit_diffuser_curved, 3},
    {"ffit_diffuser_pipe_reducer", (DL_FUNC)&ffit_diffuser_pipe_reducer, 5},
    {"ffit_entrance_beveled_orifice", (DL_FUNC)&ffit_entrance_beveled_orifice, 4},
    {"ffit_orifice_quarter_circle_coefficient", (DL_FUNC)&ffit_orifice_quarter_circle_coefficient, 2},
    {"ffit_orifice_coefficient_from_loss", (DL_FUNC)&ffit_orifice_coefficient_from_loss, 3},
    {"ffit_propagate", (DL_FUNC)&ffit_propagate, 5},
    {NULL, NULL, 0}
};

void R_init_ricemathfluidfittings(DllInfo *dll) {
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
