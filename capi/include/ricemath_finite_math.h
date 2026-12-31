/* C99 interface. Status codes and meanings:
 * RM_FINITE_OK (0): success; RM_FINITE_INVALID_INPUT (1): invalid input;
 * RM_FINITE_LENGTH_MISMATCH (2): wrong array length;
 * RM_FINITE_SINGULAR (3): singular matrix;
 * RM_FINITE_NO_VALUE (4): no finite value;
 * RM_FINITE_NO_SOLUTION (5): no solution found;
 * RM_FINITE_NULL_POINTER (6): null pointer;
 * RM_FINITE_PANIC (7): core call panicked;
 * RM_FINITE_UNKNOWN_ERROR (8): unrecognized core error.
 * when: RM_FINITE_WHEN_END (0) pays at period end;
 * RM_FINITE_WHEN_BEGIN (1) pays at period start.
 * Status 0 writes *out; a scalar *out is unchanged for any other status.
 * Output and work arrays are unspecified after any other status.
 * A null pointer gives kind 6, including for a zero-length array.
 * Dimensions specify each array length below; matrices use row order.
 * Non-null pointers must be aligned and valid for their stated lengths in one
 * allocation. Output/work storage must be writable and must not overlap any
 * other array or scalar output of the call; work arrays must be initialized.
 * Error code rule: every computing function returns an int32_t that alone
 * carries the error. 0 is ok, else code = kind + 256 * (position + 1). kind is
 * one of the RM_FINITE_* numbers above. position is the 0-based place of the
 * argument among ALL C arguments of that function, output pointers included
 * (the order of this header, with `when` before `out` where a function has it).
 * When no argument applies, the position part is 0 and the code is the kind
 * alone (singular, no_value, no_solution, panic, unknown_error). A null pointer
 * gives 6 + 256 * (position + 1). The core error name is matched to the C
 * argument names of the function; there is no alias, and a name with no match
 * gives position part 0. Decode: kind = code & 255, position = (code >> 8) - 1
 * when code >= 256. rm_finite_error_kind returns the kind;
 * rm_finite_error_kind_name returns its name.
 * The library has no state: a code can be decoded on any thread, and no call
 * reads or changes a stored error. Returned strings are static and must not be
 * freed. A code does not carry the reason text or the expected and found counts.
 * Fallible functions take a caller-owned detail struct as their last argument.
 * detail may be null; otherwise every outcome writes it, all zero on success.
 * Use one struct per call in progress, with no overlap with another argument.
 * The library does not check overlap.
 */
#ifndef RICEMATH_FINITE_MATH_H
#define RICEMATH_FINITE_MATH_H
#include <stddef.h>
#include <stdint.h>

#define RM_FINITE_OK 0
#define RM_FINITE_INVALID_INPUT 1
#define RM_FINITE_LENGTH_MISMATCH 2
#define RM_FINITE_SINGULAR 3
#define RM_FINITE_NO_VALUE 4
#define RM_FINITE_NO_SOLUTION 5
#define RM_FINITE_NULL_POINTER 6
#define RM_FINITE_PANIC 7
#define RM_FINITE_UNKNOWN_ERROR 8
#define RM_FINITE_WHEN_END 0
#define RM_FINITE_WHEN_BEGIN 1

#define RM_FINITE_DETAIL_EXPECTED 1u
#define RM_FINITE_DETAIL_FOUND 2u
#define RM_FINITE_DETAIL_INDEX 4u
#define RM_FINITE_DETAIL_EXPECTED_VALUE 8u
#define RM_FINITE_DETAIL_FOUND_VALUE 16u

typedef struct rm_finite_error_detail { int32_t code; uint32_t set; uint64_t expected; uint64_t found; uint64_t index; double expected_value; double found_value; char field[32]; char reason[128]; } rm_finite_error_detail;

typedef struct rm_finite_period { uint32_t number; double payment; double interest; double principal; double balance; } rm_finite_period;
typedef struct rm_finite_period_f32 { uint32_t number; float payment; float interest; float principal; float balance; } rm_finite_period_f32;

#ifdef __cplusplus
extern "C" {
#endif

/* Time value, periods/rate, and payment parts. */
int32_t rm_finite_fv(double rate, double nper, double pmt, double pv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_fv_f32(float rate, float nper, float pmt, float pv, int32_t when, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_pv(double rate, double nper, double pmt, double fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_pv_f32(float rate, float nper, float pmt, float fv, int32_t when, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_pmt(double rate, double nper, double pv, double fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_pmt_f32(float rate, float nper, float pv, float fv, int32_t when, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_nper(double rate, double pmt, double pv, double fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_nper_f32(float rate, float pmt, float pv, float fv, int32_t when, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_rate(double nper, double pmt, double pv, double fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_rate_f32(float nper, float pmt, float pv, float fv, int32_t when, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_ipmt(double rate, uint32_t per, double nper, double pv, double fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_ipmt_f32(float rate, uint32_t per, float nper, float pv, float fv, int32_t when, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_ppmt(double rate, uint32_t per, double nper, double pv, double fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_ppmt_f32(float rate, uint32_t per, float nper, float pv, float fv, int32_t when, float *out, rm_finite_error_detail *detail);
/* Interest. */
int32_t rm_finite_simple_interest(double principal, double rate, double time, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_simple_interest_f32(float principal, float rate, float time, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_compound_amount(double principal, double annual_rate, uint32_t periods_per_year, double years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_compound_amount_f32(float principal, float annual_rate, uint32_t periods_per_year, float years, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_continuous_amount(double principal, double annual_rate, double years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_continuous_amount_f32(float principal, float annual_rate, float years, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_effective_rate(double nominal_rate, uint32_t periods_per_year, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_effective_rate_f32(float nominal_rate, uint32_t periods_per_year, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_nominal_rate(double effective_rate, uint32_t periods_per_year, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_nominal_rate_f32(float effective_rate, uint32_t periods_per_year, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_time_to_multiple(double rate, double multiple, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_time_to_multiple_f32(float rate, float multiple, float *out, rm_finite_error_detail *detail);
/* Annuities. */
int32_t rm_finite_annuity_pv(double rate, double nper, double payment, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_pv_f32(float rate, float nper, float payment, int32_t when, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_fv(double rate, double nper, double payment, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_fv_f32(float rate, float nper, float payment, int32_t when, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_growing_annuity_pv(double rate, double growth, double nper, double payment, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_growing_annuity_pv_f32(float rate, float growth, float nper, float payment, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_perpetuity(double rate, double payment, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_perpetuity_f32(float rate, float payment, int32_t when, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_growing_perpetuity(double rate, double growth, double payment, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_growing_perpetuity_f32(float rate, float growth, float payment, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_sinking_fund_payment(double rate, double nper, double future_value, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_sinking_fund_payment_f32(float rate, float nper, float future_value, int32_t when, float *out, rm_finite_error_detail *detail);
/* Depreciation. */
int32_t rm_finite_straight_line(double cost, double salvage, uint32_t life, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_straight_line_f32(float cost, float salvage, uint32_t life, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_declining_balance(double cost, double salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_declining_balance_f32(float cost, float salvage, uint32_t life, uint32_t period, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_double_declining_balance(double cost, double salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_double_declining_balance_f32(float cost, float salvage, uint32_t life, uint32_t period, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_sum_of_years_digits(double cost, double salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_sum_of_years_digits_f32(float cost, float salvage, uint32_t life, uint32_t period, float *out, rm_finite_error_detail *detail);
/* Amortization scalar results. */
int32_t rm_finite_balance_after(double rate, uint32_t nper, double principal, uint32_t k, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_balance_after_f32(float rate, uint32_t nper, float principal, uint32_t k, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_total_interest(double rate, uint32_t nper, double principal, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_total_interest_f32(float rate, uint32_t nper, float principal, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_total_paid(double rate, uint32_t nper, double principal, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_total_paid_f32(float rate, uint32_t nper, float principal, float *out, rm_finite_error_detail *detail);
/* Cash flows. */
/* values: count; out: one value. */
int32_t rm_finite_npv(double rate, const double *values, size_t count, double *out, rm_finite_error_detail *detail);
/* values: count; out: one value. */
int32_t rm_finite_npv_f32(float rate, const float *values, size_t count, float *out, rm_finite_error_detail *detail);
/* values: count; out: one value. */
int32_t rm_finite_irr(const double *values, size_t count, double *out, rm_finite_error_detail *detail);
/* values: count; out: one value. */
int32_t rm_finite_irr_f32(const float *values, size_t count, float *out, rm_finite_error_detail *detail);
/* values: count; out: one value. */
int32_t rm_finite_mirr(const double *values, size_t count, double finance_rate, double reinvest_rate, double *out, rm_finite_error_detail *detail);
/* values: count; out: one value. */
int32_t rm_finite_mirr_f32(const float *values, size_t count, float finance_rate, float reinvest_rate, float *out, rm_finite_error_detail *detail);
/* Bonds and day counts. */
/* out: 3 values (dirty, accrued, clean). */
int32_t rm_finite_bond_price(double face, double coupon_rate, uint32_t frequency, uint32_t periods, double redemption, double next_coupon_fraction, double yield_rate, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_bond_yield(double dirty_price, double face, double coupon_rate, uint32_t frequency, uint32_t periods, double redemption, double next_coupon_fraction, double *out, rm_finite_error_detail *detail);
/* out: 4 values (macaulay, modified, convexity, price change for 1 basis point). */
int32_t rm_finite_bond_duration(double face, double coupon_rate, uint32_t frequency, uint32_t periods, double redemption, double next_coupon_fraction, double yield_rate, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_zero_coupon_price(double face, double yield_rate, uint32_t frequency, double years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_zero_coupon_yield(double price, double face, uint32_t frequency, double years, double *out, rm_finite_error_detail *detail);
/* convention: 0 30/360 bond basis, 1 30E/360, 2 Actual/360, 3 Actual/365 fixed, 4 Actual/364, 5 Actual/Actual ISDA, 6 Actual/Actual ICMA (next date and frequency used only for 6). out: factor; fraction: 2 values (numerator, denominator). */
int32_t rm_finite_day_count_factor(int32_t start_year, uint32_t start_month, uint32_t start_day, int32_t end_year, uint32_t end_month, uint32_t end_day, int32_t convention, int32_t next_year, uint32_t next_month, uint32_t next_day, uint32_t frequency, double *out, int64_t *fraction, rm_finite_error_detail *detail);
/* out: 3 values (dirty, accrued, clean). */
int32_t rm_finite_bond_price_f32(float face, float coupon_rate, uint32_t frequency, uint32_t periods, float redemption, float next_coupon_fraction, float yield_rate, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_bond_yield_f32(float dirty_price, float face, float coupon_rate, uint32_t frequency, uint32_t periods, float redemption, float next_coupon_fraction, float *out, rm_finite_error_detail *detail);
/* out: 4 values (macaulay, modified, convexity, price change for 1 basis point). */
int32_t rm_finite_bond_duration_f32(float face, float coupon_rate, uint32_t frequency, uint32_t periods, float redemption, float next_coupon_fraction, float yield_rate, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_zero_coupon_price_f32(float face, float yield_rate, uint32_t frequency, float years, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_zero_coupon_yield_f32(float price, float face, uint32_t frequency, float years, float *out, rm_finite_error_detail *detail);
/* convention: 0 30/360 bond basis, 1 30E/360, 2 Actual/360, 3 Actual/365 fixed, 4 Actual/364, 5 Actual/Actual ISDA, 6 Actual/Actual ICMA (next date and frequency used only for 6). out: factor; fraction: 2 values (numerator, denominator). */
int32_t rm_finite_day_count_factor_f32(int32_t start_year, uint32_t start_month, uint32_t start_day, int32_t end_year, uint32_t end_month, uint32_t end_day, int32_t convention, int32_t next_year, uint32_t next_month, uint32_t next_day, uint32_t frequency, float *out, int64_t *fraction, rm_finite_error_detail *detail);
/* out: days between two dates. */
int32_t rm_finite_days_between(int32_t start_year, uint32_t start_month, uint32_t start_day, int32_t end_year, uint32_t end_month, uint32_t end_day, int64_t *out, rm_finite_error_detail *detail);
/* out: 1 for a leap year, else 0. */
int32_t rm_finite_is_leap_year(int32_t year, int32_t *out, rm_finite_error_detail *detail);
int32_t rm_finite_error_kind(int32_t code);
const char *rm_finite_error_kind_name(int32_t code);
const char *rm_finite_status_name(int32_t status);
const char *rm_finite_version(void);
/* Matrices. */
/* a, b, out: rows*cols. */
int32_t rm_finite_add(size_t rows, size_t cols, const double *a, const double *b, double *out, rm_finite_error_detail *detail);
/* a, b, out: rows*cols. */
int32_t rm_finite_add_f32(size_t rows, size_t cols, const float *a, const float *b, float *out, rm_finite_error_detail *detail);
/* a: m*k; b: k*p; out: m*p. */
int32_t rm_finite_multiply(size_t m, size_t k, size_t p, const double *a, const double *b, double *out, rm_finite_error_detail *detail);
/* a: m*k; b: k*p; out: m*p. */
int32_t rm_finite_multiply_f32(size_t m, size_t k, size_t p, const float *a, const float *b, float *out, rm_finite_error_detail *detail);
/* a, out: n*n; work: 2*n*n. */
int32_t rm_finite_power(size_t n, const double *a, uint32_t e, double *out, double *work, rm_finite_error_detail *detail);
/* a, out: n*n; work: 2*n*n. */
int32_t rm_finite_power_f32(size_t n, const float *a, uint32_t e, float *out, float *work, rm_finite_error_detail *detail);
/* Linear systems. */
/* a, work: n*n; out: one value. */
int32_t rm_finite_determinant(size_t n, const double *a, double *work, double *out, rm_finite_error_detail *detail);
/* a, work: n*n; out: one value. */
int32_t rm_finite_determinant_f32(size_t n, const float *a, float *work, float *out, rm_finite_error_detail *detail);
/* a, work: n*n; b, x: n. */
int32_t rm_finite_solve(size_t n, const double *a, const double *b, double *x, double *work, rm_finite_error_detail *detail);
/* a, work: n*n; b, x: n. */
int32_t rm_finite_solve_f32(size_t n, const float *a, const float *b, float *x, float *work, rm_finite_error_detail *detail);
/* a, out, work: n*n. */
int32_t rm_finite_inverse(size_t n, const double *a, double *out, double *work, rm_finite_error_detail *detail);
/* a, out, work: n*n. */
int32_t rm_finite_inverse_f32(size_t n, const float *a, float *out, float *work, rm_finite_error_detail *detail);
/* Markov chains. */
/* p: n*n; out: one int32_t (1 true, 0 false). */
int32_t rm_finite_is_row_stochastic(size_t n, const double *p, double tol, int32_t *out, rm_finite_error_detail *detail);
/* p: n*n; out: one int32_t (1 true, 0 false). */
int32_t rm_finite_is_row_stochastic_f32(size_t n, const float *p, float tol, int32_t *out, rm_finite_error_detail *detail);
/* p: n*n; start, out, work: n. */
int32_t rm_finite_distribution_after(size_t n, const double *p, const double *start, uint32_t steps, double *out, double *work, rm_finite_error_detail *detail);
/* p: n*n; start, out, work: n. */
int32_t rm_finite_distribution_after_f32(size_t n, const float *p, const float *start, uint32_t steps, float *out, float *work, rm_finite_error_detail *detail);
/* p: n*n; out: n; work: 2*n*n+n. */
int32_t rm_finite_stationary_distribution(size_t n, const double *p, double *out, double *work, rm_finite_error_detail *detail);
/* p: n*n; out: n; work: 2*n*n+n. */
int32_t rm_finite_stationary_distribution_f32(size_t n, const float *p, float *out, float *work, rm_finite_error_detail *detail);
/* Absorbing chains. */
/* q, out: t*t; work: 2*t*t. */
int32_t rm_finite_fundamental_matrix(size_t t, const double *q, double *out, double *work, rm_finite_error_detail *detail);
/* q, out: t*t; work: 2*t*t. */
int32_t rm_finite_fundamental_matrix_f32(size_t t, const float *q, float *out, float *work, rm_finite_error_detail *detail);
/* q: t*t; out: t; work: 2*t*t+t. */
int32_t rm_finite_expected_steps(size_t t, const double *q, double *out, double *work, rm_finite_error_detail *detail);
/* q: t*t; out: t; work: 2*t*t+t. */
int32_t rm_finite_expected_steps_f32(size_t t, const float *q, float *out, float *work, rm_finite_error_detail *detail);
/* q: t*t; r, out: t*a; work: 3*t*t. */
int32_t rm_finite_absorption_probabilities(size_t t, size_t a, const double *q, const double *r, double *out, double *work, rm_finite_error_detail *detail);
/* q: t*t; r, out: t*a; work: 3*t*t. */
int32_t rm_finite_absorption_probabilities_f32(size_t t, size_t a, const float *q, const float *r, float *out, float *work, rm_finite_error_detail *detail);
/* Amortization schedule. */
/* out: nper payment records. */
/* Dated cash flows: arrays have count elements; times are years; day_numbers are 64-bit day numbers (only differences to the first count). */
int32_t rm_finite_npv_dated(double rate, const double *amounts, const double *times, size_t count, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_irr_dated(const double *amounts, const double *times, size_t count, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_xnpv(double rate, const double *amounts, const int64_t *day_numbers, size_t count, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_xnpv_with(double rate, const double *amounts, const int64_t *day_numbers, size_t count, double year_days, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_xirr(const double *amounts, const int64_t *day_numbers, size_t count, double guess, double *out, rm_finite_error_detail *detail);
/* out: out_len values; *found: the number of roots written. */
int32_t rm_finite_xirr_all(const double *amounts, const int64_t *day_numbers, size_t count, double low, double high, double *out, size_t out_len, size_t *found, rm_finite_error_detail *detail);
int32_t rm_finite_xnpv_u(double rate, double rate_std_dev, const double *amounts, const double *amount_std_devs, const int64_t *day_numbers, size_t count, double *out_value, double *out_std_dev, rm_finite_error_detail *detail);
int32_t rm_finite_xirr_u(const double *amounts, const double *amount_std_devs, const int64_t *day_numbers, size_t count, double guess, double *out_value, double *out_std_dev, rm_finite_error_detail *detail);
int32_t rm_finite_npv_dated_f32(float rate, const float *amounts, const float *times, size_t count, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_irr_dated_f32(const float *amounts, const float *times, size_t count, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_xnpv_f32(float rate, const float *amounts, const int64_t *day_numbers, size_t count, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_xnpv_with_f32(float rate, const float *amounts, const int64_t *day_numbers, size_t count, float year_days, float *out, rm_finite_error_detail *detail);
int32_t rm_finite_xirr_f32(const float *amounts, const int64_t *day_numbers, size_t count, float guess, float *out, rm_finite_error_detail *detail);
/* out: out_len values; *found: the number of roots written. */
int32_t rm_finite_xirr_all_f32(const float *amounts, const int64_t *day_numbers, size_t count, float low, float high, float *out, size_t out_len, size_t *found, rm_finite_error_detail *detail);
int32_t rm_finite_xnpv_u_f32(float rate, float rate_std_dev, const float *amounts, const float *amount_std_devs, const int64_t *day_numbers, size_t count, float *out_value, float *out_std_dev, rm_finite_error_detail *detail);
int32_t rm_finite_xirr_u_f32(const float *amounts, const float *amount_std_devs, const int64_t *day_numbers, size_t count, float guess, float *out_value, float *out_std_dev, rm_finite_error_detail *detail);
int32_t rm_finite_schedule(double rate, uint32_t nper, double principal, rm_finite_period *out, rm_finite_error_detail *detail);
/* out: nper payment records. */
int32_t rm_finite_schedule_f32(float rate, uint32_t nper, float principal, rm_finite_period_f32 *out, rm_finite_error_detail *detail);

/* Whole tasks in one call. Rates are percent a year; payments_per_year is 1, 2, 3, 4, 6, 12, 26 or 52.
   Each function writes one record to out. The schedule is not in the record: use rm_finite_schedule.
   A measured input: use the _u loan functions, for example rm_finite_total_interest_u. */
#define RM_FINITE_CHEAPER_FIRST 0
#define RM_FINITE_CHEAPER_SECOND 1
#define RM_FINITE_CHEAPER_EQUAL 2
typedef struct rm_finite_loan_terms { double principal; double rate_percent_per_year; uint32_t payments_per_year; uint32_t payments; double fees; } rm_finite_loan_terms;
typedef struct rm_finite_loan_summary_result { double payment; double total_paid; double total_interest; double first_interest; double first_principal; int32_t last_year; uint32_t last_month; uint32_t last_day; } rm_finite_loan_summary_result;
typedef struct rm_finite_loan_comparison { double payment_a; double payment_b; double total_cost_a; double total_cost_b; double payment_difference; double cost_difference; int32_t cheaper; } rm_finite_loan_comparison;
typedef struct rm_finite_extra_payment_effect_result { double payment; uint32_t payments_before; uint32_t payments_after; uint32_t payments_saved; double interest_before; double interest_after; double interest_saved; double last_payment_amount; } rm_finite_extra_payment_effect_result;
typedef struct rm_finite_savings_goal_result { double deposit; double total_deposits; double value_of_start; double interest_earned; int32_t reached_without_deposits; } rm_finite_savings_goal_result;
int32_t rm_finite_loan_summary(double principal, double rate_percent_per_year, uint32_t payments_per_year, uint32_t payments, int32_t year, uint32_t month, uint32_t day, rm_finite_loan_summary_result *out, rm_finite_error_detail *detail);
int32_t rm_finite_loan_compare(const rm_finite_loan_terms *a, const rm_finite_loan_terms *b, rm_finite_loan_comparison *out, rm_finite_error_detail *detail);
int32_t rm_finite_extra_payment_effect(double principal, double rate_percent_per_year, uint32_t payments_per_year, uint32_t payments, double extra_payment, rm_finite_extra_payment_effect_result *out, rm_finite_error_detail *detail);
int32_t rm_finite_savings_goal(double target, double start_balance, double rate_percent_per_year, uint32_t deposits_per_year, uint32_t deposits, int32_t when, rm_finite_savings_goal_result *out, rm_finite_error_detail *detail);

/* Linear programming (exact simplex). sense: 0 maximize, 1 minimize. relations: -1 <=, 0 =, 1 >=.
   a is m*n row-major. n and m are 1 to 64. status: 0 optimal, 1 infeasible, 2 unbounded.
   Result arrays are written only when status is 0. x, reduced_cost: n; slack, dual: m; objective: 1. */
int32_t rm_finite_lp_solve(int32_t sense, size_t n, size_t m, const double *c, const double *a, const int32_t *relations, const double *b, int32_t *status, double *x, double *objective, double *slack, double *dual, double *reduced_cost, rm_finite_error_detail *detail);
/* Fractions are int64 numerator and denominator arrays; a result that does not fit int64 is an error. */
typedef struct rm_finite_lp_exact_out {
    int64_t *x_num; int64_t *x_den;
    int64_t *objective_num; int64_t *objective_den;
    int64_t *slack_num; int64_t *slack_den;
    int64_t *dual_num; int64_t *dual_den;
    int64_t *reduced_cost_num; int64_t *reduced_cost_den;
} rm_finite_lp_exact_out;
int32_t rm_finite_lp_solve_exact(int32_t sense, size_t n, size_t m, const int64_t *c_num, const int64_t *c_den, const int64_t *a_num, const int64_t *a_den, const int32_t *relations, const int64_t *b_num, const int64_t *b_den, int32_t *status, const rm_finite_lp_exact_out *out, rm_finite_error_detail *detail);
/* Called for each tableau: (rows+1)*(cols+1) cells row-major, last row = cost row, last column = right side.
   entering and leaving are -1 when none. Return 0 to go on, other to stop (the solve then returns an error). */
typedef int32_t (*rm_finite_lp_step_fn)(void *user, int32_t phase, size_t rows, size_t cols, const int64_t *num, const int64_t *den, int64_t entering, int64_t leaving);
int32_t rm_finite_lp_solve_steps(int32_t sense, size_t n, size_t m, const int64_t *c_num, const int64_t *c_den, const int64_t *a_num, const int64_t *a_den, const int32_t *relations, const int64_t *b_num, const int64_t *b_den, rm_finite_lp_step_fn callback, void *user, int32_t *status, rm_finite_error_detail *detail);


/* @generated number forms begin */
typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;
int32_t rm_finite_balance_after_ratio(rm_ratio rate, uint32_t nper, rm_ratio principal, uint32_t k, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_balance_after_i64(int64_t rate, uint32_t nper, int64_t principal, uint32_t k, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_total_interest_ratio(rm_ratio rate, uint32_t nper, rm_ratio principal, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_total_interest_i64(int64_t rate, uint32_t nper, int64_t principal, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_total_paid_ratio(rm_ratio rate, uint32_t nper, rm_ratio principal, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_total_paid_i64(int64_t rate, uint32_t nper, int64_t principal, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_pv_ratio(rm_ratio rate, rm_ratio nper, rm_ratio payment, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_pv_i64(int64_t rate, int64_t nper, int64_t payment, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_fv_ratio(rm_ratio rate, rm_ratio nper, rm_ratio payment, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_fv_i64(int64_t rate, int64_t nper, int64_t payment, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_growing_annuity_pv_ratio(rm_ratio rate, rm_ratio growth, rm_ratio nper, rm_ratio payment, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_growing_annuity_pv_i64(int64_t rate, int64_t growth, int64_t nper, int64_t payment, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_perpetuity_ratio(rm_ratio rate, rm_ratio payment, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_perpetuity_i64(int64_t rate, int64_t payment, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_growing_perpetuity_ratio(rm_ratio rate, rm_ratio growth, rm_ratio payment, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_growing_perpetuity_i64(int64_t rate, int64_t growth, int64_t payment, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_sinking_fund_payment_ratio(rm_ratio rate, rm_ratio nper, rm_ratio future_value, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_sinking_fund_payment_i64(int64_t rate, int64_t nper, int64_t future_value, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_zero_coupon_price_ratio(rm_ratio face, rm_ratio yield_rate, uint32_t frequency, rm_ratio years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_zero_coupon_price_i64(int64_t face, int64_t yield_rate, uint32_t frequency, int64_t years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_zero_coupon_yield_ratio(rm_ratio price, rm_ratio face, uint32_t frequency, rm_ratio years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_zero_coupon_yield_i64(int64_t price, int64_t face, uint32_t frequency, int64_t years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_straight_line_ratio(rm_ratio cost, rm_ratio salvage, uint32_t life, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_straight_line_i64(int64_t cost, int64_t salvage, uint32_t life, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_declining_balance_ratio(rm_ratio cost, rm_ratio salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_declining_balance_i64(int64_t cost, int64_t salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_double_declining_balance_ratio(rm_ratio cost, rm_ratio salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_double_declining_balance_i64(int64_t cost, int64_t salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_sum_of_years_digits_ratio(rm_ratio cost, rm_ratio salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_sum_of_years_digits_i64(int64_t cost, int64_t salvage, uint32_t life, uint32_t period, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_simple_interest_ratio(rm_ratio principal, rm_ratio rate, rm_ratio time, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_simple_interest_i64(int64_t principal, int64_t rate, int64_t time, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_compound_amount_ratio(rm_ratio principal, rm_ratio annual_rate, uint32_t periods_per_year, rm_ratio years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_compound_amount_i64(int64_t principal, int64_t annual_rate, uint32_t periods_per_year, int64_t years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_continuous_amount_ratio(rm_ratio principal, rm_ratio annual_rate, rm_ratio years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_continuous_amount_i64(int64_t principal, int64_t annual_rate, int64_t years, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_effective_rate_ratio(rm_ratio nominal_rate, uint32_t periods_per_year, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_effective_rate_i64(int64_t nominal_rate, uint32_t periods_per_year, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_nominal_rate_ratio(rm_ratio effective_rate, uint32_t periods_per_year, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_nominal_rate_i64(int64_t effective_rate, uint32_t periods_per_year, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_time_to_multiple_ratio(rm_ratio rate, rm_ratio multiple, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_time_to_multiple_i64(int64_t rate, int64_t multiple, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_ipmt_ratio(rm_ratio rate, uint32_t per, rm_ratio nper, rm_ratio pv, rm_ratio fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_ipmt_i64(int64_t rate, uint32_t per, int64_t nper, int64_t pv, int64_t fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_ppmt_ratio(rm_ratio rate, uint32_t per, rm_ratio nper, rm_ratio pv, rm_ratio fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_ppmt_i64(int64_t rate, uint32_t per, int64_t nper, int64_t pv, int64_t fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_nper_ratio(rm_ratio rate, rm_ratio pmt, rm_ratio pv, rm_ratio fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_nper_i64(int64_t rate, int64_t pmt, int64_t pv, int64_t fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_rate_ratio(rm_ratio nper, rm_ratio pmt, rm_ratio pv, rm_ratio fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_rate_i64(int64_t nper, int64_t pmt, int64_t pv, int64_t fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_fv_ratio(rm_ratio rate, rm_ratio nper, rm_ratio pmt, rm_ratio pv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_fv_i64(int64_t rate, int64_t nper, int64_t pmt, int64_t pv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_pv_ratio(rm_ratio rate, rm_ratio nper, rm_ratio pmt, rm_ratio fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_pv_i64(int64_t rate, int64_t nper, int64_t pmt, int64_t fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_pmt_ratio(rm_ratio rate, rm_ratio nper, rm_ratio pv, rm_ratio fv, int32_t when, double *out, rm_finite_error_detail *detail);
int32_t rm_finite_pmt_i64(int64_t rate, int64_t nper, int64_t pv, int64_t fv, int32_t when, double *out, rm_finite_error_detail *detail);
/* @generated number forms end */

#ifdef __cplusplus
}
#endif
#endif
