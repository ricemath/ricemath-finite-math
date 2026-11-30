//! Plain C ABI for WebAssembly. One instance is for one thread.
//! A Rust panic traps the instance; JavaScript receives a `WebAssembly.RuntimeError`.
//! Lists use the standard allocator; the core allocates nothing.
use ricemath_finite_math::{Error, Float};
use ricemath_finite_math_capi::{
    RmFiniteError, error_record, error_status, rm_finite_status_name, rm_finite_version,
    when_from_code,
};
use std::{cell::RefCell, ffi::CStr};
/// A malformed ABI call.
pub const RM_FINITE_WASM_BAD_CALL: i32 = 100;
/// Stable function numbering, shared with the fixture inventory.
pub const FUNCTION_NAMES: [&CStr; 42] = [
    c"fv",
    c"pv",
    c"pmt",
    c"nper",
    c"rate",
    c"ipmt",
    c"ppmt",
    c"npv",
    c"irr",
    c"mirr",
    c"simple_interest",
    c"compound_amount",
    c"continuous_amount",
    c"effective_rate",
    c"nominal_rate",
    c"time_to_multiple",
    c"annuity_pv",
    c"annuity_fv",
    c"growing_annuity_pv",
    c"perpetuity",
    c"growing_perpetuity",
    c"sinking_fund_payment",
    c"schedule",
    c"balance_after",
    c"total_interest",
    c"total_paid",
    c"straight_line",
    c"declining_balance",
    c"double_declining_balance",
    c"sum_of_years_digits",
    c"add",
    c"multiply",
    c"power",
    c"determinant",
    c"solve",
    c"inverse",
    c"is_row_stochastic",
    c"distribution_after",
    c"stationary_distribution",
    c"fundamental_matrix",
    c"expected_steps",
    c"absorption_probabilities",
];
/// Failure to decode a call, or an error from the core.
#[derive(Debug)]
pub enum Fault {
    /// Malformed arguments, timing code or function number.
    BadCall(&'static str),
    /// Valid ABI call rejected by the core.
    Core(Error),
}
fn integer(value: f64) -> Result<u32, Fault> {
    if !(0.0..=f64::from(u32::MAX)).contains(&value) || value.fract() != 0.0 {
        return Err(Fault::BadCall(
            "integer must be whole and in 0..=4294967295",
        ));
    }
    Ok(value as u32)
}
/// Dispatch directly to the core, rounding float inputs to `T` and widening results.
/// Clears `out` before decoding, including on failure.
pub fn call<T: Float>(
    function: u32,
    when: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    out.clear();
    macro_rules! input {
        (f $i:literal) => {
            T::from_f64(args[$i])
        };
        (i $i:literal) => {
            integer(args[$i])?
        };
    }
    macro_rules! fixed {
        ($module:ident::$name:ident, $($kind:ident $i:literal),*; $($w:ident)?) => {{
            if args.len() != [$(stringify!($i)),*].len() {
                return Err(Fault::BadCall("wrong argument count"));
            }
            $(let $w = when_from_code(when).ok_or(Fault::BadCall("when must be 0 or 1"))?;)?
            ricemath_finite_math::$module::$name($(input!($kind $i),)* $($w)?)
        }};
    }
    let value = match function {
        0 => fixed!(tvm::fv, f 0, f 1, f 2, f 3; w),
        1 => fixed!(tvm::pv, f 0, f 1, f 2, f 3; w),
        2 => fixed!(tvm::pmt, f 0, f 1, f 2, f 3; w),
        3 => fixed!(periods_rate::nper, f 0, f 1, f 2, f 3; w),
        4 => fixed!(periods_rate::rate, f 0, f 1, f 2, f 3; w),
        5 => fixed!(payment_parts::ipmt, f 0, i 1, f 2, f 3, f 4; w),
        6 => fixed!(payment_parts::ppmt, f 0, i 1, f 2, f 3, f 4; w),
        7..=9 => {
            let minimum = match function {
                7 => 1,
                9 => 2,
                _ => 0,
            };
            if args.len() < minimum {
                return Err(Fault::BadCall("not enough arguments"));
            }
            let a: Vec<T> = args.iter().map(|&v| T::from_f64(v)).collect();
            match function {
                7 => ricemath_finite_math::cash_flows::npv(a[0], &a[1..]),
                8 => ricemath_finite_math::cash_flows::irr(&a),
                _ => ricemath_finite_math::cash_flows::mirr(&a[2..], a[0], a[1]),
            }
        }
        10 => fixed!(interest::simple_interest, f 0, f 1, f 2;),
        11 => fixed!(interest::compound_amount, f 0, f 1, i 2, f 3;),
        12 => fixed!(interest::continuous_amount, f 0, f 1, f 2;),
        13 => fixed!(interest::effective_rate, f 0, i 1;),
        14 => fixed!(interest::nominal_rate, f 0, i 1;),
        15 => fixed!(interest::time_to_multiple, f 0, f 1;),
        16 => fixed!(annuity::annuity_pv, f 0, f 1, f 2; w),
        17 => fixed!(annuity::annuity_fv, f 0, f 1, f 2; w),
        18 => fixed!(annuity::growing_annuity_pv, f 0, f 1, f 2, f 3;),
        19 => fixed!(annuity::perpetuity, f 0, f 1; w),
        20 => fixed!(annuity::growing_perpetuity, f 0, f 1, f 2;),
        21 => fixed!(annuity::sinking_fund_payment, f 0, f 1, f 2; w),
        23 => fixed!(amortization::balance_after, f 0, i 1, f 2, i 3;),
        24 => fixed!(amortization::total_interest, f 0, i 1, f 2;),
        25 => fixed!(amortization::total_paid, f 0, i 1, f 2;),
        26 => fixed!(depreciation::straight_line, f 0, f 1, i 2;),
        27 => fixed!(depreciation::declining_balance, f 0, f 1, i 2, i 3;),
        28 => fixed!(depreciation::double_declining_balance, f 0, f 1, i 2, i 3;),
        29 => fixed!(depreciation::sum_of_years_digits, f 0, f 1, i 2, i 3;),
        _ => return Err(Fault::BadCall("unknown or unavailable function")),
    }
    .map_err(Fault::Core)?;
    out.push(value.to_f64());
    Ok(())
}
const EMPTY: RmFiniteError = RmFiniteError {
    expected: 0,
    found: 0,
    status: 0,
    name: [0; 28],
    reason: [0; 80],
};
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    error: RmFiniteError,
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), error: EMPTY }) };
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args.resize(count as usize, 0.0);
        s.args.as_mut_ptr()
    })
}
fn run<T: Float>(function: u32, when: i32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State { args, out, error } = &mut *s;
        *error = match call::<T>(function, when, args, out) {
            Ok(()) => EMPTY,
            Err(Fault::Core(e)) => {
                debug_assert_eq!(error_status(&e), error_record(&e).status);
                error_record(&e)
            }
            Err(Fault::BadCall(reason)) => {
                let mut record = RmFiniteError {
                    status: RM_FINITE_WASM_BAD_CALL,
                    ..EMPTY
                };
                for (dst, src) in record.reason.iter_mut().take(79).zip(reason.bytes()) {
                    *dst = src as _;
                }
                record
            }
        };
        error.status
    })
}
macro_rules! export {
    ($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $doc:literal, $body:expr) => {
        #[doc = $doc]
        // SAFETY: this uniquely named ABI export uses only scalar parameters and returns addresses without dereferencing them.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    };
}
export!(
    rm_finite_wasm_args(count: u32) -> u32,
    "Zero the argument buffer; its address lasts until the next argument allocation.",
    args_ptr(count) as usize as u32
);
export!(
    rm_finite_wasm_call(function: u32, when: i32) -> i32,
    "Run an f64 call and update results and error record.",
    run::<f64>(function, when)
);
export!(
    rm_finite_wasm_call_f32(function: u32, when: i32) -> i32,
    "Run an f32 call and widen its results to f64.",
    run::<f32>(function, when)
);
export!(rm_finite_wasm_result_ptr() -> u32, "Result address, valid until the next call.", STATE.with(|s| s.borrow().out.as_ptr() as usize as u32));
export!(rm_finite_wasm_result_len() -> u32, "Number of f64 results of the last call.", STATE.with(|s| s.borrow().out.len() as u32));
export!(rm_finite_wasm_error_ptr() -> u32, "Address of the last call's 128-byte error record.", STATE.with(|s| &s.borrow().error as *const RmFiniteError as usize as u32));
export!(rm_finite_wasm_function_count() -> u32, "Number of assigned function numbers, including reserved functions.", FUNCTION_NAMES.len() as u32);
export!(
    rm_finite_wasm_function_name(function: u32) -> u32,
    "Static nul-terminated function name, or zero for an unknown number.",
    FUNCTION_NAMES
        .get(function as usize)
        .map_or(0, |s| s.as_ptr() as usize as u32)
);
export!(
    rm_finite_wasm_status_name(status: i32) -> u32,
    "Static nul-terminated status name.",
    if status == RM_FINITE_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        rm_finite_status_name(status)
    } as usize as u32
);
export!(rm_finite_wasm_version() -> u32, "Static nul-terminated core version.", rm_finite_version() as usize as u32);
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn errors_and_reset() {
        args_ptr(4);
        STATE.with(|s| s.borrow_mut().args.copy_from_slice(&[-1.0, 1.0, 0.0, 1.0]));
        assert_eq!(run::<f64>(0, 0), 1);
        STATE.with(|s| {
            let s = s.borrow();
            assert_eq!(&s.error.name[..5], &[114, 97, 116, 101, 0]);
            assert!(s.out.is_empty());
        });
        assert_eq!(run::<f64>(42, 0), 100);
        args_ptr(3);
        assert_eq!(run::<f64>(0, 0), 100);
        args_ptr(4);
        assert_eq!(run::<f64>(0, 2), 100);
        assert_eq!(run::<f64>(0, 0), 0);
        STATE.with(|s| assert_eq!(s.borrow().error, EMPTY));
    }
}
