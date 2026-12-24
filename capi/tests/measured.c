/* C99 check of the _u exports: both precisions, plain parity, sentinels on failure, notes, four threads. */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_finite_math_uncertain.h"

static volatile int failures;
static void check_at(int ok, int line) {
    if (!ok) {
        printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(c) check_at((c) ? 1 : 0, __LINE__)

static void check_values_and_exact(void) {
    rm_measured r = { 0.05, 0.004 };
    rm_measured n = { 120.0, 5.0 };
    rm_measured p = { -100.0, 2.0 };
    rm_measured v = { 1000.0, 3.0 };
    rm_measured_out o;
    rm_measured_out_f32 of;
    rm_measured_f32 rf = { 0.05f, 0.004f };
    rm_measured_f32 nf = { 120.0f, 5.0f };
    rm_measured_f32 pf = { -100.0f, 2.0f };
    rm_measured_f32 vf = { 1000.0f, 3.0f };
    rm_measured_out z;
    double plain = 0.0;
    float plainf = 0.0f;
    CHECK(rm_finite_math_fv_u(r, n, p, v, RM_FINITE_WHEN_END, &o, NULL) == 0);
    CHECK(rm_finite_fv(0.05, 120.0, -100.0, 1000.0, RM_FINITE_WHEN_END, &plain, NULL) == 0);
    CHECK(plain == o.value && o.std_dev > 0.0 && o.note == 0);
    CHECK(rm_finite_math_fv_f32_u(rf, nf, pf, vf, RM_FINITE_WHEN_END, &of, NULL) == 0);
    CHECK(rm_finite_fv_f32(0.05f, 120.0f, -100.0f, 1000.0f, RM_FINITE_WHEN_END, &plainf, NULL) == 0);
    CHECK(plainf == of.value && of.std_dev > 0.0f);
    r.std_dev = n.std_dev = p.std_dev = v.std_dev = 0.0;
    CHECK(rm_finite_math_fv_u(r, n, p, v, RM_FINITE_WHEN_END, &z, NULL) == 0);
    CHECK(z.std_dev == 0.0 && z.note == 0);
}

static void set_sentinel(rm_measured_out *o) {
    o->value = -123.5;
    o->std_dev = -123.5;
    o->note = -77;
}
static int is_sentinel(const rm_measured_out *o) {
    return o->value == -123.5 && o->std_dev == -123.5 && o->note == -77;
}

static void check_failures_keep_memory(void) {
    rm_measured a = { 1000.0, 1.0 };
    rm_measured b = { 0.05, 0.01 };
    rm_measured c = { 2.0, 0.1 };
    rm_measured_out o;
    rm_finite_error_detail d;
    const double bad[3] = { -1.0, INFINITY, NAN };
    int i;
    for (i = 0; i < 3; i++) {
        rm_measured q = b;
        q.std_dev = bad[i];
        set_sentinel(&o);
        CHECK(rm_finite_math_simple_interest_u(a, q, c, &o, &d) == RM_FINITE_INVALID_STD_DEV + 512);
        CHECK(strcmp(d.field, "rate") == 0 && is_sentinel(&o));
    }
    CHECK(rm_finite_math_simple_interest_u(a, b, c, NULL, &d) == RM_FINITE_NULL_POINTER + 256 * 4);
    set_sentinel(&o);
    CHECK(rm_finite_math_fv_u(b, c, a, a, 7, &o, &d) == RM_FINITE_INVALID_INPUT + 256 * 5);
    CHECK(is_sentinel(&o));
}

static void check_note(void) {
    rm_measured a = { 1000.0, 1.0 };
    rm_measured b = { 0.05, 0.0 };
    rm_measured c = { 0.1, 0.1 };
    rm_measured_out o;
    CHECK(rm_finite_math_simple_interest_u(a, b, c, &o, NULL) == 0);
    CHECK((o.note & 255) == RM_FINITE_NOTE_NEAR_LIMIT && (o.note >> 8) - 1 == 2);
    CHECK(strcmp(rm_finite_math_note_text(o.note), "near_limit") == 0);
}

static void *worker(void *arg) {
    const int t = *(int *)arg;
    int k;
    for (k = 0; k < 2000; k++) {
        rm_measured a = { 1000.0 + t, 1.0 };
        rm_measured b = { 0.05, 0.0 };
        rm_measured c = { 2.0, 0.0 };
        rm_measured_f32 af = { 1000.0f + (float)t, 1.0f };
        rm_measured_f32 bf = { 0.05f, 0.0f };
        rm_measured_f32 cf = { 2.0f, 0.0f };
        rm_measured_out o;
        rm_measured_out_f32 of;
        if (rm_finite_math_simple_interest_u(a, b, c, &o, NULL) != 0 || o.value != (1000.0 + t) * 0.05 * 2.0 || o.note != 0) {
            failures++;
        }
        if (rm_finite_math_simple_interest_f32_u(af, bf, cf, &of, NULL) != 0 || of.note != 0) {
            failures++;
        }
        b.std_dev = -1.0;
        if (rm_finite_math_simple_interest_u(a, b, c, &o, NULL) != RM_FINITE_INVALID_STD_DEV + 512) {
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
    check_values_and_exact();
    check_failures_keep_memory();
    check_note();
    check_threads();
    if (failures != 0) {
        printf("%d failures\n", failures);
        return 1;
    }
    printf("measured: ok\n");
    return 0;
}
