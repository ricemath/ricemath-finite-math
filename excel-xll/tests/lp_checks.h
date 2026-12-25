/* Included by harness.c; the gate compiles that translation unit. Checks LP_SOLVE and LP_SOLVE_EXACT
 * against the C functions on one problem (maximize 3x+2y; x+y<=4, x+3y<=6, x<=3), and gives invalid inputs. */
typedef XLOPER12 *(WINAPI *Lp7)(double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Lp10)(double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
static void lp_range(XLOPER12 *out, XLOPER12 *storage, const double *values, size_t count) { range(out, storage, values, count); }
static int lp_cells_match(const XLOPER12 *got, const double *expected, size_t count, int32_t columns) {
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.columns != columns || (size_t)got->val.array.rows * (size_t)columns != count) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        if (got->val.array.lparray[i].xltype != xltypeNum || fabs(got->val.array.lparray[i].val.num - expected[i]) > 1e-12 * (1 + fabs(expected[i]))) { return 0; }
    }
    return 1;
}
static void check_lp(HMODULE dll) {
    union { FARPROC raw; Lp7 plain; Lp10 exact; } lp, lpe;
    lp.raw = GetProcAddress(dll, "xll_lp_solve"); lpe.raw = GetProcAddress(dll, "xll_lp_solve_exact");
    if (lp.raw == NULL || lpe.raw == NULL) { check(0); return; }
    const double c[] = {3, 2}; const double a[] = {1, 1, 1, 3, 1, 0}; const double rel[] = {-1, -1, -1}; const double b[] = {4, 6, 3};
    const int32_t relations[] = {-1, -1, -1};
    const double ones2[] = {1, 1}; const double ones6[] = {1, 1, 1, 1, 1, 1}; const double ones3[] = {1, 1, 1};
    XLOPER12 sc[2] = {0}; XLOPER12 sa[6] = {0}; XLOPER12 sr[3] = {0}; XLOPER12 sb[3] = {0};
    XLOPER12 xc = {0}; XLOPER12 xa = {0}; XLOPER12 xr = {0}; XLOPER12 xb = {0};
    lp_range(&xc, sc, c, 2); lp_range(&xa, sa, a, 6); lp_range(&xr, sr, rel, 3); lp_range(&xb, sb, b, 3);
    int32_t status = -1; double x[2] = {0}; double objective = 0; double slack[3] = {0}; double dual[3] = {0}; double reduced[2] = {0};
    check(rm_finite_lp_solve(0, 2, 3, c, a, relations, b, &status, x, &objective, slack, dual, reduced, NULL) == RM_FINITE_OK && status == 0);
    const double want[] = {0, objective, x[0], x[1], slack[0], slack[1], slack[2], dual[0], dual[1], dual[2], reduced[0], reduced[1]};
    check(lp_cells_match(lp.plain(0, 2, 3, &xc, &xa, &xr, &xb), want, 12, 1));
    /* Exact form: same problem with denominators 1; objective and x as fractions. */
    const int64_t cn[] = {3, 2}; const int64_t cd[] = {1, 1}; const int64_t an[] = {1, 1, 1, 3, 1, 0}; const int64_t ad[] = {1, 1, 1, 1, 1, 1};
    const int64_t bn[] = {4, 6, 3}; const int64_t bd[] = {1, 1, 1};
    int64_t num[12] = {0}; int64_t den[12] = {0}; int32_t exact_status = -1;
    const rm_finite_lp_exact_out parts = {.x_num = num + 2, .x_den = den + 2, .objective_num = num + 1, .objective_den = den + 1,
        .slack_num = num + 4, .slack_den = den + 4, .dual_num = num + 7, .dual_den = den + 7, .reduced_cost_num = num + 10, .reduced_cost_den = den + 10};
    check(rm_finite_lp_solve_exact(0, 2, 3, cn, cd, an, ad, relations, bn, bd, &exact_status, &parts, NULL) == RM_FINITE_OK && exact_status == 0);
    double pairs[24] = {0};
    for (size_t i = 1; i < 12; ++i) { pairs[2 * i] = (double)num[i]; pairs[2 * i + 1] = (double)den[i]; }
    XLOPER12 s1[2] = {0}; XLOPER12 s2[2] = {0}; XLOPER12 s3[6] = {0}; XLOPER12 s4[6] = {0}; XLOPER12 s5[3] = {0}; XLOPER12 s6[3] = {0}; XLOPER12 s7[3] = {0};
    XLOPER12 r1 = {0}; XLOPER12 r2 = {0}; XLOPER12 r3 = {0}; XLOPER12 r4 = {0}; XLOPER12 r5 = {0}; XLOPER12 r6 = {0}; XLOPER12 r7 = {0};
    const double dc[] = {3, 2}; const double dn[] = {1, 1, 1, 3, 1, 0};
    lp_range(&r1, s1, dc, 2); lp_range(&r2, s2, ones2, 2); lp_range(&r3, s3, dn, 6); lp_range(&r4, s4, ones6, 6);
    lp_range(&r5, s5, b, 3); lp_range(&r6, s6, ones3, 3); lp_range(&r7, s7, rel, 3);
    check(lp_cells_match(lpe.exact(0, 2, 3, &r1, &r2, &r3, &r4, &r7, &r5, &r6), pairs, 24, 2));
    /* Invalid input: a relation of 2, a size of 0, a fraction in an exact numerator. */
    const double bad_rel[] = {2, -1, -1}; XLOPER12 sbad[3] = {0}; XLOPER12 xbad = {0}; lp_range(&xbad, sbad, bad_rel, 3);
    numeric_error(lp.plain(0, 2, 3, &xc, &xa, &xbad, &xb)); numeric_error(lp.plain(0, 0, 3, &xc, &xa, &xr, &xb));
    numeric_error(lpe.exact(0, 2, 3, &r1, &r2, &r3, &r4, &xbad, &r5, &r6));
    const double half[] = {0.5, 2}; XLOPER12 shalf[2] = {0}; XLOPER12 xhalf = {0}; lp_range(&xhalf, shalf, half, 2);
    numeric_error(lpe.exact(0, 2, 3, &xhalf, &r2, &r3, &r4, &r7, &r5, &r6));
}
