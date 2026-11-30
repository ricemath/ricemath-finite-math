#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}};
    use ricemath_finite_math::{payment_parts, periods_rate, tvm};

    macro_rules! same_bits {
        ($ty:ty; $( $ffi:ident, $core:path, ($($arg:expr),+) );+ $(;)?) => {
            for (code, when) in [(0, When::End), (1, When::Begin)] {
                $(let mut out = 0.0 as $ty;
                // SAFETY: out is a live, aligned value of the required type.
                assert_eq!(unsafe { $ffi($($arg),+, code, &mut out) }, 0);
                let expected: $ty = $core($($arg),+, when).unwrap();
                assert_eq!(out.to_bits(), expected.to_bits());)+
            }
        };
    }

    #[test]
    fn time_value_bits() {
        same_bits!(f64;
            rm_finite_fv, tvm::fv, (0.05 / 12.0, 120.0, -100.0, -100.0);
            rm_finite_pv, tvm::pv, (0.05 / 12.0, 120.0, -100.0, -100.0);
            rm_finite_pmt, tvm::pmt, (0.05 / 12.0, 120.0, -100.0, -100.0);
            rm_finite_nper, periods_rate::nper, (0.005, -150.0, 8000.0, 0.0);
            rm_finite_rate, periods_rate::rate, (120.0, -100.0, 8000.0, 0.0);
            rm_finite_ipmt, payment_parts::ipmt, (0.005, 2, 120.0, 8000.0, 0.0);
            rm_finite_ppmt, payment_parts::ppmt, (0.005, 2, 120.0, 8000.0, 0.0));
        same_bits!(f32;
            rm_finite_fv_f32, tvm::fv, (0.05 / 12.0, 120.0, -100.0, -100.0);
            rm_finite_pv_f32, tvm::pv, (0.05 / 12.0, 120.0, -100.0, -100.0);
            rm_finite_pmt_f32, tvm::pmt, (0.05 / 12.0, 120.0, -100.0, -100.0);
            rm_finite_nper_f32, periods_rate::nper, (0.005, -150.0, 8000.0, 0.0);
            rm_finite_rate_f32, periods_rate::rate, (120.0, -100.0, 8000.0, 0.0);
            rm_finite_ipmt_f32, payment_parts::ipmt, (0.005, 2, 120.0, 8000.0, 0.0);
            rm_finite_ppmt_f32, payment_parts::ppmt, (0.005, 2, 120.0, 8000.0, 0.0));
    }

    fn last() -> RmFiniteError {
        let mut record = EMPTY;
        // SAFETY: record is a writable, aligned error record.
        assert_eq!(unsafe { rm_finite_last_error(&mut record) }, 0);
        record
    }

    #[test]
    fn errors_and_reset() {
        let mut out = 123.0;
        // SAFETY: out is writable; null pointers are explicitly supported.
        unsafe {
            assert_eq!(rm_finite_fv(-1.0, 1.0, 0.0, 1.0, 0, &mut out), 1);
            assert_eq!(out, 123.0);
            assert_eq!(last(), error_record(&tvm::fv(-1.0_f64, 1.0, 0.0, 1.0, When::End).unwrap_err()));
            assert_eq!(rm_finite_fv(0.0, 1.0, 0.0, 1.0, 2, &mut out), 1);
            assert_eq!(last(), error_record(&Error::InvalidInput { name: "when", reason: "must be 0 (end) or 1 (begin)" }));
            assert_eq!(out, 123.0);
            assert_eq!(rm_finite_fv(-1.0, 1.0, 0.0, 1.0, 2, core::ptr::null_mut()), 6);
            let record = last();
            assert_eq!(record.status, 6);
            assert_eq!(&record.name[..4], &[111, 117, 116, 0]);
            assert_eq!(rm_finite_last_error(core::ptr::null_mut()), 6);
            assert_eq!(last(), record);
            assert_eq!(rm_finite_fv(0.0, 1.0, 0.0, 1.0, 0, &mut out), 0);
            assert_eq!(last(), EMPTY);
        }
        let mut small = 123.0_f32;
        // SAFETY: small is a writable f32.
        assert_eq!(unsafe { rm_finite_fv_f32(-1.0, 1.0, 0.0, 1.0, 0, &mut small) }, 1);
        assert_eq!(small, 123.0);
    }

    #[test]
    fn layout_and_records() {
        assert_eq!(size_of::<RmFiniteError>(), 128);
        assert_eq!([offset_of!(RmFiniteError, expected), offset_of!(RmFiniteError, found), offset_of!(RmFiniteError, status), offset_of!(RmFiniteError, name), offset_of!(RmFiniteError, reason)], [0, 8, 16, 20, 48]);
        for (error, status) in [(Error::Singular, 3), (Error::NoValue { reason: "value" }, 4), (Error::NoSolution { reason: "root" }, 5), (Error::LengthMismatch { name: "work", expected: 10, found: 2 }, 2)] {
            assert_eq!(error_status(&error), status);
            assert_eq!(error_record(&error).status, status);
        }
        let mismatch = error_record(&Error::LengthMismatch { name: "work", expected: 10, found: 2 });
        assert_eq!((mismatch.expected, mismatch.found), (10, 2));
        let record = error_record(&Error::InvalidInput { name: "abcdefghijklmnopqrstuvwxyz012345", reason: "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz012345" });
        assert_eq!(record.name[27], 0);
        assert_eq!(record.reason[79], 0);
        assert_eq!(when_from_code(-1), None);
        // SAFETY: both functions return static, nul-terminated strings.
        unsafe {
            assert_eq!(CStr::from_ptr(rm_finite_version()).to_bytes(), ricemath_finite_math::VERSION.as_bytes());
            assert_eq!(CStr::from_ptr(rm_finite_status_name(8)), c"unknown_error");
            assert_eq!(CStr::from_ptr(rm_finite_status_name(-1)), c"unknown");
        }
    }

    #[test]
    fn panic_is_caught() {
        let mut out = 123.0;
        assert_eq!(scalar(&mut out, 0, |_| -> Result<f64, Error> { panic!("test") }), 7);
        assert_eq!(out, 123.0);
        assert_eq!(last(), RmFiniteError { status: 7, ..EMPTY });
    }
}
