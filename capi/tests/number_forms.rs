//! Number forms preserve exact integer inputs at the C boundary.
use ricemath_finite_math_capi::{RmFiniteErrorDetail, number_forms::*};
use std::process::Command;

#[test]
fn index_coverage_is_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let output = Command::new("python3").args(["-I", "tools/gen_c_number_forms.py", "--check"]).current_dir(root).output().unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}

#[test]
fn rounded_forms_reject_lost_integer_and_zero_denominator() {
    let mut out = 123.0;
    let mut detail = RmFiniteErrorDetail::default();
    // SAFETY: both outputs are writable, aligned, and disjoint.
    unsafe {
        let code = rm_finite_simple_interest_i64(9_007_199_254_740_993, 1, 1, &mut out, &mut detail);
        assert_eq!(code, 257);
        assert_eq!(detail.code, code);
        assert_eq!(out, 123.0);
        assert_eq!(rm_finite_simple_interest_ratio(RmRatio { num: 1, den: 0 }, RmRatio { num: 1, den: 1 }, RmRatio { num: 1, den: 1 }, &mut out, &mut detail), 257);
        assert_eq!(out, 123.0);
    }
}
