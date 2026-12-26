#include "ricemath_fluidfittings.h"
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>

static int checks = 0;
static int failed = 0;
static void check(int ok, const char *name) {
    ++checks;
    if (!ok) { printf("FAIL: %s\n", name); failed = 1; }
}
static void check_result(int32_t status, int valid, const char *name) {
    check(status == 0 && valid, name);
}
/* Typed pointers make a header argument-width mismatch a compile error. */
#define BOTH(T, S, L, TOL, REL) static void test##S(void) { \
    typedef T scalar; \
    scalar out = L(12345.0); \
    scalar flow = L(0.0); \
    int32_t status; \
    int32_t (*oc)(scalar, scalar, scalar, int32_t, scalar *, rm_fluidfittings_error_detail *) = \
        rm_fluidfittings_orifice_coefficient##S; \
    status = rm_fluidfittings_entrance_sharp##S(&out, NULL); check_result(status, out == L(0.57), "sharp" #S); \
    status = rm_fluidfittings_exit_normal##S(&out, NULL); check_result(status, isfinite(out), "exit" #S); \
    status = rm_fluidfittings_expansion_sudden##S(L(0.05), L(0.1), &out, NULL); check_result(status, out == L(0.5625), "expansion" #S); \
    status = rm_fluidfittings_orifice_pressure_loss##S(L(0.1), L(0.1), L(0.6), L(1000.0), &out, NULL); check_result(status, out == L(0.0), "zero loss" #S); \
    WD(S, cv_to_kv, L(10.0)); \
    status = rm_fluidfittings_mass_flow##S(RM_FLUIDFITTINGS_METER_VENTURI_NOZZLE, L(0.1), L(0.05), L(100.0), L(998.0), L(1e-3), L(1.0), &flow, NULL); check(status == 2, "flow" #S); \
    status = rm_fluidfittings_mass_flow##S(RM_FLUIDFITTINGS_METER_ORIFICE_CORNER, L(0.1), L(0.05), L(100.0), L(998.0), L(1e-3), L(1.0), &flow, NULL); check_result(status, flow > L(0.0), "orifice flow" #S); \
    status = rm_fluidfittings_differential_pressure##S(RM_FLUIDFITTINGS_METER_VENTURI_NOZZLE, L(0.1), L(0.05), flow, L(998.0), L(1e-3), L(1.0), &out, NULL); check(status == 2, "dp" #S); \
    status = oc(L(0.1), L(0.05), L(1e5), RM_FLUIDFITTINGS_TAPS_CORNER, &out, NULL); check_result(status, isfinite(out), "orifice" #S); \
    check(oc(L(0.1), L(0.05), L(1e5), 7, &out, NULL) == 1025, "bad taps" #S); \
    out = L(12345.0); \
    check(rm_fluidfittings_k_to_kv##S(L(-1.0), L(0.1), &out, NULL) == 2 && out == L(12345.0), "bad k" #S); \
    check(rm_fluidfittings_mass_flow##S(0, L(0.1), L(0.05), L(100.0), L(998.0), L(1e-3), L(1.0), NULL, NULL) == 2052, "null out" #S); \
    OTHER(S, L); \
}
#define WD(S, F, ...) status = rm_fluidfittings_##F##S(__VA_ARGS__, &out, NULL); check(status == 2, #F #S " withdrawn")
#define CALL(S, F, ...) status = rm_fluidfittings_##F##S(__VA_ARGS__, &out, NULL); check_result(status, isfinite(out), #F #S)
#define OTHER(S, L) \
    CALL(S, contraction_beveled, L(0.1), L(0.05), L(0.01), L(30.0)); \
    CALL(S, diffuser_curved, L(0.05), L(0.1), L(0.2)); \
    CALL(S, diffuser_pipe_reducer, L(0.05), L(0.1), L(0.2), L(0.02), L(0.03)); \
    CALL(S, entrance_beveled_orifice, L(0.1), L(0.05), L(0.01), L(30.0)); \
    WD(S, kv_to_cv, L(8.0)); \
    WD(S, k_to_kv, L(0.5), L(0.1)); \
    WD(S, kv_to_k, L(8.0), L(0.1)); \
    CALL(S, k_to_cv, L(0.5), L(0.1)); \
    CALL(S, cv_to_k, L(10.0), L(0.1)); \
    CALL(S, change_k_basis, L(0.5), L(0.1), L(0.05)); \
    CALL(S, pressure_drop, L(0.5), L(998.0), L(2.0)); \
    CALL(S, k_from_pressure_drop, L(1000.0), L(998.0), L(2.0)); \
    CALL(S, entrance_rounded, L(0.1), L(0.02)); \
    CALL(S, entrance_angled, L(30.0)); \
    CALL(S, entrance_beveled, L(0.1), L(0.01), L(30.0)); \
    CALL(S, entrance_distance, L(0.1), L(0.001)); \
    CALL(S, contraction_sudden, L(0.1), L(0.05)); \
    CALL(S, contraction_rounded, L(0.1), L(0.05), L(0.02)); \
    CALL(S, contraction_conical, L(0.1), L(0.05), L(30.0), L(0.02)); \
    CALL(S, diffuser_conical, L(0.05), L(0.1), L(30.0), L(0.02)); \
    CALL(S, bend_rounded, L(0.1), L(0.02), L(30.0), L(0.02)); \
    CALL(S, bend_miter, L(30.0)); \
    CALL(S, orifice_expansibility, L(0.1), L(0.05), L(2e5), L(1.9e5), L(1.4)); \
    CALL(S, orifice_pressure_loss, L(0.1), L(0.05), L(0.6), L(1000.0)); \
    CALL(S, orifice_loss_coefficient, L(0.1), L(0.05), L(0.6)); \
    WD(S, isa_1932_nozzle_coefficient, L(0.1), L(0.05), L(1e5)); \
    WD(S, long_radius_nozzle_coefficient, L(0.1), L(0.05), L(1e5)); \
    WD(S, venturi_nozzle_coefficient, L(0.1), L(0.05)); \
    CALL(S, nozzle_expansibility, L(0.1), L(0.05), L(2e5), L(1.9e5), L(1.4)); \
    WD(S, orifice_quarter_circle_coefficient, L(0.1), L(0.05)); \
    CALL(S, orifice_coefficient_from_loss, L(0.1), L(0.05), L(10.0))
#define F64(x) (x)
#define F32(x) (x##f)
BOTH(double, , F64, 1e-13, 1e-10)
BOTH(float, _f32, F32, 1e-5, 1e-4)
static void detail_checks(void) {
    rm_fluidfittings_error_detail d;
    double out = 0.0;
    int32_t status;
    check(sizeof d == 208, "detail size");
    check(offsetof(rm_fluidfittings_error_detail, code) == 0 && offsetof(rm_fluidfittings_error_detail, set) == 4 &&
          offsetof(rm_fluidfittings_error_detail, expected) == 8 && offsetof(rm_fluidfittings_error_detail, found) == 16 &&
          offsetof(rm_fluidfittings_error_detail, index) == 24 && offsetof(rm_fluidfittings_error_detail, expected_value) == 32 &&
          offsetof(rm_fluidfittings_error_detail, found_value) == 40 && offsetof(rm_fluidfittings_error_detail, field) == 48 &&
          offsetof(rm_fluidfittings_error_detail, reason) == 80, "detail offsets");
    memset(&d, 0xff, sizeof d);
    status = rm_fluidfittings_cv_to_k(-1.0, 0.1, &out, &d);
    check(status == 257 && d.code == 257 && d.set == 0u, "detail code");
    check(d.field[0] != '\0' && d.reason[0] != '\0', "detail text");
    status = rm_fluidfittings_mass_flow(0, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0, NULL, &d);
    check(status == 2052 && strcmp(d.field, "out") == 0, "detail null out");
    status = rm_fluidfittings_cv_to_k(10.0, 0.1, &out, &d);
    check(status == 0 && d.code == 0 && d.set == 0u && d.expected == 0u && d.found == 0u && d.index == 0u &&
          d.expected_value == 0.0 && d.found_value == 0.0 && d.field[0] == '\0' && d.reason[0] == '\0', "detail zero");
}
int main(void) {
    static const char *const names[] = {"ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"};
    int32_t i;
    test();
    test_f32();
    check(rm_fluidfittings_error_kind(257) == RM_FLUIDFITTINGS_INVALID_INPUT, "kind");
    for (i = 0; i <= 6; ++i) { check(strcmp(rm_fluidfittings_error_kind_name(i), names[i]) == 0, names[i]); }
    check(strcmp(rm_fluidfittings_error_kind_name(99), "unknown") == 0, "unknown");
    check(rm_fluidfittings_version()[0] != '\0', "version");
    detail_checks();
    printf("%d checks\n", checks);
    return failed;
}
