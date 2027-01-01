/* Included by harness.c: the gate builds that translation unit. */
#include <stdlib.h>
#include <errno.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_fluidfittings.h"

#define REPLAY_FUNCTIONS(APPLY) \
    APPLY(cv_to_kv, 1, ((double[]){10.0})) \
    APPLY(kv_to_cv, 1, ((double[]){8.0})) \
    APPLY(k_to_kv, 2, ((double[]){0.5, 0.1})) \
    APPLY(kv_to_k, 2, ((double[]){8.0, 0.1})) \
    APPLY(k_to_cv, 2, ((double[]){0.5, 0.1})) \
    APPLY(cv_to_k, 2, ((double[]){10.0, 0.1})) \
    APPLY(change_k_basis, 3, ((double[]){0.5, 0.1, 0.05})) \
    APPLY(pressure_drop, 3, ((double[]){0.5, 998.0, 2.0})) \
    APPLY(k_from_pressure_drop, 3, ((double[]){1000.0, 998.0, 2.0})) \
    APPLY(expansion_sudden, 2, ((double[]){0.05, 0.1})) \
    APPLY(entrance_sharp, 0, ((double[]){0})) \
    APPLY(exit_normal, 0, ((double[]){0})) \
    APPLY(entrance_rounded, 2, ((double[]){0.1, 0.02})) \
    APPLY(entrance_angled, 1, ((double[]){30.0})) \
    APPLY(entrance_beveled, 3, ((double[]){0.1, 0.01, 30.0})) \
    APPLY(entrance_distance, 2, ((double[]){0.1, 0.001})) \
    APPLY(contraction_sudden, 2, ((double[]){0.1, 0.05})) \
    APPLY(contraction_rounded, 3, ((double[]){0.1, 0.05, 0.02})) \
    APPLY(contraction_conical, 4, ((double[]){0.1, 0.05, 30.0, 0.02})) \
    APPLY(diffuser_conical, 4, ((double[]){0.05, 0.1, 30.0, 0.02})) \
    APPLY(bend_rounded, 4, ((double[]){0.1, 0.02, 30.0, 0.02})) \
    APPLY(bend_miter, 1, ((double[]){30.0})) \
    APPLY(orifice_expansibility, 5, ((double[]){0.1, 0.05, 2e5, 1.9e5, 1.4})) \
    APPLY(orifice_pressure_loss, 4, ((double[]){0.1, 0.05, 0.6, 1000.0})) \
    APPLY(orifice_loss_coefficient, 3, ((double[]){0.1, 0.05, 0.6})) \
    APPLY(isa_1932_nozzle_coefficient, 3, ((double[]){0.1, 0.05, 1e5})) \
    APPLY(long_radius_nozzle_coefficient, 3, ((double[]){0.1, 0.05, 1e5})) \
    APPLY(venturi_nozzle_coefficient, 2, ((double[]){0.1, 0.05})) \
    APPLY(nozzle_expansibility, 5, ((double[]){0.1, 0.05, 2e5, 1.9e5, 1.4})) \
    APPLY(orifice_coefficient, T, ((double[]){0.1, 0.05, 1e5, 0.0})) \
    APPLY(mass_flow, M, ((double[]){0.0, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0})) \
    APPLY(differential_pressure, M, ((double[]){0.0, 0.1, 0.05, 0.8, 998.0, 1e-3, 1.0})) \
    APPLY(contraction_beveled, 4, ((double[]){0.1, 0.05, 0.02, 30.0})) \
    APPLY(diffuser_curved, 3, ((double[]){0.05, 0.1, 0.1})) \
    APPLY(diffuser_pipe_reducer, 5, ((double[]){0.05, 0.1, 0.1, 0.02, 0.02})) \
    APPLY(entrance_beveled_orifice, 4, ((double[]){0.1, 0.05, 0.01, 30.0})) \
    APPLY(orifice_quarter_circle_coefficient, 2, ((double[]){0.1, 0.05})) \
    APPLY(orifice_coefficient_from_loss, 3, ((double[]){0.1, 0.05, 0.6}))

#define C0(a) &out, NULL
#define C1(a) (a)[0], C0(a)
#define C2(a) (a)[0], (a)[1], C0(a)
#define C3(a) (a)[0], (a)[1], (a)[2], C0(a)
#define C4(a) (a)[0], (a)[1], (a)[2], (a)[3], C0(a)
#define C5(a) (a)[0], (a)[1], (a)[2], (a)[3], (a)[4], C0(a)
#define CT(a) (a)[0], (a)[1], (a)[2], (int32_t)(a)[3], C0(a)
#define CM(a) (int32_t)(a)[0], (a)[1], (a)[2], (a)[3], (a)[4], (a)[5], (a)[6], C0(a)
#define ARITY0 0
#define ARITY1 1
#define ARITY2 2
#define ARITY3 3
#define ARITY4 4
#define ARITY5 5
#define ARITYT 4
#define ARITYM 7
/* The eight withdrawn functions return no_value for every input. */
static int is_withdrawn(const char *name) {
    static const char *const names[] = {"cv_to_kv", "kv_to_cv", "k_to_kv", "kv_to_k",
        "isa_1932_nozzle_coefficient", "long_radius_nozzle_coefficient",
        "venturi_nozzle_coefficient", "orifice_quarter_circle_coefficient"};
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (strcmp(name, names[i]) == 0) { return 1; }
    }
    return 0;
}
#define BASELINE(fn, shape, sample) \
    static double baseline_ ## fn(void) { \
        double out = 0; const double *args = sample; (void)args; \
        int32_t status = rm_fluidfittings_ ## fn(C ## shape(args)); \
        check(is_withdrawn(#fn) ? status == RM_FLUIDFITTINGS_NO_VALUE : status == 0); return out; }
REPLAY_FUNCTIONS(BASELINE)
#undef BASELINE
static const struct { const char *name; unsigned arity; const double *sample; double (*baseline)(void); } replay_rows[] = {
#define ENTRY(fn, shape, sample) {#fn, ARITY ## shape, sample, baseline_ ## fn},
REPLAY_FUNCTIONS(ENTRY)
#undef ENTRY
};
static const XLOPER12 *invoke(FARPROC raw, unsigned arity, const double *a) {
    union { FARPROC raw;
        XLOPER12 *(*s0)(void); XLOPER12 *(*s1)(double); XLOPER12 *(*s2)(double, double);
        XLOPER12 *(*s3)(double, double, double); XLOPER12 *(*s4)(double, double, double, double);
        XLOPER12 *(*s5)(double, double, double, double, double);
        XLOPER12 *(*s7)(double, double, double, double, double, double, double);
    } proc = {.raw = raw};
    switch (arity) {
    case 0: return proc.s0();
    case 1: return proc.s1(a[0]);
    case 2: return proc.s2(a[0], a[1]);
    case 3: return proc.s3(a[0], a[1], a[2]);
    case 4: return proc.s4(a[0], a[1], a[2], a[3]);
    case 5: return proc.s5(a[0], a[1], a[2], a[3], a[4]);
    case 7: return proc.s7(a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
    default: return NULL;
    }
}
static FARPROC address_of(HMODULE module, const char *name) {
    char symbol[128];
    (void)snprintf(symbol, sizeof symbol, "xll_%s", name);
    return GetProcAddress(module, symbol);
}
/* Number forms of the XLL come with their own task (docs/language-coverage.md). */
static int deferred_number_form(const char *name) {
    const char *ending = strrchr(name, '_');
    if (ending == NULL || (strcmp(ending, "_f32") != 0 &&
        strcmp(ending, "_ratio") != 0 && strcmp(ending, "_i64") != 0)) { return 0; }
    size_t length = (size_t)(ending - name);
    for (size_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) {
        if (strlen(replay_rows[i].name) == length &&
            strncmp(name, replay_rows[i].name, length) == 0) { return 1; }
    }
    return 0;
}
/* Given form names, only a supported ending on an existing plain UDF is deferred. */
static void test_number_form_names(void) {
    check(deferred_number_form("pressure_drop_f32"));
    check(deferred_number_form("pressure_drop_ratio"));
    check(deferred_number_form("pressure_drop_i64"));
    check(!deferred_number_form("pressure_drop"));
    check(!deferred_number_form("missing_f32"));
    check(!deferred_number_form("missing_ratio"));
    check(!deferred_number_form("missing_i64"));
    check(!deferred_number_form("pressure_drop_f32_extra"));
    check(!deferred_number_form("pressure_drop_ratio_extra"));
    check(!deferred_number_form("pressure_drop_i64_extra"));
    check(!deferred_number_form("pressure_drop_u"));
}
/* Given the public header, every f64 calculation must have an exported UDF. */
static void test_coverage(HMODULE module) {
    FILE *header = fopen("capi/include/ricemath_fluidfittings.h", "r");
    check(header != NULL);
    if (header == NULL) { return; }
    char line[1024]; unsigned exports = 0;
    while (fgets(line, sizeof line, header) != NULL) {
        char name[128] = {0};
        if (sscanf(line, "int32_t rm_fluidfittings_%127[^ (]", name) != 1 ||
            deferred_number_form(name) || strcmp(name, "error_kind") == 0) { continue; }
        ++exports;
        unsigned matches = 0;
        for (size_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) {
            if (strcmp(name, replay_rows[i].name) == 0) { ++matches; }
        }
        if (matches != 1 || address_of(module, name) == NULL) {
            fprintf(stderr, "missing UDF for rm_fluidfittings_%s\n", name); check(0);
        }
    }
    check(exports == sizeof replay_rows / sizeof replay_rows[0]);
    check(ferror(header) == 0); check(fclose(header) == 0);
}
/* Given valid arguments, compare each UDF against the C library's exact bits. */
static void test_samples(HMODULE module) {
    for (size_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) {
        FARPROC proc = address_of(module, replay_rows[i].name);
        if (proc == NULL) { continue; }
        double expected = replay_rows[i].baseline();
        const XLOPER12 *value = invoke(proc, replay_rows[i].arity, replay_rows[i].sample);
        if (is_withdrawn(replay_rows[i].name)) {
            check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum); continue;
        }
        check(value != NULL && value->xltype == xltypeNum && same_bits(value->val.num, expected));
    }
}
static int hex_value(const char *text, double *value) {
    if (strlen(text) != 16 || strspn(text, "0123456789abcdefABCDEF") != 16) { return 0; }
    char *end = NULL; errno = 0;
    uint64_t bits = strtoull(text, &end, 16);
    if (errno != 0 || end == text || *end != '\0') { return 0; }
    memcpy(value, &bits, sizeof bits); return 1;
}
static int parse_values(char *text, double *values, unsigned capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    unsigned count = 0; char *next = text;
    while (next != NULL) {
        const char *part = next; next = strchr(part, ',');
        if (next != NULL) { *next = '\0'; ++next; }
        if (count == capacity || !hex_value(part, &values[count])) { return -1; }
        ++count;
    }
    return (int)count;
}
static void difference(unsigned *count, const char *label) {
    ++*count;
    if (*count <= 10) { fprintf(stderr, "XLL replay difference: %s\n", label); }
}
static int replay_line(HMODULE module, char **fields, unsigned *unregistered) {
    char *end = NULL;
    unsigned long number = strtoul(fields[2], &end, 10);
    if (*fields[2] == '\0' || *end != '\0' || number >= sizeof replay_rows / sizeof replay_rows[0]) { return 0; }
    FARPROC proc = address_of(module, replay_rows[number].name);
    if (proc == NULL) { ++*unregistered; return 1; }
    double args[7] = {0}; double expected = 0;
    int count = parse_values(fields[4], args, 7);
    if (count < 0 || (unsigned)count != replay_rows[number].arity) { return 0; }
    errno = 0; long status = strtol(fields[6], &end, 10);
    if (*fields[6] == '\0' || *end != '\0' || status < 0 || errno != 0) { return 0; }
    const XLOPER12 *value = invoke(proc, replay_rows[number].arity, args);
    if (value == NULL) { return 0; }
    if (status == 0) {
        return hex_value(fields[5], &expected) && value->xltype == xltypeNum && same_bits(value->val.num, expected);
    }
    long kind = status & 255;
    int32_t error = kind == RM_FLUIDFITTINGS_INVALID_INPUT || kind == RM_FLUIDFITTINGS_NO_VALUE ? xlerrNum : xlerrValue;
    return strcmp(fields[5], "-") == 0 && value->xltype == xltypeErr && value->val.err == error;
}
static int split_fields(char *line, char **fields) {
    unsigned count = 0; char *next = line;
    while (count < 8 && next != NULL) {
        fields[count++] = next; next = strchr(next, '\t');
        if (next != NULL) { *next = '\0'; ++next; }
    }
    return count == 8 && next == NULL && strcmp(fields[0], "R") == 0;
}
/* Given invalid enum doubles or malformed bits, reject them without conversion overflow. */
static void test_replay_edges(HMODULE module) {
    double value = 0; char none[] = "-"; char malformed[] = "0000000000000000,";
    check(parse_values(none, &value, 1) == 0);
    check(parse_values(malformed, &value, 1) == -1);
    check(!hex_value("-", &value)); check(!hex_value("000000000000000g", &value));
    const char *invalid[] = {"7ff0000000000000", "fff0000000000000", "7ff8000000000000",
        "bff0000000000000", "3fe0000000000000", "41e0000000000000"};
    const unsigned functions[] = {29, 30, 31};
    for (unsigned i = 0; i < 3; ++i) {
        unsigned number = functions[i]; FARPROC proc = address_of(module, replay_rows[number].name);
        if (proc == NULL) { continue; }
        for (unsigned j = 0; j < sizeof invalid / sizeof invalid[0]; ++j) {
            double args[7] = {0};
            memcpy(args, replay_rows[number].sample, replay_rows[number].arity * sizeof(double));
            check(hex_value(invalid[j], &args[number == 29 ? 3 : 0]));
            const XLOPER12 *result_value = invoke(proc, replay_rows[number].arity, args);
            check(result_value != NULL && result_value->xltype == xltypeErr && result_value->val.err == xlerrNum);
        }
    }
}
/* Given R/END results, replay every f64 row; reject missing or truncated input. */
static void replay(HMODULE module, const char *path) {
    FILE *input = path == NULL ? NULL : fopen(path, "r");
    if (input == NULL) { fprintf(stderr, "XLL replay: missing results file\n"); check(0); return; }
    char line[2048]; unsigned total = 0; unsigned replayed = 0; unsigned skipped = 0;
    unsigned unregistered = 0; unsigned differences = 0;
    int ended = 0;
    while (fgets(line, sizeof line, input) != NULL) {
        if (strncmp(line, "END ", 4) == 0) {
            char *end = NULL; errno = 0;
            unsigned long declared = strtoul(line + 4, &end, 10);
            ended = errno == 0 && end != line + 4 && strcmp(end, "\n") == 0 && declared == total;
            break;
        }
        char *fields[8]; int valid = split_fields(line, fields);
        ++total;
        if (!valid) { difference(&differences, "malformed row"); continue; }
        if (strcmp(fields[1], "f32") == 0) { ++skipped; continue; }
        if (strcmp(fields[1], "f64") != 0 || !replay_line(module, fields, &unregistered)) {
            difference(&differences, fields[3]);
        }
        ++replayed;
    }
    check(ended && fgetc(input) == EOF && ferror(input) == 0); check(fclose(input) == 0);
    printf("XLL replay: %u f64 rows, %u f32 skipped, %u unregistered, %u differences\n", replayed, skipped, unregistered, differences);
    check(replayed > 0 && differences == 0);
}
