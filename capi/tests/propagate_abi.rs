//! C `_propagate` exports: reference replay, coverage, correlation, pointers, warnings, threads.
#[cfg(test)]
mod abi {
    use core::ptr::{null, null_mut};
    use ricemath_finite_math_capi::propagate::*;
    use ricemath_finite_math_capi::*;
    use std::fs;
    use std::path::Path;

    const ROOT: &str = env!("CARGO_MANIFEST_DIR");
    const NULL_DETAIL: *mut RmFiniteErrorDetail = null_mut();

    fn read(path: &str) -> String {
        fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_default()
    }

    struct Res {
        status: i32,
        value: f64,
        sd: f64,
        note: i32,
        grad: Vec<f64>,
    }

    // One row per function: the plain call and the propagate call, both through the C ABI.
    macro_rules! table {
    ($x:ident, $e:ident; $( $name:literal => $plain:ident, $prop:ident, n = $n:literal,
        plain($($pa:expr),*), extras($($pe:expr),*) );+ $(;)?) => {
        const NAMES: &[&str] = &[$($name),+];
        fn plain_bits(name: &str, $x: &[f64], $e: &dyn Fn(&str) -> u32) -> Option<u64> {
            let mut out = 0.0_f64;
            let status = match name {
                $($name => {
 // SAFETY: x and out are valid for the call; detail is null.
 unsafe { $plain($($pa,)* &raw mut out, NULL_DETAIL) } },)+
                _ => return None,
            };
            (status == 0).then(|| out.to_bits())
        }
        fn call_propagate(name: &str, x: &[f64], s: &[f64], corr: *const f64, $e: &dyn Fn(&str) -> u32) -> Res {
            let (mut value, mut sd, mut note) = (-1.0, -1.0, -1);
            let mut grad = vec![f64::NAN; 4];
            let status = match name {
                $($name => {
                    let _ = $n;
                    // SAFETY: the arrays and outputs are valid for the call; detail is null.
                    unsafe { $prop(x.as_ptr(), s.as_ptr(), corr, $($pe,)* &raw mut value, &raw mut sd, &raw mut note, grad.as_mut_ptr(), NULL_DETAIL) }
                })+
                _ => panic!("no row for {name}"),
            };
            grad.truncate(x.len());
            Res { status, value, sd, note, grad }
        }
    };
}
    fn wh(e: &dyn Fn(&str) -> u32) -> i32 {
        i32::try_from(e("when")).unwrap()
    }
    table! {
        x, e;
        "simple_interest" => rm_finite_simple_interest, rm_finite_simple_interest_propagate, n = 3,
            plain(x[0], x[1], x[2]), extras();
        "compound_amount" => rm_finite_compound_amount, rm_finite_compound_amount_propagate, n = 3,
            plain(x[0], x[1], e("m"), x[2]), extras(e("m"));
        "continuous_amount" => rm_finite_continuous_amount, rm_finite_continuous_amount_propagate, n = 3,
            plain(x[0], x[1], x[2]), extras();
        "effective_rate" => rm_finite_effective_rate, rm_finite_effective_rate_propagate, n = 1,
            plain(x[0], e("m")), extras(e("m"));
        "nominal_rate" => rm_finite_nominal_rate, rm_finite_nominal_rate_propagate, n = 1,
            plain(x[0], e("m")), extras(e("m"));
        "time_to_multiple" => rm_finite_time_to_multiple, rm_finite_time_to_multiple_propagate, n = 2,
            plain(x[0], x[1]), extras();
        "fv" => rm_finite_fv, rm_finite_fv_propagate, n = 4,
            plain(x[0], x[1], x[2], x[3], wh(e)), extras(wh(e));
        "pv" => rm_finite_pv, rm_finite_pv_propagate, n = 4,
            plain(x[0], x[1], x[2], x[3], wh(e)), extras(wh(e));
        "pmt" => rm_finite_pmt, rm_finite_pmt_propagate, n = 4,
            plain(x[0], x[1], x[2], x[3], wh(e)), extras(wh(e));
        "nper" => rm_finite_nper, rm_finite_nper_propagate, n = 4,
            plain(x[0], x[1], x[2], x[3], wh(e)), extras(wh(e));
        "rate" => rm_finite_rate, rm_finite_rate_propagate, n = 4,
            plain(x[0], x[1], x[2], x[3], wh(e)), extras(wh(e));
        "ipmt" => rm_finite_ipmt, rm_finite_ipmt_propagate, n = 4,
            plain(x[0], e("per"), x[1], x[2], x[3], wh(e)), extras(e("per"), wh(e));
        "ppmt" => rm_finite_ppmt, rm_finite_ppmt_propagate, n = 4,
            plain(x[0], e("per"), x[1], x[2], x[3], wh(e)), extras(e("per"), wh(e));
        "annuity_pv" => rm_finite_annuity_pv, rm_finite_annuity_pv_propagate, n = 3,
            plain(x[0], x[1], x[2], wh(e)), extras(wh(e));
        "annuity_fv" => rm_finite_annuity_fv, rm_finite_annuity_fv_propagate, n = 3,
            plain(x[0], x[1], x[2], wh(e)), extras(wh(e));
        "growing_annuity_pv" => rm_finite_growing_annuity_pv, rm_finite_growing_annuity_pv_propagate, n = 4,
            plain(x[0], x[1], x[2], x[3]), extras();
        "perpetuity" => rm_finite_perpetuity, rm_finite_perpetuity_propagate, n = 2,
            plain(x[0], x[1], wh(e)), extras(wh(e));
        "growing_perpetuity" => rm_finite_growing_perpetuity, rm_finite_growing_perpetuity_propagate, n = 3,
            plain(x[0], x[1], x[2]), extras();
        "sinking_fund_payment" => rm_finite_sinking_fund_payment, rm_finite_sinking_fund_payment_propagate, n = 3,
            plain(x[0], x[1], x[2], wh(e)), extras(wh(e));
        "straight_line" => rm_finite_straight_line, rm_finite_straight_line_propagate, n = 2,
            plain(x[0], x[1], e("life")), extras(e("life"));
        "declining_balance" => rm_finite_declining_balance, rm_finite_declining_balance_propagate, n = 2,
            plain(x[0], x[1], e("life"), e("period")), extras(e("life"), e("period"));
        "double_declining_balance" => rm_finite_double_declining_balance, rm_finite_double_declining_balance_propagate, n = 2,
            plain(x[0], x[1], e("life"), e("period")), extras(e("life"), e("period"));
        "sum_of_years_digits" => rm_finite_sum_of_years_digits, rm_finite_sum_of_years_digits_propagate, n = 2,
            plain(x[0], x[1], e("life"), e("period")), extras(e("life"), e("period"));
        "balance_after" => rm_finite_balance_after, rm_finite_balance_after_propagate, n = 2,
            plain(x[0], e("nper"), x[1], e("k")), extras(e("nper"), e("k"));
        "total_interest" => rm_finite_total_interest, rm_finite_total_interest_propagate, n = 2,
            plain(x[0], e("nper"), x[1]), extras(e("nper"));
        "total_paid" => rm_finite_total_paid, rm_finite_total_paid_propagate, n = 2,
            plain(x[0], e("nper"), x[1]), extras(e("nper"));
    }

    fn nums(s: &str) -> Vec<f64> {
        s.split(',').map(|v| v.parse().unwrap()).collect()
    }
    fn extras_of(text: &str) -> impl Fn(&str) -> u32 + '_ {
        move |key| {
            text.split(',')
                .filter_map(|kv| kv.split_once('='))
                .find(|(k, _)| *k == key || (key == "m" && *k == "m"))
                .map_or(0, |(_, v)| v.parse().unwrap())
        }
    }
    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * b.abs().max(a.abs()) + 1e-12
    }

    #[test]
    fn reference_replay_and_coverage() {
        let mut seen = std::collections::BTreeSet::new();
        for line in read("../tests/data/uncertain_reference.tsv").lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if line.starts_with('#') || f.len() < 6 {
                continue;
            }
            let (x, s, g, want_sd) = (
                nums(f[2]),
                nums(f[3]),
                nums(f[4]),
                f[5].parse::<f64>().unwrap(),
            );
            let e = extras_of(f[1]);
            let r = call_propagate(f[0], &x, &s, null(), &e);
            assert_eq!(r.status, 0, "{}", f[0]);
            assert_eq!(
                Some(r.value.to_bits()),
                plain_bits(f[0], &x, &e),
                "{}",
                f[0]
            );
            assert!(close(r.sd, want_sd), "{} sd {} vs {}", f[0], r.sd, want_sd);
            for (a, b) in r.grad.iter().zip(&g) {
                assert!(close(*a, *b), "{} grad {a} vs {b}", f[0]);
            }
            seen.insert(f[0].to_string());
        }
        assert!(seen.len() >= 14);
        let header = read("include/ricemath_finite_math_uncertain.h");
        let scope = read("../docs/uncertainty-scope.md");
        let mut count = 0;
        for line in scope
            .lines()
            .filter(|l| l.contains("_propagate`") && l.contains("in scope"))
        {
            let core = line.split('`').nth(1).unwrap().rsplit("::").next().unwrap();
            let base = core.trim_end_matches("_propagate");
            assert!(NAMES.contains(&base), "no export row for {base}");
            for suffix in ["", "_f32"] {
                let decl = format!("rm_finite_{base}_propagate{suffix}(");
                assert!(header.contains(&decl), "{decl} not declared");
            }
            count += 1;
        }
        assert_eq!(count, NAMES.len());
    }

    #[test]
    fn correlation_exact_and_optional_pointers() {
        let (x, s) = ([0.05, 120.0, -100.0, 1000.0], [0.004, 5.0, 2.0, 0.0]);
        let e = |_k: &str| 0;
        let base = call_propagate("fv", &x, &s, null(), &e);
        let ident: Vec<f64> = (0..16)
            .map(|i| f64::from(u8::from(i / 4 == i % 4)))
            .collect();
        let same = call_propagate("fv", &x, &s, ident.as_ptr(), &e);
        assert_eq!(base.sd.to_bits(), same.sd.to_bits());
        let mut r = ident.clone();
        for (i, j, v) in [(0, 1, 0.3), (1, 0, 0.3), (0, 2, -0.5), (2, 0, -0.5)] {
            r[i * 4 + j] = v;
        }
        let c = call_propagate("fv", &x, &s, r.as_ptr(), &e);
        assert_eq!(c.status, 0);
        let mut var = 0.0_f64;
        for i in 0..4 {
            for j in 0..4 {
                var += c.grad[i] * c.grad[j] * s[i] * s[j] * r[i * 4 + j];
            }
        }
        assert!(close(c.sd, var.sqrt()));
        let ex = call_propagate("fv", &x, &[0.0; 4], null(), &e);
        assert_eq!((ex.status, ex.sd), (0, 0.0));
        assert!(ex.grad.iter().all(|g| g.is_finite() && *g != 0.0));
        // A matrix that is not symmetric is an error and writes nothing.
        r[1] = 0.9;
        let bad = call_propagate("fv", &x, &s, r.as_ptr(), &e);
        assert_eq!(bad.status & 255, RM_FINITE_INVALID_INPUT);
        assert_eq!((bad.value, bad.note), (-1.0, -1));
    }

    #[test]
    fn null_pointers_and_input_errors_keep_results() {
        let (x, s) = ([1000.0, 0.05, 2.0], [1.0, 0.0, 0.0]);
        let (mut v, mut d, mut n, mut g) = (7.0, 8.0, 9, [6.0; 3]);
        let mut det = core::mem::MaybeUninit::<RmFiniteErrorDetail>::uninit();
        // SAFETY: all pointers are valid or null as the interface allows.
        let ok = unsafe {
            rm_finite_simple_interest_propagate(
                x.as_ptr(),
                s.as_ptr(),
                null(),
                &raw mut v,
                &raw mut d,
                &raw mut n,
                null_mut(),
                det.as_mut_ptr(),
            )
        };
        assert_eq!(ok, 0);
        // SAFETY: a call with a non-null detail always writes it.
        let written = unsafe { det.assume_init() };
        assert_eq!(written.code, 0);
        let gp = g.as_mut_ptr();
        // SAFETY: the pointers are valid or null as the interface allows.
        let call = |xp: *const f64,
                    sp: *const f64,
                    ov: *mut f64,
                    od: *mut f64,
                    on: *mut i32,
                    det: *mut RmFiniteErrorDetail| unsafe {
            rm_finite_simple_interest_propagate(xp, sp, null(), ov, od, on, gp, det)
        };
        let (pv, pd, pn) = (
            core::ptr::from_mut(&mut v),
            core::ptr::from_mut(&mut d),
            core::ptr::from_mut(&mut n),
        );
        let (before_v, before_d, before_n) = (v, d, n);
        let codes = [
            call(null(), s.as_ptr(), pv, pd, pn, null_mut()),
            call(x.as_ptr(), null(), pv, pd, pn, null_mut()),
            call(x.as_ptr(), s.as_ptr(), null_mut(), pd, pn, null_mut()),
            call(x.as_ptr(), s.as_ptr(), pv, null_mut(), pn, null_mut()),
            call(x.as_ptr(), s.as_ptr(), pv, pd, null_mut(), null_mut()),
        ];
        for (i, code) in codes.iter().enumerate() {
            let pos = [0, 1, 3, 4, 5][i];
            assert_eq!(*code, RM_FINITE_NULL_POINTER + 256 * (pos + 1));
        }
        assert_eq!((v, d, n, g), (before_v, before_d, before_n, [6.0; 3]));
        let mut det = core::mem::MaybeUninit::<RmFiniteErrorDetail>::uninit();
        let bad_sd = [1.0, -1.0, 0.0];
        let c = call(x.as_ptr(), bad_sd.as_ptr(), pv, pd, pn, det.as_mut_ptr());
        assert_eq!(c, RM_FINITE_INVALID_STD_DEV + 256 * 2);
        // SAFETY: a call with a non-null detail always writes it.
        let written = unsafe { det.assume_init() };
        assert_eq!(written.code, c);
        let nan_x = [1000.0, f64::NAN, 2.0];
        assert_eq!(
            call(nan_x.as_ptr(), s.as_ptr(), pv, pd, pn, null_mut()) & 255,
            RM_FINITE_INVALID_INPUT
        );
        assert_eq!((v, d, n), (before_v, before_d, before_n));
    }

    #[test]
    fn near_limit_and_unavailable() {
        let e = |_: &str| 0;
        let w = call_propagate(
            "simple_interest",
            &[1000.0, 0.05, 0.1],
            &[1.0, 0.0, 0.1],
            null(),
            &e,
        );
        assert_eq!((w.status, w.note), (0, RM_FINITE_NOTE_NEAR_LIMIT + 256 * 3));
        let out = call_propagate(
            "simple_interest",
            &[1000.0, 0.05, -1.0],
            &[1.0, 0.0, 0.1],
            null(),
            &e,
        );
        assert_eq!(out.status & 255, RM_FINITE_INVALID_INPUT);
        assert_eq!(out.value, -1.0);
        // Salvage 0 with an uncertain salvage has an infinite slope: no output remains.
        let life5 = |k: &str| if k == "life" { 5 } else { 2 };
        let lost = call_propagate(
            "declining_balance",
            &[1000.0, 0.0],
            &[1.0, 1.0],
            null(),
            &life5,
        );
        assert_eq!(lost.status & 255, RM_FINITE_NO_VALUE);
        assert_eq!((lost.value, lost.sd, lost.note), (-1.0, -1.0, -1));
    }

    #[test]
    fn seams_report_near_limit_through_the_c_entry_point() {
        // Seam probe: cost 1000, life 5, period 3 has its book-value seam near salvage 216.
        let e = |k: &str| if k == "life" { 5 } else { 3 };
        let seam = call_propagate(
            "double_declining_balance",
            &[1000.0, 216.0],
            &[10.0, 8.0],
            null(),
            &e,
        );
        assert_eq!(seam.status, 0);
        assert_eq!(seam.note & 255, RM_FINITE_NOTE_NEAR_LIMIT);
        // The seam value is never below the root sum of squares of the two side gradients.
        assert!(seam.sd.is_finite() && seam.sd >= 8.77, "{}", seam.sd);
        let far = call_propagate(
            "double_declining_balance",
            &[1000.0, 100.0],
            &[10.0, 8.0],
            null(),
            &e,
        );
        assert_eq!((far.status, far.note), (0, 0));
        assert!(close(far.sd, 1.44));
    }

    #[test]
    fn four_threads_do_not_interfere() {
        let handles: Vec<_> = (0..4)
            .map(|t| {
                std::thread::spawn(move || {
                    let e = |_: &str| 0;
                    let x = [1000.0 + f64::from(t), 0.05, 2.0];
                    let want = call_propagate("simple_interest", &x, &[1.0, 0.0, 0.0], null(), &e);
                    for _ in 0..2000 {
                        let r = call_propagate("simple_interest", &x, &[1.0, 0.0, 0.0], null(), &e);
                        assert_eq!(
                            (r.value.to_bits(), r.sd.to_bits()),
                            (want.value.to_bits(), want.sd.to_bits())
                        );
                        let bad =
                            call_propagate("simple_interest", &x, &[-1.0, 0.0, 0.0], null(), &e);
                        assert_eq!(bad.status, RM_FINITE_INVALID_STD_DEV + 256);
                    }
                    assert_eq!(want.value, x[0] * 0.05 * 2.0);
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
    }
}
