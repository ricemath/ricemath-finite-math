//! Number forms preserve exact integer inputs at the C boundary.
use ricemath_finite_math_capi::number_forms::*;
use std::process::Command;

#[test]
fn index_coverage_is_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let output = Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn consumers_skip_only_forms_with_a_plain_function() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let script = r#"
import importlib.util
from types import SimpleNamespace
spec = importlib.util.spec_from_file_location('fortran_gen', 'fortran/tools/gen.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
header = '\n'.join('int32_t rm_finite_' + name +
    '(double x, double *out, rm_finite_error_detail *detail);'
    for name in ('sample', 'sample_ratio', 'sample_i64', 'unknown_ratio', 'unknown_i64'))
module.HEADER = SimpleNamespace(read_text=lambda: header)
assert {name for name, _ in module.functions()} == {'sample', 'unknown_ratio', 'unknown_i64'}
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn rounded_forms_reject_lost_integer_and_zero_denominator() {
    let mut out = 123.0;
    let mut detail =
        ricemath_finite_math_capi::fault_of(&ricemath_finite_math::Error::Singular, &[]).detail();
    // SAFETY: both outputs are writable, aligned, and disjoint.
    // SAFETY: writable disjoint outputs; null is supported.
    let code = unsafe {
        rm_finite_simple_interest_i64(9_007_199_254_740_993, 1, 1, &raw mut out, &raw mut detail)
    };
    assert_eq!(code, 257);
    assert_eq!(detail.code, code);
    assert_eq!(out, 123.0);
    // SAFETY: writable disjoint outputs; null is supported.
    assert_eq!(
        // SAFETY: outputs are aligned, writable, and disjoint.
        unsafe {
            rm_finite_simple_interest_ratio(
                RmRatio { num: 1, den: 0 },
                RmRatio { num: 1, den: 1 },
                RmRatio { num: 1, den: 1 },
                &raw mut out,
                &raw mut detail,
            )
        },
        257
    );
    assert_eq!(out, 123.0);
}

#[test]
fn float_overflow_and_null_outputs_are_errors() {
    let mut out = 123.0_f32;
    // SAFETY: output is aligned and writable; null pointers are explicitly supported.
    // SAFETY: writable disjoint outputs; null is supported.
    let code = unsafe {
        ricemath_finite_math_capi::rm_finite_simple_interest_f32(
            f32::MAX,
            2.0,
            1.0,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 4);
    assert_eq!(out, 123.0);
    // SAFETY: writable disjoint outputs; null is supported.
    let code = unsafe {
        rm_finite_simple_interest_i64(1, 1, 1, core::ptr::null_mut(), core::ptr::null_mut())
    };
    assert_eq!(code, 6 + 256 * 4);
}
