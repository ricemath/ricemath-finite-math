/* C99 check of the _propagate exports: corr, optional pointers, errors, notes, four threads. */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include "ricemath_finite_math_uncertain.h"

static int failures;
static void check_at(int ok, int line) {
    if (!ok) {
        printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(c) check_at((c) ? 1 : 0, __LINE__)

static void check_corr_and_exact(void) {
    const double x[4] = { 0.05, 120.0, -100.0, 1000.0 };
    const double s[4] = { 0.004, 5.0, 2.0, 3.0 };
    const double zero[4] = { 0, 0, 0, 0 };
    const double r[16] = { 1, 0.3, -0.5, 0, 0.3, 1, 0, 0, -0.5, 0, 1, 0, 0, 0, 0, 1 };
    double v = 0.0;
    double sd = 0.0;
    double g[4];
    double var = 0.0;
    double plain = 0.0;
    int32_t note = 0;
    int i;
    int j;
    CHECK(rm_finite_fv_propagate(x, s, r, RM_FINITE_WHEN_END, &v, &sd, &note, g, NULL) == 0);
    for (i = 0; i < 4; i++) {
        for (j = 0; j < 4; j++) {
            var += g[i] * g[j] * s[i] * s[j] * r[i * 4 + j];
        }
    }
    CHECK(fabs(sd - sqrt(var)) <= 1e-12 * sd);
    CHECK(rm_finite_fv(x[0], x[1], x[2], x[3], RM_FINITE_WHEN_END, &plain, NULL) == 0);
    CHECK(plain == v);
    /* NULL corr and NULL out_grad are accepted. */
    CHECK(rm_finite_fv_propagate(x, s, NULL, RM_FINITE_WHEN_END, &v, &sd, &note, NULL, NULL) == 0);
    CHECK(rm_finite_fv_propagate(x, zero, NULL, RM_FINITE_WHEN_END, &v, &sd, &note, g, NULL) == 0);
    CHECK(sd == 0.0 && note == 0 && g[0] != 0.0 && g[3] != 0.0);
}

static void check_errors_and_notes(void) {
    const double x[3] = { 1000.0, 0.05, 0.1 };
    const double s[3] = { 1.0, 0.0, 0.1 };
    const double bad[3] = { 1.0, -1.0, 0.0 };
    double v = 7;
    double sd = 8;
    double g[3];
    int32_t note = 9;
    int32_t code;
    rm_finite_error_detail d;
    CHECK(rm_finite_simple_interest_propagate(NULL, s, NULL, &v, &sd, &note, g, NULL) == RM_FINITE_NULL_POINTER + 256);
    CHECK(rm_finite_simple_interest_propagate(x, s, NULL, NULL, &sd, &note, g, NULL) == RM_FINITE_NULL_POINTER + 256 * 4);
    code = rm_finite_simple_interest_propagate(x, bad, NULL, &v, &sd, &note, g, &d);
    CHECK(code == RM_FINITE_INVALID_STD_DEV + 256 * 2 && d.code == code);
    CHECK(v == 7 && sd == 8 && note == 9);
    CHECK(rm_finite_simple_interest_propagate(x, s, NULL, &v, &sd, &note, g, &d) == 0 && d.code == 0);
    CHECK((note & 255) == RM_FINITE_NOTE_NEAR_LIMIT && (note >> 8) - 1 == 2);
}

static void *worker(void *arg) {
    const int t = *(int *)arg;
    int k;
    for (k = 0; k < 2000; k++) {
        const double x[3] = { 1000.0 + t, 0.05, 2.0 };
        double s[3] = { 1.0, 0.0, 0.0 };
        double v = 0.0;
        double sd = 0.0;
        double g[3];
        int32_t note = 0;
        if (rm_finite_simple_interest_propagate(x, s, NULL, &v, &sd, &note, g, NULL) != 0 ||
            v != x[0] * 0.05 * 2.0 || g[0] != 0.05 * 2.0) {
            failures++;
        }
        s[1] = -1.0;
        if (rm_finite_simple_interest_propagate(x, s, NULL, &v, &sd, &note, g, NULL) != RM_FINITE_INVALID_STD_DEV + 512) {
            failures++;
        }
    }
    return NULL;
}

static void check_threads(void) {
    pthread_t th[4];
    int id[4];
    int i;
    for (i = 0; i < 4; i++) {
        id[i] = i;
        pthread_create(&th[i], NULL, worker, &id[i]);
    }
    for (i = 0; i < 4; i++) {
        pthread_join(th[i], NULL);
    }
}

int main(void) {
    check_corr_and_exact();
    check_errors_and_notes();
    check_threads();
    if (failures == 0) {
        printf("propagate: ok\n");
    }
    return failures != 0;
}
