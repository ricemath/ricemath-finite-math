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

int main(void) {
    const double c[2] = { 3, 5 };
    const double a[6] = { 1, 0, 0, 2, 3, 2 };
    const double b[3] = { 4, 12, 18 };
    const int32_t rel[3] = { -1, -1, -1 };
    const int64_t cn[2] = { 3, 5 }, one2[2] = { 1, 1 };
    const int64_t an[6] = { 1, 0, 0, 2, 3, 2 }, one6[6] = { 1, 1, 1, 1, 1, 1 };
    const int64_t bn[3] = { 4, 12, 18 }, one3[3] = { 1, 1, 1 };
    double x[2], obj, sl[3], du[3], rc[2];
    int64_t xn[2], xd[2], on, od, sn[3], sd[3], dn[3], dd[3], rn[2], rd[2];
    rm_finite_lp_exact_out out = { xn, xd, &on, &od, sn, sd, dn, dd, rn, rd };
    int32_t st = -1;
    int stop = 0;
    rm_finite_error_detail d;
    CHECK(rm_finite_lp_solve(0, 2, 3, c, a, rel, b, &st, x, &obj, sl, du, rc, NULL) == 0);
    CHECK(st == 0 && fabs(obj - 36) < 1e-12 && fabs(x[0] - 2) < 1e-12 && fabs(x[1] - 6) < 1e-12);
    CHECK(fabs(du[1] - 1.5) < 1e-12 && fabs(du[2] - 1) < 1e-12);
    st = -1;
    CHECK(rm_finite_lp_solve_exact(0, 2, 3, cn, one2, an, one6, rel, bn, one3, &st, &out, NULL) == 0);
    CHECK(st == 0 && on == 36 && od == 1 && dn[1] == 3 && dd[1] == 2);
    CHECK(rm_finite_lp_solve_steps(0, 2, 3, cn, one2, an, one6, rel, bn, one3, on_step, &stop, &st, NULL) == 0);
    CHECK(st == 0 && steps_seen >= 2);
    stop = 1;
    CHECK(rm_finite_lp_solve_steps(0, 2, 3, cn, one2, an, one6, rel, bn, one3, on_step, &stop, &st, &d) != 0);
    CHECK(d.code != 0);
    /* invalid input: relation code 5 */
    {
        const int32_t bad[3] = { -1, 5, -1 };
        CHECK(rm_finite_lp_solve(0, 2, 3, c, a, bad, b, &st, x, &obj, sl, du, rc, &d) != 0);
        CHECK(d.code != 0);
        CHECK(rm_finite_lp_solve(0, 2, 3, NULL, a, rel, b, &st, x, &obj, sl, du, rc, NULL) != 0);
    }
    /* unbounded: max 2x + y, x - y <= 1 */
    {
        const double c1[2] = { 2, 1 }, a1[2] = { 1, -1 }, b1[1] = { 1 };
        const int32_t r1[1] = { -1 };
        CHECK(rm_finite_lp_solve(0, 2, 1, c1, a1, r1, b1, &st, x, &obj, sl, du, rc, NULL) == 0 && st == 2);
    }
    if (failures == 0) printf("simplex C ok\n");
    return failures != 0;
}
