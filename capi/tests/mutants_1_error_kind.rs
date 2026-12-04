//! Tests for the error-kind helpers of the C library.
use ricemath_finite_math_capi::{
    rm_finite_error_kind, rm_finite_error_kind_name, rm_finite_status_name,
};
use std::ffi::CStr;

fn name(p: *const std::os::raw::c_char) -> String {
    // SAFETY: the library returns a static, nul-terminated string.
    unsafe { CStr::from_ptr(p) }.to_str().unwrap().to_owned()
}

#[test]
fn kind_is_low_byte_of_code() {
    for kind in 0..=255i32 {
        assert_eq!(rm_finite_error_kind(kind), kind);
        assert_eq!(rm_finite_error_kind(kind | (7 << 8)), kind);
        assert_eq!(rm_finite_error_kind(kind | 0x7f00_0000), kind);
    }
    assert_eq!(rm_finite_error_kind(0), 0);
    assert_eq!(rm_finite_error_kind(256), 0);
    assert_eq!(rm_finite_error_kind(0x103), 3);
}

#[test]
fn kind_name_matches_status_name_for_every_kind() {
    let expected = [
        "ok",
        "invalid_input",
        "length_mismatch",
        "singular",
        "no_value",
        "no_solution",
        "null_pointer",
        "panic",
        "unknown_error",
    ];
    assert_eq!(name(rm_finite_error_kind_name(9)), "unknown");
    for (k, want) in expected.iter().enumerate() {
        let k = k as i32;
        assert_eq!(name(rm_finite_error_kind_name(k)), *want);
        assert_eq!(name(rm_finite_error_kind_name(k | 0x500)), *want);
        assert_eq!(name(rm_finite_status_name(k)), *want);
    }
}
