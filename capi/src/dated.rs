//! C exports of the dated cash flow functions (`ricemath_finite_math::dated`).
//! All arrays have `count` elements. Dates are day numbers (64-bit whole numbers): the days
//! from any fixed day; only the differences to the first day count. The work and gradient
//! buffers of the Rust functions are made inside the call.
use super::{CallError, RmFiniteErrorDetail, finish, input_slice, scalar_boundary};
use ricemath_finite_math::dated;

macro_rules! dated_exports {
    ($ty:ident: $npv:ident, $irr:ident, $xnpv:ident, $xnpv_with:ident, $xirr:ident, $xirr_all:ident, $xnpv_u:ident, $xirr_u:ident) => {
        /// `dated::npv_dated`: `times` are in years.
        /// # Safety
        /// Arrays readable for `count` aligned values; `out` writable; `detail` null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $npv(
            rate: $ty,
            amounts: *const $ty,
            times: *const $ty,
            count: usize,
            out: *mut $ty,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            finish(
                scalar_boundary(
                    out,
                    0,
                    &["rate", "amounts", "times", "count", "out"],
                    |_| {
                        // SAFETY: the C caller guarantees readable arrays.
                        let (a, t) = unsafe {
                            (
                                input_slice(amounts, count, "amounts")?,
                                input_slice(times, count, "times")?,
                            )
                        };
                        dated::npv_dated(rate, a, t).map_err(CallError::Core)
                    },
                ),
                detail,
            )
        }
        /// `dated::irr_dated`: `times` are in years.
        /// # Safety
        /// As above.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $irr(
            amounts: *const $ty,
            times: *const $ty,
            count: usize,
            out: *mut $ty,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            finish(
                scalar_boundary(out, 0, &["amounts", "times", "count", "out"], |_| {
                    // SAFETY: the C caller guarantees readable arrays.
                    let (a, t) = unsafe {
                        (
                            input_slice(amounts, count, "amounts")?,
                            input_slice(times, count, "times")?,
                        )
                    };
                    dated::irr_dated(a, t).map_err(CallError::Core)
                }),
                detail,
            )
        }
        /// `dated::xnpv`: 365-day year, `day_numbers` as 64-bit whole numbers.
        /// # Safety
        /// As above.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $xnpv(
            rate: $ty,
            amounts: *const $ty,
            day_numbers: *const i64,
            count: usize,
            out: *mut $ty,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            finish(
                scalar_boundary(
                    out,
                    0,
                    &["rate", "amounts", "day_numbers", "count", "out"],
                    |_| {
                        // SAFETY: the C caller guarantees readable arrays.
                        let (a, d) = unsafe {
                            (
                                input_slice(amounts, count, "amounts")?,
                                input_slice(day_numbers, count, "day_numbers")?,
                            )
                        };
                        let mut work: Vec<$ty> = vec![0.0; count];
                        dated::xnpv(rate, a, d, &mut work).map_err(CallError::Core)
                    },
                ),
                detail,
            )
        }
        /// `dated::xnpv_with`: as xnpv with `year_days` days in a year.
        /// # Safety
        /// As above.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $xnpv_with(
            rate: $ty,
            amounts: *const $ty,
            day_numbers: *const i64,
            count: usize,
            year_days: $ty,
            out: *mut $ty,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            finish(
                scalar_boundary(
                    out,
                    0,
                    &[
                        "rate",
                        "amounts",
                        "day_numbers",
                        "count",
                        "year_days",
                        "out",
                    ],
                    |_| {
                        // SAFETY: the C caller guarantees readable arrays.
                        let (a, d) = unsafe {
                            (
                                input_slice(amounts, count, "amounts")?,
                                input_slice(day_numbers, count, "day_numbers")?,
                            )
                        };
                        let mut work: Vec<$ty> = vec![0.0; count];
                        dated::xnpv_with(rate, a, d, year_days, &mut work).map_err(CallError::Core)
                    },
                ),
                detail,
            )
        }
        /// `dated::xirr`: the rate nearest to `guess`.
        /// # Safety
        /// As above.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $xirr(
            amounts: *const $ty,
            day_numbers: *const i64,
            count: usize,
            guess: $ty,
            out: *mut $ty,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            finish(
                scalar_boundary(
                    out,
                    0,
                    &["amounts", "day_numbers", "count", "guess", "out"],
                    |_| {
                        // SAFETY: the C caller guarantees readable arrays.
                        let (a, d) = unsafe {
                            (
                                input_slice(amounts, count, "amounts")?,
                                input_slice(day_numbers, count, "day_numbers")?,
                            )
                        };
                        let mut work: Vec<$ty> = vec![0.0; count];
                        dated::xirr(a, d, guess, &mut work).map_err(CallError::Core)
                    },
                ),
                detail,
            )
        }
        /// `dated::xirr_all`: writes at most `out_len` roots to `out`, and their number to `found`.
        /// A short `out` gives the length error. `out` and `found` must be non-null.
        /// # Safety
        /// As above; `out` is writable for `out_len` values, `found` for one `usize`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $xirr_all(
            amounts: *const $ty,
            day_numbers: *const i64,
            count: usize,
            low: $ty,
            high: $ty,
            out: *mut $ty,
            out_len: usize,
            found: *mut usize,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            finish(
                scalar_boundary(
                    &mut (),
                    0,
                    &[
                        "amounts",
                        "day_numbers",
                        "count",
                        "low",
                        "high",
                        "out",
                        "out_len",
                        "found",
                    ],
                    |_| {
                        if out.is_null() {
                            return Err(CallError::Null("out"));
                        }
                        if found.is_null() {
                            return Err(CallError::Null("found"));
                        }
                        // SAFETY: the C caller guarantees readable arrays.
                        let (a, d) = unsafe {
                            (
                                input_slice(amounts, count, "amounts")?,
                                input_slice(day_numbers, count, "day_numbers")?,
                            )
                        };
                        let mut work: Vec<$ty> = vec![0.0; count];
                        let mut roots: Vec<$ty> = vec![0.0; out_len];
                        let n = dated::xirr_all(a, d, low, high, &mut roots, &mut work)
                            .map_err(CallError::Core)?;
                        for (i, r) in roots.iter().take(n).enumerate() {
                            // SAFETY: the caller gives `out_len` writable values and n <= out_len.
                            unsafe { out.add(i).write(*r) };
                        }
                        // SAFETY: `found` is non-null and writable.
                        unsafe { found.write(n) };
                        Ok(())
                    },
                ),
                detail,
            )
        }
        /// `dated::xnpv_u`: value and standard deviation (independent inputs).
        /// # Safety
        /// As above; `out_value` and `out_std_dev` writable for one value each.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $xnpv_u(
            rate: $ty,
            rate_std_dev: $ty,
            amounts: *const $ty,
            amount_std_devs: *const $ty,
            day_numbers: *const i64,
            count: usize,
            out_value: *mut $ty,
            out_std_dev: *mut $ty,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            finish(
                scalar_boundary(
                    &mut (),
                    0,
                    &[
                        "rate",
                        "rate_std_dev",
                        "amounts",
                        "amount_std_devs",
                        "day_numbers",
                        "count",
                        "out_value",
                        "out_std_dev",
                    ],
                    |_| {
                        if out_value.is_null() {
                            return Err(CallError::Null("out_value"));
                        }
                        if out_std_dev.is_null() {
                            return Err(CallError::Null("out_std_dev"));
                        }
                        // SAFETY: the C caller guarantees readable arrays.
                        let (a, s, d) = unsafe {
                            (
                                input_slice(amounts, count, "amounts")?,
                                input_slice(amount_std_devs, count, "amount_std_devs")?,
                                input_slice(day_numbers, count, "day_numbers")?,
                            )
                        };
                        let mut work: Vec<$ty> = vec![0.0; count];
                        let mut grad: Vec<$ty> = vec![0.0; count.saturating_add(1)];
                        let r = dated::xnpv_u(rate, rate_std_dev, a, s, d, &mut work, &mut grad)
                            .map_err(CallError::Core)?;
                        // SAFETY: both pointers are non-null and writable.
                        unsafe {
                            out_value.write(r.value);
                            out_std_dev.write(r.std_dev);
                        }
                        Ok(())
                    },
                ),
                detail,
            )
        }
        /// `dated::xirr_u`: rate and standard deviation (independent inputs).
        /// # Safety
        /// As above.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $xirr_u(
            amounts: *const $ty,
            amount_std_devs: *const $ty,
            day_numbers: *const i64,
            count: usize,
            guess: $ty,
            out_value: *mut $ty,
            out_std_dev: *mut $ty,
            detail: *mut RmFiniteErrorDetail,
        ) -> i32 {
            finish(
                scalar_boundary(
                    &mut (),
                    0,
                    &[
                        "amounts",
                        "amount_std_devs",
                        "day_numbers",
                        "count",
                        "guess",
                        "out_value",
                        "out_std_dev",
                    ],
                    |_| {
                        if out_value.is_null() {
                            return Err(CallError::Null("out_value"));
                        }
                        if out_std_dev.is_null() {
                            return Err(CallError::Null("out_std_dev"));
                        }
                        // SAFETY: the C caller guarantees readable arrays.
                        let (a, s, d) = unsafe {
                            (
                                input_slice(amounts, count, "amounts")?,
                                input_slice(amount_std_devs, count, "amount_std_devs")?,
                                input_slice(day_numbers, count, "day_numbers")?,
                            )
                        };
                        let mut work: Vec<$ty> = vec![0.0; count];
                        let mut grad: Vec<$ty> = vec![0.0; count];
                        let r = dated::xirr_u(a, s, d, guess, &mut work, &mut grad)
                            .map_err(CallError::Core)?;
                        // SAFETY: both pointers are non-null and writable.
                        unsafe {
                            out_value.write(r.value);
                            out_std_dev.write(r.std_dev);
                        }
                        Ok(())
                    },
                ),
                detail,
            )
        }
    };
}
dated_exports!(f64: rm_finite_npv_dated, rm_finite_irr_dated, rm_finite_xnpv, rm_finite_xnpv_with, rm_finite_xirr, rm_finite_xirr_all, rm_finite_xnpv_u, rm_finite_xirr_u);
dated_exports!(f32: rm_finite_npv_dated_f32, rm_finite_irr_dated_f32, rm_finite_xnpv_f32, rm_finite_xnpv_with_f32, rm_finite_xirr_f32, rm_finite_xirr_all_f32, rm_finite_xnpv_u_f32, rm_finite_xirr_u_f32);
