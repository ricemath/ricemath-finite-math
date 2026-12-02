#include "ricemath_finite_math.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>

static unsigned checks;
static int failed;

static void check(const char *name, int condition)
{
    ++checks;
    if (!condition) {
        printf("FAIL: %s\n", name);
        failed = 1;
    }
}

#define FN(name, suffix) rm_finite_##name##suffix
/* The helpers read the result after the call, which is an earlier argument. */
#define VALUE(name, suffix, ...) \
    check_value##suffix(#name #suffix " status", #name #suffix " finite", \
                        (v = NAN, FN(name, suffix)(__VA_ARGS__, &v, NULL)), &v)
#define ARRAY(name, suffix, length, ...) \
    check_array##suffix(#name #suffix " status", #name #suffix " finite", \
                        (fill##suffix(out, (length)), FN(name, suffix)(__VA_ARGS__, NULL)), out, (length))

/* Both precisions use identical calls and checks. */
#define DEFINE_TESTS(T, S, PERIOD, tolerance) \
    static void fill##S(T out[], size_t length) \
    { \
        size_t i; \
        for (i = 0; i < length; ++i) { out[i] = NAN; } \
    } \
    static void check_value##S(const char *status_name, const char *finite_name, \
                               int32_t status, const T v[]) \
    { \
        check(status_name, status == RM_FINITE_OK); \
        check(finite_name, isfinite(*v)); \
    } \
    static void check_array##S(const char *status_name, const char *finite_name, \
                               int32_t status, const T out[], size_t length) \
    { \
        size_t i; \
        check(status_name, status == RM_FINITE_OK); \
        for (i = 0; i < length; ++i) { check(finite_name, isfinite(out[i])); } \
    } \
    static void run_interest##S(void) \
    { \
        T v; \
        VALUE(fv, S, 0, 12, -100, -100, RM_FINITE_WHEN_END); \
        check("fv" #S " exact", v == 1300); \
        VALUE(pv, S, (T)(0.05 / 12), 120, -100, -100, RM_FINITE_WHEN_END); \
        VALUE(pmt, S, (T)(0.05 / 12), 120, -100, -100, RM_FINITE_WHEN_END); \
        VALUE(nper, S, (T)0.005, -150, 8000, 0, RM_FINITE_WHEN_END); \
        VALUE(rate, S, 120, -100, 8000, 0, RM_FINITE_WHEN_END); \
        VALUE(ipmt, S, (T)0.005, 2, 120, 8000, 0, RM_FINITE_WHEN_END); \
        VALUE(ppmt, S, (T)0.005, 2, 120, 8000, 0, RM_FINITE_WHEN_END); \
        VALUE(simple_interest, S, 1000, (T)0.05, 2); \
        VALUE(compound_amount, S, 1000, (T)0.05, 12, 10); \
        VALUE(continuous_amount, S, 1000, (T)0.05, 10); \
        VALUE(effective_rate, S, (T)0.05, 12); \
        VALUE(nominal_rate, S, (T)0.05, 12); \
        VALUE(time_to_multiple, S, (T)0.05, 2); \
    } \
    static void run_annuities##S(void) \
    { \
        T v; \
        VALUE(annuity_pv, S, (T)0.01, 12, 100, RM_FINITE_WHEN_END); \
        VALUE(annuity_fv, S, (T)0.01, 12, 100, RM_FINITE_WHEN_BEGIN); \
        VALUE(growing_annuity_pv, S, (T)0.05, (T)0.02, 10, 100); \
        VALUE(perpetuity, S, (T)0.05, 100, RM_FINITE_WHEN_END); \
        VALUE(growing_perpetuity, S, (T)0.05, (T)0.02, 100); \
        VALUE(sinking_fund_payment, S, (T)0.01, 12, 1000, RM_FINITE_WHEN_END); \
    } \
    static void run_depreciation##S(void) \
    { \
        T v; \
        VALUE(straight_line, S, 10000, 1000, 5); \
        check("straight_line" #S " exact", v == 1800); \
        VALUE(declining_balance, S, 10000, 1000, 5, 2); \
        VALUE(double_declining_balance, S, 10000, 1000, 5, 2); \
        VALUE(sum_of_years_digits, S, 10000, 1000, 5, 2); \
        VALUE(balance_after, S, (T)0.01, 12, 2500, 3); \
        VALUE(total_interest, S, (T)0.01, 12, 2500); \
        VALUE(total_paid, S, (T)0.01, 12, 2500); \
    } \
    static void run_cash_flows##S(void) \
    { \
        T v; \
        const T cash[] = {-40000, 5000, 8000, 12000, 30000}; \
        const T irr[] = {-100, 39, 59, 55, 20}; \
        const T mirr[] = {-100, 50, -60, 70}; \
        VALUE(npv, S, (T)0.08, cash, 5); \
        VALUE(irr, S, irr, 5); \
        VALUE(mirr, S, mirr, 4, (T)0.1, (T)0.12); \
    } \
    static void run_matrices##S(void) \
    { \
        T out[4]; \
        T work[8] = {0}; \
        const T a[] = {4, 3, 6, 3}; \
        const T b[] = {1, -2, (T)0.5, 7}; \
        const T ma[] = {1, 2, 3, 4, 5, 6}; \
        const T mb[] = {7, 8, 9, 10, 11, 12}; \
        ARRAY(add, S, 4, 2, 2, a, b, out); \
        check("add" #S " exact", out[0] == 5 && out[1] == 1 && out[2] == (T)6.5 && out[3] == 10); \
        ARRAY(multiply, S, 4, 2, 3, 2, ma, mb, out); \
        check("multiply" #S " exact", out[0] == 58 && out[1] == 64 && out[2] == 139 && out[3] == 154); \
        ARRAY(power, S, 4, 2, a, 0, out, work); \
        check("power" #S " identity", out[0] == 1 && out[1] == 0 && out[2] == 0 && out[3] == 1); \
    } \
    static void run_linear##S(void) \
    { \
        T v; \
        T out[4]; \
        T work[27] = {0}; \
        const T a[] = {4, 3, 6, 3}; \
        const T rhs[] = {1, 2}; \
        VALUE(determinant, S, 2, a, work); \
        check("determinant" #S " tolerance", fabs((double)v + 6) <= (tolerance)); \
        ARRAY(solve, S, 2, 2, a, rhs, out, work); \
        ARRAY(inverse, S, 4, 2, a, out, work); \
    } \
    static void run_markov##S(void) \
    { \
        T out[9]; \
        T work[27] = {0}; \
        int32_t flag = -1; \
        const T p[] = {(T)0.9, (T)0.1, (T)0.5, (T)0.5}; \
        const T start[] = {1, 0}; \
        const T q[] = {0, (T)0.5, 0, (T)0.5, 0, (T)0.5, 0, (T)0.5, 0}; \
        const T r[] = {(T)0.5, 0, 0, 0, 0, (T)0.5}; \
        check("is_row_stochastic" #S " status", FN(is_row_stochastic, S)(2, p, (T)0.0001, &flag, NULL) == RM_FINITE_OK); \
        check("is_row_stochastic" #S " true", flag == 1); \
        ARRAY(distribution_after, S, 2, 2, p, start, 3, out, work); \
        ARRAY(stationary_distribution, S, 2, 2, p, out, work); \
        ARRAY(fundamental_matrix, S, 9, 3, q, out, work); \
        ARRAY(expected_steps, S, 3, 3, q, out, work); \
        ARRAY(absorption_probabilities, S, 6, 3, 2, q, r, out, work); \
    } \
    static void run_schedule##S(void) \
    { \
        PERIOD periods[2]; \
        size_t i; \
        memset(periods, 0, sizeof periods); \
        check("schedule" #S " status", FN(schedule, S)(0, 2, 100, periods, NULL) == RM_FINITE_OK); \
        check("schedule" #S " exact", periods[1].number == 2 && periods[1].payment == 50 && periods[1].balance == 0); \
        for (i = 0; i < 2; ++i) { \
            check("schedule" #S " finite", isfinite(periods[i].payment) && isfinite(periods[i].interest) && isfinite(periods[i].principal) && isfinite(periods[i].balance)); \
        } \
    } \
    static void run_errors##S(void) \
    { \
        T v = 123; \
        T out[2]; \
        T work[27] = {0}; \
        const T singular[] = {1, 2, 2, 4}; \
        const T rhs[] = {1, 2}; \
        const T negative[] = {-100, -50}; \
        check("invalid rate" #S, FN(fv, S)(-1, 12, -100, -100, 0, &v, NULL) == 257); \
        check("scalar unchanged" #S, v == 123); \
        check("rate code" #S, FN(fv, S)(-1, 120, -100, -100, 0, &v, NULL) == 257); \
        check("when code" #S, FN(fv, S)((T)0.01, 120, -100, -100, 9, &v, NULL) == 1281); \
        check("out code" #S, FN(fv, S)((T)0.01, 120, -100, -100, 0, NULL, NULL) == 1542); \
        check("npv code" #S, FN(npv, S)((T)0.1, NULL, 0, &v, NULL) == 518); \
        check("irr code" #S, FN(irr, S)(NULL, 0, &v, NULL) == 262); \
        check("declining code" #S, FN(declining_balance, S)(10000, 1000, 5, 6, &v, NULL) == 1025); \
        check("singular code" #S, FN(solve, S)(2, singular, rhs, out, work, NULL) == 3); \
        check("schedule code" #S, FN(schedule, S)((T)0.01, 3, 1000, NULL, NULL) == 1030); \
        check("code kind" #S, rm_finite_error_kind(1281) == RM_FINITE_INVALID_INPUT && ((1281 >> 8) - 1) == 4); \
        check("code unchanged" #S, v == 123); \
        check("no root" #S, FN(irr, S)(negative, 2, &v, NULL) == RM_FINITE_NO_SOLUTION); \
        check("singular" #S, FN(solve, S)(2, singular, rhs, out, work, NULL) == RM_FINITE_SINGULAR); \
        check("null out" #S, FN(fv, S)(0, 12, -100, -100, 0, NULL, NULL) == 1542); \
        check("invalid when" #S, FN(fv, S)(0, 12, -100, -100, 2, &v, NULL) == 1281); \
        VALUE(fv, S, 0, 12, -100, -100, RM_FINITE_WHEN_END); \
        check("ok code" #S, FN(fv, S)(0, 12, -100, -100, 0, &v, NULL) == 0); \
    } \
    static void run##S(void) \
    { \
        run_interest##S(); \
        run_annuities##S(); \
        run_depreciation##S(); \
        run_cash_flows##S(); \
        run_matrices##S(); \
        run_linear##S(); \
        run_markov##S(); \
        run_schedule##S(); \
        run_errors##S(); \
    }

DEFINE_TESTS(double, , rm_finite_period, 1e-12)
DEFINE_TESTS(float, _f32, rm_finite_period_f32, 1e-4)

static void check_details(void)
{
    double v;
    rm_finite_error_detail d;
    const rm_finite_error_detail zero = {0};
    check("detail size", sizeof(rm_finite_error_detail) == 208);
    check("detail code offset", offsetof(rm_finite_error_detail, code) == 0);
    check("detail set offset", offsetof(rm_finite_error_detail, set) == 4);
    check("detail expected offset", offsetof(rm_finite_error_detail, expected) == 8);
    check("detail found offset", offsetof(rm_finite_error_detail, found) == 16);
    check("detail index offset", offsetof(rm_finite_error_detail, index) == 24);
    check("detail expected_value offset", offsetof(rm_finite_error_detail, expected_value) == 32);
    check("detail found_value offset", offsetof(rm_finite_error_detail, found_value) == 40);
    check("detail field offset", offsetof(rm_finite_error_detail, field) == 48);
    check("detail reason offset", offsetof(rm_finite_error_detail, reason) == 80);
    memset(&d, 0x5a, sizeof d);
    check("detail error", rm_finite_fv(-1, 120, -100, -100, RM_FINITE_WHEN_END, &v, &d) == 257);
    check("detail code", d.code == 257);
    check("detail set", d.set == 0);
    check("detail field", strcmp(d.field, "rate") == 0);
    check("detail reason", strcmp(d.reason, "must be finite and greater than -1") == 0);
    check("detail success", rm_finite_fv(0, 12, -100, -100, RM_FINITE_WHEN_END, &v, &d) == 0);
    /* Compare bytes deliberately: success must clear the complete ABI record. */
    check("detail cleared", memcmp((const unsigned char *)&d, (const unsigned char *)&zero, sizeof d) == 0);
}

static void check_layout(void)
{
    check("kind of 513", rm_finite_error_kind(513) == 1);
    check("kind name 0", strcmp(rm_finite_error_kind_name(0), "ok") == 0);
    check("kind name 1", strcmp(rm_finite_error_kind_name(1), "invalid_input") == 0);
    check("kind name 2", strcmp(rm_finite_error_kind_name(2), "length_mismatch") == 0);
    check("kind name 3", strcmp(rm_finite_error_kind_name(3), "singular") == 0);
    check("kind name 4", strcmp(rm_finite_error_kind_name(4), "no_value") == 0);
    check("kind name 5", strcmp(rm_finite_error_kind_name(5), "no_solution") == 0);
    check("kind name 6", strcmp(rm_finite_error_kind_name(6), "null_pointer") == 0);
    check("kind name 7", strcmp(rm_finite_error_kind_name(7), "panic") == 0);
    check("kind name 8", strcmp(rm_finite_error_kind_name(8), "unknown_error") == 0);
    check("kind name plus 256", strcmp(rm_finite_error_kind_name(6 + 256), "null_pointer") == 0);
    check("kind name 99", strcmp(rm_finite_error_kind_name(99), "unknown") == 0);
    check("period size", sizeof(rm_finite_period) == 40);
    check("period payment offset", offsetof(rm_finite_period, payment) == 8);
    check("period balance offset", offsetof(rm_finite_period, balance) == 32);
    check("period f32 size", sizeof(rm_finite_period_f32) == 20);
    check("period f32 payment offset", offsetof(rm_finite_period_f32, payment) == 4);
    check("period f32 balance offset", offsetof(rm_finite_period_f32, balance) == 16);
}

int main(void)
{
    int32_t status;
    const char *names[] = {"ok", "invalid_input", "length_mismatch", "singular", "no_value", "no_solution", "null_pointer", "panic", "unknown_error"};
    check_layout();
    check_details();
    run();
    run_f32();
    for (status = 0; status <= 8; ++status) {
        check("status name", strcmp(rm_finite_status_name(status), names[status]) == 0);
    }
    check("unknown status name", strcmp(rm_finite_status_name(99), "unknown") == 0);
    check("version", rm_finite_version()[0] != '\0');
    printf("%u checks\n", checks);
    return failed;
}
