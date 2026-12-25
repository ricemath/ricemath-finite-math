//! Bond and day count functions: the core result as plain tuples, in the order of the C library.
use pyo3::prelude::*;
use ricemath_finite_math::{bonds as core_bonds, daycount as core_days};
use ricemath_finite_math::bonds::Bond;
use ricemath_finite_math::daycount::{Convention, Date};
use ricemath_finite_math::{Error, Float};

use crate::errors::convert;

fn convention(code: i32, next: Option<Date>, frequency: u32) -> Result<Convention, Error> {
    Ok(match code {
        0 => Convention::Thirty360BondBasis,
        1 => Convention::Thirty360European,
        2 => Convention::Actual360,
        3 => Convention::Actual365Fixed,
        4 => Convention::Actual364,
        5 => Convention::ActualActualIsda,
        6 => Convention::ActualActualIcma {
            next_coupon: next.unwrap_or((0, 0, 0)),
            frequency,
        },
        _ => {
            return Err(Error::InvalidInput {
                name: "convention",
                reason: "must be 0 to 6",
            });
        }
    })
}

macro_rules! both {
    ($(
        $wide:ident, $single:ident, $imp:ident, $out:ty,
        fn($($arg:ident: $ty:ty),*) $body:block
    )+) => {
        $(
            fn $imp<T: Float>($($arg: $ty),*) -> PyResult<$out> $body
            #[pyfunction]
            #[allow(clippy::too_many_arguments, reason = "one argument for each bond term")]
            fn $wide($($arg: $ty),*) -> PyResult<$out> { $imp::<f64>($($arg),*) }
            #[pyfunction]
            #[allow(clippy::too_many_arguments, reason = "one argument for each bond term")]
            fn $single($($arg: $ty),*) -> PyResult<$out> { $imp::<f32>($($arg),*) }
        )+
        pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
            $(module.add_function(wrap_pyfunction!($wide, module)?)?;
            module.add_function(wrap_pyfunction!($single, module)?)?;)+
            module.add_function(wrap_pyfunction!(days_between_py, module)?)?;
            module.add_function(wrap_pyfunction!(is_leap_year_py, module)?)
        }
    };
}
fn make<T: Float>(face: f64, c: f64, frequency: u32, periods: u32, red: f64, w: f64) -> Bond<T> {
    Bond {
        face: T::from_f64(face),
        coupon_rate: T::from_f64(c),
        frequency,
        periods,
        redemption: T::from_f64(red),
        next_coupon_fraction: T::from_f64(w),
    }
}
both! {
    bond_price, bond_price_f32, bond_price_impl, (f64, f64, f64),
    fn(face: f64, coupon_rate: f64, frequency: u32, periods: u32, redemption: f64, next_coupon_fraction: f64, yield_rate: f64) {
        let b = make::<T>(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction);
        let p = core_bonds::bond_price(&b, T::from_f64(yield_rate)).map_err(convert)?;
        Ok((p.dirty.to_f64(), p.accrued.to_f64(), p.clean.to_f64()))
    }
    bond_duration, bond_duration_f32, bond_duration_impl, (f64, f64, f64, f64),
    fn(face: f64, coupon_rate: f64, frequency: u32, periods: u32, redemption: f64, next_coupon_fraction: f64, yield_rate: f64) {
        let b = make::<T>(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction);
        let d = core_bonds::bond_duration(&b, T::from_f64(yield_rate)).map_err(convert)?;
        Ok((d.macaulay.to_f64(), d.modified.to_f64(), d.convexity.to_f64(), d.price_change_1bp.to_f64()))
    }
    bond_yield, bond_yield_f32, bond_yield_impl, f64,
    fn(dirty_price: f64, face: f64, coupon_rate: f64, frequency: u32, periods: u32, redemption: f64, next_coupon_fraction: f64) {
        let b = make::<T>(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction);
        Ok(core_bonds::bond_yield(T::from_f64(dirty_price), &b).map_err(convert)?.to_f64())
    }
    zero_coupon_price, zero_coupon_price_f32, zero_coupon_price_impl, f64,
    fn(face: f64, yield_rate: f64, frequency: u32, years: f64) {
        let r = core_bonds::zero_coupon_price(T::from_f64(face), T::from_f64(yield_rate), frequency, T::from_f64(years));
        Ok(r.map_err(convert)?.to_f64())
    }
    zero_coupon_yield, zero_coupon_yield_f32, zero_coupon_yield_impl, f64,
    fn(price: f64, face: f64, frequency: u32, years: f64) {
        let r = core_bonds::zero_coupon_yield(T::from_f64(price), T::from_f64(face), frequency, T::from_f64(years));
        Ok(r.map_err(convert)?.to_f64())
    }
    day_count_factor, day_count_factor_f32, day_count_factor_impl, (i64, i64, f64),
    fn(start: Date, end: Date, convention_code: i32, next_coupon: Option<Date>, frequency: u32) {
        let c = convention(convention_code, next_coupon, frequency).map_err(convert)?;
        let f = core_days::day_count_factor::<T>(start, end, c).map_err(convert)?;
        Ok((f.numerator, f.denominator, f.factor.to_f64()))
    }
}

/// Days from `start` to `end`.
#[pyfunction(name = "days_between")]
fn days_between_py(start: Date, end: Date) -> PyResult<i64> {
    core_days::days_between(start, end).map_err(convert)
}
/// True for a leap year.
#[pyfunction(name = "is_leap_year")]
fn is_leap_year_py(year: i32) -> bool {
    core_days::is_leap_year(year)
}
