/* C99 test of the _propagate exports: identity, NULL matrix, exact inputs, near_limit, errors. */
#include "ricemath_fluid_fittings_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static int failed = 0;
static void check(int ok, const char *name) {
    if (!ok) { printf("FAIL: %s\n", name); failed = 1; }
}

int main(void) {
    const double x[2] = { 0.1, 0.05 };
    const double u[2] = { 0.001, 0.0005 };
    const double id[4] = { 1.0, 0.0, 0.0, 1.0 };
    const double lin[4] = { 1.0, 0.5, 0.5, 1.0 };
    const double zero[2] = { 0.0, 0.0 };
    const double wide[2] = { 0.0, 0.03 };
    const double bad[2] = { 0.0, -1.0 };
    double v = -7.25;
    double s = -7.25;
    double g[2] = { -7.25, -7.25 };
    double v2 = 0.0;
    double s2 = 0.0;
    double g2[2] = { 0.0, 0.0 };
    double var;
    int32_t note = -9;
    int32_t note2 = -9;
    int32_t st;

    st = rm_fluidfittings_contraction_sudden_propagate(x, u, NULL, &v, &s, &note, g, NULL);
    check(st == 0 && note == 0 && s > 0.0, "null matrix");
    st = rm_fluidfittings_contraction_sudden_propagate(x, u, id, &v2, &s2, &note2, NULL, NULL);
    check(st == 0 && v == v2 && s == s2, "identity equals NULL, grad NULL allowed");
    st = rm_fluidfittings_contraction_sudden_propagate(x, u, lin, &v2, &s2, &note2, g2, NULL);
    var = g2[0] * g2[0] * u[0] * u[0] + g2[1] * g2[1] * u[1] * u[1]
        + 2.0 * g2[0] * g2[1] * u[0] * u[1] * 0.5;
    check(st == 0 && fabs(s2 * s2 - var) <= 1e-9 * var, "covariance sum");
    st = rm_fluidfittings_contraction_sudden_propagate(x, zero, NULL, &v2, &s2, &note2, g2, NULL);
    check(st == 0 && s2 == 0.0 && g2[0] == g[0] && g2[1] == g[1], "exact inputs keep gradient");
    st = rm_fluidfittings_contraction_sudden_propagate(x, wide, NULL, &v2, &s2, &note2, g2, NULL);
    check(st == 0 && note2 == (RM_FLUID_FITTINGS_NOTE_NEAR_LIMIT + 256 * 2), "near_limit note");
    check(strlen(rm_fluid_fittings_note_text(note2)) > 0, "note text");
    v2 = -7.25; s2 = -7.25; note2 = -9;
    st = rm_fluidfittings_contraction_sudden_propagate(x, bad, NULL, &v2, &s2, &note2, g2, NULL);
    check(st != 0 && v2 == -7.25 && s2 == -7.25 && note2 == -9, "negative std_dev keeps outputs");
    st = rm_fluidfittings_contraction_sudden_propagate(NULL, u, NULL, &v2, &s2, &note2, g2, NULL);
    check(st != 0 && v2 == -7.25, "NULL value pointer");
    if (!failed) {
        puts("ok");
    }
    return failed;
}
