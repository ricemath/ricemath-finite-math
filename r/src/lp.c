/* Linear programming wrappers. Written by hand; r/tools/gen.py only lists them in the table. */
#include "glue.h"

static SEXP named_list(const char **names, SEXP *items, int count) {
    SEXP list = PROTECT(Rf_allocVector(VECSXP, count));
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, count));
    for (int i = 0; i < count; i++) {
        SET_VECTOR_ELT(list, i, items[i]);
        SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
    }
    Rf_setAttrib(list, R_NamesSymbol, nm);
    UNPROTECT(2);
    return list;
}

static int32_t *relation_codes(SEXP rel, size_t m) {
    if (TYPEOF(rel) != INTSXP || (size_t)XLENGTH(rel) != m) Rf_error("wrong array length");
    return INTEGER(rel);
}

SEXP w_lp_solve(SEXP s_sense, SEXP s_c, SEXP s_a, SEXP s_rel, SEXP s_b) {
    size_t n = (size_t)XLENGTH(s_c), m = (size_t)XLENGTH(s_b);
    need(s_a, n * m);
    const double *c = input(s_c), *a = input(s_a), *b = input(s_b);
    int32_t *rel = relation_codes(s_rel, m);
    double *x = zeros(n, sizeof *x), *slack = zeros(m, sizeof *slack);
    double *dual = zeros(m, sizeof *dual), *rc = zeros(n, sizeof *rc);
    double obj = 0.0;
    int32_t status = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_lp_solve(Rf_asInteger(s_sense), n, m, c, a, rel, b, &status, x, &obj,
                                      slack, dual, rc, &detail);
    if (code != 0) return failure(code, &detail);
    const char *names[] = {"status", "x", "objective", "slack", "dual", "reduced_cost"};
    SEXP items[6];
    items[0] = PROTECT(Rf_ScalarInteger(status));
    items[1] = PROTECT(numbers(x, status == 0 ? (R_xlen_t)n : 0));
    items[2] = PROTECT(Rf_ScalarReal(status == 0 ? obj : NA_REAL));
    items[3] = PROTECT(numbers(slack, status == 0 ? (R_xlen_t)m : 0));
    items[4] = PROTECT(numbers(dual, status == 0 ? (R_xlen_t)m : 0));
    items[5] = PROTECT(numbers(rc, status == 0 ? (R_xlen_t)n : 0));
    SEXP out = named_list(names, items, 6);
    UNPROTECT(6);
    return out;
}

int64_t *lp_to_i64(SEXP v, size_t n) {
    if (TYPEOF(v) != REALSXP || (size_t)XLENGTH(v) != n) Rf_error("wrong array length");
    int64_t *p = zeros(n, sizeof *p);
    for (size_t i = 0; i < n; i++) {
        double d = REAL(v)[i];
        if (!(d > -9007199254740992.0 && d < 9007199254740992.0) || d != (double)(int64_t)d)
            Rf_error("a fraction part must be a whole number below 2^53");
        p[i] = (int64_t)d;
    }
    return p;
}

static SEXP from_i64(const int64_t *p, size_t n) {
    SEXP v = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) REAL(v)[i] = (double)p[i];
    UNPROTECT(1);
    return v;
}

SEXP w_lp_solve_exact(SEXP s_sense, SEXP s_cn, SEXP s_cd, SEXP s_an, SEXP s_ad, SEXP s_rel,
                      SEXP s_bn, SEXP s_bd) {
    size_t n = (size_t)XLENGTH(s_cn), m = (size_t)XLENGTH(s_bn);
    int64_t *cn = lp_to_i64(s_cn, n), *cd = lp_to_i64(s_cd, n), *an = lp_to_i64(s_an, n * m);
    int64_t *ad = lp_to_i64(s_ad, n * m), *bn = lp_to_i64(s_bn, m), *bd = lp_to_i64(s_bd, m);
    int32_t *rel = relation_codes(s_rel, m);
    int64_t *xn = zeros(n, 8), *xd = zeros(n, 8), *sn = zeros(m, 8), *sd = zeros(m, 8);
    int64_t *dn = zeros(m, 8), *dd = zeros(m, 8), *rn = zeros(n, 8), *rd = zeros(n, 8);
    int64_t on = 0, od = 1;
    rm_finite_lp_exact_out out = {xn, xd, &on, &od, sn, sd, dn, dd, rn, rd};
    int32_t status = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_lp_solve_exact(Rf_asInteger(s_sense), n, m, cn, cd, an, ad, rel, bn, bd,
                                            &status, &out, &detail);
    if (code != 0) return failure(code, &detail);
    size_t nn = status == 0 ? n : 0, mm = status == 0 ? m : 0;
    const char *names[] = {"status", "x_num", "x_den", "objective_num", "objective_den", "slack_num",
                           "slack_den", "dual_num", "dual_den", "rc_num", "rc_den"};
    SEXP items[11];
    items[0] = PROTECT(Rf_ScalarInteger(status));
    items[1] = PROTECT(from_i64(xn, nn));
    items[2] = PROTECT(from_i64(xd, nn));
    items[3] = PROTECT(from_i64(&on, status == 0 ? 1 : 0));
    items[4] = PROTECT(from_i64(&od, status == 0 ? 1 : 0));
    items[5] = PROTECT(from_i64(sn, mm));
    items[6] = PROTECT(from_i64(sd, mm));
    items[7] = PROTECT(from_i64(dn, mm));
    items[8] = PROTECT(from_i64(dd, mm));
    items[9] = PROTECT(from_i64(rn, nn));
    items[10] = PROTECT(from_i64(rd, nn));
    SEXP res = named_list(names, items, 11);
    UNPROTECT(11);
    return res;
}
