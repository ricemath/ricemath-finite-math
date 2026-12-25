/* Made by r/tools/gen.py. Do not edit. */
#include "glue.h"

static SEXP w_fv(SEXP s_rate, SEXP s_nper, SEXP s_pmt, SEXP s_pv, SEXP s_when) {
    double rate = (double)Rf_asReal(s_rate);
    double nper = (double)Rf_asReal(s_nper);
    double pmt = (double)Rf_asReal(s_pmt);
    double pv = (double)Rf_asReal(s_pv);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_fv(rate, nper, pmt, pv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_fv_f32(SEXP s_rate, SEXP s_nper, SEXP s_pmt, SEXP s_pv, SEXP s_when) {
    float rate = (float)Rf_asReal(s_rate);
    float nper = (float)Rf_asReal(s_nper);
    float pmt = (float)Rf_asReal(s_pmt);
    float pv = (float)Rf_asReal(s_pv);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_fv_f32(rate, nper, pmt, pv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_pv(SEXP s_rate, SEXP s_nper, SEXP s_pmt, SEXP s_fv, SEXP s_when) {
    double rate = (double)Rf_asReal(s_rate);
    double nper = (double)Rf_asReal(s_nper);
    double pmt = (double)Rf_asReal(s_pmt);
    double fv = (double)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_pv(rate, nper, pmt, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_pv_f32(SEXP s_rate, SEXP s_nper, SEXP s_pmt, SEXP s_fv, SEXP s_when) {
    float rate = (float)Rf_asReal(s_rate);
    float nper = (float)Rf_asReal(s_nper);
    float pmt = (float)Rf_asReal(s_pmt);
    float fv = (float)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_pv_f32(rate, nper, pmt, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_pmt(SEXP s_rate, SEXP s_nper, SEXP s_pv, SEXP s_fv, SEXP s_when) {
    double rate = (double)Rf_asReal(s_rate);
    double nper = (double)Rf_asReal(s_nper);
    double pv = (double)Rf_asReal(s_pv);
    double fv = (double)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_pmt(rate, nper, pv, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_pmt_f32(SEXP s_rate, SEXP s_nper, SEXP s_pv, SEXP s_fv, SEXP s_when) {
    float rate = (float)Rf_asReal(s_rate);
    float nper = (float)Rf_asReal(s_nper);
    float pv = (float)Rf_asReal(s_pv);
    float fv = (float)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_pmt_f32(rate, nper, pv, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_nper(SEXP s_rate, SEXP s_pmt, SEXP s_pv, SEXP s_fv, SEXP s_when) {
    double rate = (double)Rf_asReal(s_rate);
    double pmt = (double)Rf_asReal(s_pmt);
    double pv = (double)Rf_asReal(s_pv);
    double fv = (double)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_nper(rate, pmt, pv, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_nper_f32(SEXP s_rate, SEXP s_pmt, SEXP s_pv, SEXP s_fv, SEXP s_when) {
    float rate = (float)Rf_asReal(s_rate);
    float pmt = (float)Rf_asReal(s_pmt);
    float pv = (float)Rf_asReal(s_pv);
    float fv = (float)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_nper_f32(rate, pmt, pv, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_rate(SEXP s_nper, SEXP s_pmt, SEXP s_pv, SEXP s_fv, SEXP s_when) {
    double nper = (double)Rf_asReal(s_nper);
    double pmt = (double)Rf_asReal(s_pmt);
    double pv = (double)Rf_asReal(s_pv);
    double fv = (double)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_rate(nper, pmt, pv, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_rate_f32(SEXP s_nper, SEXP s_pmt, SEXP s_pv, SEXP s_fv, SEXP s_when) {
    float nper = (float)Rf_asReal(s_nper);
    float pmt = (float)Rf_asReal(s_pmt);
    float pv = (float)Rf_asReal(s_pv);
    float fv = (float)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_rate_f32(nper, pmt, pv, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_ipmt(SEXP s_rate, SEXP s_per, SEXP s_nper, SEXP s_pv, SEXP s_fv, SEXP s_when) {
    double rate = (double)Rf_asReal(s_rate);
    uint32_t per = (uint32_t)Rf_asReal(s_per);
    double nper = (double)Rf_asReal(s_nper);
    double pv = (double)Rf_asReal(s_pv);
    double fv = (double)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_ipmt(rate, per, nper, pv, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_ipmt_f32(SEXP s_rate, SEXP s_per, SEXP s_nper, SEXP s_pv, SEXP s_fv, SEXP s_when) {
    float rate = (float)Rf_asReal(s_rate);
    uint32_t per = (uint32_t)Rf_asReal(s_per);
    float nper = (float)Rf_asReal(s_nper);
    float pv = (float)Rf_asReal(s_pv);
    float fv = (float)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_ipmt_f32(rate, per, nper, pv, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_ppmt(SEXP s_rate, SEXP s_per, SEXP s_nper, SEXP s_pv, SEXP s_fv, SEXP s_when) {
    double rate = (double)Rf_asReal(s_rate);
    uint32_t per = (uint32_t)Rf_asReal(s_per);
    double nper = (double)Rf_asReal(s_nper);
    double pv = (double)Rf_asReal(s_pv);
    double fv = (double)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_ppmt(rate, per, nper, pv, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_ppmt_f32(SEXP s_rate, SEXP s_per, SEXP s_nper, SEXP s_pv, SEXP s_fv, SEXP s_when) {
    float rate = (float)Rf_asReal(s_rate);
    uint32_t per = (uint32_t)Rf_asReal(s_per);
    float nper = (float)Rf_asReal(s_nper);
    float pv = (float)Rf_asReal(s_pv);
    float fv = (float)Rf_asReal(s_fv);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_ppmt_f32(rate, per, nper, pv, fv, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_simple_interest(SEXP s_principal, SEXP s_rate, SEXP s_time) {
    double principal = (double)Rf_asReal(s_principal);
    double rate = (double)Rf_asReal(s_rate);
    double time = (double)Rf_asReal(s_time);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_simple_interest(principal, rate, time, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_simple_interest_f32(SEXP s_principal, SEXP s_rate, SEXP s_time) {
    float principal = (float)Rf_asReal(s_principal);
    float rate = (float)Rf_asReal(s_rate);
    float time = (float)Rf_asReal(s_time);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_simple_interest_f32(principal, rate, time, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_compound_amount(SEXP s_principal, SEXP s_annual_rate, SEXP s_periods_per_year, SEXP s_years) {
    double principal = (double)Rf_asReal(s_principal);
    double annual_rate = (double)Rf_asReal(s_annual_rate);
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    double years = (double)Rf_asReal(s_years);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_compound_amount(principal, annual_rate, periods_per_year, years, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_compound_amount_f32(SEXP s_principal, SEXP s_annual_rate, SEXP s_periods_per_year, SEXP s_years) {
    float principal = (float)Rf_asReal(s_principal);
    float annual_rate = (float)Rf_asReal(s_annual_rate);
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    float years = (float)Rf_asReal(s_years);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_compound_amount_f32(principal, annual_rate, periods_per_year, years, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_continuous_amount(SEXP s_principal, SEXP s_annual_rate, SEXP s_years) {
    double principal = (double)Rf_asReal(s_principal);
    double annual_rate = (double)Rf_asReal(s_annual_rate);
    double years = (double)Rf_asReal(s_years);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_continuous_amount(principal, annual_rate, years, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_continuous_amount_f32(SEXP s_principal, SEXP s_annual_rate, SEXP s_years) {
    float principal = (float)Rf_asReal(s_principal);
    float annual_rate = (float)Rf_asReal(s_annual_rate);
    float years = (float)Rf_asReal(s_years);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_continuous_amount_f32(principal, annual_rate, years, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_effective_rate(SEXP s_nominal_rate, SEXP s_periods_per_year) {
    double nominal_rate = (double)Rf_asReal(s_nominal_rate);
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_effective_rate(nominal_rate, periods_per_year, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_effective_rate_f32(SEXP s_nominal_rate, SEXP s_periods_per_year) {
    float nominal_rate = (float)Rf_asReal(s_nominal_rate);
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_effective_rate_f32(nominal_rate, periods_per_year, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_nominal_rate(SEXP s_effective_rate, SEXP s_periods_per_year) {
    double effective_rate = (double)Rf_asReal(s_effective_rate);
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_nominal_rate(effective_rate, periods_per_year, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_nominal_rate_f32(SEXP s_effective_rate, SEXP s_periods_per_year) {
    float effective_rate = (float)Rf_asReal(s_effective_rate);
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_nominal_rate_f32(effective_rate, periods_per_year, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_time_to_multiple(SEXP s_rate, SEXP s_multiple) {
    double rate = (double)Rf_asReal(s_rate);
    double multiple = (double)Rf_asReal(s_multiple);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_time_to_multiple(rate, multiple, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_time_to_multiple_f32(SEXP s_rate, SEXP s_multiple) {
    float rate = (float)Rf_asReal(s_rate);
    float multiple = (float)Rf_asReal(s_multiple);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_time_to_multiple_f32(rate, multiple, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_annuity_pv(SEXP s_rate, SEXP s_nper, SEXP s_payment, SEXP s_when) {
    double rate = (double)Rf_asReal(s_rate);
    double nper = (double)Rf_asReal(s_nper);
    double payment = (double)Rf_asReal(s_payment);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_annuity_pv(rate, nper, payment, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_annuity_pv_f32(SEXP s_rate, SEXP s_nper, SEXP s_payment, SEXP s_when) {
    float rate = (float)Rf_asReal(s_rate);
    float nper = (float)Rf_asReal(s_nper);
    float payment = (float)Rf_asReal(s_payment);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_annuity_pv_f32(rate, nper, payment, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_annuity_fv(SEXP s_rate, SEXP s_nper, SEXP s_payment, SEXP s_when) {
    double rate = (double)Rf_asReal(s_rate);
    double nper = (double)Rf_asReal(s_nper);
    double payment = (double)Rf_asReal(s_payment);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_annuity_fv(rate, nper, payment, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_annuity_fv_f32(SEXP s_rate, SEXP s_nper, SEXP s_payment, SEXP s_when) {
    float rate = (float)Rf_asReal(s_rate);
    float nper = (float)Rf_asReal(s_nper);
    float payment = (float)Rf_asReal(s_payment);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_annuity_fv_f32(rate, nper, payment, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_growing_annuity_pv(SEXP s_rate, SEXP s_growth, SEXP s_nper, SEXP s_payment) {
    double rate = (double)Rf_asReal(s_rate);
    double growth = (double)Rf_asReal(s_growth);
    double nper = (double)Rf_asReal(s_nper);
    double payment = (double)Rf_asReal(s_payment);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_growing_annuity_pv(rate, growth, nper, payment, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_growing_annuity_pv_f32(SEXP s_rate, SEXP s_growth, SEXP s_nper, SEXP s_payment) {
    float rate = (float)Rf_asReal(s_rate);
    float growth = (float)Rf_asReal(s_growth);
    float nper = (float)Rf_asReal(s_nper);
    float payment = (float)Rf_asReal(s_payment);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_growing_annuity_pv_f32(rate, growth, nper, payment, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_perpetuity(SEXP s_rate, SEXP s_payment, SEXP s_when) {
    double rate = (double)Rf_asReal(s_rate);
    double payment = (double)Rf_asReal(s_payment);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_perpetuity(rate, payment, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_perpetuity_f32(SEXP s_rate, SEXP s_payment, SEXP s_when) {
    float rate = (float)Rf_asReal(s_rate);
    float payment = (float)Rf_asReal(s_payment);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_perpetuity_f32(rate, payment, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_growing_perpetuity(SEXP s_rate, SEXP s_growth, SEXP s_payment) {
    double rate = (double)Rf_asReal(s_rate);
    double growth = (double)Rf_asReal(s_growth);
    double payment = (double)Rf_asReal(s_payment);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_growing_perpetuity(rate, growth, payment, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_growing_perpetuity_f32(SEXP s_rate, SEXP s_growth, SEXP s_payment) {
    float rate = (float)Rf_asReal(s_rate);
    float growth = (float)Rf_asReal(s_growth);
    float payment = (float)Rf_asReal(s_payment);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_growing_perpetuity_f32(rate, growth, payment, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_sinking_fund_payment(SEXP s_rate, SEXP s_nper, SEXP s_future_value, SEXP s_when) {
    double rate = (double)Rf_asReal(s_rate);
    double nper = (double)Rf_asReal(s_nper);
    double future_value = (double)Rf_asReal(s_future_value);
    int32_t when = Rf_asInteger(s_when);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_sinking_fund_payment(rate, nper, future_value, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_sinking_fund_payment_f32(SEXP s_rate, SEXP s_nper, SEXP s_future_value, SEXP s_when) {
    float rate = (float)Rf_asReal(s_rate);
    float nper = (float)Rf_asReal(s_nper);
    float future_value = (float)Rf_asReal(s_future_value);
    int32_t when = Rf_asInteger(s_when);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_sinking_fund_payment_f32(rate, nper, future_value, when, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_straight_line(SEXP s_cost, SEXP s_salvage, SEXP s_life) {
    double cost = (double)Rf_asReal(s_cost);
    double salvage = (double)Rf_asReal(s_salvage);
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_straight_line(cost, salvage, life, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_straight_line_f32(SEXP s_cost, SEXP s_salvage, SEXP s_life) {
    float cost = (float)Rf_asReal(s_cost);
    float salvage = (float)Rf_asReal(s_salvage);
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_straight_line_f32(cost, salvage, life, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_declining_balance(SEXP s_cost, SEXP s_salvage, SEXP s_life, SEXP s_period) {
    double cost = (double)Rf_asReal(s_cost);
    double salvage = (double)Rf_asReal(s_salvage);
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_declining_balance(cost, salvage, life, period, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_declining_balance_f32(SEXP s_cost, SEXP s_salvage, SEXP s_life, SEXP s_period) {
    float cost = (float)Rf_asReal(s_cost);
    float salvage = (float)Rf_asReal(s_salvage);
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_declining_balance_f32(cost, salvage, life, period, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_double_declining_balance(SEXP s_cost, SEXP s_salvage, SEXP s_life, SEXP s_period) {
    double cost = (double)Rf_asReal(s_cost);
    double salvage = (double)Rf_asReal(s_salvage);
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_double_declining_balance(cost, salvage, life, period, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_double_declining_balance_f32(SEXP s_cost, SEXP s_salvage, SEXP s_life, SEXP s_period) {
    float cost = (float)Rf_asReal(s_cost);
    float salvage = (float)Rf_asReal(s_salvage);
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_double_declining_balance_f32(cost, salvage, life, period, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_sum_of_years_digits(SEXP s_cost, SEXP s_salvage, SEXP s_life, SEXP s_period) {
    double cost = (double)Rf_asReal(s_cost);
    double salvage = (double)Rf_asReal(s_salvage);
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_sum_of_years_digits(cost, salvage, life, period, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_sum_of_years_digits_f32(SEXP s_cost, SEXP s_salvage, SEXP s_life, SEXP s_period) {
    float cost = (float)Rf_asReal(s_cost);
    float salvage = (float)Rf_asReal(s_salvage);
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_sum_of_years_digits_f32(cost, salvage, life, period, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_balance_after(SEXP s_rate, SEXP s_nper, SEXP s_principal, SEXP s_k) {
    double rate = (double)Rf_asReal(s_rate);
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    double principal = (double)Rf_asReal(s_principal);
    uint32_t k = (uint32_t)Rf_asReal(s_k);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_balance_after(rate, nper, principal, k, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_balance_after_f32(SEXP s_rate, SEXP s_nper, SEXP s_principal, SEXP s_k) {
    float rate = (float)Rf_asReal(s_rate);
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    float principal = (float)Rf_asReal(s_principal);
    uint32_t k = (uint32_t)Rf_asReal(s_k);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_balance_after_f32(rate, nper, principal, k, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_total_interest(SEXP s_rate, SEXP s_nper, SEXP s_principal) {
    double rate = (double)Rf_asReal(s_rate);
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    double principal = (double)Rf_asReal(s_principal);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_total_interest(rate, nper, principal, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_total_interest_f32(SEXP s_rate, SEXP s_nper, SEXP s_principal) {
    float rate = (float)Rf_asReal(s_rate);
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    float principal = (float)Rf_asReal(s_principal);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_total_interest_f32(rate, nper, principal, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_total_paid(SEXP s_rate, SEXP s_nper, SEXP s_principal) {
    double rate = (double)Rf_asReal(s_rate);
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    double principal = (double)Rf_asReal(s_principal);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_total_paid(rate, nper, principal, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_total_paid_f32(SEXP s_rate, SEXP s_nper, SEXP s_principal) {
    float rate = (float)Rf_asReal(s_rate);
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    float principal = (float)Rf_asReal(s_principal);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_total_paid_f32(rate, nper, principal, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_npv(SEXP s_rate, SEXP s_values) {
    double rate = (double)Rf_asReal(s_rate);
    const double *values = input(s_values);
    size_t count = (size_t)XLENGTH(s_values);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_npv(rate, values, count, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_npv_f32(SEXP s_rate, SEXP s_values) {
    float rate = (float)Rf_asReal(s_rate);
    const float *values = input_f32(s_values);
    size_t count = (size_t)XLENGTH(s_values);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_npv_f32(rate, values, count, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_irr(SEXP s_values) {
    const double *values = input(s_values);
    size_t count = (size_t)XLENGTH(s_values);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_irr(values, count, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_irr_f32(SEXP s_values) {
    const float *values = input_f32(s_values);
    size_t count = (size_t)XLENGTH(s_values);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_irr_f32(values, count, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_mirr(SEXP s_values, SEXP s_finance_rate, SEXP s_reinvest_rate) {
    const double *values = input(s_values);
    size_t count = (size_t)XLENGTH(s_values);
    double finance_rate = (double)Rf_asReal(s_finance_rate);
    double reinvest_rate = (double)Rf_asReal(s_reinvest_rate);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_mirr(values, count, finance_rate, reinvest_rate, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_mirr_f32(SEXP s_values, SEXP s_finance_rate, SEXP s_reinvest_rate) {
    const float *values = input_f32(s_values);
    size_t count = (size_t)XLENGTH(s_values);
    float finance_rate = (float)Rf_asReal(s_finance_rate);
    float reinvest_rate = (float)Rf_asReal(s_reinvest_rate);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_mirr_f32(values, count, finance_rate, reinvest_rate, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_add(SEXP s_rows, SEXP s_cols, SEXP s_a, SEXP s_b) {
    size_t rows = (size_t)Rf_asReal(s_rows);
    size_t cols = (size_t)Rf_asReal(s_cols);
    need(s_a, rows*cols);
    const double *a = input(s_a);
    need(s_b, rows*cols);
    const double *b = input(s_b);
    double *out = zeros(rows*cols, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_add(rows, cols, a, b, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(rows*cols));
}

static SEXP w_add_f32(SEXP s_rows, SEXP s_cols, SEXP s_a, SEXP s_b) {
    size_t rows = (size_t)Rf_asReal(s_rows);
    size_t cols = (size_t)Rf_asReal(s_cols);
    need(s_a, rows*cols);
    const float *a = input_f32(s_a);
    need(s_b, rows*cols);
    const float *b = input_f32(s_b);
    float *out = zeros(rows*cols, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_add_f32(rows, cols, a, b, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(rows*cols));
}

static SEXP w_multiply(SEXP s_m, SEXP s_k, SEXP s_p, SEXP s_a, SEXP s_b) {
    size_t m = (size_t)Rf_asReal(s_m);
    size_t k = (size_t)Rf_asReal(s_k);
    size_t p = (size_t)Rf_asReal(s_p);
    need(s_a, m*k);
    const double *a = input(s_a);
    need(s_b, k*p);
    const double *b = input(s_b);
    double *out = zeros(m*p, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_multiply(m, k, p, a, b, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(m*p));
}

static SEXP w_multiply_f32(SEXP s_m, SEXP s_k, SEXP s_p, SEXP s_a, SEXP s_b) {
    size_t m = (size_t)Rf_asReal(s_m);
    size_t k = (size_t)Rf_asReal(s_k);
    size_t p = (size_t)Rf_asReal(s_p);
    need(s_a, m*k);
    const float *a = input_f32(s_a);
    need(s_b, k*p);
    const float *b = input_f32(s_b);
    float *out = zeros(m*p, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_multiply_f32(m, k, p, a, b, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(m*p));
}

static SEXP w_power(SEXP s_n, SEXP s_a, SEXP s_e) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_a, n*n);
    const double *a = input(s_a);
    uint32_t e = (uint32_t)Rf_asReal(s_e);
    double *out = zeros(n*n, sizeof *out);
    double *work = zeros(2*n*n, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_power(n, a, e, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(n*n));
}

static SEXP w_power_f32(SEXP s_n, SEXP s_a, SEXP s_e) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_a, n*n);
    const float *a = input_f32(s_a);
    uint32_t e = (uint32_t)Rf_asReal(s_e);
    float *out = zeros(n*n, sizeof *out);
    float *work = zeros(2*n*n, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_power_f32(n, a, e, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(n*n));
}

static SEXP w_determinant(SEXP s_n, SEXP s_a) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_a, n*n);
    const double *a = input(s_a);
    double *work = zeros(n*n, sizeof *work);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_determinant(n, a, work, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_determinant_f32(SEXP s_n, SEXP s_a) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_a, n*n);
    const float *a = input_f32(s_a);
    float *work = zeros(n*n, sizeof *work);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_determinant_f32(n, a, work, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_solve(SEXP s_n, SEXP s_a, SEXP s_b) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_a, n*n);
    const double *a = input(s_a);
    need(s_b, n);
    const double *b = input(s_b);
    double *x = zeros(n, sizeof *x);
    double *work = zeros(n*n, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_solve(n, a, b, x, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers(x, (R_xlen_t)(n));
}

static SEXP w_solve_f32(SEXP s_n, SEXP s_a, SEXP s_b) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_a, n*n);
    const float *a = input_f32(s_a);
    need(s_b, n);
    const float *b = input_f32(s_b);
    float *x = zeros(n, sizeof *x);
    float *work = zeros(n*n, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_solve_f32(n, a, b, x, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(x, (R_xlen_t)(n));
}

static SEXP w_inverse(SEXP s_n, SEXP s_a) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_a, n*n);
    const double *a = input(s_a);
    double *out = zeros(n*n, sizeof *out);
    double *work = zeros(n*n, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_inverse(n, a, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(n*n));
}

static SEXP w_inverse_f32(SEXP s_n, SEXP s_a) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_a, n*n);
    const float *a = input_f32(s_a);
    float *out = zeros(n*n, sizeof *out);
    float *work = zeros(n*n, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_inverse_f32(n, a, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(n*n));
}

static SEXP w_is_row_stochastic(SEXP s_n, SEXP s_p, SEXP s_tol) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_p, n*n);
    const double *p = input(s_p);
    double tol = (double)Rf_asReal(s_tol);
    int32_t *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_is_row_stochastic(n, p, tol, out, &detail);
    return code != 0 ? failure(code, &detail) : Rf_ScalarInteger(*out);
}

static SEXP w_is_row_stochastic_f32(SEXP s_n, SEXP s_p, SEXP s_tol) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_p, n*n);
    const float *p = input_f32(s_p);
    float tol = (float)Rf_asReal(s_tol);
    int32_t *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_is_row_stochastic_f32(n, p, tol, out, &detail);
    return code != 0 ? failure(code, &detail) : Rf_ScalarInteger(*out);
}

static SEXP w_distribution_after(SEXP s_n, SEXP s_p, SEXP s_start, SEXP s_steps) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_p, n*n);
    const double *p = input(s_p);
    need(s_start, n);
    const double *start = input(s_start);
    uint32_t steps = (uint32_t)Rf_asReal(s_steps);
    double *out = zeros(n, sizeof *out);
    double *work = zeros(n, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_distribution_after(n, p, start, steps, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(n));
}

static SEXP w_distribution_after_f32(SEXP s_n, SEXP s_p, SEXP s_start, SEXP s_steps) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_p, n*n);
    const float *p = input_f32(s_p);
    need(s_start, n);
    const float *start = input_f32(s_start);
    uint32_t steps = (uint32_t)Rf_asReal(s_steps);
    float *out = zeros(n, sizeof *out);
    float *work = zeros(n, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_distribution_after_f32(n, p, start, steps, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(n));
}

static SEXP w_stationary_distribution(SEXP s_n, SEXP s_p) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_p, n*n);
    const double *p = input(s_p);
    double *out = zeros(n, sizeof *out);
    double *work = zeros(2*n*n+n, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_stationary_distribution(n, p, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(n));
}

static SEXP w_stationary_distribution_f32(SEXP s_n, SEXP s_p) {
    size_t n = (size_t)Rf_asReal(s_n);
    need(s_p, n*n);
    const float *p = input_f32(s_p);
    float *out = zeros(n, sizeof *out);
    float *work = zeros(2*n*n+n, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_stationary_distribution_f32(n, p, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(n));
}

static SEXP w_fundamental_matrix(SEXP s_t, SEXP s_q) {
    size_t t = (size_t)Rf_asReal(s_t);
    need(s_q, t*t);
    const double *q = input(s_q);
    double *out = zeros(t*t, sizeof *out);
    double *work = zeros(2*t*t, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_fundamental_matrix(t, q, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(t*t));
}

static SEXP w_fundamental_matrix_f32(SEXP s_t, SEXP s_q) {
    size_t t = (size_t)Rf_asReal(s_t);
    need(s_q, t*t);
    const float *q = input_f32(s_q);
    float *out = zeros(t*t, sizeof *out);
    float *work = zeros(2*t*t, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_fundamental_matrix_f32(t, q, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(t*t));
}

static SEXP w_expected_steps(SEXP s_t, SEXP s_q) {
    size_t t = (size_t)Rf_asReal(s_t);
    need(s_q, t*t);
    const double *q = input(s_q);
    double *out = zeros(t, sizeof *out);
    double *work = zeros(2*t*t+t, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_expected_steps(t, q, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(t));
}

static SEXP w_expected_steps_f32(SEXP s_t, SEXP s_q) {
    size_t t = (size_t)Rf_asReal(s_t);
    need(s_q, t*t);
    const float *q = input_f32(s_q);
    float *out = zeros(t, sizeof *out);
    float *work = zeros(2*t*t+t, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_expected_steps_f32(t, q, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(t));
}

static SEXP w_absorption_probabilities(SEXP s_t, SEXP s_a, SEXP s_q, SEXP s_r) {
    size_t t = (size_t)Rf_asReal(s_t);
    size_t a = (size_t)Rf_asReal(s_a);
    need(s_q, t*t);
    const double *q = input(s_q);
    need(s_r, t*a);
    const double *r = input(s_r);
    double *out = zeros(t*a, sizeof *out);
    double *work = zeros(3*t*t, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_absorption_probabilities(t, a, q, r, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(t*a));
}

static SEXP w_absorption_probabilities_f32(SEXP s_t, SEXP s_a, SEXP s_q, SEXP s_r) {
    size_t t = (size_t)Rf_asReal(s_t);
    size_t a = (size_t)Rf_asReal(s_a);
    need(s_q, t*t);
    const float *q = input_f32(s_q);
    need(s_r, t*a);
    const float *r = input_f32(s_r);
    float *out = zeros(t*a, sizeof *out);
    float *work = zeros(3*t*t, sizeof *work);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_absorption_probabilities_f32(t, a, q, r, out, work, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(t*a));
}

static SEXP w_npv_dated(SEXP s_rate, SEXP s_amounts, SEXP s_times) {
    double rate = (double)Rf_asReal(s_rate);
    const double *amounts = input(s_amounts);
    need(s_times, (size_t)XLENGTH(s_amounts));
    const double *times = input(s_times);
    size_t count = (size_t)XLENGTH(s_amounts);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_npv_dated(rate, amounts, times, count, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_npv_dated_f32(SEXP s_rate, SEXP s_amounts, SEXP s_times) {
    float rate = (float)Rf_asReal(s_rate);
    const float *amounts = input_f32(s_amounts);
    need(s_times, (size_t)XLENGTH(s_amounts));
    const float *times = input_f32(s_times);
    size_t count = (size_t)XLENGTH(s_amounts);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_npv_dated_f32(rate, amounts, times, count, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_irr_dated(SEXP s_amounts, SEXP s_times) {
    const double *amounts = input(s_amounts);
    need(s_times, (size_t)XLENGTH(s_amounts));
    const double *times = input(s_times);
    size_t count = (size_t)XLENGTH(s_amounts);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_irr_dated(amounts, times, count, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_irr_dated_f32(SEXP s_amounts, SEXP s_times) {
    const float *amounts = input_f32(s_amounts);
    need(s_times, (size_t)XLENGTH(s_amounts));
    const float *times = input_f32(s_times);
    size_t count = (size_t)XLENGTH(s_amounts);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_irr_dated_f32(amounts, times, count, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_xnpv(SEXP s_rate, SEXP s_amounts, SEXP s_day_numbers) {
    double rate = (double)Rf_asReal(s_rate);
    const double *amounts = input(s_amounts);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xnpv(rate, amounts, day_numbers, count, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_xnpv_f32(SEXP s_rate, SEXP s_amounts, SEXP s_day_numbers) {
    float rate = (float)Rf_asReal(s_rate);
    const float *amounts = input_f32(s_amounts);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xnpv_f32(rate, amounts, day_numbers, count, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_xnpv_with(SEXP s_rate, SEXP s_amounts, SEXP s_day_numbers, SEXP s_year_days) {
    double rate = (double)Rf_asReal(s_rate);
    const double *amounts = input(s_amounts);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    double year_days = (double)Rf_asReal(s_year_days);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xnpv_with(rate, amounts, day_numbers, count, year_days, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_xnpv_with_f32(SEXP s_rate, SEXP s_amounts, SEXP s_day_numbers, SEXP s_year_days) {
    float rate = (float)Rf_asReal(s_rate);
    const float *amounts = input_f32(s_amounts);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    float year_days = (float)Rf_asReal(s_year_days);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xnpv_with_f32(rate, amounts, day_numbers, count, year_days, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_xirr(SEXP s_amounts, SEXP s_day_numbers, SEXP s_guess) {
    const double *amounts = input(s_amounts);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    double guess = (double)Rf_asReal(s_guess);
    double *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xirr(amounts, day_numbers, count, guess, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)(1));
}

static SEXP w_xirr_f32(SEXP s_amounts, SEXP s_day_numbers, SEXP s_guess) {
    const float *amounts = input_f32(s_amounts);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    float guess = (float)Rf_asReal(s_guess);
    float *out = zeros(1, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xirr_f32(amounts, day_numbers, count, guess, out, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)(1));
}

static SEXP w_xirr_all(SEXP s_amounts, SEXP s_day_numbers, SEXP s_low, SEXP s_high, SEXP s_out_len) {
    size_t out_len = (size_t)Rf_asReal(s_out_len);
    const double *amounts = input(s_amounts);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    double low = (double)Rf_asReal(s_low);
    double high = (double)Rf_asReal(s_high);
    double *out = zeros(out_len, sizeof *out);
    size_t found = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xirr_all(amounts, day_numbers, count, low, high, out, out_len, &found, &detail);
    return code != 0 ? failure(code, &detail) : numbers(out, (R_xlen_t)found);
}

static SEXP w_xirr_all_f32(SEXP s_amounts, SEXP s_day_numbers, SEXP s_low, SEXP s_high, SEXP s_out_len) {
    size_t out_len = (size_t)Rf_asReal(s_out_len);
    const float *amounts = input_f32(s_amounts);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    float low = (float)Rf_asReal(s_low);
    float high = (float)Rf_asReal(s_high);
    float *out = zeros(out_len, sizeof *out);
    size_t found = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xirr_all_f32(amounts, day_numbers, count, low, high, out, out_len, &found, &detail);
    return code != 0 ? failure(code, &detail) : numbers_f32(out, (R_xlen_t)found);
}

static SEXP w_xnpv_u(SEXP s_rate, SEXP s_rate_std_dev, SEXP s_amounts, SEXP s_amount_std_devs, SEXP s_day_numbers) {
    double rate = (double)Rf_asReal(s_rate);
    double rate_std_dev = (double)Rf_asReal(s_rate_std_dev);
    const double *amounts = input(s_amounts);
    need(s_amount_std_devs, (size_t)XLENGTH(s_amounts));
    const double *amount_std_devs = input(s_amount_std_devs);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    double out_value = 0;
    double out_std_dev = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xnpv_u(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, count, &out_value, &out_std_dev, &detail);
    return code != 0 ? failure(code, &detail) : pair(out_value, out_std_dev);
}

static SEXP w_xnpv_u_f32(SEXP s_rate, SEXP s_rate_std_dev, SEXP s_amounts, SEXP s_amount_std_devs, SEXP s_day_numbers) {
    float rate = (float)Rf_asReal(s_rate);
    float rate_std_dev = (float)Rf_asReal(s_rate_std_dev);
    const float *amounts = input_f32(s_amounts);
    need(s_amount_std_devs, (size_t)XLENGTH(s_amounts));
    const float *amount_std_devs = input_f32(s_amount_std_devs);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    float out_value = 0;
    float out_std_dev = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xnpv_u_f32(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, count, &out_value, &out_std_dev, &detail);
    return code != 0 ? failure(code, &detail) : pair_f32(out_value, out_std_dev);
}

static SEXP w_xirr_u(SEXP s_amounts, SEXP s_amount_std_devs, SEXP s_day_numbers, SEXP s_guess) {
    const double *amounts = input(s_amounts);
    need(s_amount_std_devs, (size_t)XLENGTH(s_amounts));
    const double *amount_std_devs = input(s_amount_std_devs);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    double guess = (double)Rf_asReal(s_guess);
    double out_value = 0;
    double out_std_dev = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xirr_u(amounts, amount_std_devs, day_numbers, count, guess, &out_value, &out_std_dev, &detail);
    return code != 0 ? failure(code, &detail) : pair(out_value, out_std_dev);
}

static SEXP w_xirr_u_f32(SEXP s_amounts, SEXP s_amount_std_devs, SEXP s_day_numbers, SEXP s_guess) {
    const float *amounts = input_f32(s_amounts);
    need(s_amount_std_devs, (size_t)XLENGTH(s_amounts));
    const float *amount_std_devs = input_f32(s_amount_std_devs);
    need(s_day_numbers, (size_t)XLENGTH(s_amounts));
    const int64_t *day_numbers = day_input(s_day_numbers);
    size_t count = (size_t)XLENGTH(s_amounts);
    float guess = (float)Rf_asReal(s_guess);
    float out_value = 0;
    float out_std_dev = 0;
    rm_finite_error_detail detail;
    int32_t code = rm_finite_xirr_u_f32(amounts, amount_std_devs, day_numbers, count, guess, &out_value, &out_std_dev, &detail);
    return code != 0 ? failure(code, &detail) : pair_f32(out_value, out_std_dev);
}

static SEXP w_schedule(SEXP s_rate, SEXP s_nper, SEXP s_principal) {
    double rate = (double)Rf_asReal(s_rate);
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    double principal = (double)Rf_asReal(s_principal);
    rm_finite_period *out = zeros(nper, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_schedule(rate, nper, principal, out, &detail);
    return code != 0 ? failure(code, &detail) : periods(out, (R_xlen_t)(nper));
}

static SEXP w_schedule_f32(SEXP s_rate, SEXP s_nper, SEXP s_principal) {
    float rate = (float)Rf_asReal(s_rate);
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    float principal = (float)Rf_asReal(s_principal);
    rm_finite_period_f32 *out = zeros(nper, sizeof *out);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_schedule_f32(rate, nper, principal, out, &detail);
    return code != 0 ? failure(code, &detail) : periods_f32(out, (R_xlen_t)(nper));
}

static SEXP w_simple_interest_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_simple_interest_propagate(value, std_dev, corr, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_simple_interest_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_simple_interest_propagate_f32(value, std_dev, corr, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_compound_amount_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_periods_per_year) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_compound_amount_propagate(value, std_dev, corr, periods_per_year, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_compound_amount_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_periods_per_year) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_compound_amount_propagate_f32(value, std_dev, corr, periods_per_year, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_continuous_amount_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_continuous_amount_propagate(value, std_dev, corr, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_continuous_amount_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_continuous_amount_propagate_f32(value, std_dev, corr, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_effective_rate_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_periods_per_year) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_effective_rate_propagate(value, std_dev, corr, periods_per_year, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_effective_rate_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_periods_per_year) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_effective_rate_propagate_f32(value, std_dev, corr, periods_per_year, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_nominal_rate_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_periods_per_year) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_nominal_rate_propagate(value, std_dev, corr, periods_per_year, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_nominal_rate_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_periods_per_year) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t periods_per_year = (uint32_t)Rf_asReal(s_periods_per_year);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_nominal_rate_propagate_f32(value, std_dev, corr, periods_per_year, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_time_to_multiple_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_time_to_multiple_propagate(value, std_dev, corr, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_time_to_multiple_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_time_to_multiple_propagate_f32(value, std_dev, corr, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_fv_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_fv_propagate(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_fv_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_fv_propagate_f32(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_pv_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_pv_propagate(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_pv_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_pv_propagate_f32(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_pmt_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_pmt_propagate(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_pmt_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_pmt_propagate_f32(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_nper_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_nper_propagate(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_nper_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_nper_propagate_f32(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_rate_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_rate_propagate(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_rate_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_rate_propagate_f32(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_ipmt_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_per, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t per = (uint32_t)Rf_asReal(s_per);
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_ipmt_propagate(value, std_dev, corr, per, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_ipmt_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_per, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t per = (uint32_t)Rf_asReal(s_per);
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_ipmt_propagate_f32(value, std_dev, corr, per, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_ppmt_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_per, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t per = (uint32_t)Rf_asReal(s_per);
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_ppmt_propagate(value, std_dev, corr, per, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_ppmt_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_per, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t per = (uint32_t)Rf_asReal(s_per);
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_ppmt_propagate_f32(value, std_dev, corr, per, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_annuity_pv_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_annuity_pv_propagate(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_annuity_pv_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_annuity_pv_propagate_f32(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_annuity_fv_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_annuity_fv_propagate(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_annuity_fv_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_annuity_fv_propagate_f32(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_growing_annuity_pv_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_growing_annuity_pv_propagate(value, std_dev, corr, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_growing_annuity_pv_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_growing_annuity_pv_propagate_f32(value, std_dev, corr, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_perpetuity_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_perpetuity_propagate(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_perpetuity_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_perpetuity_propagate_f32(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_growing_perpetuity_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_growing_perpetuity_propagate(value, std_dev, corr, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_growing_perpetuity_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_growing_perpetuity_propagate_f32(value, std_dev, corr, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_sinking_fund_payment_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_sinking_fund_payment_propagate(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_sinking_fund_payment_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_when) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    int32_t when = Rf_asInteger(s_when);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_sinking_fund_payment_propagate_f32(value, std_dev, corr, when, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_straight_line_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_life) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_straight_line_propagate(value, std_dev, corr, life, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_straight_line_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_life) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_straight_line_propagate_f32(value, std_dev, corr, life, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_declining_balance_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_life, SEXP s_period) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_declining_balance_propagate(value, std_dev, corr, life, period, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_declining_balance_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_life, SEXP s_period) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_declining_balance_propagate_f32(value, std_dev, corr, life, period, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_double_declining_balance_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_life, SEXP s_period) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_double_declining_balance_propagate(value, std_dev, corr, life, period, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_double_declining_balance_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_life, SEXP s_period) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_double_declining_balance_propagate_f32(value, std_dev, corr, life, period, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_sum_of_years_digits_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_life, SEXP s_period) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_sum_of_years_digits_propagate(value, std_dev, corr, life, period, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_sum_of_years_digits_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_life, SEXP s_period) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t life = (uint32_t)Rf_asReal(s_life);
    uint32_t period = (uint32_t)Rf_asReal(s_period);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_sum_of_years_digits_propagate_f32(value, std_dev, corr, life, period, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_balance_after_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_nper, SEXP s_k) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    uint32_t k = (uint32_t)Rf_asReal(s_k);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_balance_after_propagate(value, std_dev, corr, nper, k, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_balance_after_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_nper, SEXP s_k) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    uint32_t k = (uint32_t)Rf_asReal(s_k);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_balance_after_propagate_f32(value, std_dev, corr, nper, k, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_total_interest_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_nper) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_total_interest_propagate(value, std_dev, corr, nper, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_total_interest_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_nper) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_total_interest_propagate_f32(value, std_dev, corr, nper, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_total_paid_propagate(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_nper) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const double *value = input(s_value);
    const double *std_dev = input(s_std_dev);
    const double *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input(s_corr); }
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    double out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    double *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_total_paid_propagate(value, std_dev, corr, nper, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f64(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

static SEXP w_total_paid_propagate_f32(SEXP s_value, SEXP s_std_dev, SEXP s_corr, SEXP s_nper) {
    size_t n = (size_t)XLENGTH(s_value);
    need(s_std_dev, n);
    const float *value = input_f32(s_value);
    const float *std_dev = input_f32(s_std_dev);
    const float *corr = NULL;
    if (XLENGTH(s_corr) > 0) { need(s_corr, n * n); corr = input_f32(s_corr); }
    uint32_t nper = (uint32_t)Rf_asReal(s_nper);
    float out_value = 0, out_std_dev = 0;
    int32_t out_note = 0;
    float *grad = zeros(n, sizeof *grad);
    rm_finite_error_detail detail;
    int32_t code = rm_finite_total_paid_propagate_f32(value, std_dev, corr, nper, &out_value, &out_std_dev, &out_note, grad, &detail);
    return code != 0 ? failure(code, &detail)
        : propagated_f32(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);
}

SEXP w_lp_solve(SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP w_lp_solve_exact(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP w_bond_price(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP w_bond_yield(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP w_bond_duration(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP w_zero_coupon_price(SEXP, SEXP, SEXP, SEXP);
SEXP w_zero_coupon_yield(SEXP, SEXP, SEXP, SEXP);
SEXP w_day_count_factor(SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP w_days_between(SEXP, SEXP);
SEXP w_is_leap_year(SEXP);
SEXP w_lp_solve_steps(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);
static const R_CallMethodDef calls[] = {
    {"w_fv", (DL_FUNC)&w_fv, 5},
    {"w_fv_f32", (DL_FUNC)&w_fv_f32, 5},
    {"w_pv", (DL_FUNC)&w_pv, 5},
    {"w_pv_f32", (DL_FUNC)&w_pv_f32, 5},
    {"w_pmt", (DL_FUNC)&w_pmt, 5},
    {"w_pmt_f32", (DL_FUNC)&w_pmt_f32, 5},
    {"w_nper", (DL_FUNC)&w_nper, 5},
    {"w_nper_f32", (DL_FUNC)&w_nper_f32, 5},
    {"w_rate", (DL_FUNC)&w_rate, 5},
    {"w_rate_f32", (DL_FUNC)&w_rate_f32, 5},
    {"w_ipmt", (DL_FUNC)&w_ipmt, 6},
    {"w_ipmt_f32", (DL_FUNC)&w_ipmt_f32, 6},
    {"w_ppmt", (DL_FUNC)&w_ppmt, 6},
    {"w_ppmt_f32", (DL_FUNC)&w_ppmt_f32, 6},
    {"w_simple_interest", (DL_FUNC)&w_simple_interest, 3},
    {"w_simple_interest_f32", (DL_FUNC)&w_simple_interest_f32, 3},
    {"w_compound_amount", (DL_FUNC)&w_compound_amount, 4},
    {"w_compound_amount_f32", (DL_FUNC)&w_compound_amount_f32, 4},
    {"w_continuous_amount", (DL_FUNC)&w_continuous_amount, 3},
    {"w_continuous_amount_f32", (DL_FUNC)&w_continuous_amount_f32, 3},
    {"w_effective_rate", (DL_FUNC)&w_effective_rate, 2},
    {"w_effective_rate_f32", (DL_FUNC)&w_effective_rate_f32, 2},
    {"w_nominal_rate", (DL_FUNC)&w_nominal_rate, 2},
    {"w_nominal_rate_f32", (DL_FUNC)&w_nominal_rate_f32, 2},
    {"w_time_to_multiple", (DL_FUNC)&w_time_to_multiple, 2},
    {"w_time_to_multiple_f32", (DL_FUNC)&w_time_to_multiple_f32, 2},
    {"w_annuity_pv", (DL_FUNC)&w_annuity_pv, 4},
    {"w_annuity_pv_f32", (DL_FUNC)&w_annuity_pv_f32, 4},
    {"w_annuity_fv", (DL_FUNC)&w_annuity_fv, 4},
    {"w_annuity_fv_f32", (DL_FUNC)&w_annuity_fv_f32, 4},
    {"w_growing_annuity_pv", (DL_FUNC)&w_growing_annuity_pv, 4},
    {"w_growing_annuity_pv_f32", (DL_FUNC)&w_growing_annuity_pv_f32, 4},
    {"w_perpetuity", (DL_FUNC)&w_perpetuity, 3},
    {"w_perpetuity_f32", (DL_FUNC)&w_perpetuity_f32, 3},
    {"w_growing_perpetuity", (DL_FUNC)&w_growing_perpetuity, 3},
    {"w_growing_perpetuity_f32", (DL_FUNC)&w_growing_perpetuity_f32, 3},
    {"w_sinking_fund_payment", (DL_FUNC)&w_sinking_fund_payment, 4},
    {"w_sinking_fund_payment_f32", (DL_FUNC)&w_sinking_fund_payment_f32, 4},
    {"w_straight_line", (DL_FUNC)&w_straight_line, 3},
    {"w_straight_line_f32", (DL_FUNC)&w_straight_line_f32, 3},
    {"w_declining_balance", (DL_FUNC)&w_declining_balance, 4},
    {"w_declining_balance_f32", (DL_FUNC)&w_declining_balance_f32, 4},
    {"w_double_declining_balance", (DL_FUNC)&w_double_declining_balance, 4},
    {"w_double_declining_balance_f32", (DL_FUNC)&w_double_declining_balance_f32, 4},
    {"w_sum_of_years_digits", (DL_FUNC)&w_sum_of_years_digits, 4},
    {"w_sum_of_years_digits_f32", (DL_FUNC)&w_sum_of_years_digits_f32, 4},
    {"w_balance_after", (DL_FUNC)&w_balance_after, 4},
    {"w_balance_after_f32", (DL_FUNC)&w_balance_after_f32, 4},
    {"w_total_interest", (DL_FUNC)&w_total_interest, 3},
    {"w_total_interest_f32", (DL_FUNC)&w_total_interest_f32, 3},
    {"w_total_paid", (DL_FUNC)&w_total_paid, 3},
    {"w_total_paid_f32", (DL_FUNC)&w_total_paid_f32, 3},
    {"w_npv", (DL_FUNC)&w_npv, 2},
    {"w_npv_f32", (DL_FUNC)&w_npv_f32, 2},
    {"w_irr", (DL_FUNC)&w_irr, 1},
    {"w_irr_f32", (DL_FUNC)&w_irr_f32, 1},
    {"w_mirr", (DL_FUNC)&w_mirr, 3},
    {"w_mirr_f32", (DL_FUNC)&w_mirr_f32, 3},
    {"w_add", (DL_FUNC)&w_add, 4},
    {"w_add_f32", (DL_FUNC)&w_add_f32, 4},
    {"w_multiply", (DL_FUNC)&w_multiply, 5},
    {"w_multiply_f32", (DL_FUNC)&w_multiply_f32, 5},
    {"w_power", (DL_FUNC)&w_power, 3},
    {"w_power_f32", (DL_FUNC)&w_power_f32, 3},
    {"w_determinant", (DL_FUNC)&w_determinant, 2},
    {"w_determinant_f32", (DL_FUNC)&w_determinant_f32, 2},
    {"w_solve", (DL_FUNC)&w_solve, 3},
    {"w_solve_f32", (DL_FUNC)&w_solve_f32, 3},
    {"w_inverse", (DL_FUNC)&w_inverse, 2},
    {"w_inverse_f32", (DL_FUNC)&w_inverse_f32, 2},
    {"w_is_row_stochastic", (DL_FUNC)&w_is_row_stochastic, 3},
    {"w_is_row_stochastic_f32", (DL_FUNC)&w_is_row_stochastic_f32, 3},
    {"w_distribution_after", (DL_FUNC)&w_distribution_after, 4},
    {"w_distribution_after_f32", (DL_FUNC)&w_distribution_after_f32, 4},
    {"w_stationary_distribution", (DL_FUNC)&w_stationary_distribution, 2},
    {"w_stationary_distribution_f32", (DL_FUNC)&w_stationary_distribution_f32, 2},
    {"w_fundamental_matrix", (DL_FUNC)&w_fundamental_matrix, 2},
    {"w_fundamental_matrix_f32", (DL_FUNC)&w_fundamental_matrix_f32, 2},
    {"w_expected_steps", (DL_FUNC)&w_expected_steps, 2},
    {"w_expected_steps_f32", (DL_FUNC)&w_expected_steps_f32, 2},
    {"w_absorption_probabilities", (DL_FUNC)&w_absorption_probabilities, 4},
    {"w_absorption_probabilities_f32", (DL_FUNC)&w_absorption_probabilities_f32, 4},
    {"w_npv_dated", (DL_FUNC)&w_npv_dated, 3},
    {"w_npv_dated_f32", (DL_FUNC)&w_npv_dated_f32, 3},
    {"w_irr_dated", (DL_FUNC)&w_irr_dated, 2},
    {"w_irr_dated_f32", (DL_FUNC)&w_irr_dated_f32, 2},
    {"w_xnpv", (DL_FUNC)&w_xnpv, 3},
    {"w_xnpv_f32", (DL_FUNC)&w_xnpv_f32, 3},
    {"w_xnpv_with", (DL_FUNC)&w_xnpv_with, 4},
    {"w_xnpv_with_f32", (DL_FUNC)&w_xnpv_with_f32, 4},
    {"w_xirr", (DL_FUNC)&w_xirr, 3},
    {"w_xirr_f32", (DL_FUNC)&w_xirr_f32, 3},
    {"w_xirr_all", (DL_FUNC)&w_xirr_all, 5},
    {"w_xirr_all_f32", (DL_FUNC)&w_xirr_all_f32, 5},
    {"w_xnpv_u", (DL_FUNC)&w_xnpv_u, 5},
    {"w_xnpv_u_f32", (DL_FUNC)&w_xnpv_u_f32, 5},
    {"w_xirr_u", (DL_FUNC)&w_xirr_u, 4},
    {"w_xirr_u_f32", (DL_FUNC)&w_xirr_u_f32, 4},
    {"w_schedule", (DL_FUNC)&w_schedule, 3},
    {"w_schedule_f32", (DL_FUNC)&w_schedule_f32, 3},
    {"w_simple_interest_propagate", (DL_FUNC)&w_simple_interest_propagate, 3},
    {"w_simple_interest_propagate_f32", (DL_FUNC)&w_simple_interest_propagate_f32, 3},
    {"w_compound_amount_propagate", (DL_FUNC)&w_compound_amount_propagate, 4},
    {"w_compound_amount_propagate_f32", (DL_FUNC)&w_compound_amount_propagate_f32, 4},
    {"w_continuous_amount_propagate", (DL_FUNC)&w_continuous_amount_propagate, 3},
    {"w_continuous_amount_propagate_f32", (DL_FUNC)&w_continuous_amount_propagate_f32, 3},
    {"w_effective_rate_propagate", (DL_FUNC)&w_effective_rate_propagate, 4},
    {"w_effective_rate_propagate_f32", (DL_FUNC)&w_effective_rate_propagate_f32, 4},
    {"w_nominal_rate_propagate", (DL_FUNC)&w_nominal_rate_propagate, 4},
    {"w_nominal_rate_propagate_f32", (DL_FUNC)&w_nominal_rate_propagate_f32, 4},
    {"w_time_to_multiple_propagate", (DL_FUNC)&w_time_to_multiple_propagate, 3},
    {"w_time_to_multiple_propagate_f32", (DL_FUNC)&w_time_to_multiple_propagate_f32, 3},
    {"w_fv_propagate", (DL_FUNC)&w_fv_propagate, 4},
    {"w_fv_propagate_f32", (DL_FUNC)&w_fv_propagate_f32, 4},
    {"w_pv_propagate", (DL_FUNC)&w_pv_propagate, 4},
    {"w_pv_propagate_f32", (DL_FUNC)&w_pv_propagate_f32, 4},
    {"w_pmt_propagate", (DL_FUNC)&w_pmt_propagate, 4},
    {"w_pmt_propagate_f32", (DL_FUNC)&w_pmt_propagate_f32, 4},
    {"w_nper_propagate", (DL_FUNC)&w_nper_propagate, 4},
    {"w_nper_propagate_f32", (DL_FUNC)&w_nper_propagate_f32, 4},
    {"w_rate_propagate", (DL_FUNC)&w_rate_propagate, 4},
    {"w_rate_propagate_f32", (DL_FUNC)&w_rate_propagate_f32, 4},
    {"w_ipmt_propagate", (DL_FUNC)&w_ipmt_propagate, 5},
    {"w_ipmt_propagate_f32", (DL_FUNC)&w_ipmt_propagate_f32, 5},
    {"w_ppmt_propagate", (DL_FUNC)&w_ppmt_propagate, 5},
    {"w_ppmt_propagate_f32", (DL_FUNC)&w_ppmt_propagate_f32, 5},
    {"w_annuity_pv_propagate", (DL_FUNC)&w_annuity_pv_propagate, 4},
    {"w_annuity_pv_propagate_f32", (DL_FUNC)&w_annuity_pv_propagate_f32, 4},
    {"w_annuity_fv_propagate", (DL_FUNC)&w_annuity_fv_propagate, 4},
    {"w_annuity_fv_propagate_f32", (DL_FUNC)&w_annuity_fv_propagate_f32, 4},
    {"w_growing_annuity_pv_propagate", (DL_FUNC)&w_growing_annuity_pv_propagate, 3},
    {"w_growing_annuity_pv_propagate_f32", (DL_FUNC)&w_growing_annuity_pv_propagate_f32, 3},
    {"w_perpetuity_propagate", (DL_FUNC)&w_perpetuity_propagate, 4},
    {"w_perpetuity_propagate_f32", (DL_FUNC)&w_perpetuity_propagate_f32, 4},
    {"w_growing_perpetuity_propagate", (DL_FUNC)&w_growing_perpetuity_propagate, 3},
    {"w_growing_perpetuity_propagate_f32", (DL_FUNC)&w_growing_perpetuity_propagate_f32, 3},
    {"w_sinking_fund_payment_propagate", (DL_FUNC)&w_sinking_fund_payment_propagate, 4},
    {"w_sinking_fund_payment_propagate_f32", (DL_FUNC)&w_sinking_fund_payment_propagate_f32, 4},
    {"w_straight_line_propagate", (DL_FUNC)&w_straight_line_propagate, 4},
    {"w_straight_line_propagate_f32", (DL_FUNC)&w_straight_line_propagate_f32, 4},
    {"w_declining_balance_propagate", (DL_FUNC)&w_declining_balance_propagate, 5},
    {"w_declining_balance_propagate_f32", (DL_FUNC)&w_declining_balance_propagate_f32, 5},
    {"w_double_declining_balance_propagate", (DL_FUNC)&w_double_declining_balance_propagate, 5},
    {"w_double_declining_balance_propagate_f32", (DL_FUNC)&w_double_declining_balance_propagate_f32, 5},
    {"w_sum_of_years_digits_propagate", (DL_FUNC)&w_sum_of_years_digits_propagate, 5},
    {"w_sum_of_years_digits_propagate_f32", (DL_FUNC)&w_sum_of_years_digits_propagate_f32, 5},
    {"w_balance_after_propagate", (DL_FUNC)&w_balance_after_propagate, 5},
    {"w_balance_after_propagate_f32", (DL_FUNC)&w_balance_after_propagate_f32, 5},
    {"w_total_interest_propagate", (DL_FUNC)&w_total_interest_propagate, 4},
    {"w_total_interest_propagate_f32", (DL_FUNC)&w_total_interest_propagate_f32, 4},
    {"w_total_paid_propagate", (DL_FUNC)&w_total_paid_propagate, 4},
    {"w_total_paid_propagate_f32", (DL_FUNC)&w_total_paid_propagate_f32, 4},
    {"w_lp_solve", (DL_FUNC)&w_lp_solve, 5},
    {"w_lp_solve_exact", (DL_FUNC)&w_lp_solve_exact, 8},
    {"w_bond_price", (DL_FUNC)&w_bond_price, 7},
    {"w_bond_yield", (DL_FUNC)&w_bond_yield, 7},
    {"w_bond_duration", (DL_FUNC)&w_bond_duration, 7},
    {"w_zero_coupon_price", (DL_FUNC)&w_zero_coupon_price, 4},
    {"w_zero_coupon_yield", (DL_FUNC)&w_zero_coupon_yield, 4},
    {"w_day_count_factor", (DL_FUNC)&w_day_count_factor, 5},
    {"w_days_between", (DL_FUNC)&w_days_between, 2},
    {"w_is_leap_year", (DL_FUNC)&w_is_leap_year, 1},
    {"w_lp_solve_steps", (DL_FUNC)&w_lp_solve_steps, 8},
    {"w_error_kind", (DL_FUNC)&w_error_kind, 1},
    {"w_error_kind_name", (DL_FUNC)&w_error_kind_name, 1},
    {"w_status_name", (DL_FUNC)&w_status_name, 1},
    {"w_library_version", (DL_FUNC)&w_library_version, 0},
    {NULL, NULL, 0}
};

void R_init_ricemathfinitemath(DllInfo *dll) {
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
