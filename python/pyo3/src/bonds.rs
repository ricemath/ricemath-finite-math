//! Bond and day count functions: the core result as plain tuples, in the order of the C library.
use pyo3::prelude::*;
use ricemath_finite_math::bonds::{
    Bond, bond_duration, bond_price, bond_yield, zero_coupon_price, zero_coupon_yield,
};
use ricemath_finite_math::daycount::{Convention, Date, day_count_factor, days_between, is_leap_year};
use ricemath_finite_math::{Error, Float};

use crate::errors::convert;

type Spec = (f64, f64, u32, u32, f64, f64);

fn bond<T: Float>(s: Spec) -> Bond<T> {
    Bond {
        face: T::from_f64(s.0),
        coupon_rate: T::from_f64(s.1),
        frequency: s.2,
        periods: s.3,
        redemption: T::from_f64(s.4),
        next_coupon_fraction: T::from_f64(s.5),
    }
}

fn price<T: Float>(s: Spec, y: f64) -> PyResult<(f64, f64, f64)> {
    let p = bond_price(&bond::<T>(s), T::from_f64(y)).map_err(convert)?;
    Ok((p.dirty.to_f64(), p.accrued.to_f64(), p.clean.to_f64()))
}
fn duration<T: Float>(s: Spec, y: f64) -> PyResult<(f64, f64, f64, f64)> {
    let d = bond_duration(&bond::<T>(s), T::from_f64(y)).map_err(convert)?;
    Ok((
        d.macaulay.to_f64(),
        d.modified.to_f64(),
        d.convexity.to_f64(),
        d.price_change_1bp.to_f64(),
    ))
}
fn solve<T: Float>(dirty: f64, s: Spec) -> PyResult<f64> {
    Ok(bond_yield(T::from_f64(dirty), &bond::<T>(s)).map_err(convert)?.to_f64())
}
fn zero_price<T: Float>(face: f64, y: f64, f: u32, years: f64) -> PyResult<f64> {
    let r = zero_coupon_price(T::from_f64(face), T::from_f64(y), f, T::from_f64(years));
    Ok(r.map_err(convert)?.to_f64())
}
fn zero_yield<T: Float>(price: f64, face: f64, f: u32, years: f64) -> PyResult<f64> {
    let r = zero_coupon_yield(T::from_f64(price), T::from_f64(face), f, T::from_f64(years));
    Ok(r.map_err(convert)?.to_f64())
}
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
fn factor<T: Float>(
    start: Date,
    end: Date,
    code: i32,
    next: Option<Date>,
    frequency: u32,
) -> PyResult<(i64, i64, f64)> {
    let c = convention(code, next, frequency).map_err(convert)?;
    let f = day_count_factor::<T>(start, end, c).map_err(convert)?;
    Ok((f.numerator, f.denominator, f.factor.to_f64()))
}

macro_rules! bonds {
    ($($wide:ident, $single:ident, $kind:ty, $body:ident ($($arg:ident: $ty:ty),*);)+) => {
        $(
            #[pyfunction]
            #[allow(clippy::too_many_arguments, reason = "one argument for each bond term")]
            fn $wide($($arg: $ty),*) -> PyResult<$kind> { $body::<f64>($($arg),*) }
            #[pyfunction]
            #[allow(clippy::too_many_arguments, reason = "one argument for each bond term")]
            fn $single($($arg: $ty),*) -> PyResult<$kind> { $body::<f32>($($arg),*) }
        )+
    };
}
bonds! {
    bond_price_py, bond_price_f32_py, (f64, f64, f64), price(s: Spec, y: f64);
    bond_duration_py, bond_duration_f32_py, (f64, f64, f64, f64), duration(s: Spec, y: f64);
    bond_yield_py, bond_yield_f32_py, f64, solve(dirty: f64, s: Spec);
    zero_coupon_price_py, zero_coupon_price_f32_py, f64, zero_price(face: f64, y: f64, f: u32, years: f64);
    zero_coupon_yield_py, zero_coupon_yield_f32_py, f64, zero_yield(price: f64, face: f64, f: u32, years: f64);
    day_count_factor_py, day_count_factor_f32_py, (i64, i64, f64),
        factor(start: Date, end: Date, code: i32, next: Option<Date>, frequency: u32);
}

/// Days from `start` to `end`.
#[pyfunction(name = "days_between")]
fn days_between_py(start: Date, end: Date) -> PyResult<i64> {
    days_between(start, end).map_err(convert)
}
/// True for a leap year.
#[pyfunction(name = "is_leap_year")]
fn is_leap_year_py(year: i32) -> bool {
    is_leap_year(year)
}

/// Adds the functions to the module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident => $n:literal),+) => { $(
            module.add($n, wrap_pyfunction!($f, module)?)?;
            module.add_function(wrap_pyfunction!($f, module)?.setattr("__name__", $n).map(|()| wrap_pyfunction!($f, module))??)?;
        )+ };
    }
    let _ = &add;
    Ok(())
}
