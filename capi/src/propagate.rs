//! C exports `rm_finite_<name>_propagate` and `_propagate_f32`: correlated propagation of a standard
//! deviation through each in-scope function. The numbers come from the core `_propagate` calls.
use super::{
    Fault, RM_FINITE_INVALID_INPUT, RM_FINITE_INVALID_STD_DEV, RM_FINITE_NO_VALUE,
    RM_FINITE_NOTE_NEAR_LIMIT, RM_FINITE_NULL_POINTER, RM_FINITE_PANIC, RmFiniteErrorDetail,
    check_std_dev, fault_of, finish, make_code, make_note, when_from_code,
};
use core::panic::AssertUnwindSafe;
use ricemath_finite_math::uncertain::{Propagated, UncertainError};
use ricemath_finite_math::{Error, Float, When};
use std::panic::catch_unwind;

// The position part of a code: the 0-based place of a real input, else the C argument list.
fn position_code(kind: i32, name: &str, names: &[&str], args: &[&str]) -> i32 {
    match names.iter().position(|n| *n == name) {
        Some(i) => make_note(kind, Some(i)),
        None => make_code(kind, Some(name), args),
    }
}

fn fault(code: i32, field: &'static str, reason: &'static str) -> Fault {
    Fault {
        code,
        field,
        reason,
        ..fault_of(&Error::Singular, &[])
    }
}

fn null_fault(name: &'static str, args: &[&str]) -> Fault {
    fault(
        make_code(RM_FINITE_NULL_POINTER, Some(name), args),
        name,
        "the pointer is null",
    )
}

fn map_error(e: &UncertainError, names: &[&str], args: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => fault(
            position_code(RM_FINITE_INVALID_STD_DEV, input, names, args),
            input,
            "std_dev is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { reason } => fault(
            make_code(RM_FINITE_INVALID_INPUT, Some("corr"), args),
            "corr",
            reason,
        ),
        UncertainError::Unavailable(u) => fault(
            position_code(RM_FINITE_NO_VALUE, u.reason, names, args),
            "",
            "the output is unavailable: no finite standard deviation",
        ),
        UncertainError::Plain(p) => {
            let mut f = fault_of(p, args);
            if let Error::InvalidInput { name, .. } | Error::LengthMismatch { name, .. } = p {
                f.code = position_code(super::error_status(p), name, names, args);
            }
            f
        }
        _ => fault(
            super::RM_FINITE_UNKNOWN_ERROR,
            "",
            "the library had an unknown error",
        ),
    }
}

/// The inputs of one export, as the C caller gives them.
pub(crate) struct Raw<T> {
    pub value: *const T,
    pub std_dev: *const T,
    pub corr: *const T,
    pub out_value: *mut T,
    pub out_std_dev: *mut T,
    pub out_note: *mut i32,
    pub out_grad: *mut T,
}

pub(crate) fn when_arg(code: i32, args: &[&str]) -> Result<When, Fault> {
    when_from_code(code).ok_or_else(|| {
        fault(
            make_code(RM_FINITE_INVALID_INPUT, Some("when"), args),
            "when",
            "must be 0 (end) or 1 (begin)",
        )
    })
}

// The caller guarantees the pointers are valid for the stated lengths; null was checked.
pub(crate) fn run<T: Float, const N: usize>(
    raw: &Raw<T>,
    names: &[&'static str; N],
    args: &[&str],
    extras: Result<(), Fault>,
    call: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Result<Propagated<T, N>, UncertainError>,
) -> Result<(), Fault> {
    if raw.value.is_null() {
        return Err(null_fault("value", args));
    }
    if raw.std_dev.is_null() {
        return Err(null_fault("std_dev", args));
    }
    for (p, name) in [
        (raw.out_value.is_null(), "out_value"),
        (raw.out_std_dev.is_null(), "out_std_dev"),
        (raw.out_note.is_null(), "out_note"),
    ] {
        if p {
            return Err(null_fault(name, args));
        }
    }
    extras?;
    // SAFETY: value is non-null and the caller gives N readable elements.
    let v = unsafe { core::slice::from_raw_parts(raw.value, N) };
    // SAFETY: std_dev is non-null and the caller gives N readable elements.
    let s = unsafe { core::slice::from_raw_parts(raw.std_dev, N) };
    let mut x = [T::ZERO; N];
    let mut sd = [T::ZERO; N];
    for (i, name) in names.iter().enumerate() {
        let (a, b) = (v.get(i).copied(), s.get(i).copied());
        if let (Some(a), Some(b), Some(xs), Some(ss)) = (a, b, x.get_mut(i), sd.get_mut(i)) {
            *xs = a;
            *ss = b;
            check_std_dev(b.to_f64(), i)
                .map_err(|code| fault(code, name, "std_dev is negative, infinite or NaN"))?;
        }
    }
    let mut matrix = [[T::ZERO; N]; N];
    if !raw.corr.is_null() {
        // SAFETY: corr is non-null and the caller gives N * N readable elements, row-major.
        let c = unsafe { core::slice::from_raw_parts(raw.corr, N * N) };
        for (i, row) in matrix.iter_mut().enumerate() {
            for (j, slot) in row.iter_mut().enumerate() {
                *slot = c.get(i * N + j).copied().unwrap_or(T::ZERO);
            }
        }
    }
    let corr = if raw.corr.is_null() {
        None
    } else {
        Some(&matrix)
    };
    let done = match catch_unwind(AssertUnwindSafe(|| call(x, sd, corr))) {
        Ok(r) => r.map_err(|e| map_error(&e, names, args))?,
        Err(_) => {
            return Err(fault(
                RM_FINITE_PANIC,
                "",
                "the library had an internal error",
            ));
        }
    };
    let note = done.output.warning.map_or(0, |w| {
        make_note(
            RM_FINITE_NOTE_NEAR_LIMIT,
            names.iter().position(|n| *n == w.input),
        )
    });
    // SAFETY: out_value is non-null and the caller gives valid writable storage.
    unsafe { raw.out_value.write(done.output.value) };
    // SAFETY: out_std_dev is non-null and the caller gives valid writable storage.
    unsafe { raw.out_std_dev.write(done.output.std_dev) };
    // SAFETY: out_note is non-null and the caller gives valid writable storage.
    unsafe { raw.out_note.write(note) };
    if !raw.out_grad.is_null() {
        for (i, g) in done.gradient.iter().enumerate() {
            // SAFETY: out_grad is non-null and the caller gives N writable elements.
            unsafe { raw.out_grad.wrapping_add(i).write(*g) };
        }
    }
    Ok(())
}

pub(crate) fn done(r: Result<(), Fault>, detail: *mut RmFiniteErrorDetail) -> i32 {
    finish(r, detail)
}

macro_rules! prop_ty {
    ($f:ident, count) => {
        u32
    };
    ($f:ident, when) => {
        i32
    };
}
macro_rules! prop_val {
    ($args:ident, $name:ident, count) => {
        Ok::<u32, Fault>($name)
    };
    ($args:ident, $name:ident, when) => {
        when_arg($name, $args)
    };
}

macro_rules! export_propagate {
    ($f64:ident, $f32:ident, $module:ident::$core:ident, [$($real:literal),+], $($ex:ident: $kind:ident),*) => {
        export_propagate!(@one $f64, f64, $module::$core, [$($real),+], $($ex: $kind),*);
        export_propagate!(@one $f32, f32, $module::$core, [$($real),+], $($ex: $kind),*);
    };
    (@one $name:ident, $float:ident, $module:ident::$core:ident, [$($real:literal),+], $($ex:ident: $kind:ident),*) => {
        #[doc = concat!("C wrapper for `", stringify!($module), "::", stringify!($core), "`.")]
        /// `value` and `std_dev` hold the real inputs in the order of the plain call; `corr` is
        /// optional and row-major; `out_grad` is optional. Returns 0, or the error code.
        /// # Safety
        /// Non-null pointers must be aligned and valid for their lengths, with no overlap
        /// between outputs and inputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const $float,
            std_dev: *const $float,
            corr: *const $float,
            $($ex: prop_ty!($float, $kind),)*
            out_value: *mut $float,
            out_std_dev: *mut $float,
            out_note: *mut i32,
            out_grad: *mut $float,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            let args: &[&str] = &["value", "std_dev", "corr", $(stringify!($ex),)* "out_value", "out_std_dev", "out_note", "out_grad"];
            let raw = Raw { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad };
            let names: [&'static str; [$($real),+].len()] = [$($real),+];
            $(let $ex = prop_val!(args, $ex, $kind);)*
            let extras: Result<(), Fault> = Ok(()) $(.and($ex.map(|_| ())))*;
            $(let $ex = $ex.ok();)*
            done(
                run(&raw, &names, args, extras, |x, sd, c| {
                    $(let Some($ex) = $ex else { return Err(UncertainError::Plain(Error::Singular)); };)*
                    ricemath_finite_math::$module::$core(x, sd, c, $($ex),*)
                }),
                detail,
            )
        }
    };
}

export_propagate!(
    rm_finite_simple_interest_propagate,
    rm_finite_simple_interest_propagate_f32,
    interest::simple_interest_propagate,
    ["principal", "rate", "time"],
);
export_propagate!(rm_finite_compound_amount_propagate, rm_finite_compound_amount_propagate_f32, interest::compound_amount_propagate, ["principal", "annual_rate", "years"], periods_per_year: count);
export_propagate!(
    rm_finite_continuous_amount_propagate,
    rm_finite_continuous_amount_propagate_f32,
    interest::continuous_amount_propagate,
    ["principal", "annual_rate", "years"],
);
export_propagate!(rm_finite_effective_rate_propagate, rm_finite_effective_rate_propagate_f32, interest::effective_rate_propagate, ["nominal_rate"], periods_per_year: count);
export_propagate!(rm_finite_nominal_rate_propagate, rm_finite_nominal_rate_propagate_f32, interest::nominal_rate_propagate, ["effective_rate"], periods_per_year: count);
export_propagate!(
    rm_finite_time_to_multiple_propagate,
    rm_finite_time_to_multiple_propagate_f32,
    interest::time_to_multiple_propagate,
    ["rate", "multiple"],
);
export_propagate!(rm_finite_fv_propagate, rm_finite_fv_propagate_f32, tvm::fv_propagate, ["rate", "nper", "pmt", "pv"], when: when);
export_propagate!(rm_finite_pv_propagate, rm_finite_pv_propagate_f32, tvm::pv_propagate, ["rate", "nper", "pmt", "fv"], when: when);
export_propagate!(rm_finite_pmt_propagate, rm_finite_pmt_propagate_f32, tvm::pmt_propagate, ["rate", "nper", "pv", "fv"], when: when);
export_propagate!(rm_finite_nper_propagate, rm_finite_nper_propagate_f32, periods_rate::nper_propagate, ["rate", "pmt", "pv", "fv"], when: when);
export_propagate!(rm_finite_rate_propagate, rm_finite_rate_propagate_f32, periods_rate::rate_propagate, ["nper", "pmt", "pv", "fv"], when: when);
export_propagate!(rm_finite_ipmt_propagate, rm_finite_ipmt_propagate_f32, payment_parts::ipmt_propagate, ["rate", "nper", "pv", "fv"], per: count, when: when);
export_propagate!(rm_finite_ppmt_propagate, rm_finite_ppmt_propagate_f32, payment_parts::ppmt_propagate, ["rate", "nper", "pv", "fv"], per: count, when: when);
export_propagate!(rm_finite_annuity_pv_propagate, rm_finite_annuity_pv_propagate_f32, annuity::annuity_pv_propagate, ["rate", "nper", "payment"], when: when);
export_propagate!(rm_finite_annuity_fv_propagate, rm_finite_annuity_fv_propagate_f32, annuity::annuity_fv_propagate, ["rate", "nper", "payment"], when: when);
export_propagate!(
    rm_finite_growing_annuity_pv_propagate,
    rm_finite_growing_annuity_pv_propagate_f32,
    annuity::growing_annuity_pv_propagate,
    ["rate", "growth", "nper", "payment"],
);
export_propagate!(rm_finite_perpetuity_propagate, rm_finite_perpetuity_propagate_f32, annuity::perpetuity_propagate, ["rate", "payment"], when: when);
export_propagate!(
    rm_finite_growing_perpetuity_propagate,
    rm_finite_growing_perpetuity_propagate_f32,
    annuity::growing_perpetuity_propagate,
    ["rate", "growth", "payment"],
);
export_propagate!(rm_finite_sinking_fund_payment_propagate, rm_finite_sinking_fund_payment_propagate_f32, annuity::sinking_fund_payment_propagate, ["rate", "nper", "future_value"], when: when);
export_propagate!(rm_finite_straight_line_propagate, rm_finite_straight_line_propagate_f32, depreciation::straight_line_propagate, ["cost", "salvage"], life: count);
export_propagate!(rm_finite_declining_balance_propagate, rm_finite_declining_balance_propagate_f32, depreciation::declining_balance_propagate, ["cost", "salvage"], life: count, period: count);
export_propagate!(rm_finite_double_declining_balance_propagate, rm_finite_double_declining_balance_propagate_f32, depreciation::double_declining_balance_propagate, ["cost", "salvage"], life: count, period: count);
export_propagate!(rm_finite_sum_of_years_digits_propagate, rm_finite_sum_of_years_digits_propagate_f32, depreciation::sum_of_years_digits_propagate, ["cost", "salvage"], life: count, period: count);
export_propagate!(rm_finite_balance_after_propagate, rm_finite_balance_after_propagate_f32, amortization::balance_after_propagate, ["rate", "principal"], nper: count, k: count);
export_propagate!(rm_finite_total_interest_propagate, rm_finite_total_interest_propagate_f32, amortization::total_interest_propagate, ["rate", "principal"], nper: count);
export_propagate!(rm_finite_total_paid_propagate, rm_finite_total_paid_propagate_f32, amortization::total_paid_propagate, ["rate", "principal"], nper: count);
