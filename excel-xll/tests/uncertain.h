/* Included by harness.c: the _U functions against the reference table and the C library. */
#include "ricemath_fluid_fittings_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static const XLOPER12 *invoke_u(FARPROC raw, unsigned count, const double *a) {
    union { FARPROC raw;
        XLOPER12 *(*c2)(double, double);
        XLOPER12 *(*c4)(double, double, double, double);
        XLOPER12 *(*c6)(double, double, double, double, double, double);
        XLOPER12 *(*c7)(double, double, double, double, double, double, double);
        XLOPER12 *(*c8)(double, double, double, double, double, double, double, double);
        XLOPER12 *(*c10)(double, double, double, double, double, double, double, double, double, double);
    } proc = {.raw = raw};
    switch (count) {
    case 2: return proc.c2(a[0], a[1]);
    case 4: return proc.c4(a[0], a[1], a[2], a[3]);
    case 6: return proc.c6(a[0], a[1], a[2], a[3], a[4], a[5]);
    case 7: return proc.c7(a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
    case 8: return proc.c8(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
    case 10: return proc.c10(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9]);
    default: return NULL;
    }
}
static int near_value(double a, double b) {
    double scale = fabs(a) > fabs(b) ? fabs(a) : fabs(b);
    if (scale < 1e-300) { scale = 1e-300; }
    return fabs(a - b) <= 1e-9 * scale;
}
/* Given one row of the table, when its _U function runs, then value and std_dev agree. */
static int check_reference_row(HMODULE module, char *line) {
    char *save = NULL;
    const char *name = strtok_r(line, "\t\r\n", &save);
    const char *field = strtok_r(NULL, "\t\r\n", &save);
    if (name == NULL || field == NULL) { return 0; }
    double want = strtod(field, NULL);
    double x[8] = {0}; double g[8] = {0}; unsigned n = 0;
    for (;;) {
        const char *xs = strtok_r(NULL, "\t\r\n", &save);
        const char *gs = strtok_r(NULL, "\t\r\n", &save);
        if (xs == NULL || gs == NULL || n >= 5) { break; }
        x[n] = strtod(xs, NULL); g[n] = strtod(gs, NULL); ++n;
    }
    char symbol[160];
    (void)snprintf(symbol, sizeof symbol, "xll_%s_u", name);
    FARPROC proc = GetProcAddress(module, symbol);
    if (proc == NULL) { return 0; }
    double args[10] = {0}; double variance = 0;
    for (unsigned i = 0; i < n; ++i) {
        args[i] = x[i]; args[n + i] = i % 2 == 0 ? 0.001 * fabs(x[i]) : 0;
        variance += g[i] * g[i] * args[n + i] * args[n + i];
    }
    const XLOPER12 *value = invoke_u(proc, 2 * n, args);
    if (value == NULL || value->xltype != xltypeMulti || value->val.array.columns != 3 ||
        value->val.array.rows != 1) { return -1; }
    const XLOPER12 *cells = value->val.array.lparray;
    int ok = cells[0].xltype == xltypeNum && cells[1].xltype == xltypeNum && cells[2].xltype == xltypeStr;
    ok = ok && near_value(cells[0].val.num, want);
    double sd = sqrt(variance);
    ok = ok && fabs(cells[1].val.num - sd) <= 1e-9 * sd + 1e-300;
    return ok ? 1 : -1;
}
static void test_uncertain(HMODULE module, const char *path) {
    if (path == NULL) { return; }
    FILE *file = fopen(path, "r");
    check(file != NULL);
    if (file == NULL) { return; }
    char line[2048]; unsigned rows_checked = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        int outcome = check_reference_row(module, line);
        if (outcome < 0) { fprintf(stderr, "reference row failed: %s\n", line); }
        check(outcome != -1);
        if (outcome == 1) { ++rows_checked; }
    }
    (void)fclose(file);
    check(rows_checked > 20);
    /* Given an empty std_dev cell (0), the std_dev is 0 and the note is empty. */
    FARPROC proc = GetProcAddress(module, "xll_change_k_basis_u");
    check(proc != NULL);
    if (proc != NULL) {
        const double zero[6] = {0.5, 0.1, 0.05, 0, 0, 0};
        const XLOPER12 *value = invoke_u(proc, 6, zero);
        check(value != NULL && value->xltype == xltypeMulti);
        if (value != NULL && value->xltype == xltypeMulti) {
            const XLOPER12 *cells = value->val.array.lparray;
            double plain = 0;
            check(rm_fluidfittings_change_k_basis(0.5, 0.1, 0.05, &plain, NULL) == 0);
            check(same_bits(cells[0].val.num, plain) && cells[1].val.num == 0);
            check(cells[2].xltype == xltypeStr && cells[2].val.str[0] == 0);
        }
        /* Given a negative std_dev, the call is refused with the error for bad input. */
        const double bad[6] = {0.5, 0.1, 0.05, 0, -1, 0};
        value = invoke_u(proc, 6, bad);
        check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum);
        /* Given an input within 2 std_dev of its limit, the note names near_limit. */
        const double close[6] = {0.5, 0.1, 0.05, 0, 0.06, 0};
        value = invoke_u(proc, 6, close);
        check(value != NULL && value->xltype == xltypeMulti && value->val.array.lparray[2].val.str[0] > 8);
    }
}
