/* Optional C99 header: measured values (a value with a standard deviation).
 * It includes the plain header, which stays unchanged; a client that needs no
 * uncertainty does not include this file.
 * Types (frozen layouts, equal in every ricemath library):
 *   rm_measured         { double value, std_dev; }                 16 bytes
 *   rm_measured_out     { double value, std_dev; int32_t note; }   24 bytes
 *   rm_measured_f32     { float value, std_dev; }                   8 bytes
 *   rm_measured_out_f32 { float value, std_dev; int32_t note; }    12 bytes
 * Each type has its own guard (RM_MEASURED_DEFINED, RM_MEASURED_OUT_DEFINED,
 * RM_MEASURED_F32_DEFINED, RM_MEASURED_OUT_F32_DEFINED), so another ricemath
 * header can define the same type in any include order.
 * note: the caller MUST inspect note after every call with a measured output.
 * 0 is nothing to report. Else note = kind + 256 * (input position + 1);
 * kind alone (no position part) is a seam with no named input.
 * kind 1 (RM_FINITE_NOTE_NEAR_LIMIT): the result is near a limit of the model.
 * kind 2 (RM_FINITE_NOTE_UNAVAILABLE): value and std_dev are NaN.
 * Decode: kind = note & 255, position = (note >> 8) - 1 when note >= 256.
 * A call with a note returns status 0. A call that returns another status
 * leaves the result memory unchanged. std_dev must be finite and not negative;
 * else the status is RM_FINITE_INVALID_STD_DEV with the position of the input.
 * rm_finite_math_note_text returns a static, nul-terminated text; do not free it.
 */
#ifndef RICEMATH_FINITE_MATH_UNCERTAIN_H
#define RICEMATH_FINITE_MATH_UNCERTAIN_H
#include "ricemath_finite_math.h"

#define RM_FINITE_INVALID_STD_DEV 16
#define RM_FINITE_NOTE_NEAR_LIMIT 1
#define RM_FINITE_NOTE_UNAVAILABLE 2

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

#ifdef __cplusplus
extern "C" {
#endif

const char *rm_finite_math_note_text(int32_t note);

/* Correlated propagation: rm_finite_<name>_propagate (double) and _propagate_f32 (float).
 * value, std_dev: the real inputs of the plain call, in its order (integer and when
 * inputs are not in the arrays); the array length is the number of real inputs.
 * corr: optional (NULL is the identity), row-major n*n, symmetric, unit diagonal.
 * The integer and when inputs follow corr, in the order of the plain call.
 * out_value, out_std_dev, out_note: required. out_grad: optional, n partial
 * derivatives in input order, also for an exact input. detail: optional, last.
 * The value has the bits of the plain call. A near limit gives status 0 and
 * out_note kind 1 with the input position. An output that has no finite standard
 * deviation returns RM_FINITE_NO_VALUE and writes nothing. Error positions of a
 * real input are its index in the arrays; a null pointer has its argument position.
 */
int32_t rm_finite_simple_interest_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_simple_interest_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_compound_amount_propagate(const double *value, const double *std_dev, const double *corr, uint32_t periods_per_year, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_compound_amount_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t periods_per_year, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_continuous_amount_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_continuous_amount_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_effective_rate_propagate(const double *value, const double *std_dev, const double *corr, uint32_t periods_per_year, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_effective_rate_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t periods_per_year, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_nominal_rate_propagate(const double *value, const double *std_dev, const double *corr, uint32_t periods_per_year, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_nominal_rate_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t periods_per_year, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_time_to_multiple_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_time_to_multiple_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_fv_propagate(const double *value, const double *std_dev, const double *corr, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_fv_propagate_f32(const float *value, const float *std_dev, const float *corr, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_pv_propagate(const double *value, const double *std_dev, const double *corr, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_pv_propagate_f32(const float *value, const float *std_dev, const float *corr, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_pmt_propagate(const double *value, const double *std_dev, const double *corr, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_pmt_propagate_f32(const float *value, const float *std_dev, const float *corr, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_nper_propagate(const double *value, const double *std_dev, const double *corr, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_nper_propagate_f32(const float *value, const float *std_dev, const float *corr, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_rate_propagate(const double *value, const double *std_dev, const double *corr, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_rate_propagate_f32(const float *value, const float *std_dev, const float *corr, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_ipmt_propagate(const double *value, const double *std_dev, const double *corr, uint32_t per, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_ipmt_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t per, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_ppmt_propagate(const double *value, const double *std_dev, const double *corr, uint32_t per, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_ppmt_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t per, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_pv_propagate(const double *value, const double *std_dev, const double *corr, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_pv_propagate_f32(const float *value, const float *std_dev, const float *corr, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_fv_propagate(const double *value, const double *std_dev, const double *corr, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_annuity_fv_propagate_f32(const float *value, const float *std_dev, const float *corr, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_growing_annuity_pv_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_growing_annuity_pv_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_perpetuity_propagate(const double *value, const double *std_dev, const double *corr, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_perpetuity_propagate_f32(const float *value, const float *std_dev, const float *corr, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_growing_perpetuity_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_growing_perpetuity_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_sinking_fund_payment_propagate(const double *value, const double *std_dev, const double *corr, int32_t when, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_sinking_fund_payment_propagate_f32(const float *value, const float *std_dev, const float *corr, int32_t when, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_straight_line_propagate(const double *value, const double *std_dev, const double *corr, uint32_t life, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_straight_line_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t life, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_declining_balance_propagate(const double *value, const double *std_dev, const double *corr, uint32_t life, uint32_t period, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_declining_balance_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t life, uint32_t period, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_double_declining_balance_propagate(const double *value, const double *std_dev, const double *corr, uint32_t life, uint32_t period, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_double_declining_balance_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t life, uint32_t period, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_sum_of_years_digits_propagate(const double *value, const double *std_dev, const double *corr, uint32_t life, uint32_t period, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_sum_of_years_digits_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t life, uint32_t period, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_balance_after_propagate(const double *value, const double *std_dev, const double *corr, uint32_t nper, uint32_t k, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_balance_after_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t nper, uint32_t k, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_total_interest_propagate(const double *value, const double *std_dev, const double *corr, uint32_t nper, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_total_interest_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t nper, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_total_paid_propagate(const double *value, const double *std_dev, const double *corr, uint32_t nper, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_finite_error_detail *detail);
int32_t rm_finite_total_paid_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t nper, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_finite_error_detail *detail);


/* Measured calls: rm_finite_math_<name>_u (double) and rm_finite_math_<name>_f32_u (float).
 * Each real input of the plain call is a measured value, in the plain order; the integer and
 * when inputs stay as they are. out is one measured output with a note; detail is optional and
 * last. A nonzero status leaves out unchanged; an invalid std_dev names std_dev in detail.
 * An output with no finite standard deviation returns RM_FINITE_NO_VALUE. A near limit gives
 * status 0 and note kind 1. The caller MUST inspect out->note after every call with status 0.
 */
int32_t rm_finite_math_fv_u(rm_measured rate, rm_measured nper, rm_measured pmt, rm_measured pv, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_fv_f32_u(rm_measured_f32 rate, rm_measured_f32 nper, rm_measured_f32 pmt, rm_measured_f32 pv, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_pv_u(rm_measured rate, rm_measured nper, rm_measured pmt, rm_measured fv, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_pv_f32_u(rm_measured_f32 rate, rm_measured_f32 nper, rm_measured_f32 pmt, rm_measured_f32 fv, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_pmt_u(rm_measured rate, rm_measured nper, rm_measured pv, rm_measured fv, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_pmt_f32_u(rm_measured_f32 rate, rm_measured_f32 nper, rm_measured_f32 pv, rm_measured_f32 fv, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_nper_u(rm_measured rate, rm_measured pmt, rm_measured pv, rm_measured fv, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_nper_f32_u(rm_measured_f32 rate, rm_measured_f32 pmt, rm_measured_f32 pv, rm_measured_f32 fv, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_rate_u(rm_measured nper, rm_measured pmt, rm_measured pv, rm_measured fv, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_rate_f32_u(rm_measured_f32 nper, rm_measured_f32 pmt, rm_measured_f32 pv, rm_measured_f32 fv, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_ipmt_u(rm_measured rate, uint32_t per, rm_measured nper, rm_measured pv, rm_measured fv, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_ipmt_f32_u(rm_measured_f32 rate, uint32_t per, rm_measured_f32 nper, rm_measured_f32 pv, rm_measured_f32 fv, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_ppmt_u(rm_measured rate, uint32_t per, rm_measured nper, rm_measured pv, rm_measured fv, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_ppmt_f32_u(rm_measured_f32 rate, uint32_t per, rm_measured_f32 nper, rm_measured_f32 pv, rm_measured_f32 fv, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_simple_interest_u(rm_measured principal, rm_measured rate, rm_measured time, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_simple_interest_f32_u(rm_measured_f32 principal, rm_measured_f32 rate, rm_measured_f32 time, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_compound_amount_u(rm_measured principal, rm_measured annual_rate, uint32_t periods_per_year, rm_measured years, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_compound_amount_f32_u(rm_measured_f32 principal, rm_measured_f32 annual_rate, uint32_t periods_per_year, rm_measured_f32 years, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_continuous_amount_u(rm_measured principal, rm_measured annual_rate, rm_measured years, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_continuous_amount_f32_u(rm_measured_f32 principal, rm_measured_f32 annual_rate, rm_measured_f32 years, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_effective_rate_u(rm_measured nominal_rate, uint32_t periods_per_year, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_effective_rate_f32_u(rm_measured_f32 nominal_rate, uint32_t periods_per_year, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_nominal_rate_u(rm_measured effective_rate, uint32_t periods_per_year, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_nominal_rate_f32_u(rm_measured_f32 effective_rate, uint32_t periods_per_year, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_time_to_multiple_u(rm_measured rate, rm_measured multiple, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_time_to_multiple_f32_u(rm_measured_f32 rate, rm_measured_f32 multiple, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_annuity_pv_u(rm_measured rate, rm_measured nper, rm_measured payment, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_annuity_pv_f32_u(rm_measured_f32 rate, rm_measured_f32 nper, rm_measured_f32 payment, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_annuity_fv_u(rm_measured rate, rm_measured nper, rm_measured payment, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_annuity_fv_f32_u(rm_measured_f32 rate, rm_measured_f32 nper, rm_measured_f32 payment, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_growing_annuity_pv_u(rm_measured rate, rm_measured growth, rm_measured nper, rm_measured payment, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_growing_annuity_pv_f32_u(rm_measured_f32 rate, rm_measured_f32 growth, rm_measured_f32 nper, rm_measured_f32 payment, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_perpetuity_u(rm_measured rate, rm_measured payment, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_perpetuity_f32_u(rm_measured_f32 rate, rm_measured_f32 payment, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_growing_perpetuity_u(rm_measured rate, rm_measured growth, rm_measured payment, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_growing_perpetuity_f32_u(rm_measured_f32 rate, rm_measured_f32 growth, rm_measured_f32 payment, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_sinking_fund_payment_u(rm_measured rate, rm_measured nper, rm_measured future_value, int32_t when, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_sinking_fund_payment_f32_u(rm_measured_f32 rate, rm_measured_f32 nper, rm_measured_f32 future_value, int32_t when, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_straight_line_u(rm_measured cost, rm_measured salvage, uint32_t life, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_straight_line_f32_u(rm_measured_f32 cost, rm_measured_f32 salvage, uint32_t life, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_declining_balance_u(rm_measured cost, rm_measured salvage, uint32_t life, uint32_t period, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_declining_balance_f32_u(rm_measured_f32 cost, rm_measured_f32 salvage, uint32_t life, uint32_t period, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_double_declining_balance_u(rm_measured cost, rm_measured salvage, uint32_t life, uint32_t period, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_double_declining_balance_f32_u(rm_measured_f32 cost, rm_measured_f32 salvage, uint32_t life, uint32_t period, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_sum_of_years_digits_u(rm_measured cost, rm_measured salvage, uint32_t life, uint32_t period, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_sum_of_years_digits_f32_u(rm_measured_f32 cost, rm_measured_f32 salvage, uint32_t life, uint32_t period, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_balance_after_u(rm_measured rate, uint32_t nper, rm_measured principal, uint32_t k, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_balance_after_f32_u(rm_measured_f32 rate, uint32_t nper, rm_measured_f32 principal, uint32_t k, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_total_interest_u(rm_measured rate, uint32_t nper, rm_measured principal, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_total_interest_f32_u(rm_measured_f32 rate, uint32_t nper, rm_measured_f32 principal, rm_measured_out_f32 *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_total_paid_u(rm_measured rate, uint32_t nper, rm_measured principal, rm_measured_out *out, rm_finite_error_detail *detail);
int32_t rm_finite_math_total_paid_f32_u(rm_measured_f32 rate, uint32_t nper, rm_measured_f32 principal, rm_measured_out_f32 *out, rm_finite_error_detail *detail);

#ifdef __cplusplus
}
#endif
#endif
