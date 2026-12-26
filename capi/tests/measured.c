/* C99 reference test of the measured calls: bits equal the plain call, errors are atomic,
 * a warning gives status 0 with a note, four threads agree. Exit 0 on success. */
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_fluid_fittings_uncertain.h"

static int failures = 0;

static void expect(int ok, int line) {
    if (!ok) {
        printf("FAIL line %d\n", line);
        failures = failures + 1;
    }
}

#define CHECK(c) expect((c), __LINE__)

static int same_d(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same_f(float a, float b) {
    uint32_t x = 0;
    uint32_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static void check_one_input(void) {
    rm_fluidfittings_error_detail d;
    double plain = 0;
    float plain32 = 0;
    rm_measured_out o;
    rm_measured_out_f32 o32;
    rm_measured cv = {10.0, 0.1};
    rm_measured_f32 cv32 = {10.0f, 0.1f};
    rm_measured pd = {0.1, 0.001};
    rm_measured_f32 pd32 = {0.1f, 0.001f};
    CHECK(rm_fluidfittings_cv_to_k(10.0, 0.1, &plain, &d) == 0);
    CHECK(rm_fluid_fittings_cv_to_k_u(cv, pd, &o, &d) == 0);
    CHECK(same_d(o.value, plain) && o.note == 0 && o.std_dev > 0.0);
    CHECK(rm_fluidfittings_cv_to_k_f32(10.0f, 0.1f, &plain32, &d) == 0);
    CHECK(rm_fluid_fittings_cv_to_k_f32_u(cv32, pd32, &o32, &d) == 0);
    CHECK(same_f(o32.value, plain32) && o32.note == 0 && o32.std_dev > 0.0f);
}

static void check_exact_inputs(void) {
    rm_fluidfittings_error_detail d;
    double plain = 0;
    rm_measured_out o;
    rm_measured e1 = {2.0, 0.0};
    rm_measured e2 = {0.05, 0.0};
    CHECK(rm_fluidfittings_k_to_cv(2.0, 0.05, &plain, &d) == 0);
    CHECK(rm_fluid_fittings_k_to_cv_u(e1, e2, &o, &d) == 0);
    CHECK(same_d(o.value, plain) && o.std_dev == 0.0);
}

static void check_two_inputs(void) {
    rm_fluidfittings_error_detail d;
    double plain = 0;
    float plain32 = 0;
    rm_measured_out o;
    rm_measured_out_f32 o32;
    rm_measured k = {2.0, 0.1};
    rm_measured dd = {0.05, 0.001};
    rm_measured_f32 k32 = {2.0f, 0.1f};
    rm_measured_f32 d32 = {0.05f, 0.001f};
    CHECK(rm_fluidfittings_k_to_cv(2.0, 0.05, &plain, &d) == 0);
    CHECK(rm_fluid_fittings_k_to_cv_u(k, dd, &o, &d) == 0);
    CHECK(same_d(o.value, plain));
    CHECK(rm_fluidfittings_k_to_cv_f32(2.0f, 0.05f, &plain32, &d) == 0);
    CHECK(rm_fluid_fittings_k_to_cv_f32_u(k32, d32, &o32, &d) == 0);
    CHECK(same_f(o32.value, plain32));
}

static int unchanged(rm_measured_out o) {
    return same_d(o.value, 1.5) && same_d(o.std_dev, 2.5) && o.note == 77;
}

static void check_bad_std_dev(void) {
    rm_fluidfittings_error_detail d;
    rm_measured_out o = {1.5, 2.5, 77};
    rm_measured_out_f32 o32 = {1.5f, 2.5f, 77};
    rm_measured bad = {10.0, -1.0};
    rm_measured_f32 bad32 = {10.0f, -1.0f};
    rm_measured pd = {0.1, 0.001};
    rm_measured_f32 pd32 = {0.1f, 0.001f};
    int32_t s = rm_fluid_fittings_cv_to_k_u(bad, pd, &o, &d);
    CHECK(s != 0 && (s & 255) == RM_FLUIDFITTINGS_INVALID_INPUT && (s >> 8) == 1);
    CHECK(strcmp(d.field, "std_dev") == 0);
    CHECK(unchanged(o));
    s = rm_fluid_fittings_cv_to_k_f32_u(bad32, pd32, &o32, &d);
    CHECK(s != 0 && strcmp(d.field, "std_dev") == 0);
    CHECK(same_f(o32.value, 1.5f) && same_f(o32.std_dev, 2.5f) && o32.note == 77);
}

static void check_out_of_range_and_null(void) {
    rm_fluidfittings_error_detail d;
    rm_measured_out o = {1.5, 2.5, 77};
    rm_measured neg = {-10.0, 0.1};
    rm_measured ok = {10.0, 0.1};
    rm_measured pd = {0.1, 0.001};
    int32_t s = rm_fluid_fittings_cv_to_k_u(neg, pd, &o, &d);
    CHECK(s != 0 && (s & 255) == RM_FLUIDFITTINGS_INVALID_INPUT);
    CHECK(unchanged(o));
    s = rm_fluid_fittings_cv_to_k_u(ok, pd, NULL, &d);
    CHECK((s & 255) == RM_FLUIDFITTINGS_NULL_POINTER);
    CHECK(rm_fluid_fittings_cv_to_k_u(ok, pd, NULL, NULL) != 0);
}

static void check_warning(void) {
    rm_fluidfittings_error_detail d;
    rm_measured_out o;
    /* The limit d2 <= d1 lies within 2 std_dev of d2. */
    rm_measured d1 = {1.0, 0.01};
    rm_measured d2 = {0.995, 0.01};
    int32_t s = rm_fluid_fittings_contraction_sudden_u(d1, d2, &o, &d);
    CHECK(s == 0);
    CHECK((o.note & 255) == RM_FLUID_FITTINGS_NOTE_NEAR_LIMIT);
    CHECK(strncmp(rm_fluid_fittings_note_text(o.note), "near_limit", 10) == 0);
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
        rm_measured pd = {0.1, 0.001};
        rm_measured_f32 pd32 = {0.1f, 0.001f};
        double plain = 0;
        int ok = rm_fluid_fittings_cv_to_k_u(cv, pd, &o, &d) == 0;
        ok = ok && rm_fluidfittings_cv_to_k(10.0 + (double)i, 0.1, &plain, &d) == 0;
        ok = ok && same_d(plain, o.value);
        ok = ok && rm_fluid_fittings_cv_to_k_f32_u(cv32, pd32, &o32, &d) == 0 && o32.note == 0;
        if (!ok) {
            *bad = 1;
        }
    }
    return NULL;
}

static void check_threads(void) {
    pthread_t t[4];
    int bad[4] = {0, 0, 0, 0};
    int i;
    for (i = 0; i < 4; i++) {
        CHECK(pthread_create(&t[i], NULL, worker, &bad[i]) == 0);
    }
    for (i = 0; i < 4; i++) {
        pthread_join(t[i], NULL);
        CHECK(bad[i] == 0);
    }
}

int main(void) {
    check_one_input();
    check_exact_inputs();
    check_two_inputs();
    check_bad_std_dev();
    check_out_of_range_and_null();
    check_warning();
    check_threads();
    if (failures != 0) {
        return 1;
    }
    puts("measured ok");
    return 0;
}
