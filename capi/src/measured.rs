//! C exports `rm_finite_math_<name>_u` and `_f32_u`: each real input is a measured value and the
//! output is one measured value with a note. The numbers come from the core `_propagate` calls, so
//! they have the bits of the `_u` calls. On a nonzero status the output memory is not touched.
use super::propagate::{Raw, done, run, when_arg};
use super::{
    Fault, RM_FINITE_NULL_POINTER, RmFiniteErrorDetail, RmMeasured, RmMeasuredF32, RmMeasuredOut,
    RmMeasuredOutF32, make_code,
};
use ricemath_finite_math::Error;
use ricemath_finite_math::uncertain::UncertainError;

macro_rules! m_ty {
    ($m:ident, m) => {
        $m
    };
    ($m:ident, c) => {
        u32
    };
    ($m:ident, w) => {
        i32
    };
}
macro_rules! m_take {
    ($name:ident, m, $x:ident, $sd:ident, $i:ident) => {
        if let (Some(a), Some(b)) = ($x.get_mut($i), $sd.get_mut($i)) {
            *a = $name.value;
            *b = $name.std_dev;
        }
        $i += 1;
    };
    ($name:ident, c, $x:ident, $sd:ident, $i:ident) => {};
    ($name:ident, w, $x:ident, $sd:ident, $i:ident) => {};
}
macro_rules! m_extra {
    ($args:ident, $name:ident, c) => {
        Ok::<u32, Fault>($name)
    };
    ($args:ident, $name:ident, w) => {
        when_arg($name, $args)
    };
}

macro_rules! export_u {
    ($f64:ident, $f32:ident, $module:ident::$core:ident, [$($real:literal),+],
     ($($arg:ident: $ak:ident),+), ($($ex:ident: $ek:ident),*)) => {
        export_u!(@one $f64, f64, RmMeasured, RmMeasuredOut, $module::$core, [$($real),+], ($($arg: $ak),+), ($($ex: $ek),*));
        export_u!(@one $f32, f32, RmMeasuredF32, RmMeasuredOutF32, $module::$core, [$($real),+], ($($arg: $ak),+), ($($ex: $ek),*));
    };
    (@one $name:ident, $float:ident, $m:ident, $o:ident, $module:ident::$core:ident,
     [$($real:literal),+], ($($arg:ident: $ak:ident),+), ($($ex:ident: $ek:ident),*)) => {
        #[doc = concat!("C wrapper for `", stringify!($module), "::", stringify!($core), "` with measured inputs.")]
        /// Each real input is a measured value, in the order of the plain call. Returns 0, or the
        /// error code; `out` is written only when the status is 0, and the caller must inspect its note.
        /// # Safety
        /// Non-null `out` and `detail` must be aligned and valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($arg: m_ty!($m, $ak),)+
            out: *mut $o,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            let args: &[&str] = &[$(stringify!($arg),)+ "out"];
            let names: [&'static str; [$($real),+].len()] = [$($real),+];
            let mut x = [<$float>::default(); [$($real),+].len()];
            let mut sd = [<$float>::default(); [$($real),+].len()];
            let mut i = 0usize;
            $(m_take!($arg, $ak, x, sd, i);)+
            let _ = i;
            $(let $ex = m_extra!(args, $ex, $ek);)*
            let r = (|| {
                if out.is_null() {
                    return Err(Fault {
                        code: make_code(RM_FINITE_NULL_POINTER, Some("out"), args),
                        field: "out",
                        reason: "the pointer is null",
                        ..super::fault_of(&Error::Singular, &[])
                    });
                }
                let (mut ov, mut os, mut on) = (<$float>::default(), <$float>::default(), 0i32);
                let raw = Raw {
                    value: x.as_ptr(),
                    std_dev: sd.as_ptr(),
                    corr: core::ptr::null(),
                    out_value: &raw mut ov,
                    out_std_dev: &raw mut os,
                    out_note: &raw mut on,
                    out_grad: core::ptr::null_mut(),
                };
                let extras: Result<(), Fault> = Ok(()) $(.and($ex.clone().map(|_| ())))*;
                $(let $ex = $ex.ok();)*
                run(&raw, &names, args, extras, |x, sd, c| {
                    $(let Some($ex) = $ex else { return Err(UncertainError::Plain(Error::Singular)); };)*
                    ricemath_finite_math::$module::$core(x, sd, c, $($ex),*)
                })?;
                // SAFETY: out is non-null and the caller gives valid writable storage.
                unsafe { out.write($o { value: ov, std_dev: os, note: on }) };
                Ok(())
            })();
            done(r, detail)
        }
    };
}

// The C arguments in order, then the non-real arguments in the order of the core call.
export_u!(rm_finite_math_fv_u, rm_finite_math_fv_f32_u, tvm::fv_propagate, ["rate", "nper", "pmt", "pv"], (rate: m, nper: m, pmt: m, pv: m, when: w), (when: w));
export_u!(rm_finite_math_pv_u, rm_finite_math_pv_f32_u, tvm::pv_propagate, ["rate", "nper", "pmt", "fv"], (rate: m, nper: m, pmt: m, fv: m, when: w), (when: w));
export_u!(rm_finite_math_pmt_u, rm_finite_math_pmt_f32_u, tvm::pmt_propagate, ["rate", "nper", "pv", "fv"], (rate: m, nper: m, pv: m, fv: m, when: w), (when: w));
export_u!(rm_finite_math_nper_u, rm_finite_math_nper_f32_u, periods_rate::nper_propagate, ["rate", "pmt", "pv", "fv"], (rate: m, pmt: m, pv: m, fv: m, when: w), (when: w));
export_u!(rm_finite_math_rate_u, rm_finite_math_rate_f32_u, periods_rate::rate_propagate, ["nper", "pmt", "pv", "fv"], (nper: m, pmt: m, pv: m, fv: m, when: w), (when: w));
export_u!(rm_finite_math_ipmt_u, rm_finite_math_ipmt_f32_u, payment_parts::ipmt_propagate, ["rate", "nper", "pv", "fv"], (rate: m, per: c, nper: m, pv: m, fv: m, when: w), (per: c, when: w));
export_u!(rm_finite_math_ppmt_u, rm_finite_math_ppmt_f32_u, payment_parts::ppmt_propagate, ["rate", "nper", "pv", "fv"], (rate: m, per: c, nper: m, pv: m, fv: m, when: w), (per: c, when: w));
export_u!(rm_finite_math_simple_interest_u, rm_finite_math_simple_interest_f32_u, interest::simple_interest_propagate, ["principal", "rate", "time"], (principal: m, rate: m, time: m), ());
export_u!(rm_finite_math_compound_amount_u, rm_finite_math_compound_amount_f32_u, interest::compound_amount_propagate, ["principal", "annual_rate", "years"], (principal: m, annual_rate: m, periods_per_year: c, years: m), (periods_per_year: c));
export_u!(rm_finite_math_continuous_amount_u, rm_finite_math_continuous_amount_f32_u, interest::continuous_amount_propagate, ["principal", "annual_rate", "years"], (principal: m, annual_rate: m, years: m), ());
export_u!(rm_finite_math_effective_rate_u, rm_finite_math_effective_rate_f32_u, interest::effective_rate_propagate, ["nominal_rate"], (nominal_rate: m, periods_per_year: c), (periods_per_year: c));
export_u!(rm_finite_math_nominal_rate_u, rm_finite_math_nominal_rate_f32_u, interest::nominal_rate_propagate, ["effective_rate"], (effective_rate: m, periods_per_year: c), (periods_per_year: c));
export_u!(rm_finite_math_time_to_multiple_u, rm_finite_math_time_to_multiple_f32_u, interest::time_to_multiple_propagate, ["rate", "multiple"], (rate: m, multiple: m), ());
export_u!(rm_finite_math_annuity_pv_u, rm_finite_math_annuity_pv_f32_u, annuity::annuity_pv_propagate, ["rate", "nper", "payment"], (rate: m, nper: m, payment: m, when: w), (when: w));
export_u!(rm_finite_math_annuity_fv_u, rm_finite_math_annuity_fv_f32_u, annuity::annuity_fv_propagate, ["rate", "nper", "payment"], (rate: m, nper: m, payment: m, when: w), (when: w));
export_u!(rm_finite_math_growing_annuity_pv_u, rm_finite_math_growing_annuity_pv_f32_u, annuity::growing_annuity_pv_propagate, ["rate", "growth", "nper", "payment"], (rate: m, growth: m, nper: m, payment: m), ());
export_u!(rm_finite_math_perpetuity_u, rm_finite_math_perpetuity_f32_u, annuity::perpetuity_propagate, ["rate", "payment"], (rate: m, payment: m, when: w), (when: w));
export_u!(rm_finite_math_growing_perpetuity_u, rm_finite_math_growing_perpetuity_f32_u, annuity::growing_perpetuity_propagate, ["rate", "growth", "payment"], (rate: m, growth: m, payment: m), ());
export_u!(rm_finite_math_sinking_fund_payment_u, rm_finite_math_sinking_fund_payment_f32_u, annuity::sinking_fund_payment_propagate, ["rate", "nper", "future_value"], (rate: m, nper: m, future_value: m, when: w), (when: w));
export_u!(rm_finite_math_straight_line_u, rm_finite_math_straight_line_f32_u, depreciation::straight_line_propagate, ["cost", "salvage"], (cost: m, salvage: m, life: c), (life: c));
export_u!(rm_finite_math_declining_balance_u, rm_finite_math_declining_balance_f32_u, depreciation::declining_balance_propagate, ["cost", "salvage"], (cost: m, salvage: m, life: c, period: c), (life: c, period: c));
export_u!(rm_finite_math_double_declining_balance_u, rm_finite_math_double_declining_balance_f32_u, depreciation::double_declining_balance_propagate, ["cost", "salvage"], (cost: m, salvage: m, life: c, period: c), (life: c, period: c));
export_u!(rm_finite_math_sum_of_years_digits_u, rm_finite_math_sum_of_years_digits_f32_u, depreciation::sum_of_years_digits_propagate, ["cost", "salvage"], (cost: m, salvage: m, life: c, period: c), (life: c, period: c));
export_u!(rm_finite_math_balance_after_u, rm_finite_math_balance_after_f32_u, amortization::balance_after_propagate, ["rate", "principal"], (rate: m, nper: c, principal: m, k: c), (nper: c, k: c));
export_u!(rm_finite_math_total_interest_u, rm_finite_math_total_interest_f32_u, amortization::total_interest_propagate, ["rate", "principal"], (rate: m, nper: c, principal: m), (nper: c));
export_u!(rm_finite_math_total_paid_u, rm_finite_math_total_paid_f32_u, amortization::total_paid_propagate, ["rate", "principal"], (rate: m, nper: c, principal: m), (nper: c));
