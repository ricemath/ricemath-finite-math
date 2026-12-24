//! C `_u` exports: reference replay, plain parity, errors, warnings, threads, header coverage.
//! The dispatch table below is written by a generator from `capi/src/measured.rs`; the numbers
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
    // Round to single precision through the text form: the same value as a cast.
    fn f(v: f64) -> f32 {
        v.to_string().parse().unwrap_or(0.0)
    }
    fn m(v: f64, s: f64) -> RmMeasured {
        RmMeasured {
            value: v,
            std_dev: s,
        }
    }
    fn m32(v: f64, s: f64) -> RmMeasuredF32 {
        RmMeasuredF32 {
            value: f(v),
            std_dev: f(s),
        }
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

    /// The result of one call: status, value, `std_dev`, note and detail.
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
            .map(|c| char::from(c.to_le_bytes()[0]))
            .collect()
    }

    macro_rules! table {
    ($x:ident, $s:ident, $e:ident, $o64:ident, $o32:ident, $dp:ident;
     $($name:literal => $p:ident, $p32:ident, $u:ident, $u32:ident,
        plain($($pa:expr),*), plain32($($pa32:expr),*), meas($($ma:expr),*), meas32($($ma32:expr),*));+ $(;)?) => {
        const NAMES: &[&str] = &[$($name),+];
        /// Plain call; the value as f64 (single precision widened) when the status is 0.
        fn plain(name: &str, ty32: bool, $x: &[f64], $e: &dyn Fn(&str) -> u32) -> Option<f64> {
            let (mut $o64, mut $o32) = (0.0_f64, 0.0_f32);
            let status = match (name, ty32) {
                $(($name, false) => {
                    // SAFETY: the output is valid for the call; detail is null.
                    unsafe { $p($($pa,)* &raw mut $o64, NULL_DETAIL) }
                }
                ($name, true) => {
                    // SAFETY: the output is valid for the call; detail is null.
                    unsafe { $p32($($pa32,)* &raw mut $o32, NULL_DETAIL) }
                })+
                _ => return None,
            };
            (status == 0).then(|| if ty32 { f64::from($o32) } else { $o64 })
        }
        /// Measured call; the output memory starts as the sentinel.
        fn measured(name: &str, ty32: bool, $x: &[f64], $s: &[f64], $e: &dyn Fn(&str) -> u32, detail: bool) -> Res {
            let mut d = blank();
            let $dp: *mut RmFiniteErrorDetail = if detail { &raw mut d } else { NULL_DETAIL };
            let mut $o64 = RmMeasuredOut { value: SENTINEL, std_dev: SENTINEL, note: -77 };
            let mut $o32 = RmMeasuredOutF32 { value: f(SENTINEL), std_dev: f(SENTINEL), note: -77 };
            let status = match (name, ty32) {
                $(($name, false) => {
                    // SAFETY: the output is valid for the call; detail is null or valid.
                    unsafe { $u($($ma,)* &raw mut $o64, $dp) }
                }
                ($name, true) => {
                    // SAFETY: the output is valid for the call; detail is null or valid.
                    unsafe { $u32($($ma32,)* &raw mut $o32, $dp) }
                })+
                _ => panic!("no row for {name}"),
            };
            if ty32 {
                Res { status, value: f64::from($o32.value), sd: f64::from($o32.std_dev), note: $o32.note, detail: d }
            } else {
                Res { status, value: $o64.value, sd: $o64.std_dev, note: $o64.note, detail: d }
            }
        }
    };
}
    table! {
        x, s, e, o64, o32, dp;
        "fv" => rm_finite_fv, rm_finite_fv_f32, rm_finite_math_fv_u, rm_finite_math_fv_f32_u,
            plain(x[0], x[1], x[2], x[3], wh(e)), plain32(f(x[0]), f(x[1]), f(x[2]), f(x[3]), wh(e)), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2]), m(x[3], s[3]), wh(e)), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]), m32(x[3], s[3]), wh(e));
        "pv" => rm_finite_pv, rm_finite_pv_f32, rm_finite_math_pv_u, rm_finite_math_pv_f32_u,
            plain(x[0], x[1], x[2], x[3], wh(e)), plain32(f(x[0]), f(x[1]), f(x[2]), f(x[3]), wh(e)), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2]), m(x[3], s[3]), wh(e)), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]), m32(x[3], s[3]), wh(e));
        "pmt" => rm_finite_pmt, rm_finite_pmt_f32, rm_finite_math_pmt_u, rm_finite_math_pmt_f32_u,
            plain(x[0], x[1], x[2], x[3], wh(e)), plain32(f(x[0]), f(x[1]), f(x[2]), f(x[3]), wh(e)), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2]), m(x[3], s[3]), wh(e)), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]), m32(x[3], s[3]), wh(e));
        "nper" => rm_finite_nper, rm_finite_nper_f32, rm_finite_math_nper_u, rm_finite_math_nper_f32_u,
            plain(x[0], x[1], x[2], x[3], wh(e)), plain32(f(x[0]), f(x[1]), f(x[2]), f(x[3]), wh(e)), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2]), m(x[3], s[3]), wh(e)), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]), m32(x[3], s[3]), wh(e));
        "rate" => rm_finite_rate, rm_finite_rate_f32, rm_finite_math_rate_u, rm_finite_math_rate_f32_u,
            plain(x[0], x[1], x[2], x[3], wh(e)), plain32(f(x[0]), f(x[1]), f(x[2]), f(x[3]), wh(e)), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2]), m(x[3], s[3]), wh(e)), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]), m32(x[3], s[3]), wh(e));
        "ipmt" => rm_finite_ipmt, rm_finite_ipmt_f32, rm_finite_math_ipmt_u, rm_finite_math_ipmt_f32_u,
            plain(x[0], e("per"), x[1], x[2], x[3], wh(e)), plain32(f(x[0]), e("per"), f(x[1]), f(x[2]), f(x[3]), wh(e)), meas(m(x[0], s[0]), e("per"), m(x[1], s[1]), m(x[2], s[2]), m(x[3], s[3]), wh(e)), meas32(m32(x[0], s[0]), e("per"), m32(x[1], s[1]), m32(x[2], s[2]), m32(x[3], s[3]), wh(e));
        "ppmt" => rm_finite_ppmt, rm_finite_ppmt_f32, rm_finite_math_ppmt_u, rm_finite_math_ppmt_f32_u,
            plain(x[0], e("per"), x[1], x[2], x[3], wh(e)), plain32(f(x[0]), e("per"), f(x[1]), f(x[2]), f(x[3]), wh(e)), meas(m(x[0], s[0]), e("per"), m(x[1], s[1]), m(x[2], s[2]), m(x[3], s[3]), wh(e)), meas32(m32(x[0], s[0]), e("per"), m32(x[1], s[1]), m32(x[2], s[2]), m32(x[3], s[3]), wh(e));
        "simple_interest" => rm_finite_simple_interest, rm_finite_simple_interest_f32, rm_finite_math_simple_interest_u, rm_finite_math_simple_interest_f32_u,
            plain(x[0], x[1], x[2]), plain32(f(x[0]), f(x[1]), f(x[2])), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2])), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]));
        "compound_amount" => rm_finite_compound_amount, rm_finite_compound_amount_f32, rm_finite_math_compound_amount_u, rm_finite_math_compound_amount_f32_u,
            plain(x[0], x[1], e("m"), x[2]), plain32(f(x[0]), f(x[1]), e("m"), f(x[2])), meas(m(x[0], s[0]), m(x[1], s[1]), e("m"), m(x[2], s[2])), meas32(m32(x[0], s[0]), m32(x[1], s[1]), e("m"), m32(x[2], s[2]));
        "continuous_amount" => rm_finite_continuous_amount, rm_finite_continuous_amount_f32, rm_finite_math_continuous_amount_u, rm_finite_math_continuous_amount_f32_u,
            plain(x[0], x[1], x[2]), plain32(f(x[0]), f(x[1]), f(x[2])), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2])), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]));
        "effective_rate" => rm_finite_effective_rate, rm_finite_effective_rate_f32, rm_finite_math_effective_rate_u, rm_finite_math_effective_rate_f32_u,
            plain(x[0], e("m")), plain32(f(x[0]), e("m")), meas(m(x[0], s[0]), e("m")), meas32(m32(x[0], s[0]), e("m"));
        "nominal_rate" => rm_finite_nominal_rate, rm_finite_nominal_rate_f32, rm_finite_math_nominal_rate_u, rm_finite_math_nominal_rate_f32_u,
            plain(x[0], e("m")), plain32(f(x[0]), e("m")), meas(m(x[0], s[0]), e("m")), meas32(m32(x[0], s[0]), e("m"));
        "time_to_multiple" => rm_finite_time_to_multiple, rm_finite_time_to_multiple_f32, rm_finite_math_time_to_multiple_u, rm_finite_math_time_to_multiple_f32_u,
            plain(x[0], x[1]), plain32(f(x[0]), f(x[1])), meas(m(x[0], s[0]), m(x[1], s[1])), meas32(m32(x[0], s[0]), m32(x[1], s[1]));
        "annuity_pv" => rm_finite_annuity_pv, rm_finite_annuity_pv_f32, rm_finite_math_annuity_pv_u, rm_finite_math_annuity_pv_f32_u,
            plain(x[0], x[1], x[2], wh(e)), plain32(f(x[0]), f(x[1]), f(x[2]), wh(e)), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2]), wh(e)), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]), wh(e));
        "annuity_fv" => rm_finite_annuity_fv, rm_finite_annuity_fv_f32, rm_finite_math_annuity_fv_u, rm_finite_math_annuity_fv_f32_u,
            plain(x[0], x[1], x[2], wh(e)), plain32(f(x[0]), f(x[1]), f(x[2]), wh(e)), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2]), wh(e)), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]), wh(e));
        "growing_annuity_pv" => rm_finite_growing_annuity_pv, rm_finite_growing_annuity_pv_f32, rm_finite_math_growing_annuity_pv_u, rm_finite_math_growing_annuity_pv_f32_u,
            plain(x[0], x[1], x[2], x[3]), plain32(f(x[0]), f(x[1]), f(x[2]), f(x[3])), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2]), m(x[3], s[3])), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]), m32(x[3], s[3]));
        "perpetuity" => rm_finite_perpetuity, rm_finite_perpetuity_f32, rm_finite_math_perpetuity_u, rm_finite_math_perpetuity_f32_u,
            plain(x[0], x[1], wh(e)), plain32(f(x[0]), f(x[1]), wh(e)), meas(m(x[0], s[0]), m(x[1], s[1]), wh(e)), meas32(m32(x[0], s[0]), m32(x[1], s[1]), wh(e));
        "growing_perpetuity" => rm_finite_growing_perpetuity, rm_finite_growing_perpetuity_f32, rm_finite_math_growing_perpetuity_u, rm_finite_math_growing_perpetuity_f32_u,
            plain(x[0], x[1], x[2]), plain32(f(x[0]), f(x[1]), f(x[2])), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2])), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]));
        "sinking_fund_payment" => rm_finite_sinking_fund_payment, rm_finite_sinking_fund_payment_f32, rm_finite_math_sinking_fund_payment_u, rm_finite_math_sinking_fund_payment_f32_u,
            plain(x[0], x[1], x[2], wh(e)), plain32(f(x[0]), f(x[1]), f(x[2]), wh(e)), meas(m(x[0], s[0]), m(x[1], s[1]), m(x[2], s[2]), wh(e)), meas32(m32(x[0], s[0]), m32(x[1], s[1]), m32(x[2], s[2]), wh(e));
        "straight_line" => rm_finite_straight_line, rm_finite_straight_line_f32, rm_finite_math_straight_line_u, rm_finite_math_straight_line_f32_u,
            plain(x[0], x[1], e("life")), plain32(f(x[0]), f(x[1]), e("life")), meas(m(x[0], s[0]), m(x[1], s[1]), e("life")), meas32(m32(x[0], s[0]), m32(x[1], s[1]), e("life"));
        "declining_balance" => rm_finite_declining_balance, rm_finite_declining_balance_f32, rm_finite_math_declining_balance_u, rm_finite_math_declining_balance_f32_u,
            plain(x[0], x[1], e("life"), e("period")), plain32(f(x[0]), f(x[1]), e("life"), e("period")), meas(m(x[0], s[0]), m(x[1], s[1]), e("life"), e("period")), meas32(m32(x[0], s[0]), m32(x[1], s[1]), e("life"), e("period"));
        "double_declining_balance" => rm_finite_double_declining_balance, rm_finite_double_declining_balance_f32, rm_finite_math_double_declining_balance_u, rm_finite_math_double_declining_balance_f32_u,
            plain(x[0], x[1], e("life"), e("period")), plain32(f(x[0]), f(x[1]), e("life"), e("period")), meas(m(x[0], s[0]), m(x[1], s[1]), e("life"), e("period")), meas32(m32(x[0], s[0]), m32(x[1], s[1]), e("life"), e("period"));
        "sum_of_years_digits" => rm_finite_sum_of_years_digits, rm_finite_sum_of_years_digits_f32, rm_finite_math_sum_of_years_digits_u, rm_finite_math_sum_of_years_digits_f32_u,
            plain(x[0], x[1], e("life"), e("period")), plain32(f(x[0]), f(x[1]), e("life"), e("period")), meas(m(x[0], s[0]), m(x[1], s[1]), e("life"), e("period")), meas32(m32(x[0], s[0]), m32(x[1], s[1]), e("life"), e("period"));
        "balance_after" => rm_finite_balance_after, rm_finite_balance_after_f32, rm_finite_math_balance_after_u, rm_finite_math_balance_after_f32_u,
            plain(x[0], e("nper"), x[1], e("k")), plain32(f(x[0]), e("nper"), f(x[1]), e("k")), meas(m(x[0], s[0]), e("nper"), m(x[1], s[1]), e("k")), meas32(m32(x[0], s[0]), e("nper"), m32(x[1], s[1]), e("k"));
        "total_interest" => rm_finite_total_interest, rm_finite_total_interest_f32, rm_finite_math_total_interest_u, rm_finite_math_total_interest_f32_u,
            plain(x[0], e("nper"), x[1]), plain32(f(x[0]), e("nper"), f(x[1])), meas(m(x[0], s[0]), e("nper"), m(x[1], s[1])), meas32(m32(x[0], s[0]), e("nper"), m32(x[1], s[1]));
        "total_paid" => rm_finite_total_paid, rm_finite_total_paid_f32, rm_finite_math_total_paid_u, rm_finite_math_total_paid_f32_u,
            plain(x[0], e("nper"), x[1]), plain32(f(x[0]), e("nper"), f(x[1])), meas(m(x[0], s[0]), e("nper"), m(x[1], s[1])), meas32(m32(x[0], s[0]), e("nper"), m32(x[1], s[1]));
    }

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
        for (name, x, s, ex) in rows() {
            let want_sd = read("../tests/data/uncertain_reference.tsv")
                .lines()
                .filter(|l| {
                    l.starts_with(&name) && l.split('\t').nth(2).is_some_and(|v| nums(v) == x)
                })
                .find_map(|l| l.split('\t').nth(5).and_then(|v| v.parse::<f64>().ok()))
                .unwrap();
            let e = extras_of(&ex);
            for ty32 in [false, true] {
                let r = measured(&name, ty32, &x, &s, &e, true);
                assert_eq!(r.status, 0, "{name} {}", field_of(&r.detail));
                let p = plain(&name, ty32, &x, &e).unwrap();
                assert_eq!(r.value.to_bits(), p.to_bits(), "{name} f32={ty32}");
                let tol = if ty32 { 1e-4 } else { 1e-9 };
                assert!(close(r.sd, want_sd, tol), "{name} sd {} vs {want_sd}", r.sd);
                // Exact inputs give zero uncertainty and no note.
                let zero = vec![0.0; s.len()];
                let z = measured(&name, ty32, &x, &zero, &e, false);
                assert_eq!((z.status, z.sd.to_bits(), z.note), (0, 0, 0), "{name}");
            }
            seen.insert(name);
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
            for decl in [
                format!("rm_finite_math_{base}_u("),
                format!("rm_finite_math_{base}_f32_u("),
            ] {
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
            for (i, bad) in [(0_usize, -1.0), (1, f64::INFINITY), (2, f64::NAN)] {
                let mut s = [1.0, 0.01, 0.1];
                s[i] = bad;
                let r = measured("simple_interest", ty32, &x, &s, &e, true);
                assert_eq!(
                    r.status,
                    RM_FINITE_INVALID_STD_DEV + 256 * i32::try_from(i + 1).unwrap()
                );
                assert_eq!(r.detail.code, r.status);
                assert_eq!(field_of(&r.detail), ["principal", "rate", "time"][i]);
                assert_eq!((r.note, r.value.to_bits()), (-77, SENTINEL.to_bits()));
                assert_eq!(r.sd.to_bits(), SENTINEL.to_bits());
            }
            // Invalid nominal value: zero periods per year.
            let r = measured("effective_rate", ty32, &[0.05], &[0.001], &|_| 0, true);
            assert_ne!(r.status, 0);
            assert_eq!((r.note, r.value.to_bits()), (-77, SENTINEL.to_bits()));
            // Invalid payment timing code.
            let r = measured(
                "fv",
                ty32,
                &[0.05, 10.0, -100.0, 0.0],
                &[0.0; 4],
                &|_| 7,
                true,
            );
            assert_eq!(r.status, RM_FINITE_INVALID_INPUT + 256 * 5);
            assert_eq!((r.note, r.value.to_bits()), (-77, SENTINEL.to_bits()));
        }
        // A null output pointer is named.
        let z = |v: f64| RmMeasured {
            value: v,
            std_dev: 0.0,
        };
        // SAFETY: out is null on purpose; the call must report it.
        let st = unsafe {
            rm_finite_math_simple_interest_u(z(1.0), z(0.05), z(1.0), null_mut(), NULL_DETAIL)
        };
        assert_eq!(st, RM_FINITE_NULL_POINTER + 256 * 4);
    }

    #[test]
    fn warning_has_status_zero_and_input_note() {
        let e = |_k: &str| 0;
        for ty32 in [false, true] {
            let x = [1000.0, 0.05, 0.1];
            let near = measured("simple_interest", ty32, &x, &[1.0, 0.0, 0.1], &e, false);
            let far = measured("simple_interest", ty32, &x, &[1.0, 0.0, 0.0], &e, false);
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
                            assert_eq!(r.value.to_bits(), SENTINEL.to_bits());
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
