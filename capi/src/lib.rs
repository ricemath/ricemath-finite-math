//! C ABI for finite mathematics. The library keeps no state: the returned code alone carries the error.
use core::ffi::c_char;
use core::panic::AssertUnwindSafe;
use ricemath_finite_math::{Error, When};
use std::panic::catch_unwind;
pub mod dated;
pub mod measured;
pub mod number_forms;
pub mod propagate;
pub mod simplex;
pub mod whole_task;
/// Success.
pub const RM_FINITE_OK: i32 = 0;
/// An input is invalid.
pub const RM_FINITE_INVALID_INPUT: i32 = 1;
/// A slice has the wrong length.
pub const RM_FINITE_LENGTH_MISMATCH: i32 = 2;
/// The matrix is singular.
pub const RM_FINITE_SINGULAR: i32 = 3;
/// No finite value exists.
pub const RM_FINITE_NO_VALUE: i32 = 4;
/// No solution was found.
pub const RM_FINITE_NO_SOLUTION: i32 = 5;
/// An output pointer is null.
pub const RM_FINITE_NULL_POINTER: i32 = 6;
/// The core call panicked.
pub const RM_FINITE_PANIC: i32 = 7;
/// An unrecognized core error occurred.
pub const RM_FINITE_UNKNOWN_ERROR: i32 = 8;
/// Payments occur at period end.
pub const RM_FINITE_WHEN_END: i32 = 0;
/// Payments occur at period start.
pub const RM_FINITE_WHEN_BEGIN: i32 = 1;
/// Translate a core error to its stable C status code.
#[must_use]
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => RM_FINITE_INVALID_INPUT,
        Error::LengthMismatch { .. } => RM_FINITE_LENGTH_MISMATCH,
        Error::Singular => RM_FINITE_SINGULAR,
        Error::NoValue { .. } => RM_FINITE_NO_VALUE,
        Error::NoSolution { .. } => RM_FINITE_NO_SOLUTION,
        _ => RM_FINITE_UNKNOWN_ERROR,
    }
}
/// Decode the C payment timing value.
#[must_use]
pub fn when_from_code(code: i32) -> Option<When> {
    match code {
        RM_FINITE_WHEN_END => Some(When::End),
        RM_FINITE_WHEN_BEGIN => Some(When::Begin),
        _ => None,
    }
}
enum CallError {
    Core(Error),
    Null(&'static str),
}
// Make the code from the kind, the core name and the C argument names of the function.
fn make_code(kind: i32, name: Option<&str>, args: &[&str]) -> i32 {
    let position = name
        .and_then(|n| args.iter().position(|a| *a == n))
        .and_then(|i| i32::try_from(i + 1).ok())
        .unwrap_or(0);
    kind.saturating_add(position.saturating_mul(256))
}
fn core_code(e: &Error, args: &[&str]) -> i32 {
    let name = match e {
        Error::InvalidInput { name, .. } | Error::LengthMismatch { name, .. } => Some(*name),
        _ => None,
    };
    make_code(error_status(e), name, args)
}
/// Bit of `set`: `expected` is valid.
pub const RM_FINITE_DETAIL_EXPECTED: u32 = 1;
/// Bit of `set`: `found` is valid.
pub const RM_FINITE_DETAIL_FOUND: u32 = 2;
/// Bit of `set`: `index` is valid.
pub const RM_FINITE_DETAIL_INDEX: u32 = 4;
/// Bit of `set`: `expected_value` is valid.
pub const RM_FINITE_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Bit of `set`: `found_value` is valid.
pub const RM_FINITE_DETAIL_FOUND_VALUE: u32 = 16;
/// Error details that the caller owns. A number field is valid only if its bit in `set` is set;
/// otherwise it is 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFiniteErrorDetail {
    /// The full returned code.
    pub code: i32,
    /// Bits `RM_FINITE_DETAIL_*` of the valid number fields.
    pub set: u32,
    /// The expected length or count.
    pub expected: u64,
    /// The length or count that was found.
    pub found: u64,
    /// The index of the bad element.
    pub index: u64,
    /// The expected value.
    pub expected_value: f64,
    /// The value that was found.
    pub found_value: f64,
    /// The name of the input, a UTF-8 text with a 0 at the end.
    pub field: [c_char; 32],
    /// The reason, a UTF-8 text with a 0 at the end.
    pub reason: [c_char; 128],
}
/// The data of one failure, before the copy to the caller struct.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    expected: Option<u64>,
    found: Option<u64>,
}
/// Make the fault of a core error. `inputs` are the C argument names of the function.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let mut fault = Fault {
        code: core_code(e, inputs),
        field: "",
        reason: "",
        expected: None,
        found: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::LengthMismatch {
            name,
            expected,
            found,
        } => {
            fault.field = name;
            fault.expected = u64::try_from(*expected).ok();
            fault.found = u64::try_from(*found).ok();
        }
        Error::NoValue { reason } | Error::NoSolution { reason } => fault.reason = reason,
        _ => {}
    }
    fault
}
// Copy a text, cut at a character boundary to fit `dest` with a 0 at the end.
fn copy_text(dest: &mut [c_char], text: &str) {
    let mut end = text.len().min(dest.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    let kept = text.get(..end).unwrap_or("");
    for (d, b) in dest.iter_mut().zip(kept.bytes()) {
        *d = c_char::from_ne_bytes([b]);
    }
}
impl Fault {
    /// Make the struct for the caller.
    #[must_use]
    pub fn detail(&self) -> RmFiniteErrorDetail {
        let mut d = RmFiniteErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        if let Some(v) = self.expected {
            d.expected = v;
            d.set |= RM_FINITE_DETAIL_EXPECTED;
        }
        if let Some(v) = self.found {
            d.found = v;
            d.set |= RM_FINITE_DETAIL_FOUND;
        }
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}
// The entry point guarantees out is writable when non-null.
fn scalar_boundary<T>(
    out: *mut T,
    code: i32,
    args: &[&str],
    call: impl FnOnce(When) -> Result<T, CallError>,
) -> Result<(), Fault> {
    if out.is_null() {
        Err(Fault {
            code: make_code(RM_FINITE_NULL_POINTER, Some("out"), args),
            field: "out",
            reason: "the pointer is null",
            ..fault_of(&Error::Singular, args)
        })
    } else if let Some(when) = when_from_code(code) {
        match catch_unwind(AssertUnwindSafe(|| call(when))) {
            Ok(Ok(value)) => {
                // SAFETY: the C caller provides a valid, aligned writable out; null was checked.
                unsafe {
                    out.write(value);
                }
                Ok(())
            }
            Ok(Err(CallError::Core(e))) => Err(fault_of(&e, args)),
            Ok(Err(CallError::Null(name))) => Err(Fault {
                code: make_code(RM_FINITE_NULL_POINTER, Some(name), args),
                field: name,
                reason: "the pointer is null",
                ..fault_of(&Error::Singular, args)
            }),
            Err(_) => Err(Fault {
                code: RM_FINITE_PANIC,
                reason: "the library had an internal error",
                ..fault_of(&Error::Singular, args)
            }),
        }
    } else {
        Err(fault_of(
            &Error::InvalidInput {
                name: "when",
                reason: "must be 0 (end) or 1 (begin)",
            },
            args,
        ))
    }
}
// The C entry point guarantees non-null detail is aligned, writable and disjoint.
fn finish(result: Result<(), Fault>, detail: *mut RmFiniteErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        ..fault_of(&Error::Singular, &[])
    });
    if !detail.is_null() {
        // SAFETY: the entry point requires one writable struct; null was checked.
        unsafe {
            detail.write(fault.detail());
        }
    }
    fault.code
}
macro_rules! export {
    ($f64:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident: $kind:ident),+) => {
        export!(@one $f64, f64, $module::$core, $($arg: $kind),+);
        export!(@one $f32, f32, $module::$core, $($arg: $kind),+);
    };
    (@type $float:ident, float) => { $float };
    (@type $float:ident, count) => { u32 };
    (@one $name:ident, $float:ident, $module:ident::$core:ident, $($arg:ident: $kind:ident),+) => {
        #[doc = concat!("C wrapper for `", stringify!($module), "::", stringify!($core), "`.")]
        /// Returns 0, or the error code: kind + 256 * (argument position + 1).
        /// # Safety
        /// A non-null `out` must be aligned and valid for one write, with exclusive access.
        /// `detail` is null, or aligned and valid for a write of one struct, and does not overlap another argument.
        /// The library does not check overlap. A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: export!(@type $float, $kind),)+ when: i32, out: *mut $float, detail: *mut RmFiniteErrorDetail) -> i32 {
            finish(scalar_boundary(out, when, &[$(stringify!($arg),)+ "when", "out"], |when| ricemath_finite_math::$module::$core($($arg,)+ when).map_err(CallError::Core)), detail)
        }
    };
}
export!(rm_finite_fv, rm_finite_fv_f32, tvm::fv, rate: float, nper: float, pmt: float, pv: float);
export!(rm_finite_pv, rm_finite_pv_f32, tvm::pv, rate: float, nper: float, pmt: float, fv: float);
export!(rm_finite_pmt, rm_finite_pmt_f32, tvm::pmt, rate: float, nper: float, pv: float, fv: float);
export!(rm_finite_nper, rm_finite_nper_f32, periods_rate::nper, rate: float, pmt: float, pv: float, fv: float);
export!(rm_finite_rate, rm_finite_rate_f32, periods_rate::rate, nper: float, pmt: float, pv: float, fv: float);
export!(rm_finite_ipmt, rm_finite_ipmt_f32, payment_parts::ipmt, rate: float, per: count, nper: float, pv: float, fv: float);
export!(rm_finite_ppmt, rm_finite_ppmt_f32, payment_parts::ppmt, rate: float, per: count, nper: float, pv: float, fv: float);
// The caller guarantees alignment and readable storage for count elements.
unsafe fn input_slice<'a, T>(
    values: *const T,
    count: usize,
    name: &'static str,
) -> Result<&'a [T], CallError> {
    if values.is_null() {
        return Err(CallError::Null(name));
    }
    if count > isize::MAX as usize / size_of::<T>() {
        return Err(CallError::Core(Error::InvalidInput {
            name,
            reason: "is too long",
        }));
    }
    // SAFETY: caller guarantees valid aligned storage; null and excessive length were rejected.
    Ok(unsafe { core::slice::from_raw_parts(values, count) })
}
macro_rules! export_scalar {
    ($f64:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident: $kind:ident),+) => {
        export_scalar!(@one $f64, f64, $module::$core, $($arg: $kind),+);
        export_scalar!(@one $f32, f32, $module::$core, $($arg: $kind),+);
    };
    (@one $name:ident, $float:ident, $module:ident::$core:ident, $($arg:ident: $kind:ident),+) => {
        #[doc = concat!("C wrapper for `", stringify!($module), "::", stringify!($core), "`.")]
        /// Returns 0, or the error code: kind + 256 * (argument position + 1).
        /// # Safety
        /// A non-null `out` must be aligned and valid for one write, with exclusive access.
        /// `detail` is null, or aligned and valid for a write of one struct, and does not overlap another argument.
        /// The library does not check overlap. A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: export!(@type $float, $kind),)+ out: *mut $float, detail: *mut RmFiniteErrorDetail) -> i32 {
            finish(scalar_boundary(out, 0, &[$(stringify!($arg),)+ "out"], |_| ricemath_finite_math::$module::$core($($arg),+).map_err(CallError::Core)), detail)
        }
    };
}
export_scalar!(rm_finite_simple_interest, rm_finite_simple_interest_f32, interest::simple_interest, principal: float, rate: float, time: float);
export_scalar!(rm_finite_compound_amount, rm_finite_compound_amount_f32, interest::compound_amount, principal: float, annual_rate: float, periods_per_year: count, years: float);
export_scalar!(rm_finite_continuous_amount, rm_finite_continuous_amount_f32, interest::continuous_amount, principal: float, annual_rate: float, years: float);
export_scalar!(rm_finite_effective_rate, rm_finite_effective_rate_f32, interest::effective_rate, nominal_rate: float, periods_per_year: count);
export_scalar!(rm_finite_nominal_rate, rm_finite_nominal_rate_f32, interest::nominal_rate, effective_rate: float, periods_per_year: count);
export_scalar!(rm_finite_time_to_multiple, rm_finite_time_to_multiple_f32, interest::time_to_multiple, rate: float, multiple: float);
export!(rm_finite_annuity_pv, rm_finite_annuity_pv_f32, annuity::annuity_pv, rate: float, nper: float, payment: float);
export!(rm_finite_annuity_fv, rm_finite_annuity_fv_f32, annuity::annuity_fv, rate: float, nper: float, payment: float);
export_scalar!(rm_finite_growing_annuity_pv, rm_finite_growing_annuity_pv_f32, annuity::growing_annuity_pv, rate: float, growth: float, nper: float, payment: float);
export!(rm_finite_perpetuity, rm_finite_perpetuity_f32, annuity::perpetuity, rate: float, payment: float);
export_scalar!(rm_finite_growing_perpetuity, rm_finite_growing_perpetuity_f32, annuity::growing_perpetuity, rate: float, growth: float, payment: float);
export!(rm_finite_sinking_fund_payment, rm_finite_sinking_fund_payment_f32, annuity::sinking_fund_payment, rate: float, nper: float, future_value: float);
export_scalar!(rm_finite_straight_line, rm_finite_straight_line_f32, depreciation::straight_line, cost: float, salvage: float, life: count);
export_scalar!(rm_finite_declining_balance, rm_finite_declining_balance_f32, depreciation::declining_balance, cost: float, salvage: float, life: count, period: count);
export_scalar!(rm_finite_double_declining_balance, rm_finite_double_declining_balance_f32, depreciation::double_declining_balance, cost: float, salvage: float, life: count, period: count);
export_scalar!(rm_finite_sum_of_years_digits, rm_finite_sum_of_years_digits_f32, depreciation::sum_of_years_digits, cost: float, salvage: float, life: count, period: count);
export_scalar!(rm_finite_balance_after, rm_finite_balance_after_f32, amortization::balance_after, rate: float, nper: count, principal: float, k: count);
export_scalar!(rm_finite_total_interest, rm_finite_total_interest_f32, amortization::total_interest, rate: float, nper: count, principal: float);
export_scalar!(rm_finite_total_paid, rm_finite_total_paid_f32, amortization::total_paid, rate: float, nper: count, principal: float);
macro_rules! export_cash {
    ($f64:ident, $f32:ident, $core:ident, ($($before:ident),*), ($($after:ident),*)) => {
        export_cash!(@one $f64, f64, $core, ($($before),*), ($($after),*));
        export_cash!(@one $f32, f32, $core, ($($before),*), ($($after),*));
    };
    (@one $name:ident, $float:ident, $core:ident, ($($before:ident),*), ($($after:ident),*)) => {
        #[doc = concat!("C wrapper for `cash_flows::", stringify!($core), "`.")]
        /// Returns 0, or the error code: kind + 256 * (argument position + 1).
        /// A null `values` is rejected even for count zero; empty inputs go to the core.
        /// # Safety
        /// `values` must point to `count` readable, aligned values in one allocation.
        /// A non-null `out` must be aligned and valid for one write, with exclusive access,
        /// and must not overlap the input values. The inputs must remain readable during the call.
        /// `detail` is null, or aligned and valid for a write of one struct, and does not overlap another argument.
        /// The library does not check overlap. A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($before: $float,)* values: *const $float, count: usize, $($after: $float,)* out: *mut $float, detail: *mut RmFiniteErrorDetail) -> i32 {
            finish(scalar_boundary(out, 0, &[$(stringify!($before),)* "values", "count", $(stringify!($after),)* "out"], |_| {
                // SAFETY: the C caller guarantees readable storage disjoint from out.
                let values = unsafe { input_slice(values, count, "values") }?;
                ricemath_finite_math::cash_flows::$core($($before,)* values $(, $after)*).map_err(CallError::Core)
            }), detail)
        }
    };
}
export_cash!(rm_finite_npv, rm_finite_npv_f32, npv, (rate), ());
export_cash!(rm_finite_irr, rm_finite_irr_f32, irr, (), ());
export_cash!(
    rm_finite_mirr,
    rm_finite_mirr_f32,
    mirr,
    (),
    (finance_rate, reinvest_rate)
);
/// Return the kind of an error code (`code & 255`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_finite_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static, nul-terminated name of the kind of an error code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_finite_error_kind_name(code: i32) -> *const c_char {
    rm_finite_status_name(code & 255)
}
/// Error number: a standard deviation is negative, infinite or NaN.
pub const RM_FINITE_INVALID_STD_DEV: i32 = 16;
/// Note kind: the result is near a limit of the model.
pub const RM_FINITE_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the result is unavailable (value and `std_dev` are NaN).
pub const RM_FINITE_NOTE_UNAVAILABLE: i32 = 2;
/// A measured value as the C header `ricemath_finite_math_uncertain.h` defines it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
}
/// A measured output with a note.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
    /// The note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}
/// A single-precision measured value.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredF32 {
    /// The value.
    pub value: f32,
    /// The standard deviation.
    pub std_dev: f32,
}
/// A single-precision measured output with a note.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOutF32 {
    /// The value.
    pub value: f32,
    /// The standard deviation.
    pub std_dev: f32,
    /// The note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}
/// Make a note from its kind and the 0-based input position (`None`: a seam).
#[must_use]
pub fn make_note(kind: i32, position: Option<usize>) -> i32 {
    let part = position
        .and_then(|p| i32::try_from(p + 1).ok())
        .unwrap_or(0);
    kind.saturating_add(part.saturating_mul(256))
}
/// Check a standard deviation of the input at the 0-based `position`.
///
/// # Errors
/// Returns `RM_FINITE_INVALID_STD_DEV + 256 * (position + 1)` when it is negative, infinite or NaN.
pub fn check_std_dev(std_dev: f64, position: usize) -> Result<(), i32> {
    if std_dev.is_finite() && std_dev >= 0.0 {
        Ok(())
    } else {
        Err(make_note(RM_FINITE_INVALID_STD_DEV, Some(position)))
    }
}
/// Write `result` to `out` only when `result` is `Ok`; return the status.
///
/// # Safety
/// `out` must be null or valid for one write.
pub unsafe fn commit_measured<T>(out: *mut T, result: Result<T, i32>) -> i32 {
    match result {
        Ok(v) if !out.is_null() => {
            // SAFETY: out is non-null and the caller guarantees it is valid for a write.
            unsafe { out.write(v) };
            RM_FINITE_OK
        }
        Ok(_) => RM_FINITE_NULL_POINTER,
        Err(code) => code,
    }
}
/// Return a static, nul-terminated text for a measured output note.
#[unsafe(no_mangle)]
pub extern "C" fn rm_finite_math_note_text(note: i32) -> *const c_char {
    match note {
        0 => c"no note",
        n if n < 0 => c"unknown note",
        n => match n & 255 {
            RM_FINITE_NOTE_NEAR_LIMIT => c"near_limit",
            RM_FINITE_NOTE_UNAVAILABLE => c"unavailable",
            _ => c"unknown note",
        },
    }
    .as_ptr()
}
/// Return a static, nul-terminated status name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_finite_status_name(status: i32) -> *const c_char {
    match status {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"length_mismatch",
        3 => c"singular",
        4 => c"no_value",
        5 => c"no_solution",
        6 => c"null_pointer",
        7 => c"panic",
        8 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: [u8; ricemath_finite_math::VERSION.len() + 1] = const {
    let mut bytes = [0; ricemath_finite_math::VERSION.len() + 1];
    let mut source = ricemath_finite_math::VERSION.as_bytes();
    let mut destination: &mut [u8] = &mut bytes;
    while let (Some((byte, rest)), Some((slot, remaining))) =
        (source.split_first(), destination.split_first_mut())
    {
        *slot = *byte;
        source = rest;
        destination = remaining;
    }
    bytes
};
/// Return the core crate version as a static, nul-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_finite_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
// Lengths are validated together before any caller memory is borrowed.
fn array_length<T>(name: &'static str, count: Option<usize>) -> Result<usize, CallError> {
    count
        .filter(|&n| n <= isize::MAX as usize / size_of::<T>())
        .ok_or(CallError::Core(Error::InvalidInput {
            name,
            reason: "is too large",
        }))
}
// The C entry point guarantees exclusive, aligned storage for count initialized elements.
unsafe fn output_slice<'a, T>(
    values: *mut T,
    count: usize,
    name: &'static str,
) -> Result<&'a mut [T], CallError> {
    if values.is_null() {
        return Err(CallError::Null(name));
    }
    // SAFETY: caller guarantees disjoint writable storage; length was checked by the entry point.
    Ok(unsafe { core::slice::from_raw_parts_mut(values, count) })
}
macro_rules! export_array {
    ($f64:ident, $f32:ident, $module:ident::$core:ident, $doc:literal, $dim:ident;
     ($($arg:ident: $kind:ident [$($len:ident)?]),+); ($($size:ident = $expr:expr),+);
     ($($pass:ident),+); $result:ident $destination:ident) => {
        export_array!(@one $f64, f64, $module::$core, $doc, $dim; ($($arg: $kind [$($len)?]),+); ($($size = $expr),+); ($($pass),+); $result $destination);
        export_array!(@one $f32, f32, $module::$core, $doc, $dim; ($($arg: $kind [$($len)?]),+); ($($size = $expr),+); ($($pass),+); $result $destination);
    };
    (@type $ty:ident, size) => { usize };
    (@type $ty:ident, count) => { u32 };
    (@type $ty:ident, float) => { $ty };
    (@type $ty:ident, input) => { *const $ty };
    (@type $ty:ident, output) => { *mut $ty };
    (@type $ty:ident, scalar) => { *mut $ty };
    (@type $ty:ident, boolean) => { *mut i32 };
    (@check $arg:ident, size) => {};
    (@check $arg:ident, count) => {};
    (@check $arg:ident, float) => {};
    (@check $arg:ident, $kind:ident) => {
        if $arg.is_null() { return Err(CallError::Null(stringify!($arg))); }
    };
    (@slice $arg:ident, input, $len:ident) => {
        // SAFETY: caller supplies readable storage; pointers and all lengths were checked first.
        let $arg = unsafe { input_slice($arg, $len, stringify!($arg))? };
    };
    (@slice $arg:ident, output, $len:ident) => {
        // SAFETY: caller supplies disjoint writable storage; pointers and lengths were checked first.
        let $arg = unsafe { output_slice($arg, $len, stringify!($arg))? };
    };
    (@slice $arg:ident, $kind:ident) => {};
    (@finish unit, $value:ident, $out:ident) => { $value };
    (@finish scalar, $value:expr, $out:ident) => {
        $value.map(|value| {
            // SAFETY: out is checked non-null and the caller guarantees one disjoint writable value.
            unsafe { $out.write(value); }
        })
    };
    (@finish boolean, $value:ident, $out:ident) => {
        export_array!(@finish scalar, $value.map(i32::from), $out)
    };
    (@one $name:ident, $ty:ident, $module:ident::$core:ident, $doc:literal, $dim:ident;
     ($($arg:ident: $kind:ident [$($len:ident)?]),+); ($($size:ident = $expr:expr),+);
     ($($pass:ident),+); $result:ident $destination:ident) => {
        #[doc = concat!("C wrapper for `", stringify!($module), "::", stringify!($core), "`. ", $doc)]
        /// Arrays use row order. Nonzero status leaves output/work contents unspecified.
        /// Scalar outputs are written only on success. Returns 0, or the error code.
        /// # Safety
        /// Every non-null pointer must be aligned and valid for its stated count of initialized values
        /// in one allocation, even at count zero. Output/work arrays must be writable and must not
        /// overlap any other array or scalar output of the call.
        /// `detail` is null, or aligned and valid for a write of one struct, and does not overlap another argument.
        /// The library does not check overlap. A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: export_array!(@type $ty, $kind),)+ detail: *mut RmFiniteErrorDetail) -> i32 {
            finish(scalar_boundary(&mut (), 0, &[$(stringify!($arg)),+], |_| {
                $(export_array!(@check $arg, $kind);)+
                $(let $size = array_length::<$ty>(stringify!($dim), $expr)?;)+
                $(export_array!(@slice $arg, $kind $(, $len)?);)+
                let value = ricemath_finite_math::$module::$core($($pass),+).map_err(CallError::Core);
                export_array!(@finish $result, value, $destination)
            }), detail)
        }
    };
}
export_array!(rm_finite_add, rm_finite_add_f32, matrix::add, "a, b, out: rows*cols.", rows;
    (rows:size[], cols:size[], a:input[len], b:input[len], out:output[len]); (len = rows.checked_mul(cols)); (rows, cols, a, b, out); unit out);
export_array!(rm_finite_multiply, rm_finite_multiply_f32, matrix::multiply, "a: m*k; b: k*p; out: m*p.", m;
    (m:size[], k:size[], p:size[], a:input[al], b:input[bl], out:output[ol]); (al = m.checked_mul(k), bl = k.checked_mul(p), ol = m.checked_mul(p)); (m, k, p, a, b, out); unit out);
export_array!(rm_finite_power, rm_finite_power_f32, matrix::power, "a, out: n*n; work: 2*n*n.", n;
    (n:size[], a:input[len], e:count[], out:output[len], work:output[wl]); (len = n.checked_mul(n), wl = len.checked_mul(2)); (n, a, e, out, work); unit out);
export_array!(rm_finite_determinant, rm_finite_determinant_f32, linsys::determinant, "a, work: n*n; out: one value.", n;
    (n:size[], a:input[len], work:output[len], out:scalar[]); (len = n.checked_mul(n)); (n, a, work); scalar out);
export_array!(rm_finite_solve, rm_finite_solve_f32, linsys::solve, "a, work: n*n; b, x: n.", n;
    (n:size[], a:input[len], b:input[n], x:output[n], work:output[len]); (len = n.checked_mul(n)); (n, a, b, x, work); unit out);
export_array!(rm_finite_inverse, rm_finite_inverse_f32, linsys::inverse, "a, out, work: n*n.", n;
    (n:size[], a:input[len], out:output[len], work:output[len]); (len = n.checked_mul(n)); (n, a, out, work); unit out);
export_array!(rm_finite_is_row_stochastic, rm_finite_is_row_stochastic_f32, markov::is_row_stochastic, "p: n*n; out: one i32 (1 true, 0 false).", n;
    (n:size[], p:input[len], tol:float[], out:boolean[]); (len = n.checked_mul(n)); (n, p, tol); boolean out);
export_array!(rm_finite_distribution_after, rm_finite_distribution_after_f32, markov::distribution_after, "p: n*n; start, out, work: n.", n;
    (n:size[], p:input[len], start:input[n], steps:count[], out:output[n], work:output[n]); (len = n.checked_mul(n)); (n, p, start, steps, out, work); unit out);
export_array!(rm_finite_stationary_distribution, rm_finite_stationary_distribution_f32, markov::stationary_distribution, "p: n*n; out: n; work: 2*n*n+n.", n;
    (n:size[], p:input[len], out:output[n], work:output[wl]); (len = n.checked_mul(n), wl = len.checked_mul(2).and_then(|v| v.checked_add(n))); (n, p, out, work); unit out);
export_array!(rm_finite_fundamental_matrix, rm_finite_fundamental_matrix_f32, absorbing::fundamental_matrix, "q, out: t*t; work: 2*t*t.", t;
    (t:size[], q:input[len], out:output[len], work:output[wl]); (len = t.checked_mul(t), wl = len.checked_mul(2)); (t, q, out, work); unit out);
export_array!(rm_finite_expected_steps, rm_finite_expected_steps_f32, absorbing::expected_steps, "q: t*t; out: t; work: 2*t*t+t.", t;
    (t:size[], q:input[len], out:output[t], work:output[wl]); (len = t.checked_mul(t), wl = len.checked_mul(2).and_then(|v| v.checked_add(t))); (t, q, out, work); unit out);
export_array!(rm_finite_absorption_probabilities, rm_finite_absorption_probabilities_f32, absorbing::absorption_probabilities, "q: t*t; r, out: t*a; work: 3*t*t.", t;
    (t:size[], a:size[], q:input[len], r:input[ol], out:output[ol], work:output[wl]); (len = t.checked_mul(t), ol = t.checked_mul(a), wl = len.checked_mul(3)); (t, a, q, r, out, work); unit out);
/// One C-compatible payment record, with the same fields as the core period.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmFinitePeriod<T> {
    /// Period number, starting at 1.
    pub number: u32,
    /// Total payment.
    pub payment: T,
    /// Interest charged.
    pub interest: T,
    /// Principal repaid.
    pub principal: T,
    /// Remaining balance.
    pub balance: T,
}
macro_rules! export_schedule {
    ($name:ident, $ty:ident) => {
        /// Write `nper` payment records in iterator order. Core validation errors write nothing.
        /// # Safety
        /// Non-null `out` must point to `nper` aligned, writable records in one allocation,
        /// with exclusive access, including when `nper` is zero.
        /// `detail` is null, or aligned and valid for a write of one struct, and does not overlap another argument.
        /// The library does not check overlap. A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            rate: $ty,
            nper: u32,
            principal: $ty,
            out: *mut RmFinitePeriod<$ty>,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            let result = scalar_boundary(&mut (), 0, &["rate", "nper", "principal", "out"], |_| {
                if out.is_null() {
                    return Err(CallError::Null("out"));
                }
                let periods = ricemath_finite_math::amortization::schedule(rate, nper, principal)
                    .map_err(CallError::Core)?;
                array_length::<RmFinitePeriod<$ty>>("nper", Some(nper as usize))?;
                for (i, p) in periods.enumerate() {
                    // SAFETY: caller provides nper writable records; null and byte length were checked.
                    unsafe {
                        out.add(i).write(RmFinitePeriod {
                            number: p.number,
                            payment: p.payment,
                            interest: p.interest,
                            principal: p.principal,
                            balance: p.balance,
                        });
                    }
                }
                Ok(())
            });
            finish(result, detail)
        }
    };
}
export_schedule!(rm_finite_schedule, f64);
export_schedule!(rm_finite_schedule_f32, f32);
#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr::null_mut,
    };
    use ricemath_finite_math::{payment_parts, periods_rate, tvm};
    macro_rules! same_bits {
        ($ty:ty; $( $ffi:ident, $core:path, ($($arg:expr),+) );+ $(;)?) => {
            for (code, when) in [(0, When::End), (1, When::Begin)] {
                $({
                    fn check(code: i32, when: When) {
                        let mut out: $ty = 0.0;
                        // SAFETY: out is a live, aligned value of the required type.
                        assert_eq!(unsafe { $ffi($($arg),+, code, &mut out, null_mut()) }, 0);
                        let expected: $ty = $core($($arg),+, when).unwrap();
                        assert_eq!(out.to_bits(), expected.to_bits());
                    }
                    check(code, when);
                })+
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
    macro_rules! scalar_cash_bits {
        ($ty:ident; $( $ffi:ident, $module:ident::$core:ident, ($($args:expr),*), ($($cargs:expr),*) );+ $(;)?) => {
            $({
                fn check() {
                    let mut out: $ty = 123.0;
                    // SAFETY: arrays are readable and out is separate writable storage.
                    assert_eq!(unsafe { $ffi($($cargs,)* &mut out, null_mut()) }, RM_FINITE_OK);
                    let expected: $ty = ricemath_finite_math::$module::$core($($args),*).unwrap();
                    assert_eq!(out.to_bits(), expected.to_bits(), stringify!($ffi));
                }
                check();
            })+
        };
    }
    #[test]
    fn scalar_and_cash_flow_bits() {
        scalar_cash_bits!(f64;
            rm_finite_simple_interest, interest::simple_interest, (1000.0, 0.05, 2.0), (1000.0, 0.05, 2.0);
            rm_finite_compound_amount, interest::compound_amount, (1000.0, 0.05, 12, 10.0), (1000.0, 0.05, 12, 10.0);
            rm_finite_continuous_amount, interest::continuous_amount, (1000.0, 0.05, 10.0), (1000.0, 0.05, 10.0);
            rm_finite_effective_rate, interest::effective_rate, (0.05, 12), (0.05, 12);
            rm_finite_nominal_rate, interest::nominal_rate, (0.05, 12), (0.05, 12);
            rm_finite_time_to_multiple, interest::time_to_multiple, (0.05, 2.0), (0.05, 2.0);
            rm_finite_growing_annuity_pv, annuity::growing_annuity_pv, (0.05, 0.02, 10.0, 100.0), (0.05, 0.02, 10.0, 100.0);
            rm_finite_growing_perpetuity, annuity::growing_perpetuity, (0.05, 0.02, 100.0), (0.05, 0.02, 100.0);
            rm_finite_straight_line, depreciation::straight_line, (10000.0, 1000.0, 5), (10000.0, 1000.0, 5);
            rm_finite_declining_balance, depreciation::declining_balance, (10000.0, 1000.0, 5, 2), (10000.0, 1000.0, 5, 2);
            rm_finite_double_declining_balance, depreciation::double_declining_balance, (10000.0, 1000.0, 5, 2), (10000.0, 1000.0, 5, 2);
            rm_finite_sum_of_years_digits, depreciation::sum_of_years_digits, (10000.0, 1000.0, 5, 2), (10000.0, 1000.0, 5, 2);
            rm_finite_balance_after, amortization::balance_after, (0.01, 12, 2500.0, 3), (0.01, 12, 2500.0, 3);
            rm_finite_total_interest, amortization::total_interest, (0.01, 12, 2500.0), (0.01, 12, 2500.0);
            rm_finite_total_paid, amortization::total_paid, (0.01, 12, 2500.0), (0.01, 12, 2500.0);
            rm_finite_npv, cash_flows::npv, (0.08, &[-40000.0, 5000.0, 8000.0, 12000.0, 30000.0]), (0.08, [-40000.0, 5000.0, 8000.0, 12000.0, 30000.0].as_ptr(), 5);
            rm_finite_irr, cash_flows::irr, (&[-100.0, 39.0, 59.0, 55.0, 20.0]), ([-100.0, 39.0, 59.0, 55.0, 20.0].as_ptr(), 5);
            rm_finite_mirr, cash_flows::mirr, (&[-100.0, 50.0, -60.0, 70.0], 0.1, 0.12), ([-100.0, 50.0, -60.0, 70.0].as_ptr(), 4, 0.1, 0.12));
        same_bits!(f64;
            rm_finite_annuity_pv, ricemath_finite_math::annuity::annuity_pv, (0.01, 12.0, 100.0);
            rm_finite_annuity_fv, ricemath_finite_math::annuity::annuity_fv, (0.01, 12.0, 100.0);
            rm_finite_perpetuity, ricemath_finite_math::annuity::perpetuity, (0.05, 100.0);
            rm_finite_sinking_fund_payment, ricemath_finite_math::annuity::sinking_fund_payment, (0.01, 12.0, 1000.0));
        scalar_cash_bits!(f32;
            rm_finite_simple_interest_f32, interest::simple_interest, (1000.0, 0.05, 2.0), (1000.0, 0.05, 2.0);
            rm_finite_compound_amount_f32, interest::compound_amount, (1000.0, 0.05, 12, 10.0), (1000.0, 0.05, 12, 10.0);
            rm_finite_continuous_amount_f32, interest::continuous_amount, (1000.0, 0.05, 10.0), (1000.0, 0.05, 10.0);
            rm_finite_effective_rate_f32, interest::effective_rate, (0.05, 12), (0.05, 12);
            rm_finite_nominal_rate_f32, interest::nominal_rate, (0.05, 12), (0.05, 12);
            rm_finite_time_to_multiple_f32, interest::time_to_multiple, (0.05, 2.0), (0.05, 2.0);
            rm_finite_growing_annuity_pv_f32, annuity::growing_annuity_pv, (0.05, 0.02, 10.0, 100.0), (0.05, 0.02, 10.0, 100.0);
            rm_finite_growing_perpetuity_f32, annuity::growing_perpetuity, (0.05, 0.02, 100.0), (0.05, 0.02, 100.0);
            rm_finite_straight_line_f32, depreciation::straight_line, (10000.0, 1000.0, 5), (10000.0, 1000.0, 5);
            rm_finite_declining_balance_f32, depreciation::declining_balance, (10000.0, 1000.0, 5, 2), (10000.0, 1000.0, 5, 2);
            rm_finite_double_declining_balance_f32, depreciation::double_declining_balance, (10000.0, 1000.0, 5, 2), (10000.0, 1000.0, 5, 2);
            rm_finite_sum_of_years_digits_f32, depreciation::sum_of_years_digits, (10000.0, 1000.0, 5, 2), (10000.0, 1000.0, 5, 2);
            rm_finite_balance_after_f32, amortization::balance_after, (0.01, 12, 2500.0, 3), (0.01, 12, 2500.0, 3);
            rm_finite_total_interest_f32, amortization::total_interest, (0.01, 12, 2500.0), (0.01, 12, 2500.0);
            rm_finite_total_paid_f32, amortization::total_paid, (0.01, 12, 2500.0), (0.01, 12, 2500.0);
            rm_finite_npv_f32, cash_flows::npv, (0.08, &[-40000.0, 5000.0, 8000.0, 12000.0, 30000.0]), (0.08, [-40000.0, 5000.0, 8000.0, 12000.0, 30000.0].as_ptr(), 5);
            rm_finite_irr_f32, cash_flows::irr, (&[-100.0, 39.0, 59.0, 55.0, 20.0]), ([-100.0, 39.0, 59.0, 55.0, 20.0].as_ptr(), 5);
            rm_finite_mirr_f32, cash_flows::mirr, (&[-100.0, 50.0, -60.0, 70.0], 0.1, 0.12), ([-100.0, 50.0, -60.0, 70.0].as_ptr(), 4, 0.1, 0.12));
        same_bits!(f32;
            rm_finite_annuity_pv_f32, ricemath_finite_math::annuity::annuity_pv, (0.01, 12.0, 100.0);
            rm_finite_annuity_fv_f32, ricemath_finite_math::annuity::annuity_fv, (0.01, 12.0, 100.0);
            rm_finite_perpetuity_f32, ricemath_finite_math::annuity::perpetuity, (0.05, 100.0);
            rm_finite_sinking_fund_payment_f32, ricemath_finite_math::annuity::sinking_fund_payment, (0.01, 12.0, 1000.0));
    }
    macro_rules! scalar_cash_errors {
        ($test:ident, $ty:ident, $irr:ident, $npv:ident, $mirr:ident, $perpetuity:ident, $effective:ident, $annuity:ident) => {
            #[test]
            fn $test() {
                let mut out: $ty = 123.0;
                let values: [$ty; 2] = [-100.0, -50.0];
                // SAFETY: live arrays and separate output; invalid pointers/counts are rejected before access.
                unsafe {
                    assert_eq!($irr(values.as_ptr(), 2, &mut out, null_mut()), 5);
                    assert_eq!(out, 123.0);
                    let error =
                        ricemath_finite_math::annuity::perpetuity::<$ty>(0.0, 100.0, When::End)
                            .unwrap_err();
                    assert_eq!(
                        $perpetuity(0.0, 100.0, 0, &mut out, null_mut()),
                        core_code(&error, &["rate", "payment", "when", "out"])
                    );
                    assert_eq!($effective(0.05, 0, &mut out, null_mut()), 513);
                    for count in [0, 2] {
                        assert_eq!(
                            $npv(0.08, core::ptr::null(), count, &mut out, null_mut()),
                            518
                        );
                    }
                    assert_eq!($irr(core::ptr::null(), 0, &mut out, null_mut()), 262);
                    assert_eq!(
                        $mirr(core::ptr::null(), 0, 0.1, 0.12, &mut out, null_mut()),
                        262
                    );
                    let error =
                        ricemath_finite_math::cash_flows::npv::<$ty>(0.08, &[]).unwrap_err();
                    assert_eq!(
                        $npv(0.08, values.as_ptr(), 0, &mut out, null_mut()),
                        core_code(&error, &["rate", "values", "count", "out"])
                    );
                    let count = isize::MAX as usize / size_of::<$ty>() + 1;
                    assert_eq!(
                        $npv(0.08, values.as_ptr(), count, &mut out, null_mut()),
                        513
                    );
                    assert_eq!($npv(0.08, values.as_ptr(), 2, null_mut(), null_mut()), 1030);
                    assert_eq!($annuity(0.01, 12.0, 100.0, 5, &mut out, null_mut()), 1025);
                    assert_eq!(out, 123.0);
                    assert_eq!($npv(0.08, values.as_ptr(), 2, &mut out, null_mut()), 0);
                }
            }
        };
    }
    scalar_cash_errors!(
        scalar_cash_errors_f64,
        f64,
        rm_finite_irr,
        rm_finite_npv,
        rm_finite_mirr,
        rm_finite_perpetuity,
        rm_finite_effective_rate,
        rm_finite_annuity_pv
    );
    scalar_cash_errors!(
        scalar_cash_errors_f32,
        f32,
        rm_finite_irr_f32,
        rm_finite_npv_f32,
        rm_finite_mirr_f32,
        rm_finite_perpetuity_f32,
        rm_finite_effective_rate_f32,
        rm_finite_annuity_pv_f32
    );
    macro_rules! compare {
                    ($ty:ident; $len:expr, $work:expr; $ffi:ident($($ca:expr),*); $core:path, ($($arg:expr),*)) => {
                        let mut actual: [$ty; $len] = [0.0; $len];
                        let mut expected = actual;
                        let mut cw: [$ty; $work] = [0.0; $work];
                        let mut rw = cw;
                        // SAFETY: input arrays are live and output/work are separate correctly sized arrays.
                        assert_eq!(unsafe { $ffi($($ca,)* actual.as_mut_ptr(), cw.as_mut_ptr(), null_mut()) }, 0);
                        $core($($arg,)* &mut expected, &mut rw).unwrap();
                        assert_eq!(actual.map($ty::to_bits), expected.map($ty::to_bits));
                    };
                }
    macro_rules! array_tests {
        ($test:ident, $ty:ident; $add:ident, $multiply:ident, $power:ident, $det:ident, $solve:ident, $inverse:ident, $stochastic:ident, $distribution:ident, $stationary:ident, $fundamental:ident, $steps:ident, $absorption:ident, $schedule:ident) => {
            #[test]
            fn $test() {
                use ricemath_finite_math::{absorbing, amortization, linsys, markov, matrix};
                let a: [$ty; 4] = [4.0, 3.0, 6.0, 3.0];
                let b: [$ty; 4] = [1.0, -2.0, 0.5, 7.0];
                let rhs: [$ty; 2] = [1.0, 2.0];
                let p: [$ty; 4] = [0.9, 0.1, 0.5, 0.5];
                let q: [$ty; 9] = [0.0, 0.5, 0.0, 0.5, 0.0, 0.5, 0.0, 0.5, 0.0];
                let r: [$ty; 6] = [0.5, 0.0, 0.0, 0.0, 0.0, 0.5];
                let mut actual: [$ty; 4] = [0.0; 4];
                let mut expected = actual;
                // SAFETY: inputs are live and both output arrays have four separate writable values.
                unsafe {
                    assert_eq!($add(2, 2, a.as_ptr(), b.as_ptr(), actual.as_mut_ptr(), null_mut()), 0);
                    matrix::add(2, 2, &a, &b, &mut expected).unwrap();
                    assert_eq!(actual.map($ty::to_bits), expected.map($ty::to_bits));
                    let ma: [$ty; 6] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
                    let mb: [$ty; 6] = [7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
                    assert_eq!($multiply(2, 3, 2, ma.as_ptr(), mb.as_ptr(), actual.as_mut_ptr(), null_mut()), 0);
                    matrix::multiply(2, 3, 2, &ma, &mb, &mut expected).unwrap();
                    assert_eq!(actual.map($ty::to_bits), expected.map($ty::to_bits));
                }
                compare!($ty; 4, 8; $power(2, a.as_ptr(), 3); matrix::power, (2, &a, 3));
                compare!($ty; 2, 4; $solve(2, a.as_ptr(), rhs.as_ptr()); linsys::solve, (2, &a, &rhs));
                compare!($ty; 4, 4; $inverse(2, a.as_ptr()); linsys::inverse, (2, &a));
                compare!($ty; 2, 2; $distribution(2, p.as_ptr(), [1.0, 0.0].as_ptr(), 3); markov::distribution_after, (2, &p, &[1.0, 0.0], 3));
                compare!($ty; 2, 10; $stationary(2, p.as_ptr()); markov::stationary_distribution, (2, &p));
                compare!($ty; 9, 18; $fundamental(3, q.as_ptr()); absorbing::fundamental_matrix, (3, &q));
                compare!($ty; 3, 21; $steps(3, q.as_ptr()); absorbing::expected_steps, (3, &q));
                compare!($ty; 6, 27; $absorption(3, 2, q.as_ptr(), r.as_ptr()); absorbing::absorption_probabilities, (3, 2, &q, &r));
                let mut work: [$ty; 8] = [0.0; 8];
                let mut value: $ty = 123.0;
                let mut periods = [RmFinitePeriod::<$ty>::default(); 12];
                // SAFETY: arrays are correctly sized and disjoint; null and oversized cases are rejected before access.
                unsafe {
                    assert_eq!($det(2, a.as_ptr(), work.as_mut_ptr(), &mut value, null_mut()), 0);
                    assert_eq!(value.to_bits(), linsys::determinant(2, &a, &mut work[..4]).unwrap().to_bits());
                    for p in [p, [0.9, 0.2, 0.5, 0.5]] {
                        let mut result = -1;
                        assert_eq!($stochastic(2, p.as_ptr(), 0.0001, &mut result, null_mut()), 0);
                        assert_eq!(result, i32::from(markov::is_row_stochastic(2, &p, 0.0001).unwrap()));
                    }
                    assert_eq!($schedule(0.01, 12, 2500.0, periods.as_mut_ptr(), null_mut()), 0);
                    for (got, want) in periods.iter().zip(amortization::schedule::<$ty>(0.01, 12, 2500.0).unwrap()) {
                        assert_eq!(got.number, want.number);
                        assert_eq!([got.payment, got.interest, got.principal, got.balance].map($ty::to_bits), [want.payment, want.interest, want.principal, want.balance].map($ty::to_bits));
                    }
                    assert_eq!(periods[11].balance, 0.0);
                    let saved = periods;
                    assert_eq!($schedule(0.01, 0, 2500.0, periods.as_mut_ptr(), null_mut()), 513);
                    assert_eq!(periods, saved);
                    assert_eq!($schedule(0.01, 12, 2500.0, null_mut(), null_mut()), 1030);
                    assert_eq!($solve(2, [1.0, 2.0, 2.0, 4.0].as_ptr(), [1.0, 2.0].as_ptr(), actual.as_mut_ptr(), work.as_mut_ptr(), null_mut()), 3);
                    assert_eq!(
                        $add(0, 2, a.as_ptr(), b.as_ptr(), actual.as_mut_ptr(), null_mut()),
                        core_code(&matrix::add::<$ty>(0, 2, &[], &[], &mut []).unwrap_err(), &["rows", "cols", "a", "b", "out"])
                    );
                    for n in [0, 2] {
                        assert_eq!($power(n, core::ptr::null(), 3, actual.as_mut_ptr(), work.as_mut_ptr(), null_mut()), 518);
                        assert_eq!($power(n, a.as_ptr(), 3, null_mut(), work.as_mut_ptr(), null_mut()), 1030);
                        assert_eq!($power(n, a.as_ptr(), 3, actual.as_mut_ptr(), null_mut(), null_mut()), 1286);
                    }
                    assert_eq!($power(usize::MAX, a.as_ptr(), 3, actual.as_mut_ptr(), work.as_mut_ptr(), null_mut()), 257);
                }
            }
        };
    }
    array_tests!(array_bits_and_errors_f64, f64; rm_finite_add, rm_finite_multiply, rm_finite_power, rm_finite_determinant, rm_finite_solve, rm_finite_inverse, rm_finite_is_row_stochastic, rm_finite_distribution_after, rm_finite_stationary_distribution, rm_finite_fundamental_matrix, rm_finite_expected_steps, rm_finite_absorption_probabilities, rm_finite_schedule);
    array_tests!(array_bits_and_errors_f32, f32; rm_finite_add_f32, rm_finite_multiply_f32, rm_finite_power_f32, rm_finite_determinant_f32, rm_finite_solve_f32, rm_finite_inverse_f32, rm_finite_is_row_stochastic_f32, rm_finite_distribution_after_f32, rm_finite_stationary_distribution_f32, rm_finite_fundamental_matrix_f32, rm_finite_expected_steps_f32, rm_finite_absorption_probabilities_f32, rm_finite_schedule_f32);
    #[test]
    fn period_layout() {
        assert_eq!(size_of::<RmFinitePeriod<f64>>(), 40);
        assert_eq!(offset_of!(RmFinitePeriod<f64>, payment), 8);
        assert_eq!(offset_of!(RmFinitePeriod<f64>, balance), 32);
        assert_eq!(size_of::<RmFinitePeriod<f32>>(), 20);
        assert_eq!(offset_of!(RmFinitePeriod<f32>, payment), 4);
        assert_eq!(offset_of!(RmFinitePeriod<f32>, balance), 16);
    }
    macro_rules! code_tests {
        ($ty:ident, $fv:ident, $npv:ident, $irr:ident, $db:ident, $solve:ident, $sched:ident) => {{
            let mut v: $ty = 123.0;
            let np = core::ptr::null_mut::<$ty>();
            // SAFETY: v is writable; null pointers are explicitly supported.
            unsafe {
                assert_eq!(
                    $fv(-1.0, 120.0, -100.0, -100.0, 0, &raw mut v, null_mut()),
                    257
                );
                assert_eq!(v, 123.0);
                assert_eq!(
                    $fv(0.01, 120.0, -100.0, -100.0, 9, &raw mut v, null_mut()),
                    1281
                );
                assert_eq!(v, 123.0);
                assert_eq!($fv(0.01, 120.0, -100.0, -100.0, 0, np, null_mut()), 1542);
                assert_eq!($npv(0.1, core::ptr::null(), 0, &raw mut v, null_mut()), 518);
                assert_eq!($irr(core::ptr::null(), 0, &raw mut v, null_mut()), 262);
                assert_eq!($db(10000.0, 1000.0, 5, 6, &raw mut v, null_mut()), 1025);
                assert_eq!(v, 123.0);
                let a: [$ty; 4] = [0.0; 4];
                let b: [$ty; 2] = [0.0; 2];
                let mut x: [$ty; 2] = [0.0; 2];
                let mut w: [$ty; 4] = [0.0; 4];
                assert_eq!(
                    $solve(
                        2,
                        a.as_ptr(),
                        b.as_ptr(),
                        x.as_mut_ptr(),
                        w.as_mut_ptr(),
                        null_mut()
                    ),
                    3
                );
                assert_eq!($sched(0.01, 3, 1000.0, null_mut(), null_mut()), 1030);
                assert_eq!(
                    $fv(0.01, 120.0, -100.0, -100.0, 0, &raw mut v, null_mut()),
                    0
                );
            }
        }};
    }
    #[test]
    fn exact_codes_f64() {
        code_tests!(
            f64,
            rm_finite_fv,
            rm_finite_npv,
            rm_finite_irr,
            rm_finite_declining_balance,
            rm_finite_solve,
            rm_finite_schedule
        );
    }
    #[test]
    fn exact_codes_f32() {
        code_tests!(
            f32,
            rm_finite_fv_f32,
            rm_finite_npv_f32,
            rm_finite_irr_f32,
            rm_finite_declining_balance_f32,
            rm_finite_solve_f32,
            rm_finite_schedule_f32
        );
    }
    #[test]
    fn kinds_and_names() {
        assert_eq!(rm_finite_error_kind(513), 1);
        let names = [
            c"ok",
            c"invalid_input",
            c"length_mismatch",
            c"singular",
            c"no_value",
            c"no_solution",
            c"null_pointer",
            c"panic",
            c"unknown_error",
        ];
        for (kind, name) in (0..).zip(names) {
            // SAFETY: both functions return static, nul-terminated strings.
            let actual = unsafe { CStr::from_ptr(rm_finite_error_kind_name(kind)) };
            assert_eq!(actual, name);
            // SAFETY: the function returns a static, nul-terminated string.
            let with_argument = unsafe { CStr::from_ptr(rm_finite_error_kind_name(kind + 256)) };
            assert_eq!(with_argument, name);
        }
        // SAFETY: the function returns a static, nul-terminated string.
        let unknown = unsafe { CStr::from_ptr(rm_finite_error_kind_name(99)) };
        assert_eq!(unknown, c"unknown");
    }
    #[test]
    fn status_and_version() {
        for (error, status) in [
            (Error::Singular, 3),
            (Error::NoValue { reason: "value" }, 4),
            (Error::NoSolution { reason: "root" }, 5),
            (
                Error::LengthMismatch {
                    name: "work",
                    expected: 10,
                    found: 2,
                },
                2,
            ),
        ] {
            assert_eq!(error_status(&error), status);
        }
        assert_eq!(core_code(&Error::Singular, &["a"]), 3);
        assert_eq!(
            core_code(
                &Error::InvalidInput {
                    name: "zz",
                    reason: "r"
                },
                &["a"]
            ),
            1
        );
        assert_eq!(when_from_code(-1), None);
        // SAFETY: both functions return static, nul-terminated strings.
        let version = unsafe { CStr::from_ptr(rm_finite_version()) };
        assert_eq!(version.to_bytes(), ricemath_finite_math::VERSION.as_bytes());
        // SAFETY: the function returns a static, nul-terminated string.
        let unknown_error = unsafe { CStr::from_ptr(rm_finite_status_name(8)) };
        assert_eq!(unknown_error, c"unknown_error");
        // SAFETY: the function returns a static, nul-terminated string.
        let unknown = unsafe { CStr::from_ptr(rm_finite_status_name(-1)) };
        assert_eq!(unknown, c"unknown");
    }
    #[test]
    fn panic_is_caught() {
        let mut out = 123.0;
        let mut detail = dirty_detail();
        let result = scalar_boundary(&raw mut out, 0, &["out"], |_| -> Result<f64, CallError> {
            panic!("test")
        });
        assert_eq!(finish(result, &raw mut detail), 7);
        assert_eq!((detail.code, detail.set), (7, 0));
        assert_eq!(text(&detail.field), "");
        assert_eq!(text(&detail.reason), "the library had an internal error");
        assert_eq!(out, 123.0);
    }
    fn dirty_detail() -> RmFiniteErrorDetail {
        RmFiniteErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 1,
            found: 1,
            index: 1,
            expected_value: 1.0,
            found_value: 1.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    macro_rules! check_detail {
        ($detail:ident, $out:ident; $code:expr, $field:expr, $reason:expr, $func:ident($($arg:expr),* )) => {{
            $detail = dirty_detail();
            // SAFETY: all non-null pointers have disjoint valid storage of the stated size.
            let code = unsafe { $func($($arg,)* &mut $detail) };
            assert_eq!(code, $code);
            assert_eq!(($detail.code, $detail.set), (code, 0));
            assert_eq!((text(&$detail.field), text(&$detail.reason)), ($field.into(), $reason.into()));
            assert_eq!(($detail.expected, $detail.found, $detail.index), (0, 0, 0));
            assert_eq!(($detail.expected_value, $detail.found_value), (0.0, 0.0));
            // SAFETY: the same valid arguments are used with the supported null detail.
            assert_eq!(unsafe { $func($($arg,)* null_mut()) }, code);
            assert_eq!($out, 123.0);
        }};
    }
    macro_rules! detail_cases {
        ($test:ident, $ty:ident; $fv:ident, $db:ident, $irr:ident, $perp:ident,
         $npv:ident, $power:ident, $solve:ident) => {
            #[test]
            fn $test() {
                let mut out: $ty = 123.0;
                let a: [$ty; 4] = [1.0, 2.0, 2.0, 4.0];
                let mut x = [0.0; 4];
                let mut work = [0.0; 8];
                let mut detail;
                check_detail!(detail, out; 257, "rate", "must be finite and greater than -1", $fv(-1.0, 120.0, -100.0, -100.0, 0, &mut out));
                check_detail!(detail, out; 1281, "when", "must be 0 (end) or 1 (begin)", $fv(0.01, 120.0, -100.0, -100.0, 9, &mut out));
                check_detail!(detail, out; 1025, "period", "is outside its range", $db(10000.0, 1000.0, 5, 6, &mut out));
                check_detail!(detail, out; 5, "", "cash flows must contain both positive and negative values", $irr([-100.0, -50.0].as_ptr(), 2, &mut out));
                check_detail!(detail, out; 4, "", "perpetuity requires a positive rate", $perp(0.0, 100.0, 0, &mut out));
                check_detail!(detail, out; 257, "n", "is too large", $power(usize::MAX, a.as_ptr(), 3, x.as_mut_ptr(), work.as_mut_ptr()));
                check_detail!(detail, out; 1542, "out", "the pointer is null", $fv(0.01, 120.0, -100.0, -100.0, 0, null_mut()));
                check_detail!(detail, out; 518, "values", "the pointer is null", $npv(0.1, core::ptr::null(), 2, &mut out));
                check_detail!(detail, out; 1286, "work", "the pointer is null", $power(2, a.as_ptr(), 3, x.as_mut_ptr(), null_mut()));
                check_detail!(detail, out; 3, "", "", $solve(2, a.as_ptr(), [1.0, 2.0].as_ptr(), x.as_mut_ptr(), work.as_mut_ptr()));
                // SAFETY: out and detail are separate writable values.
                assert_eq!(unsafe { $fv(0.01, 120.0, -100.0, -100.0, 0, &mut out, &mut detail) }, 0);
                assert_eq!(detail, Fault { code: 0, ..fault_of(&Error::Singular, &[]) }.detail());
            }
        };
    }
    detail_cases!(call_details_f64, f64; rm_finite_fv, rm_finite_declining_balance, rm_finite_irr, rm_finite_perpetuity, rm_finite_npv, rm_finite_power, rm_finite_solve);
    detail_cases!(call_details_f32, f32; rm_finite_fv_f32, rm_finite_declining_balance_f32, rm_finite_irr_f32, rm_finite_perpetuity_f32, rm_finite_npv_f32, rm_finite_power_f32, rm_finite_solve_f32);
    macro_rules! thread_details {
        ($($rate:expr, $nper:expr, $when:expr, $null:expr => $code:expr, $field:expr);+ $(;)?) => {
            #[test]
            fn concurrent_details() {
                let barrier = std::sync::Barrier::new(4);
                std::thread::scope(|scope| {
                    $(scope.spawn(|| {
                        let mut detail = dirty_detail();
                        let mut out = 123.0;
                        let ptr = if $null { null_mut() } else { &raw mut out };
                        // SAFETY: each thread owns separate output and detail; null out is supported.
                        let actual = unsafe { rm_finite_fv($rate, $nper, -100.0, -100.0, $when, ptr, &raw mut detail) };
                        barrier.wait();
                        assert_eq!((actual, detail.code), ($code, $code));
                        assert_eq!(text(&detail.field), $field);
                        assert_eq!(out, 123.0);
                    });)+
                });
            }
        };
    }
    thread_details! {
        -1.0, 120.0, 0, false => 257, "rate";
        0.01, 120.0, 9, false => 1281, "when";
        0.01, -1.0, 0, false => 513, "nper";
        0.01, 120.0, 0, true => 1542, "out";
    }
    fn bytes<const N: usize>(a: &[c_char; N]) -> Vec<u8> {
        a.iter().map(|c| c.to_ne_bytes()[0]).collect()
    }
    fn text<const N: usize>(a: &[c_char; N]) -> String {
        let b = bytes(a);
        let n = b.iter().position(|x| *x == 0).unwrap();
        assert!(b[n..].iter().all(|x| *x == 0));
        String::from_utf8(b[..n].to_vec()).unwrap()
    }
    fn leak(s: String) -> &'static str {
        Box::leak(s.into_boxed_str())
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmFiniteErrorDetail>(), 208);
        assert_eq!(offset_of!(RmFiniteErrorDetail, code), 0);
        assert_eq!(offset_of!(RmFiniteErrorDetail, set), 4);
        assert_eq!(offset_of!(RmFiniteErrorDetail, expected), 8);
        assert_eq!(offset_of!(RmFiniteErrorDetail, found), 16);
        assert_eq!(offset_of!(RmFiniteErrorDetail, index), 24);
        assert_eq!(offset_of!(RmFiniteErrorDetail, expected_value), 32);
        assert_eq!(offset_of!(RmFiniteErrorDetail, found_value), 40);
        assert_eq!(offset_of!(RmFiniteErrorDetail, field), 48);
        assert_eq!(offset_of!(RmFiniteErrorDetail, reason), 80);
    }
    #[test]
    fn detail_of_core_errors() {
        let solve = ["n", "a", "b", "x", "work"];
        let d = fault_of(
            &Error::LengthMismatch {
                name: "work",
                expected: 10,
                found: 2,
            },
            &solve,
        )
        .detail();
        assert_eq!((d.code, d.expected, d.found, d.set), (1282, 10, 2, 3));
        assert_eq!(text(&d.field), "work");
        assert_eq!(text(&d.reason), "");
        let d = fault_of(
            &Error::LengthMismatch {
                name: "b",
                expected: 2,
                found: 0,
            },
            &solve,
        )
        .detail();
        assert_eq!((d.code, d.expected, d.found, d.set), (770, 2, 0, 3));
        let d = fault_of(
            &Error::InvalidInput {
                name: "n",
                reason: "must be at least 1",
            },
            &solve,
        )
        .detail();
        assert_eq!((d.code, d.set), (257, 0));
        assert_eq!(text(&d.field), "n");
        assert_eq!(text(&d.reason), "must be at least 1");
        let d = fault_of(
            &Error::InvalidInput {
                name: "rate",
                reason: "must be finite",
            },
            &solve,
        )
        .detail();
        assert_eq!(d.code, 1);
        assert_eq!(text(&d.field), "rate");
        let d = fault_of(&Error::Singular, &solve).detail();
        assert_eq!((d.code, d.set), (3, 0));
        assert_eq!(text(&d.field), "");
        assert_eq!(text(&d.reason), "");
        let tvm = ["rate", "nper", "pmt", "pv", "when", "out"];
        let r = "the formula gives no finite value for these inputs";
        let d = fault_of(&Error::NoValue { reason: r }, &tvm).detail();
        assert_eq!((d.code, d.set), (4, 0));
        assert_eq!(text(&d.field), "");
        assert_eq!(text(&d.reason), r);
        let r = "the equation has no sign change on the search grid";
        let d = fault_of(&Error::NoSolution { reason: r }, &tvm).detail();
        assert_eq!(d.code, 5);
        assert_eq!(text(&d.reason), r);
    }
    #[test]
    fn detail_text_copy() {
        let long = leak("x".repeat(130));
        for len in [31_usize, 32, 40] {
            let name = leak("a".repeat(len));
            let d = fault_of(&Error::InvalidInput { name, reason: long }, &[]).detail();
            assert_eq!(text(&d.field).len(), 31);
            assert_eq!(bytes(&d.field)[31], 0);
            assert_eq!(text(&d.reason).len(), 127);
            assert_eq!(bytes(&d.reason)[127], 0);
        }
        let wide = leak(format!("{}\u{e9}", "a".repeat(30)));
        let d = fault_of(
            &Error::InvalidInput {
                name: wide,
                reason: "",
            },
            &[],
        )
        .detail();
        assert_eq!(text(&d.field), "a".repeat(30));
        let wide = leak(format!("{}\u{e9}", "a".repeat(29)));
        let d = fault_of(
            &Error::InvalidInput {
                name: wide,
                reason: "",
            },
            &[],
        )
        .detail();
        assert_eq!(text(&d.field).len(), 31);
    }
}
// Bonds and day counts. A bond is six flat arguments; a result with several values goes to one caller array.
macro_rules! export_bonds {
    ($float:ident, $price:ident, $yield_:ident, $duration:ident, $zprice:ident, $zyield:ident, $factor:ident) => {
        /// C wrapper for `bonds::bond_price`. `out` holds 3 values: dirty, accrued, clean.
        /// # Safety
        /// A non-null `out` must be aligned and valid for 3 writes; `detail` is null or valid for one struct write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $price(face: $float, coupon_rate: $float, frequency: u32, periods: u32, redemption: $float, next_coupon_fraction: $float, yield_rate: $float, out: *mut $float, detail: *mut RmFiniteErrorDetail) -> i32 {
            let bond = ricemath_finite_math::bonds::Bond { face, coupon_rate, frequency, periods, redemption, next_coupon_fraction };
            let args = ["face", "coupon_rate", "frequency", "periods", "redemption", "next_coupon_fraction", "yield_rate", "out"];
            finish(scalar_boundary(out.cast::<[$float; 3]>(), 0, &args, |_| {
                ricemath_finite_math::bonds::bond_price(&bond, yield_rate).map(|p| [p.dirty, p.accrued, p.clean]).map_err(CallError::Core)
            }), detail)
        }
        /// C wrapper for `bonds::bond_yield`.
        /// # Safety
        /// A non-null `out` must be aligned and valid for one write; `detail` is null or valid for one struct write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $yield_(dirty_price: $float, face: $float, coupon_rate: $float, frequency: u32, periods: u32, redemption: $float, next_coupon_fraction: $float, out: *mut $float, detail: *mut RmFiniteErrorDetail) -> i32 {
            let bond = ricemath_finite_math::bonds::Bond { face, coupon_rate, frequency, periods, redemption, next_coupon_fraction };
            let args = ["dirty_price", "face", "coupon_rate", "frequency", "periods", "redemption", "next_coupon_fraction", "out"];
            finish(scalar_boundary(out, 0, &args, |_| ricemath_finite_math::bonds::bond_yield(dirty_price, &bond).map_err(CallError::Core)), detail)
        }
        /// C wrapper for `bonds::bond_duration`. `out` holds 4 values: Macaulay, modified, convexity, price change for 1 basis point.
        /// # Safety
        /// A non-null `out` must be aligned and valid for 4 writes; `detail` is null or valid for one struct write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $duration(face: $float, coupon_rate: $float, frequency: u32, periods: u32, redemption: $float, next_coupon_fraction: $float, yield_rate: $float, out: *mut $float, detail: *mut RmFiniteErrorDetail) -> i32 {
            let bond = ricemath_finite_math::bonds::Bond { face, coupon_rate, frequency, periods, redemption, next_coupon_fraction };
            let args = ["face", "coupon_rate", "frequency", "periods", "redemption", "next_coupon_fraction", "yield_rate", "out"];
            finish(scalar_boundary(out.cast::<[$float; 4]>(), 0, &args, |_| {
                ricemath_finite_math::bonds::bond_duration(&bond, yield_rate).map(|d| [d.macaulay, d.modified, d.convexity, d.price_change_1bp]).map_err(CallError::Core)
            }), detail)
        }
        /// C wrapper for `bonds::zero_coupon_price`.
        /// # Safety
        /// A non-null `out` must be aligned and valid for one write; `detail` is null or valid for one struct write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $zprice(face: $float, yield_rate: $float, frequency: u32, years: $float, out: *mut $float, detail: *mut RmFiniteErrorDetail) -> i32 {
            let args = ["face", "yield_rate", "frequency", "years", "out"];
            finish(scalar_boundary(out, 0, &args, |_| ricemath_finite_math::bonds::zero_coupon_price(face, yield_rate, frequency, years).map_err(CallError::Core)), detail)
        }
        /// C wrapper for `bonds::zero_coupon_yield`.
        /// # Safety
        /// A non-null `out` must be aligned and valid for one write; `detail` is null or valid for one struct write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $zyield(price: $float, face: $float, frequency: u32, years: $float, out: *mut $float, detail: *mut RmFiniteErrorDetail) -> i32 {
            let args = ["price", "face", "frequency", "years", "out"];
            finish(scalar_boundary(out, 0, &args, |_| ricemath_finite_math::bonds::zero_coupon_yield(price, face, frequency, years).map_err(CallError::Core)), detail)
        }
        /// C wrapper for `daycount::day_count_factor`. `convention`: 0 30/360 bond basis, 1 30E/360, 2 Actual/360,
        /// 3 Actual/365 fixed, 4 Actual/364, 5 Actual/Actual ISDA, 6 Actual/Actual ICMA (uses the next coupon date and `frequency`).
        /// `out` is the factor; `fraction` holds 2 values: numerator and denominator.
        /// # Safety
        /// Non-null `out` and `fraction` must be aligned, valid for 1 and 2 writes, and not overlap; `detail` is null or valid for one struct write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $factor(start_year: i32, start_month: u32, start_day: u32, end_year: i32, end_month: u32, end_day: u32, convention: i32, next_year: i32, next_month: u32, next_day: u32, frequency: u32, out: *mut $float, fraction: *mut i64, detail: *mut RmFiniteErrorDetail) -> i32 {
            use ricemath_finite_math::daycount::Convention as C;
            let args = ["start_year", "start_month", "start_day", "end_year", "end_month", "end_day", "convention", "next_year", "next_month", "next_day", "frequency", "out", "fraction"];
            finish(scalar_boundary(out, 0, &args, |_| {
                if fraction.is_null() {
                    return Err(CallError::Null("fraction"));
                }
                let c = match convention {
                    0 => C::Thirty360BondBasis,
                    1 => C::Thirty360European,
                    2 => C::Actual360,
                    3 => C::Actual365Fixed,
                    4 => C::Actual364,
                    5 => C::ActualActualIsda,
                    6 => C::ActualActualIcma { next_coupon: (next_year, next_month, next_day), frequency },
                    _ => return Err(CallError::Core(Error::InvalidInput { name: "convention", reason: "must be 0 to 6" })),
                };
                let f = ricemath_finite_math::daycount::day_count_factor::<$float>((start_year, start_month, start_day), (end_year, end_month, end_day), c).map_err(CallError::Core)?;
                // SAFETY: the caller guarantees `fraction` is valid for 2 writes; null was checked.
                unsafe {
                    fraction.write(f.numerator);
                    fraction.add(1).write(f.denominator);
                }
                Ok(f.factor)
            }), detail)
        }
    };
}
export_bonds!(
    f64,
    rm_finite_bond_price,
    rm_finite_bond_yield,
    rm_finite_bond_duration,
    rm_finite_zero_coupon_price,
    rm_finite_zero_coupon_yield,
    rm_finite_day_count_factor
);
export_bonds!(
    f32,
    rm_finite_bond_price_f32,
    rm_finite_bond_yield_f32,
    rm_finite_bond_duration_f32,
    rm_finite_zero_coupon_price_f32,
    rm_finite_zero_coupon_yield_f32,
    rm_finite_day_count_factor_f32
);
/// C wrapper for `daycount::days_between`.
/// # Safety
/// A non-null `out` must be aligned and valid for one write; `detail` is null or valid for one struct write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_finite_days_between(
    start_year: i32,
    start_month: u32,
    start_day: u32,
    end_year: i32,
    end_month: u32,
    end_day: u32,
    out: *mut i64,
    detail: *mut RmFiniteErrorDetail,
) -> i32 {
    let args = [
        "start_year",
        "start_month",
        "start_day",
        "end_year",
        "end_month",
        "end_day",
        "out",
    ];
    finish(
        scalar_boundary(out, 0, &args, |_| {
            ricemath_finite_math::daycount::days_between(
                (start_year, start_month, start_day),
                (end_year, end_month, end_day),
            )
            .map_err(CallError::Core)
        }),
        detail,
    )
}
/// C wrapper for `daycount::is_leap_year`: `out` is 1 for a leap year, else 0.
/// # Safety
/// A non-null `out` must be aligned and valid for one write; `detail` is null or valid for one struct write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_finite_is_leap_year(
    year: i32,
    out: *mut i32,
    detail: *mut RmFiniteErrorDetail,
) -> i32 {
    finish(
        scalar_boundary(out, 0, &["year", "out"], |_| {
            Ok(i32::from(ricemath_finite_math::daycount::is_leap_year(
                year,
            )))
        }),
        detail,
    )
}
