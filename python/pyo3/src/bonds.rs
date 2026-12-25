//! Bond and day count functions: results are named tuples, as in the ctypes layer.
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyFloat};
use ricemath_finite_math::bonds::Bond;
use ricemath_finite_math::daycount::{Convention, Date};
use ricemath_finite_math::{Error, Float};
use ricemath_finite_math::{bonds as core_bonds, daycount as core_days};

use crate::errors::convert;

fn to_convention(code: i32, next: Option<Date>, frequency: u32) -> Result<Convention, Error> {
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
        $wide:ident, $single:ident, $imp:ident, $out:ty, $wrap:ident,
        fn($($arg:ident: $ty:ty),*) $body:block
    )+) => {
        $(
            fn $imp<T: Float>($($arg: $ty),*) -> PyResult<$out> $body
            #[pyfunction]
            fn $wide(py: Python<'_>, $($arg: $ty),*) -> PyResult<Py<PyAny>> {
                $wrap(py, $imp::<f64>($($arg),*)?)
            }
            #[pyfunction]
            fn $single(py: Python<'_>, $($arg: $ty),*) -> PyResult<Py<PyAny>> {
                $wrap(py, $imp::<f32>($($arg),*)?)
            }
        )+
        pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
            $(module.add_function(wrap_pyfunction!($wide, module)?)?;
            module.add_function(wrap_pyfunction!($single, module)?)?;)+
            module.add_function(wrap_pyfunction!(day_count_factor, module)?)?;
            module.add_function(wrap_pyfunction!(day_count_factor_f32, module)?)?;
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
    bond_price, bond_price_f32, bond_price_impl, (f64, f64, f64), wrap_price,
    fn(face: f64, coupon_rate: f64, frequency: u32, periods: u32, redemption: f64, next_coupon_fraction: f64, yield_rate: f64) {
        let b = make::<T>(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction);
        let p = core_bonds::bond_price(&b, T::from_f64(yield_rate)).map_err(convert)?;
        Ok((p.dirty.to_f64(), p.accrued.to_f64(), p.clean.to_f64()))
    }
    bond_duration, bond_duration_f32, bond_duration_impl, (f64, f64, f64, f64), wrap_duration,
    fn(face: f64, coupon_rate: f64, frequency: u32, periods: u32, redemption: f64, next_coupon_fraction: f64, yield_rate: f64) {
        let b = make::<T>(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction);
        let d = core_bonds::bond_duration(&b, T::from_f64(yield_rate)).map_err(convert)?;
        Ok((d.macaulay.to_f64(), d.modified.to_f64(), d.convexity.to_f64(), d.price_change_1bp.to_f64()))
    }
    bond_yield, bond_yield_f32, bond_yield_impl, f64, wrap_float,
    fn(dirty_price: f64, face: f64, coupon_rate: f64, frequency: u32, periods: u32, redemption: f64, next_coupon_fraction: f64) {
        let b = make::<T>(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction);
        Ok(core_bonds::bond_yield(T::from_f64(dirty_price), &b).map_err(convert)?.to_f64())
    }
    zero_coupon_price, zero_coupon_price_f32, zero_coupon_price_impl, f64, wrap_float,
    fn(face: f64, yield_rate: f64, frequency: u32, years: f64) {
        let r = core_bonds::zero_coupon_price(T::from_f64(face), T::from_f64(yield_rate), frequency, T::from_f64(years));
        Ok(r.map_err(convert)?.to_f64())
    }
    zero_coupon_yield, zero_coupon_yield_f32, zero_coupon_yield_impl, f64, wrap_float,
    fn(price: f64, face: f64, frequency: u32, years: f64) {
        let r = core_bonds::zero_coupon_yield(T::from_f64(price), T::from_f64(face), frequency, T::from_f64(years));
        Ok(r.map_err(convert)?.to_f64())
    }
}

fn day_count_impl<T: Float>(
    start: Date,
    end: Date,
    convention: i32,
    next_coupon: Option<Date>,
    frequency: u32,
) -> PyResult<(i64, i64, f64)> {
    let c = to_convention(convention, next_coupon, frequency).map_err(convert)?;
    let f = core_days::day_count_factor::<T>(start, end, c).map_err(convert)?;
    Ok((f.numerator, f.denominator, f.factor.to_f64()))
}
/// The day count factor of two dates: the whole-number fraction and the factor.
#[pyfunction]
#[pyo3(signature = (start, end, convention, next_coupon=None, frequency=0))]
fn day_count_factor(
    py: Python<'_>,
    start: Date,
    end: Date,
    convention: i32,
    next_coupon: Option<Date>,
    frequency: u32,
) -> PyResult<Py<PyAny>> {
    wrap_fraction(
        py,
        day_count_impl::<f64>(start, end, convention, next_coupon, frequency)?,
    )
}
/// The day count factor in binary32.
#[pyfunction]
#[pyo3(signature = (start, end, convention, next_coupon=None, frequency=0))]
fn day_count_factor_f32(
    py: Python<'_>,
    start: Date,
    end: Date,
    convention: i32,
    next_coupon: Option<Date>,
    frequency: u32,
) -> PyResult<Py<PyAny>> {
    wrap_fraction(
        py,
        day_count_impl::<f32>(start, end, convention, next_coupon, frequency)?,
    )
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

fn named<'py>(
    py: Python<'py>,
    class: &str,
    args: impl IntoPyObject<'py, Target = pyo3::types::PyTuple>,
) -> PyResult<Py<PyAny>> {
    let module = py.import("pyrmathfinitemath._native_pyo3")?;
    let tuple = args.into_pyobject(py).map_err(Into::into)?;
    Ok(module.getattr(class)?.call1(tuple)?.unbind())
}
fn wrap_price(py: Python<'_>, v: (f64, f64, f64)) -> PyResult<Py<PyAny>> {
    named(py, "BondPrice", v)
}
fn wrap_duration(py: Python<'_>, v: (f64, f64, f64, f64)) -> PyResult<Py<PyAny>> {
    named(py, "BondDuration", v)
}
fn wrap_fraction(py: Python<'_>, v: (i64, i64, f64)) -> PyResult<Py<PyAny>> {
    named(py, "DayCountFactor", v)
}
fn wrap_float(py: Python<'_>, v: f64) -> PyResult<Py<PyAny>> {
    Ok(PyFloat::new(py, v).into_any().unbind())
}

/// Make the result types in Python, so both layers return the same shapes.
pub(crate) fn add_types(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let ns = PyDict::new(py);
    py.run(
        c"from collections import namedtuple
from enum import IntEnum
class Convention(IntEnum):
    THIRTY_360_BOND_BASIS = 0
    THIRTY_360_EUROPEAN = 1
    ACTUAL_360 = 2
    ACTUAL_365_FIXED = 3
    ACTUAL_364 = 4
    ACTUAL_ACTUAL_ISDA = 5
    ACTUAL_ACTUAL_ICMA = 6
BondPrice = namedtuple('BondPrice', 'dirty accrued clean')
BondDuration = namedtuple('BondDuration', 'macaulay modified convexity price_change_1bp')
DayCountFactor = namedtuple('DayCountFactor', 'numerator denominator factor')
",
        Some(&ns),
        None,
    )?;
    for name in ["Convention", "BondPrice", "BondDuration", "DayCountFactor"] {
        if let Some(value) = ns.get_item(name)? {
            module.add(name, value)?;
        }
    }
    Ok(())
}
