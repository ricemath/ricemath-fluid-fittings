/* C99 reference test of the measured calls: bits equal the plain call, errors are atomic,
 * a warning gives status 0 with a note, four threads agree. Exit 0 on success. */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_fluid_fittings_uncertain.h"

#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); return 1; } } while (0)

static int bits_equal_d(double a, double b) { return memcmp(&a, &b, sizeof a) == 0; }
static int bits_equal_f(float a, float b) { return memcmp(&a, &b, sizeof a) == 0; }

static int check_basic(void) {
    rm_fluidfittings_error_detail d;
    double plain = 0;
    float plain32 = 0;
    rm_measured_out o;
    rm_measured_out_f32 o32;
    rm_measured cv = {10.0, 0.1};
    rm_measured_f32 cv32 = {10.0f, 0.1f};
    CHECK(rm_fluidfittings_cv_to_kv(10.0, &plain, &d) == 0);
    CHECK(rm_fluid_fittings_cv_to_kv_u(cv, &o, &d) == 0);
    CHECK(bits_equal_d(o.value, plain) && o.note == 0 && o.std_dev > 0.0);
    CHECK(rm_fluidfittings_cv_to_kv_f32(10.0f, &plain32, &d) == 0);
    CHECK(rm_fluid_fittings_cv_to_kv_f32_u(cv32, &o32, &d) == 0);
    CHECK(bits_equal_f(o32.value, plain32) && o32.note == 0 && o32.std_dev > 0.0f);
    /* exact inputs: zero std_dev */
    {
        rm_measured e1 = {2.0, 0.0}, e2 = {0.05, 0.0};
        CHECK(rm_fluidfittings_k_to_kv(2.0, 0.05, &plain, &d) == 0);
        CHECK(rm_fluid_fittings_k_to_kv_u(e1, e2, &o, &d) == 0);
        CHECK(bits_equal_d(o.value, plain) && o.std_dev == 0.0);
    }
    /* two inputs, argument order */
    {
        rm_measured k = {2.0, 0.1}, dd = {0.05, 0.001};
        rm_measured_f32 k32 = {2.0f, 0.1f}, d32 = {0.05f, 0.001f};
        CHECK(rm_fluidfittings_k_to_cv(2.0, 0.05, &plain, &d) == 0);
        CHECK(rm_fluid_fittings_k_to_cv_u(k, dd, &o, &d) == 0);
        CHECK(bits_equal_d(o.value, plain));
        CHECK(rm_fluidfittings_k_to_cv_f32(2.0f, 0.05f, &plain32, &d) == 0);
        CHECK(rm_fluid_fittings_k_to_cv_f32_u(k32, d32, &o32, &d) == 0);
        CHECK(bits_equal_f(o32.value, plain32));
    }
    return 0;
}

static int check_errors(void) {
    rm_fluidfittings_error_detail d;
    rm_measured_out sentinel = {1.5, 2.5, 77};
    rm_measured_out o = sentinel;
    rm_measured_out_f32 o32 = {1.5f, 2.5f, 77};
    rm_measured bad = {10.0, -1.0};
    rm_measured_f32 bad32 = {10.0f, -1.0f};
    rm_measured neg = {-10.0, 0.1};
    int32_t s;
    s = rm_fluid_fittings_cv_to_kv_u(bad, &o, &d);
    CHECK(s != 0 && (s & 255) == RM_FLUIDFITTINGS_INVALID_INPUT && s >> 8 == 1);
    CHECK(strcmp(d.field, "std_dev") == 0);
    CHECK(memcmp(&o, &sentinel, sizeof o) == 0);
    s = rm_fluid_fittings_cv_to_kv_f32_u(bad32, &o32, &d);
    CHECK(s != 0 && strcmp(d.field, "std_dev") == 0);
    CHECK(o32.value == 1.5f && o32.std_dev == 2.5f && o32.note == 77);
    s = rm_fluid_fittings_cv_to_kv_u(neg, &o, &d);
    CHECK(s != 0 && (s & 255) == RM_FLUIDFITTINGS_INVALID_INPUT);
    CHECK(memcmp(&o, &sentinel, sizeof o) == 0);
    s = rm_fluid_fittings_cv_to_kv_u(bad, NULL, &d);
    CHECK((s & 255) == RM_FLUIDFITTINGS_NULL_POINTER);
    CHECK(rm_fluid_fittings_cv_to_kv_u(bad, NULL, NULL) != 0);
    return 0;
}

static int check_warning(void) {
    rm_fluidfittings_error_detail d;
    rm_measured_out o;
    /* d2 / d1 near 1: the input limit d2 <= d1 lies within 2 std_dev of d2. */
    rm_measured d1 = {1.0, 0.01}, d2 = {0.995, 0.01};
    int32_t s = rm_fluid_fittings_contraction_sudden_u(d1, d2, &o, &d);
    CHECK(s == 0);
    CHECK((o.note & 255) == RM_FLUID_FITTINGS_NOTE_NEAR_LIMIT);
    CHECK(strncmp(rm_fluid_fittings_note_text(o.note), "near_limit", 10) == 0);
    return 0;
}

static void *worker(void *arg) {
    int *bad = (int *)arg;
    int i;
    for (i = 0; i < 2000; i++) {
        rm_fluidfittings_error_detail d;
        rm_measured_out o;
        rm_measured_out_f32 o32;
        rm_measured cv = {10.0 + (double)i, 0.1};
        rm_measured_f32 cv32 = {10.0f + (float)i, 0.1f};
        double plain;
        if (rm_fluid_fittings_cv_to_kv_u(cv, &o, &d) != 0) *bad = 1;
        if (rm_fluidfittings_cv_to_kv(10.0 + (double)i, &plain, &d) != 0 || !bits_equal_d(plain, o.value)) *bad = 1;
        if (rm_fluid_fittings_cv_to_kv_f32_u(cv32, &o32, &d) != 0 || o32.note != 0) *bad = 1;
    }
    return NULL;
}

static int check_threads(void) {
    pthread_t t[4];
    int bad[4] = {0, 0, 0, 0};
    int i;
    for (i = 0; i < 4; i++) CHECK(pthread_create(&t[i], NULL, worker, &bad[i]) == 0);
    for (i = 0; i < 4; i++) { pthread_join(t[i], NULL); CHECK(bad[i] == 0); }
    return 0;
}

int main(void) {
    if (check_basic() || check_errors() || check_warning() || check_threads()) return 1;
    puts("measured ok");
    return 0;
}
