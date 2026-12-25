/* C99 check of the linear programming exports: textbook case, exact form, steps, errors. */
#include <stdio.h>
#include <math.h>
#include "ricemath_finite_math.h"

static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d\n", __LINE__); failures++; } } while (0)

static int steps_seen;
static int32_t on_step(void *user, int32_t phase, size_t rows, size_t cols, const int64_t *num, const int64_t *den, int64_t e, int64_t l) {
    (void)num; (void)den; (void)e; (void)l;
    steps_seen++;
    CHECK(phase == 1 || phase == 2);
    CHECK(rows == 3 && cols >= 2);
    return *(int *)user;
}

static const double C[2] = { 3, 5 };
static const double A[6] = { 1, 0, 0, 2, 3, 2 };
static const double B[3] = { 4, 12, 18 };
static const int32_t REL[3] = { -1, -1, -1 };
static const int64_t CN[2] = { 3, 5 };
static const int64_t ONE2[2] = { 1, 1 };
static const int64_t AN[6] = { 1, 0, 0, 2, 3, 2 };
static const int64_t ONE6[6] = { 1, 1, 1, 1, 1, 1 };
static const int64_t BN[3] = { 4, 12, 18 };
static const int64_t ONE3[3] = { 1, 1, 1 };

static void check_double(void) {
    double x[2];
    double obj;
    double sl[3];
    double du[3];
    double rc[2];
    int32_t st = -1;
    CHECK(rm_finite_lp_solve(0, 2, 3, C, A, REL, B, &st, x, &obj, sl, du, rc, NULL) == 0);
    CHECK(st == 0 && fabs(obj - 36) < 1e-12 && fabs(x[0] - 2) < 1e-12 && fabs(x[1] - 6) < 1e-12);
    CHECK(fabs(du[1] - 1.5) < 1e-12 && fabs(du[2] - 1) < 1e-12);
}

static void check_exact(void) {
    int64_t xn[2];
    int64_t xd[2];
    int64_t on;
    int64_t od;
    int64_t sn[3];
    int64_t sd[3];
    int64_t dn[3];
    int64_t dd[3];
    int64_t rn[2];
    int64_t rd[2];
    rm_finite_lp_exact_out out = { xn, xd, &on, &od, sn, sd, dn, dd, rn, rd };
    int32_t st = -1;
    CHECK(rm_finite_lp_solve_exact(0, 2, 3, CN, ONE2, AN, ONE6, REL, BN, ONE3, &st, &out, NULL) == 0);
    CHECK(st == 0 && on == 36 && od == 1 && dn[1] == 3 && dd[1] == 2);
}

static void check_steps(void) {
    int32_t st = -1;
    int stop = 0;
    rm_finite_error_detail d;
    CHECK(rm_finite_lp_solve_steps(0, 2, 3, CN, ONE2, AN, ONE6, REL, BN, ONE3, on_step, &stop, &st, NULL) == 0);
    CHECK(st == 0 && steps_seen >= 2);
    stop = 1;
    CHECK(rm_finite_lp_solve_steps(0, 2, 3, CN, ONE2, AN, ONE6, REL, BN, ONE3, on_step, &stop, &st, &d) != 0);
    CHECK(d.code != 0);
}

static void check_errors(void) {
    double x[2];
    double obj;
    double sl[3];
    double du[3];
    double rc[2];
    int32_t st = -1;
    rm_finite_error_detail d;
    const int32_t bad[3] = { -1, 5, -1 };
    CHECK(rm_finite_lp_solve(0, 2, 3, C, A, bad, B, &st, x, &obj, sl, du, rc, &d) != 0);
    CHECK(d.code != 0);
    CHECK(rm_finite_lp_solve(0, 2, 3, NULL, A, REL, B, &st, x, &obj, sl, du, rc, NULL) != 0);
}

static void check_unbounded(void) {
    /* max 2x + y, x - y <= 1 */
    const double c1[2] = { 2, 1 };
    const double a1[2] = { 1, -1 };
    const double b1[1] = { 1 };
    const int32_t r1[1] = { -1 };
    double x[2];
    double obj;
    double sl[1];
    double du[1];
    double rc[2];
    int32_t st = -1;
    CHECK(rm_finite_lp_solve(0, 2, 1, c1, a1, r1, b1, &st, x, &obj, sl, du, rc, NULL) == 0 && st == 2);
}

int main(void) {
    check_double();
    check_exact();
    check_steps();
    check_errors();
    check_unbounded();
    if (failures == 0) {
        printf("simplex C ok\n");
    }
    return failures != 0;
}
