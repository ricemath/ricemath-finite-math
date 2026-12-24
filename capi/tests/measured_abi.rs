//! C `_u` exports: reference replay, plain parity, errors, warnings, threads, header coverage.
//! The dispatch tables below are written by a generator from `capi/src/measured.rs`; the numbers
//! come from the plain calls and from `tests/data/uncertain_reference.tsv`.
#[cfg(test)]
mod abi {
    use core::ptr::null_mut;
    use ricemath_finite_math_capi::measured::*;
    use ricemath_finite_math_capi::*;
    use std::fs;
    use std::path::Path;

    const ROOT: &str = env!("CARGO_MANIFEST_DIR");
    const NULL_DETAIL: *mut RmFiniteErrorDetail = null_mut();
    const SENTINEL: f64 = -123.5;

    fn read(path: &str) -> String {
        fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_default()
    }
    fn wh(e: &dyn Fn(&str) -> u32) -> i32 {
        i32::try_from(e("when")).unwrap()
    }
    fn nums(s: &str) -> Vec<f64> {
        s.split(',').map(|v| v.parse().unwrap()).collect()
    }
    fn extras_of(text: &str) -> impl Fn(&str) -> u32 + '_ {
        move |key| {
            text.split(',')
                .filter_map(|kv| kv.split_once('='))
                .find(|(k, _)| *k == key)
                .map_or(0, |(_, v)| v.parse().unwrap())
        }
    }
    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(a.abs()) + 1e-12
    }

    /// The result of one call: status, value bits as f64, std_dev, note, detail.
    struct Res {
        status: i32,
        value: f64,
        sd: f64,
        note: i32,
        detail: RmFiniteErrorDetail,
    }
    fn blank() -> RmFiniteErrorDetail {
        RmFiniteErrorDetail {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
    fn field_of(d: &RmFiniteErrorDetail) -> String {
        d.field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| *c as u8 as char)
            .collect()
    }

    /// Plain call; the value bits as f64 (f32 widened) when the status is 0.
    fn plain(name: &str, ty32: bool, x: &[f64], e: &dyn Fn(&str) -> u32) -> Option<f64> {
        let (mut o64, mut o32) = (0.0_f64, 0.0_f32);
        let status = match (name, ty32) {
            ("fv", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_fv(x[0], x[1], x[2], x[3], wh(e), &raw mut o64, NULL_DETAIL) }
            }
            ("pv", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_pv(x[0], x[1], x[2], x[3], wh(e), &raw mut o64, NULL_DETAIL) }
            }
            ("pmt", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_pmt(x[0], x[1], x[2], x[3], wh(e), &raw mut o64, NULL_DETAIL) }
            }
            ("nper", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_nper(x[0], x[1], x[2], x[3], wh(e), &raw mut o64, NULL_DETAIL) }
            }
            ("rate", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_rate(x[0], x[1], x[2], x[3], wh(e), &raw mut o64, NULL_DETAIL) }
            }
            ("ipmt", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_ipmt(
                        x[0],
                        e("per"),
                        x[1],
                        x[2],
                        x[3],
                        wh(e),
                        &raw mut o64,
                        NULL_DETAIL,
                    )
                }
            }
            ("ppmt", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_ppmt(
                        x[0],
                        e("per"),
                        x[1],
                        x[2],
                        x[3],
                        wh(e),
                        &raw mut o64,
                        NULL_DETAIL,
                    )
                }
            }
            ("simple_interest", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_simple_interest(x[0], x[1], x[2], &raw mut o64, NULL_DETAIL) }
            }
            ("compound_amount", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_compound_amount(x[0], x[1], e("m"), x[2], &raw mut o64, NULL_DETAIL)
                }
            }
            ("continuous_amount", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_continuous_amount(x[0], x[1], x[2], &raw mut o64, NULL_DETAIL) }
            }
            ("effective_rate", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_effective_rate(x[0], e("m"), &raw mut o64, NULL_DETAIL) }
            }
            ("nominal_rate", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_nominal_rate(x[0], e("m"), &raw mut o64, NULL_DETAIL) }
            }
            ("time_to_multiple", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_time_to_multiple(x[0], x[1], &raw mut o64, NULL_DETAIL) }
            }
            ("annuity_pv", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_annuity_pv(x[0], x[1], x[2], wh(e), &raw mut o64, NULL_DETAIL) }
            }
            ("annuity_fv", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_annuity_fv(x[0], x[1], x[2], wh(e), &raw mut o64, NULL_DETAIL) }
            }
            ("growing_annuity_pv", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_growing_annuity_pv(x[0], x[1], x[2], x[3], &raw mut o64, NULL_DETAIL)
                }
            }
            ("perpetuity", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_perpetuity(x[0], x[1], wh(e), &raw mut o64, NULL_DETAIL) }
            }
            ("growing_perpetuity", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_growing_perpetuity(x[0], x[1], x[2], &raw mut o64, NULL_DETAIL) }
            }
            ("sinking_fund_payment", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_sinking_fund_payment(
                        x[0],
                        x[1],
                        x[2],
                        wh(e),
                        &raw mut o64,
                        NULL_DETAIL,
                    )
                }
            }
            ("straight_line", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_straight_line(x[0], x[1], e("life"), &raw mut o64, NULL_DETAIL) }
            }
            ("declining_balance", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_declining_balance(
                        x[0],
                        x[1],
                        e("life"),
                        e("period"),
                        &raw mut o64,
                        NULL_DETAIL,
                    )
                }
            }
            ("double_declining_balance", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_double_declining_balance(
                        x[0],
                        x[1],
                        e("life"),
                        e("period"),
                        &raw mut o64,
                        NULL_DETAIL,
                    )
                }
            }
            ("sum_of_years_digits", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_sum_of_years_digits(
                        x[0],
                        x[1],
                        e("life"),
                        e("period"),
                        &raw mut o64,
                        NULL_DETAIL,
                    )
                }
            }
            ("balance_after", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_balance_after(
                        x[0],
                        e("nper"),
                        x[1],
                        e("k"),
                        &raw mut o64,
                        NULL_DETAIL,
                    )
                }
            }
            ("total_interest", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_total_interest(x[0], e("nper"), x[1], &raw mut o64, NULL_DETAIL)
                }
            }
            ("total_paid", false) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe { rm_finite_total_paid(x[0], e("nper"), x[1], &raw mut o64, NULL_DETAIL) }
            }
            ("fv", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_fv_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        x[3] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("pv", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_pv_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        x[3] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("pmt", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_pmt_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        x[3] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("nper", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_nper_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        x[3] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("rate", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_rate_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        x[3] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("ipmt", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_ipmt_f32(
                        x[0] as f32,
                        e("per"),
                        x[1] as f32,
                        x[2] as f32,
                        x[3] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("ppmt", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_ppmt_f32(
                        x[0] as f32,
                        e("per"),
                        x[1] as f32,
                        x[2] as f32,
                        x[3] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("simple_interest", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_simple_interest_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("compound_amount", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_compound_amount_f32(
                        x[0] as f32,
                        x[1] as f32,
                        e("m"),
                        x[2] as f32,
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("continuous_amount", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_continuous_amount_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("effective_rate", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_effective_rate_f32(x[0] as f32, e("m"), &raw mut o32, NULL_DETAIL)
                }
            }
            ("nominal_rate", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_nominal_rate_f32(x[0] as f32, e("m"), &raw mut o32, NULL_DETAIL)
                }
            }
            ("time_to_multiple", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_time_to_multiple_f32(
                        x[0] as f32,
                        x[1] as f32,
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("annuity_pv", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_annuity_pv_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("annuity_fv", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_annuity_fv_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("growing_annuity_pv", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_growing_annuity_pv_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        x[3] as f32,
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("perpetuity", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_perpetuity_f32(
                        x[0] as f32,
                        x[1] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("growing_perpetuity", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_growing_perpetuity_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("sinking_fund_payment", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_sinking_fund_payment_f32(
                        x[0] as f32,
                        x[1] as f32,
                        x[2] as f32,
                        wh(e),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("straight_line", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_straight_line_f32(
                        x[0] as f32,
                        x[1] as f32,
                        e("life"),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("declining_balance", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_declining_balance_f32(
                        x[0] as f32,
                        x[1] as f32,
                        e("life"),
                        e("period"),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("double_declining_balance", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_double_declining_balance_f32(
                        x[0] as f32,
                        x[1] as f32,
                        e("life"),
                        e("period"),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("sum_of_years_digits", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_sum_of_years_digits_f32(
                        x[0] as f32,
                        x[1] as f32,
                        e("life"),
                        e("period"),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("balance_after", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_balance_after_f32(
                        x[0] as f32,
                        e("nper"),
                        x[1] as f32,
                        e("k"),
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("total_interest", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_total_interest_f32(
                        x[0] as f32,
                        e("nper"),
                        x[1] as f32,
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            ("total_paid", true) => {
                // SAFETY: the output is valid for the call; detail is null.
                unsafe {
                    rm_finite_total_paid_f32(
                        x[0] as f32,
                        e("nper"),
                        x[1] as f32,
                        &raw mut o32,
                        NULL_DETAIL,
                    )
                }
            }
            _ => return None,
        };
        (status == 0).then(|| if ty32 { f64::from(o32) } else { o64 })
    }

    /// Measured call with the given std_devs; `out` memory starts as the sentinel.
    fn measured(
        name: &str,
        ty32: bool,
        x: &[f64],
        s: &[f64],
        e: &dyn Fn(&str) -> u32,
        want_detail: bool,
    ) -> Res {
        let mut d = blank();
        let dp: *mut RmFiniteErrorDetail = if want_detail { &raw mut d } else { NULL_DETAIL };
        let mut o64 = RmMeasuredOut {
            value: SENTINEL,
            std_dev: SENTINEL,
            note: -77,
        };
        let mut o32 = RmMeasuredOutF32 {
            value: SENTINEL as f32,
            std_dev: SENTINEL as f32,
            note: -77,
        };
        let status = match (name, ty32) {
            ("fv", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_fv_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        RmMeasured {
                            value: x[3],
                            std_dev: s[3],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("pv", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_pv_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        RmMeasured {
                            value: x[3],
                            std_dev: s[3],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("pmt", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_pmt_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        RmMeasured {
                            value: x[3],
                            std_dev: s[3],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("nper", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_nper_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        RmMeasured {
                            value: x[3],
                            std_dev: s[3],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("rate", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_rate_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        RmMeasured {
                            value: x[3],
                            std_dev: s[3],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("ipmt", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_ipmt_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        e("per"),
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        RmMeasured {
                            value: x[3],
                            std_dev: s[3],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("ppmt", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_ppmt_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        e("per"),
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        RmMeasured {
                            value: x[3],
                            std_dev: s[3],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("simple_interest", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_simple_interest_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("compound_amount", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_compound_amount_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        e("m"),
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("continuous_amount", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_continuous_amount_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("effective_rate", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_effective_rate_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        e("m"),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("nominal_rate", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_nominal_rate_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        e("m"),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("time_to_multiple", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_time_to_multiple_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("annuity_pv", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_annuity_pv_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("annuity_fv", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_annuity_fv_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("growing_annuity_pv", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_growing_annuity_pv_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        RmMeasured {
                            value: x[3],
                            std_dev: s[3],
                        },
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("perpetuity", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_perpetuity_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("growing_perpetuity", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_growing_perpetuity_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("sinking_fund_payment", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_sinking_fund_payment_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        RmMeasured {
                            value: x[2],
                            std_dev: s[2],
                        },
                        wh(e),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("straight_line", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_straight_line_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        e("life"),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("declining_balance", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_declining_balance_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        e("life"),
                        e("period"),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("double_declining_balance", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_double_declining_balance_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        e("life"),
                        e("period"),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("sum_of_years_digits", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_sum_of_years_digits_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        e("life"),
                        e("period"),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("balance_after", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_balance_after_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        e("nper"),
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        e("k"),
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("total_interest", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_total_interest_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        e("nper"),
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("total_paid", false) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_total_paid_u(
                        RmMeasured {
                            value: x[0],
                            std_dev: s[0],
                        },
                        e("nper"),
                        RmMeasured {
                            value: x[1],
                            std_dev: s[1],
                        },
                        &raw mut o64,
                        dp,
                    )
                }
            }
            ("fv", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_fv_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[3] as f32,
                            std_dev: s[3] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("pv", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_pv_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[3] as f32,
                            std_dev: s[3] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("pmt", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_pmt_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[3] as f32,
                            std_dev: s[3] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("nper", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_nper_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[3] as f32,
                            std_dev: s[3] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("rate", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_rate_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[3] as f32,
                            std_dev: s[3] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("ipmt", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_ipmt_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        e("per"),
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[3] as f32,
                            std_dev: s[3] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("ppmt", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_ppmt_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        e("per"),
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[3] as f32,
                            std_dev: s[3] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("simple_interest", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_simple_interest_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("compound_amount", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_compound_amount_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        e("m"),
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("continuous_amount", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_continuous_amount_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("effective_rate", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_effective_rate_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        e("m"),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("nominal_rate", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_nominal_rate_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        e("m"),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("time_to_multiple", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_time_to_multiple_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("annuity_pv", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_annuity_pv_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("annuity_fv", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_annuity_fv_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("growing_annuity_pv", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_growing_annuity_pv_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[3] as f32,
                            std_dev: s[3] as f32,
                        },
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("perpetuity", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_perpetuity_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("growing_perpetuity", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_growing_perpetuity_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("sinking_fund_payment", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_sinking_fund_payment_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[2] as f32,
                            std_dev: s[2] as f32,
                        },
                        wh(e),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("straight_line", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_straight_line_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        e("life"),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("declining_balance", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_declining_balance_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        e("life"),
                        e("period"),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("double_declining_balance", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_double_declining_balance_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        e("life"),
                        e("period"),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("sum_of_years_digits", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_sum_of_years_digits_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        e("life"),
                        e("period"),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("balance_after", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_balance_after_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        e("nper"),
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        e("k"),
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("total_interest", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_total_interest_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        e("nper"),
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        &raw mut o32,
                        dp,
                    )
                }
            }
            ("total_paid", true) => {
                // SAFETY: the output is valid for the call; detail is null or valid.
                unsafe {
                    rm_finite_math_total_paid_f32_u(
                        RmMeasuredF32 {
                            value: x[0] as f32,
                            std_dev: s[0] as f32,
                        },
                        e("nper"),
                        RmMeasuredF32 {
                            value: x[1] as f32,
                            std_dev: s[1] as f32,
                        },
                        &raw mut o32,
                        dp,
                    )
                }
            }
            _ => panic!("no row for {name}"),
        };
        let r = if ty32 {
            Res {
                status,
                value: f64::from(o32.value),
                sd: f64::from(o32.std_dev),
                note: o32.note,
                detail: d,
            }
        } else {
            Res {
                status,
                value: o64.value,
                sd: o64.std_dev,
                note: o64.note,
                detail: d,
            }
        };
        r
    }

    const NAMES: &[&str] = &[
        "fv",
        "pv",
        "pmt",
        "nper",
        "rate",
        "ipmt",
        "ppmt",
        "simple_interest",
        "compound_amount",
        "continuous_amount",
        "effective_rate",
        "nominal_rate",
        "time_to_multiple",
        "annuity_pv",
        "annuity_fv",
        "growing_annuity_pv",
        "perpetuity",
        "growing_perpetuity",
        "sinking_fund_payment",
        "straight_line",
        "declining_balance",
        "double_declining_balance",
        "sum_of_years_digits",
        "balance_after",
        "total_interest",
        "total_paid",
    ];

    fn rows() -> Vec<(String, Vec<f64>, Vec<f64>, String)> {
        let mut v = Vec::new();
        for line in read("../tests/data/uncertain_reference.tsv").lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if line.starts_with('#') || f.len() < 6 {
                continue;
            }
            v.push((f[0].to_string(), nums(f[2]), nums(f[3]), f[1].to_string()));
        }
        v
    }

    #[test]
    fn reference_replay_both_precisions() {
        let mut seen = std::collections::BTreeSet::new();
        for line in read("../tests/data/uncertain_reference.tsv").lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if line.starts_with('#') || f.len() < 6 {
                continue;
            }
            let (x, s, want_sd) = (nums(f[2]), nums(f[3]), f[5].parse::<f64>().unwrap());
            let e = extras_of(f[1]);
            for ty32 in [false, true] {
                let r = measured(f[0], ty32, &x, &s, &e, true);
                assert_eq!(r.status, 0, "{} {}", f[0], field_of(&r.detail));
                let p = plain(f[0], ty32, &x, &e).unwrap();
                assert_eq!(r.value.to_bits(), p.to_bits(), "{} f32={ty32}", f[0]);
                let tol = if ty32 { 1e-4 } else { 1e-9 };
                assert!(
                    close(r.sd, want_sd, tol),
                    "{} sd {} vs {}",
                    f[0],
                    r.sd,
                    want_sd
                );
                // Exact inputs give zero uncertainty and no note.
                let zero = vec![0.0; s.len()];
                let z = measured(f[0], ty32, &x, &zero, &e, false);
                assert_eq!((z.status, z.sd.to_bits(), z.note), (0, 0, 0), "{}", f[0]);
            }
            seen.insert(f[0].to_string());
        }
        assert!(seen.len() >= 14);
    }

    #[test]
    fn every_scope_function_has_both_forms_in_the_header() {
        let header = read("include/ricemath_finite_math_uncertain.h");
        let scope = read("../docs/uncertainty-scope.md");
        let mut count = 0;
        for line in scope
            .lines()
            .filter(|l| l.contains("_propagate`") && l.contains("in scope"))
        {
            let core = line.split('`').nth(1).unwrap().rsplit("::").next().unwrap();
            let base = core.trim_end_matches("_propagate");
            assert!(NAMES.contains(&base), "no row for {base}");
            for suffix in ["_u(", "_f32_u("] {
                let decl = format!(
                    "rm_finite_math_{base}{}",
                    if suffix == "_u(" { "_u(" } else { "_f32_u(" }
                );
                assert!(header.contains(&decl), "{decl} not declared");
            }
            count += 1;
        }
        assert_eq!(count, NAMES.len());
        let plain_header = read("include/ricemath_finite_math.h");
        assert!(
            !plain_header.contains("_u("),
            "the plain header stays unchanged"
        );
    }

    #[test]
    fn errors_leave_the_output_unchanged() {
        let e = |_k: &str| 0;
        let x = [1000.0, 0.05, 2.0];
        for ty32 in [false, true] {
            for (i, bad) in [(0, -1.0), (1, f64::INFINITY), (2, f64::NAN)] {
                let mut s = [1.0, 0.01, 0.1];
                s[i] = bad;
                let r = measured("simple_interest", ty32, &x, &s, &e, true);
                assert_eq!(
                    r.status,
                    RM_FINITE_INVALID_STD_DEV + 256 * i32::try_from(i + 1).unwrap()
                );
                assert_eq!(r.detail.code, r.status);
                assert_eq!(field_of(&r.detail), ["principal", "rate", "time"][i]);
                assert_eq!((r.value, r.sd, r.note), (SENTINEL, SENTINEL, -77));
            }
            // An invalid nominal value (a negative principal range is not an error; a bad count is).
            let r = measured("effective_rate", ty32, &[0.05], &[0.001], &|_| 0, true);
            assert_ne!(r.status, 0);
            assert_eq!((r.value, r.sd, r.note), (SENTINEL, SENTINEL, -77));
            let r = measured(
                "fv",
                ty32,
                &[0.05, 10.0, -100.0, 0.0],
                &[0.0; 4],
                &|_| 7,
                true,
            );
            assert_eq!(r.status, RM_FINITE_INVALID_INPUT + 256 * 5);
            assert_eq!((r.value, r.sd, r.note), (SENTINEL, SENTINEL, -77));
        }
        // A null output pointer is named.
        let m = |v: f64| RmMeasured {
            value: v,
            std_dev: 0.0,
        };
        // SAFETY: out is null on purpose; the call must report it.
        let st = unsafe {
            rm_finite_math_simple_interest_u(m(1.0), m(0.05), m(1.0), null_mut(), NULL_DETAIL)
        };
        assert_eq!(st, RM_FINITE_NULL_POINTER + 256 * 4);
    }

    #[test]
    fn warning_has_status_zero_and_input_note() {
        let e = |_k: &str| 0;
        for ty32 in [false, true] {
            let near = measured(
                "simple_interest",
                ty32,
                &[1000.0, 0.05, 0.1],
                &[1.0, 0.0, 0.1],
                &e,
                false,
            );
            let far = measured(
                "simple_interest",
                ty32,
                &[1000.0, 0.05, 0.1],
                &[1.0, 0.0, 0.0],
                &e,
                false,
            );
            assert_eq!(near.status, 0);
            assert_eq!(near.note & 255, RM_FINITE_NOTE_NEAR_LIMIT);
            assert_eq!((near.note >> 8) - 1, 2);
            assert_eq!(far.note, 0);
            assert_eq!(near.value.to_bits(), far.value.to_bits());
        }
    }

    #[test]
    fn four_threads_stay_isolated() {
        let rows = rows();
        let handles: Vec<_> = (0..4)
            .map(|t| {
                let rows = rows.clone();
                std::thread::spawn(move || {
                    for _ in 0..20 {
                        for (name, x, s, ex) in &rows {
                            let e = extras_of(ex);
                            let ty32 = t % 2 == 1;
                            let ok = measured(name, ty32, x, s, &e, true);
                            let p = plain(name, ty32, x, &e).unwrap();
                            assert_eq!((ok.status, ok.value.to_bits()), (0, p.to_bits()));
                            let mut bad = s.clone();
                            bad[0] = -1.0;
                            let r = measured(name, ty32, x, &bad, &e, true);
                            assert_eq!(r.status, RM_FINITE_INVALID_STD_DEV + 256);
                            assert!(r.value.to_bits() == SENTINEL.to_bits());
                        }
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
    }
}
