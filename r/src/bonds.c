/* Bond, zero-coupon and day count wrappers. Written by hand; r/tools/gen.py only lists them in the table. */
#include "glue.h"

int64_t *lp_to_i64(SEXP v, size_t n);

#define U32(S) ((uint32_t)Rf_asReal(S))

static SEXP finish_values(int32_t code, const rm_finite_error_detail *detail, const double *out, R_xlen_t n) {
    if (code != 0) return failure(code, detail);
    return numbers(out, n);
}

SEXP w_bond_price(SEXP face, SEXP coupon, SEXP freq, SEXP periods, SEXP redemption, SEXP next, SEXP yield) {
    double out[3] = {0, 0, 0};
    rm_finite_error_detail detail;
    int32_t code = rm_finite_bond_price(Rf_asReal(face), Rf_asReal(coupon), U32(freq), U32(periods),
                                        Rf_asReal(redemption), Rf_asReal(next), Rf_asReal(yield), out, &detail);
    return finish_values(code, &detail, out, 3);
}

SEXP w_bond_yield(SEXP dirty, SEXP face, SEXP coupon, SEXP freq, SEXP periods, SEXP redemption, SEXP next) {
    double out[1] = {0};
    rm_finite_error_detail detail;
    int32_t code = rm_finite_bond_yield(Rf_asReal(dirty), Rf_asReal(face), Rf_asReal(coupon), U32(freq),
                                        U32(periods), Rf_asReal(redemption), Rf_asReal(next), out, &detail);
    return finish_values(code, &detail, out, 1);
}

SEXP w_bond_duration(SEXP face, SEXP coupon, SEXP freq, SEXP periods, SEXP redemption, SEXP next, SEXP yield) {
    double out[4] = {0, 0, 0, 0};
    rm_finite_error_detail detail;
    int32_t code = rm_finite_bond_duration(Rf_asReal(face), Rf_asReal(coupon), U32(freq), U32(periods),
                                           Rf_asReal(redemption), Rf_asReal(next), Rf_asReal(yield), out, &detail);
    return finish_values(code, &detail, out, 4);
}

SEXP w_zero_coupon_price(SEXP face, SEXP yield, SEXP freq, SEXP years) {
    double out[1] = {0};
    rm_finite_error_detail detail;
    int32_t code = rm_finite_zero_coupon_price(Rf_asReal(face), Rf_asReal(yield), U32(freq), Rf_asReal(years),
                                               out, &detail);
    return finish_values(code, &detail, out, 1);
}

SEXP w_zero_coupon_yield(SEXP price, SEXP face, SEXP freq, SEXP years) {
    double out[1] = {0};
    rm_finite_error_detail detail;
    int32_t code = rm_finite_zero_coupon_yield(Rf_asReal(price), Rf_asReal(face), U32(freq), Rf_asReal(years),
                                               out, &detail);
    return finish_values(code, &detail, out, 1);
}

/* A date is a numeric vector of year, month and day; the R code checks the length. */
static void date_of(SEXP d, int32_t *y, uint32_t *m, uint32_t *day) {
    const double *p = input(d);
    if (XLENGTH(d) != 3) Rf_error("a date needs year, month and day");
    *y = (int32_t)p[0];
    *m = (uint32_t)p[1];
    *day = (uint32_t)p[2];
}

SEXP w_days_between(SEXP start, SEXP end) {
    int32_t y1, y2;
    uint32_t m1, d1, m2, d2;
    date_of(start, &y1, &m1, &d1);
    date_of(end, &y2, &m2, &d2);
    int64_t out = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_days_between(y1, m1, d1, y2, m2, d2, &out, &detail);
    if (code != 0) return failure(code, &detail);
    return Rf_ScalarReal((double)out);
}

SEXP w_day_count_factor(SEXP start, SEXP end, SEXP convention, SEXP next, SEXP freq) {
    int32_t y1, y2, y3;
    uint32_t m1, d1, m2, d2, m3, d3;
    date_of(start, &y1, &m1, &d1);
    date_of(end, &y2, &m2, &d2);
    date_of(next, &y3, &m3, &d3);
    double out = 0;
    int64_t fraction[2] = {0, 1};
    rm_finite_error_detail detail;
    int32_t code = rm_finite_day_count_factor(y1, m1, d1, y2, m2, d2, Rf_asInteger(convention), y3, m3, d3,
                                              U32(freq), &out, fraction, &detail);
    if (code != 0) return failure(code, &detail);
    double v[3] = {out, (double)fraction[0], (double)fraction[1]};
    return numbers(v, 3);
}

SEXP w_is_leap_year(SEXP year) {
    int32_t out = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_is_leap_year(Rf_asInteger(year), &out, &detail);
    if (code != 0) return failure(code, &detail);
    return Rf_ScalarLogical(out != 0);
}

/* The steps form: every tableau is copied into a list; the R code calls the user function after the solve. */
typedef struct {
    SEXP list;
    R_xlen_t used, cap;
} steps_state;

static int32_t collect(void *user, int32_t phase, size_t rows, size_t cols, const int64_t *num, const int64_t *den,
                       int64_t entering, int64_t leaving) {
    steps_state *s = user;
    if (s->used == s->cap) {
        R_xlen_t cap = s->cap * 2;
        SEXP bigger = PROTECT(Rf_allocVector(VECSXP, cap));
        for (R_xlen_t i = 0; i < s->used; i++) SET_VECTOR_ELT(bigger, i, VECTOR_ELT(s->list, i));
        R_ReleaseObject(s->list);
        s->list = bigger;
        R_PreserveObject(bigger);
        UNPROTECT(1);
        s->cap = cap;
    }
    size_t cells = (rows + 1) * (cols + 1);
    SEXP item = PROTECT(Rf_allocVector(VECSXP, 7));
    const char *names[] = {"phase", "entering", "leaving", "rows", "cols", "num", "den"};
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, 7));
    for (int i = 0; i < 7; i++) SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
    Rf_setAttrib(item, R_NamesSymbol, nm);
    SET_VECTOR_ELT(item, 0, Rf_ScalarInteger(phase));
    SET_VECTOR_ELT(item, 1, Rf_ScalarReal(entering < 0 ? NA_REAL : (double)entering));
    SET_VECTOR_ELT(item, 2, Rf_ScalarReal(leaving < 0 ? NA_REAL : (double)leaving));
    SET_VECTOR_ELT(item, 3, Rf_ScalarReal((double)rows));
    SET_VECTOR_ELT(item, 4, Rf_ScalarReal((double)cols));
    SEXP n = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)cells));
    SEXP d = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)cells));
    for (size_t i = 0; i < cells; i++) {
        REAL(n)[i] = (double)num[i];
        REAL(d)[i] = (double)den[i];
    }
    SET_VECTOR_ELT(item, 5, n);
    SET_VECTOR_ELT(item, 6, d);
    SET_VECTOR_ELT(s->list, s->used++, item);
    UNPROTECT(4);
    return 0;
}

SEXP w_lp_solve_steps(SEXP s_sense, SEXP s_cn, SEXP s_cd, SEXP s_an, SEXP s_ad, SEXP s_rel, SEXP s_bn, SEXP s_bd) {
    size_t n = (size_t)XLENGTH(s_cn), m = (size_t)XLENGTH(s_bn);
    int64_t *cn = lp_to_i64(s_cn, n), *cd = lp_to_i64(s_cd, n), *an = lp_to_i64(s_an, n * m);
    int64_t *ad = lp_to_i64(s_ad, n * m), *bn = lp_to_i64(s_bn, m), *bd = lp_to_i64(s_bd, m);
    if (TYPEOF(s_rel) != INTSXP || (size_t)XLENGTH(s_rel) != m) Rf_error("wrong array length");
    steps_state st = {Rf_allocVector(VECSXP, 16), 0, 16};
    R_PreserveObject(st.list);
    int32_t status = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_lp_solve_steps(Rf_asInteger(s_sense), n, m, cn, cd, an, ad, INTEGER(s_rel), bn, bd,
                                            collect, &st, &status, &detail);
    SEXP list = st.list;
    if (code != 0) {
        R_ReleaseObject(list);
        return failure(code, &detail);
    }
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP tab = PROTECT(Rf_allocVector(VECSXP, st.used));
    for (R_xlen_t i = 0; i < st.used; i++) SET_VECTOR_ELT(tab, i, VECTOR_ELT(list, i));
    R_ReleaseObject(list);
    SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(status));
    SET_VECTOR_ELT(out, 1, tab);
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, 2));
    SET_STRING_ELT(nm, 0, Rf_mkChar("status"));
    SET_STRING_ELT(nm, 1, Rf_mkChar("tableaux"));
    Rf_setAttrib(out, R_NamesSymbol, nm);
    UNPROTECT(3);
    return out;
}
