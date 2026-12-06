//! Tests that kill mutants of `batch`, `payment_parts` and the `simd` dispatch.
//! The equivalent mutants of this row are listed in `docs/mutants/5-src-mod-solver.md`.

use ricemath_finite_math::batch::{BatchError, simple_interest_batch, straight_line_batch};
use ricemath_finite_math::{Error, When, ipmt, pmt, ppmt};

#[test]
fn batch_error_display_names_the_slice_and_both_lengths() {
    // Given an input one lane longer than the output, when the batch runs,
    // then the error prints the name, the found length and the expected length.
    let mut out = [Ok(0.0_f64)];
    let err = simple_interest_batch(&[1.0], &[0.1, 0.2], &[1.0], &mut out);
    assert_eq!(
        err,
        Err(BatchError::LengthMismatch {
            name: "rate",
            expected: 1,
            found: 2
        })
    );
    let text = match err {
        Err(e) => e.to_string(),
        Ok(()) => String::new(),
    };
    assert_eq!(text, "slice rate has length 2, expected 1");
}

#[test]
fn straight_line_batch_accepts_salvage_equal_to_cost() {
    // Given salvage exactly equal to cost, when depreciated, then the lane is Ok(0);
    // one ulp more salvage is rejected.
    let mut out = [Ok(1.0_f64), Ok(1.0)];
    let above = 100.0_f64.next_up();
    let r = straight_line_batch(&[100.0, 100.0], &[100.0, above], &[5, 5], &mut out);
    assert_eq!(r, Ok(()));
    assert_eq!(out[0], Ok(0.0));
    assert_eq!(
        out[1],
        Err(Error::InvalidInput {
            name: "salvage",
            reason: "must not exceed cost"
        })
    );
}

#[test]
fn ppmt_negative_exact_rate_grows_by_one_plus_rate_each_period() {
    // Given rate -0.5 (1 + rate is exact), when the principal parts of periods 2 to 4 are
    // computed, then each part is (1 + rate) times the one before, and pmt = ipmt + ppmt.
    let (rate, nper, pv) = (-0.5_f64, 4.0_f64, 1000.0_f64);
    let mut parts = [0.0_f64; 3];
    for (slot, per) in parts.iter_mut().zip(2_u32..) {
        *slot = ppmt(rate, per, nper, pv, 0.0, When::End).unwrap_or(f64::NAN);
        let whole = pmt(rate, nper, pv, 0.0, When::End).unwrap_or(f64::NAN);
        let interest = ipmt(rate, per, nper, pv, 0.0, When::End).unwrap_or(f64::NAN);
        assert!(
            (whole - interest - *slot).abs() <= 1e-12 * whole.abs(),
            "{per}"
        );
    }
    for pair in parts.windows(2) {
        assert!((pair[1] / pair[0] - 0.5).abs() <= 1e-12, "{pair:?}");
    }
}

#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
mod kernel_probe {
    use super::simple_interest_batch;
    use ricemath_finite_math::batch::batch_kernel;
    use ricemath_finite_math::simple_interest;

    const VAR: &str = "RICEMATH_FINITE_MATH_BATCH_KERNEL";
    const PROBE: &str = "MUTANTS_5_KERNEL_PROBE";

    #[test]
    fn kernel_probe_child() {
        // Runs only inside the child process started by the test below.
        if std::env::var(PROBE).is_err() {
            return;
        }
        let scalar = std::env::var(VAR).as_deref() == Ok("scalar");
        let hardware =
            std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
        let expected = if !scalar && hardware {
            "x86-64-v3 avx2"
        } else {
            "scalar"
        };
        assert_eq!(batch_kernel(), expected);
        let (mut p, mut r, mut t) = ([0.0_f64; 40], [0.0_f64; 40], [0.0_f64; 40]);
        for (k, ((p, r), t)) in p.iter_mut().zip(&mut r).zip(&mut t).enumerate() {
            let k = f64::from(u32::try_from(k).unwrap_or(0));
            (*p, *r, *t) = (100.0 + k * 1.5, 0.01 * (k + 1.0), 1.0 + k * 0.25);
        }
        let mut out = [Ok(0.0_f64); 40];
        assert_eq!(simple_interest_batch(&p, &r, &t, &mut out), Ok(()));
        let lanes = out.iter().zip(&p).zip(&r).zip(&t);
        for (((lane, &p), &r), &t) in lanes {
            let one = simple_interest(p, r, t);
            assert_eq!(lane.map(f64::to_bits), one.map(f64::to_bits));
        }
    }

    #[test]
    fn kernel_choice_follows_the_environment_variable() {
        // Given the variable unset, set to `scalar` and set to another value, when a fresh
        // process picks its kernel, then only `scalar` forces the scalar kernel.
        let exe = match std::env::current_exe() {
            Ok(path) => path,
            Err(e) => panic!("cannot find the test binary: {e}"),
        };
        for value in [None, Some("scalar"), Some("avx2")] {
            let mut cmd = std::process::Command::new(&exe);
            cmd.args(["kernel_probe::kernel_probe_child", "--exact", "--nocapture"])
                .env(PROBE, "1")
                .env_remove(VAR);
            if let Some(v) = value {
                cmd.env(VAR, v);
            }
            let output = match cmd.output() {
                Ok(o) => o,
                Err(e) => panic!("cannot start the child test process: {e}"),
            };
            let text = String::from_utf8_lossy(&output.stdout).into_owned();
            assert!(output.status.success(), "{value:?}: {text}");
            assert!(text.contains("1 passed"), "{value:?}: {text}");
        }
    }
}
