/* Helpers of the .Call wrappers. Copyright (c) 2026 Kevin J. Rice. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_finite_math.h"
#include "ricemath_finite_math_uncertain.h"

/* Zeroed scratch memory that R frees after the call. Never a null pointer. */
static void *zeros(size_t n, size_t size) {
    if (n >= (size_t)R_XLEN_T_MAX / size) Rf_error("size too large");
    void *p = R_alloc(n + 1, (int)size);
    memset(p, 0, (n + 1) * size);
    return p;
}

/* The R code checks the shapes; this keeps the C library inside the vector. */
static void need(SEXP v, size_t n) {
    if (TYPEOF(v) != REALSXP || (size_t)XLENGTH(v) != n) Rf_error("wrong array length");
}

static const double *input(SEXP v) {
    if (TYPEOF(v) != REALSXP) Rf_error("a double vector is needed");
    return REAL(v);
}

static const float *input_f32(SEXP v) {
    const double *d = input(v);
    float *f = zeros((size_t)XLENGTH(v), sizeof *f);
    for (R_xlen_t i = 0; i < XLENGTH(v); i++) f[i] = (float)d[i];
    return f;
}

static SEXP numbers(const double *x, R_xlen_t n) {
    SEXP v = PROTECT(Rf_allocVector(REALSXP, n));
    for (R_xlen_t i = 0; i < n; i++) REAL(v)[i] = x[i];
    UNPROTECT(1);
    return v;
}

static SEXP numbers_f32(const float *x, R_xlen_t n) {
    SEXP v = PROTECT(Rf_allocVector(REALSXP, n));
    for (R_xlen_t i = 0; i < n; i++) REAL(v)[i] = (double)x[i];
    UNPROTECT(1);
    return v;
}

/* Day numbers: whole values of a double vector, as 64-bit integers. */
static const int64_t *day_input(SEXP v) {
    const double *d = input(v);
    int64_t *out = zeros((size_t)XLENGTH(v), sizeof *out);
    for (R_xlen_t i = 0; i < XLENGTH(v); i++) {
        if (!R_FINITE(d[i]) || d[i] != (double)(int64_t)d[i] || d[i] > 9e15 || d[i] < -9e15)
            Rf_error("day numbers must be whole numbers");
        out[i] = (int64_t)d[i];
    }
    return out;
}

static SEXP pair(double a, double b) {
    SEXP v = PROTECT(Rf_allocVector(REALSXP, 2));
    REAL(v)[0] = a;
    REAL(v)[1] = b;
    UNPROTECT(1);
    return v;
}

static SEXP pair_f32(float a, float b) { return pair((double)a, (double)b); }

#define PERIODS(NAME, TYPE)                                                        \
    static SEXP NAME(const TYPE *p, R_xlen_t n) {                                  \
        const char *names[] = {"number", "payment", "interest", "principal",       \
                               "balance", ""};                                     \
        SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));                            \
        for (int c = 0; c < 5; c++) SET_VECTOR_ELT(list, c, Rf_allocVector(REALSXP, n)); \
        for (R_xlen_t i = 0; i < n; i++) {                                         \
            REAL(VECTOR_ELT(list, 0))[i] = (double)p[i].number;                    \
            REAL(VECTOR_ELT(list, 1))[i] = (double)p[i].payment;                   \
            REAL(VECTOR_ELT(list, 2))[i] = (double)p[i].interest;                  \
            REAL(VECTOR_ELT(list, 3))[i] = (double)p[i].principal;                 \
            REAL(VECTOR_ELT(list, 4))[i] = (double)p[i].balance;                   \
        }                                                                          \
        UNPROTECT(1);                                                              \
        return list;                                                               \
    }
PERIODS(periods, rm_finite_period)
PERIODS(periods_f32, rm_finite_period_f32)

/* The error as a list with the class "ricemath_failure"; R raises the condition. */
static SEXP failure(int32_t code, const rm_finite_error_detail *d) {
    const char *names[] = {"code", "kind", "kind_name", "field", "reason", "expected",
                           "found", "index", "expected_value", "found_value", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarInteger(code));
    SET_VECTOR_ELT(list, 1, Rf_ScalarInteger(rm_finite_error_kind(code)));
    SET_VECTOR_ELT(list, 2, Rf_mkString(rm_finite_error_kind_name(code)));
    SET_VECTOR_ELT(list, 3, Rf_mkString(d->field));
    SET_VECTOR_ELT(list, 4, Rf_mkString(d->reason));
    if (d->set & RM_FINITE_DETAIL_EXPECTED)
        SET_VECTOR_ELT(list, 5, Rf_ScalarReal((double)d->expected));
    if (d->set & RM_FINITE_DETAIL_FOUND)
        SET_VECTOR_ELT(list, 6, Rf_ScalarReal((double)d->found));
    if (d->set & RM_FINITE_DETAIL_INDEX)
        SET_VECTOR_ELT(list, 7, Rf_ScalarReal((double)d->index));
    if (d->set & RM_FINITE_DETAIL_EXPECTED_VALUE)
        SET_VECTOR_ELT(list, 8, Rf_ScalarReal(d->expected_value));
    if (d->set & RM_FINITE_DETAIL_FOUND_VALUE)
        SET_VECTOR_ELT(list, 9, Rf_ScalarReal(d->found_value));
    Rf_setAttrib(list, R_ClassSymbol, Rf_mkString("ricemath_failure"));
    UNPROTECT(1);
    return list;
}

static SEXP w_error_kind(SEXP code) {
    return Rf_ScalarInteger(rm_finite_error_kind(Rf_asInteger(code)));
}
static SEXP w_error_kind_name(SEXP code) {
    return Rf_mkString(rm_finite_error_kind_name(Rf_asInteger(code)));
}
static SEXP w_status_name(SEXP status) {
    return Rf_mkString(rm_finite_status_name(Rf_asInteger(status)));
}
static SEXP w_library_version(void) { return Rf_mkString(rm_finite_version()); }

/* The result of a propagate call: value, std_dev, note and the complete gradient. */
#define PROPAGATED(NAME, TYPE, TO)                                                    \
    static SEXP NAME(TYPE v, TYPE sd, int32_t note, const TYPE *g, R_xlen_t n) {      \
        const char *names[] = {"value", "std_dev", "note", "grad", ""};               \
        SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));                               \
        SET_VECTOR_ELT(list, 0, Rf_ScalarReal((double)v));                            \
        SET_VECTOR_ELT(list, 1, Rf_ScalarReal((double)sd));                           \
        SET_VECTOR_ELT(list, 2, Rf_ScalarInteger(note));                              \
        SET_VECTOR_ELT(list, 3, TO(g, n));                                            \
        UNPROTECT(1);                                                                 \
        return list;                                                                  \
    }
PROPAGATED(propagated_f64, double, numbers)
PROPAGATED(propagated_f32, float, numbers_f32)
