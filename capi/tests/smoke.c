#include "ricemath_finite_math.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>

static unsigned checks;
static int failed;
<<<<<<< HEAD
=======

>>>>>>> origin/dev-002
static void check(const char *name, int condition)
{
    ++checks;
    if (!condition) {
        printf("FAIL: %s\n", name);
        failed = 1;
    }
}

<<<<<<< HEAD
#define CHECK(name, condition) check(name, (condition))
#define FN(name, suffix) rm_finite_##name##suffix
#define VALUE(name, suffix, ...) do { v = NAN; \
    CHECK(#name #suffix " status", FN(name, suffix)(__VA_ARGS__, &v) == RM_FINITE_OK); \
    CHECK(#name #suffix " finite", isfinite(v)); } while (0)
#define ARRAY(name, suffix, length, ...) do { \
    for (i = 0; i < (length); ++i) { out[i] = NAN; } \
    CHECK(#name #suffix " status", FN(name, suffix)(__VA_ARGS__) == RM_FINITE_OK); \
    for (i = 0; i < (length); ++i) { CHECK(#name #suffix " finite", isfinite(out[i])); } \
    } while (0)
/* Both precisions use identical calls and checks, grouped by topic. */
#define TEST_TVM(T, S, PERIOD, tolerance) \
static void test_tvm##S(void) { \
    T v; \
    VALUE(fv, S, 0, 12, -100, -100, RM_FINITE_WHEN_END); \
    CHECK("fv" #S " exact", v == 1300); \
    VALUE(pv, S, (T)(0.05 / 12), 120, -100, -100, RM_FINITE_WHEN_END); \
    VALUE(pmt, S, (T)(0.05 / 12), 120, -100, -100, RM_FINITE_WHEN_END); \
    VALUE(nper, S, (T)0.005, -150, 8000, 0, RM_FINITE_WHEN_END); \
    VALUE(rate, S, 120, -100, 8000, 0, RM_FINITE_WHEN_END); \
    VALUE(ipmt, S, (T)0.005, 2, 120, 8000, 0, RM_FINITE_WHEN_END); \
    VALUE(ppmt, S, (T)0.005, 2, 120, 8000, 0, RM_FINITE_WHEN_END); \
}

#define TEST_INTEREST(T, S, PERIOD, tolerance) \
static void test_interest##S(void) { \
    T v; \
    VALUE(simple_interest, S, 1000, (T)0.05, 2); \
    VALUE(compound_amount, S, 1000, (T)0.05, 12, 10); \
    VALUE(continuous_amount, S, 1000, (T)0.05, 10); \
    VALUE(effective_rate, S, (T)0.05, 12); \
    VALUE(nominal_rate, S, (T)0.05, 12); \
    VALUE(time_to_multiple, S, (T)0.05, 2); \
}

#define TEST_ANNUITIES(T, S, PERIOD, tolerance) \
static void test_annuities##S(void) { \
    T v; \
    VALUE(annuity_pv, S, (T)0.01, 12, 100, RM_FINITE_WHEN_END); \
    VALUE(annuity_fv, S, (T)0.01, 12, 100, RM_FINITE_WHEN_BEGIN); \
    VALUE(growing_annuity_pv, S, (T)0.05, (T)0.02, 10, 100); \
    VALUE(perpetuity, S, (T)0.05, 100, RM_FINITE_WHEN_END); \
    VALUE(growing_perpetuity, S, (T)0.05, (T)0.02, 100); \
    VALUE(sinking_fund_payment, S, (T)0.01, 12, 1000, RM_FINITE_WHEN_END); \
}

#define TEST_DEPRECIATION(T, S, PERIOD, tolerance) \
static void test_depreciation##S(void) { \
    T v; \
    VALUE(straight_line, S, 10000, 1000, 5); \
    CHECK("straight_line" #S " exact", v == 1800); \
    VALUE(declining_balance, S, 10000, 1000, 5, 2); \
    VALUE(double_declining_balance, S, 10000, 1000, 5, 2); \
    VALUE(sum_of_years_digits, S, 10000, 1000, 5, 2); \
}

#define TEST_AMORTIZATION(T, S, PERIOD, tolerance) \
static void test_amortization##S(void) { \
    T v; \
    VALUE(balance_after, S, (T)0.01, 12, 2500, 3); \
    VALUE(total_interest, S, (T)0.01, 12, 2500); \
    VALUE(total_paid, S, (T)0.01, 12, 2500); \
}

#define TEST_CASH_FLOWS(T, S, PERIOD, tolerance) \
static void test_cash_flows##S(void) { \
    T v; \
    const T cash[] = {-40000, 5000, 8000, 12000, 30000}; \
    const T irr[] = {-100, 39, 59, 55, 20}; \
    const T mirr[] = {-100, 50, -60, 70}; \
    VALUE(npv, S, (T)0.08, cash, 5); \
    VALUE(irr, S, irr, 5); \
    VALUE(mirr, S, mirr, 4, (T)0.1, (T)0.12); \
}

#define TEST_MATRIX(T, S, PERIOD, tolerance) \
static void test_matrix##S(void) { \
    T out[9]; \
    T work[27] = {0}; \
    size_t i; \
    const T a[] = {4, 3, 6, 3}; \
    const T b[] = {1, -2, (T)0.5, 7}; \
    const T ma[] = {1, 2, 3, 4, 5, 6}; \
    const T mb[] = {7, 8, 9, 10, 11, 12}; \
    ARRAY(add, S, 4, 2, 2, a, b, out); \
    CHECK("add" #S " exact", out[0] == 5 && out[1] == 1 && out[2] == (T)6.5 && out[3] == 10); \
    ARRAY(multiply, S, 4, 2, 3, 2, ma, mb, out); \
    CHECK("multiply" #S " exact", out[0] == 58 && out[1] == 64 && out[2] == 139 && out[3] == 154); \
    ARRAY(power, S, 4, 2, a, 0, out, work); \
    CHECK("power" #S " identity", out[0] == 1 && out[1] == 0 && out[2] == 0 && out[3] == 1); \
}

#define TEST_LINEAR_SYSTEMS(T, S, PERIOD, tolerance) \
static void test_linear_systems##S(void) { \
    T v; \
    T out[9]; \
    T work[27] = {0}; \
    size_t i; \
    const T a[] = {4, 3, 6, 3}; \
    const T rhs[] = {1, 2}; \
    VALUE(determinant, S, 2, a, work); \
    CHECK("determinant" #S " tolerance", fabs((double)v + 6) <= (tolerance)); \
    ARRAY(solve, S, 2, 2, a, rhs, out, work); \
    ARRAY(inverse, S, 4, 2, a, out, work); \
}

#define TEST_MARKOV(T, S, PERIOD, tolerance) \
static void test_markov##S(void) { \
    T out[9]; \
    T work[27] = {0}; \
    size_t i; \
    int32_t flag = -1; \
    const T p[] = {(T)0.9, (T)0.1, (T)0.5, (T)0.5}; \
    const T start[] = {1, 0}; \
    CHECK("is_row_stochastic" #S " status", FN(is_row_stochastic, S)(2, p, (T)0.0001, &flag) == RM_FINITE_OK); \
    CHECK("is_row_stochastic" #S " true", flag == 1); \
    ARRAY(distribution_after, S, 2, 2, p, start, 3, out, work); \
    ARRAY(stationary_distribution, S, 2, 2, p, out, work); \
}

#define TEST_ABSORBING(T, S, PERIOD, tolerance) \
static void test_absorbing##S(void) { \
    T out[9]; \
    T work[27] = {0}; \
    size_t i; \
    const T q[] = {0, (T)0.5, 0, (T)0.5, 0, (T)0.5, 0, (T)0.5, 0}; \
    const T r[] = {(T)0.5, 0, 0, 0, 0, (T)0.5}; \
    ARRAY(fundamental_matrix, S, 9, 3, q, out, work); \
    ARRAY(expected_steps, S, 3, 3, q, out, work); \
    ARRAY(absorption_probabilities, S, 6, 3, 2, q, r, out, work); \
}

#define TEST_SCHEDULE(T, S, PERIOD, tolerance) \
static void test_schedule##S(void) { \
    size_t i; \
    PERIOD periods[2]; \
    memset(periods, 0, sizeof periods); \
    CHECK("schedule" #S " status", FN(schedule, S)(0, 2, 100, periods) == RM_FINITE_OK); \
    CHECK("schedule" #S " exact", periods[1].number == 2 && periods[1].payment == 50 && periods[1].balance == 0); \
    for (i = 0; i < 2; ++i) { CHECK("schedule" #S " finite", isfinite(periods[i].payment) && isfinite(periods[i].interest) && isfinite(periods[i].principal) && isfinite(periods[i].balance)); } \
}

#define TEST_ERRORS(T, S, PERIOD, tolerance) \
static void test_errors##S(void) { \
    T v; \
    T out[9]; \
    T work[27] = {0}; \
    rm_finite_error e; \
    const T rhs[] = {1, 2}; \
    const T singular[] = {1, 2, 2, 4}; \
    const T negative[] = {-100, -50}; \
    v = 123; \
    CHECK("invalid rate" #S, FN(fv, S)(-1, 12, -100, -100, 0, &v) == RM_FINITE_INVALID_INPUT); \
    CHECK("scalar unchanged" #S, v == 123); \
    CHECK("rate record" #S, rm_finite_last_error(&e) == 0 && e.status == 1 && strcmp(e.name, "rate") == 0); \
    CHECK("no root" #S, FN(irr, S)(negative, 2, &v) == RM_FINITE_NO_SOLUTION); \
    CHECK("singular" #S, FN(solve, S)(2, singular, rhs, out, work) == RM_FINITE_SINGULAR); \
    CHECK("null out" #S, FN(fv, S)(0, 12, -100, -100, 0, NULL) == RM_FINITE_NULL_POINTER); \
    CHECK("invalid when" #S, FN(fv, S)(0, 12, -100, -100, 2, &v) == RM_FINITE_INVALID_INPUT); \
    CHECK("when record" #S, rm_finite_last_error(&e) == 0 && e.status == 1 && strcmp(e.name, "when") == 0); \
    VALUE(fv, S, 0, 12, -100, -100, RM_FINITE_WHEN_END); \
    CHECK("record reset" #S, rm_finite_last_error(&e) == 0 && e.status == 0); \
}

#define DEFINE_TESTS(T, S, PERIOD, tolerance) \
    TEST_TVM(T, S, PERIOD, tolerance) \
    TEST_INTEREST(T, S, PERIOD, tolerance) \
    TEST_ANNUITIES(T, S, PERIOD, tolerance) \
    TEST_DEPRECIATION(T, S, PERIOD, tolerance) \
    TEST_AMORTIZATION(T, S, PERIOD, tolerance) \
    TEST_CASH_FLOWS(T, S, PERIOD, tolerance) \
    TEST_MATRIX(T, S, PERIOD, tolerance) \
    TEST_LINEAR_SYSTEMS(T, S, PERIOD, tolerance) \
    TEST_MARKOV(T, S, PERIOD, tolerance) \
    TEST_ABSORBING(T, S, PERIOD, tolerance) \
    TEST_SCHEDULE(T, S, PERIOD, tolerance) \
    TEST_ERRORS(T, S, PERIOD, tolerance)
=======
#define FN(name, suffix) rm_finite_##name##suffix
/* The helpers read the result after the call, which is an earlier argument. */
#define VALUE(name, suffix, ...) \
    check_value##suffix(#name #suffix " status", #name #suffix " finite", \
                        (v = NAN, FN(name, suffix)(__VA_ARGS__, &v)), &v)
#define ARRAY(name, suffix, length, ...) \
    check_array##suffix(#name #suffix " status", #name #suffix " finite", \
                        (fill##suffix(out, (length)), FN(name, suffix)(__VA_ARGS__)), out, (length))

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
        check("is_row_stochastic" #S " status", FN(is_row_stochastic, S)(2, p, (T)0.0001, &flag) == RM_FINITE_OK); \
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
        check("schedule" #S " status", FN(schedule, S)(0, 2, 100, periods) == RM_FINITE_OK); \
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
        rm_finite_error e; \
        const T singular[] = {1, 2, 2, 4}; \
        const T rhs[] = {1, 2}; \
        const T negative[] = {-100, -50}; \
        check("invalid rate" #S, FN(fv, S)(-1, 12, -100, -100, 0, &v) == RM_FINITE_INVALID_INPUT); \
        check("scalar unchanged" #S, v == 123); \
        check("rate record" #S, rm_finite_last_error(&e) == 0 && e.status == 1 && strcmp(e.name, "rate") == 0); \
        check("no root" #S, FN(irr, S)(negative, 2, &v) == RM_FINITE_NO_SOLUTION); \
        check("singular" #S, FN(solve, S)(2, singular, rhs, out, work) == RM_FINITE_SINGULAR); \
        check("null out" #S, FN(fv, S)(0, 12, -100, -100, 0, NULL) == RM_FINITE_NULL_POINTER); \
        check("invalid when" #S, FN(fv, S)(0, 12, -100, -100, 2, &v) == RM_FINITE_INVALID_INPUT); \
        check("when record" #S, rm_finite_last_error(&e) == 0 && e.status == 1 && strcmp(e.name, "when") == 0); \
        VALUE(fv, S, 0, 12, -100, -100, RM_FINITE_WHEN_END); \
        check("record reset" #S, rm_finite_last_error(&e) == 0 && e.status == 0); \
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
>>>>>>> origin/dev-002

DEFINE_TESTS(double, , rm_finite_period, 1e-12)
DEFINE_TESTS(float, _f32, rm_finite_period_f32, 1e-4)

<<<<<<< HEAD
#define RUN(S) do { \
    test_tvm##S(); \
    test_interest##S(); \
    test_annuities##S(); \
    test_depreciation##S(); \
    test_amortization##S(); \
    test_cash_flows##S(); \
    test_matrix##S(); \
    test_linear_systems##S(); \
    test_markov##S(); \
    test_absorbing##S(); \
    test_schedule##S(); \
    test_errors##S(); \
} while (0)
=======
static void check_layout(void)
{
    check("error size", sizeof(rm_finite_error) == 128);
    check("error expected offset", offsetof(rm_finite_error, expected) == 0);
    check("error found offset", offsetof(rm_finite_error, found) == 8);
    check("error status offset", offsetof(rm_finite_error, status) == 16);
    check("error name offset", offsetof(rm_finite_error, name) == 20);
    check("error reason offset", offsetof(rm_finite_error, reason) == 48);
    check("period size", sizeof(rm_finite_period) == 40);
    check("period payment offset", offsetof(rm_finite_period, payment) == 8);
    check("period balance offset", offsetof(rm_finite_period, balance) == 32);
    check("period f32 size", sizeof(rm_finite_period_f32) == 20);
    check("period f32 payment offset", offsetof(rm_finite_period_f32, payment) == 4);
    check("period f32 balance offset", offsetof(rm_finite_period_f32, balance) == 16);
}
>>>>>>> origin/dev-002

int main(void)
{
    int32_t status;
    const char *names[] = {"ok", "invalid_input", "length_mismatch", "singular", "no_value", "no_solution", "null_pointer", "panic", "unknown_error"};
<<<<<<< HEAD
    CHECK("error size", sizeof(rm_finite_error) == 128);
    CHECK("error expected offset", offsetof(rm_finite_error, expected) == 0);
    CHECK("error found offset", offsetof(rm_finite_error, found) == 8);
    CHECK("error status offset", offsetof(rm_finite_error, status) == 16);
    CHECK("error name offset", offsetof(rm_finite_error, name) == 20);
    CHECK("error reason offset", offsetof(rm_finite_error, reason) == 48);
    CHECK("period size", sizeof(rm_finite_period) == 40);
    CHECK("period payment offset", offsetof(rm_finite_period, payment) == 8);
    CHECK("period balance offset", offsetof(rm_finite_period, balance) == 32);
    CHECK("period f32 size", sizeof(rm_finite_period_f32) == 20);
    CHECK("period f32 payment offset", offsetof(rm_finite_period_f32, payment) == 4);
    CHECK("period f32 balance offset", offsetof(rm_finite_period_f32, balance) == 16);
    RUN();
    RUN(_f32);
    for (status = 0; status <= 8; ++status) {
        CHECK("status name", strcmp(rm_finite_status_name(status), names[status]) == 0);
    }
    CHECK("unknown status name", strcmp(rm_finite_status_name(99), "unknown") == 0);
    CHECK("version", rm_finite_version()[0] != '\0');
=======
    check_layout();
    run();
    run_f32();
    for (status = 0; status <= 8; ++status) {
        check("status name", strcmp(rm_finite_status_name(status), names[status]) == 0);
    }
    check("unknown status name", strcmp(rm_finite_status_name(99), "unknown") == 0);
    check("version", rm_finite_version()[0] != '\0');
>>>>>>> origin/dev-002
    printf("%u checks\n", checks);
    return failed;
}
