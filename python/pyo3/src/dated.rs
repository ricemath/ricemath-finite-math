//! Present value and rate of return for cash flows on dates, in f64 and f32.
#![allow(clippy::needless_pass_by_value, reason = "the macro wrapper passes Python arguments by value")]
use crate::arrays::conv;
use crate::errors::convert;
use pyo3::prelude::*;
use ricemath_finite_math::{Float, dated};

/// The room for the roots of `xirr_all`.
const MAX_ROOTS: usize = 64;

/// A day number: a whole number, or a `datetime.date` (a time of day is cut to its day).
fn days(values: &[Bound<'_, PyAny>]) -> PyResult<Vec<i64>> {
    values
        .iter()
        .map(|v| {
            if v.hasattr("toordinal")? {
                v.call_method0("toordinal")?.extract::<i64>()
            } else {
                v.extract::<i64>()
            }
        })
        .collect()
}
fn zeros<T: Float>(len: usize) -> Vec<T> {
    vec![T::ZERO; len]
}
fn wide<T: Float>(values: &[T]) -> Vec<f64> {
    values.iter().map(|&v| v.to_f64()).collect()
}

fn npv_dated<T: Float>(rate: f64, amounts: Vec<f64>, times: Vec<f64>) -> PyResult<f64> {
    let (a, t) = (conv::<T>(amounts), conv::<T>(times));
    dated::npv_dated(T::from_f64(rate), &a, &t)
        .map(T::to_f64)
        .map_err(convert)
}
fn irr_dated<T: Float>(amounts: Vec<f64>, times: Vec<f64>) -> PyResult<f64> {
    let (a, t) = (conv::<T>(amounts), conv::<T>(times));
    dated::irr_dated(&a, &t).map(T::to_f64).map_err(convert)
}
fn xnpv<T: Float>(rate: f64, amounts: Vec<f64>, dates: Vec<Bound<'_, PyAny>>) -> PyResult<f64> {
    let (a, d) = (conv::<T>(amounts), days(&dates)?);
    let mut work = zeros::<T>(a.len());
    dated::xnpv(T::from_f64(rate), &a, &d, &mut work)
        .map(T::to_f64)
        .map_err(convert)
}
fn xnpv_with<T: Float>(
    rate: f64,
    amounts: Vec<f64>,
    dates: Vec<Bound<'_, PyAny>>,
    year_days: f64,
) -> PyResult<f64> {
    let (a, d) = (conv::<T>(amounts), days(&dates)?);
    let mut work = zeros::<T>(a.len());
    dated::xnpv_with(T::from_f64(rate), &a, &d, T::from_f64(year_days), &mut work)
        .map(T::to_f64)
        .map_err(convert)
}
fn xirr<T: Float>(amounts: Vec<f64>, dates: Vec<Bound<'_, PyAny>>, guess: f64) -> PyResult<f64> {
    let (a, d) = (conv::<T>(amounts), days(&dates)?);
    let mut work = zeros::<T>(a.len());
    dated::xirr(&a, &d, T::from_f64(guess), &mut work)
        .map(T::to_f64)
        .map_err(convert)
}
fn xirr_all<T: Float>(
    amounts: Vec<f64>,
    dates: Vec<Bound<'_, PyAny>>,
    low: f64,
    high: f64,
) -> PyResult<Vec<f64>> {
    let (a, d) = (conv::<T>(amounts), days(&dates)?);
    let (mut out, mut work) = (zeros::<T>(MAX_ROOTS), zeros::<T>(a.len()));
    let found = dated::xirr_all(
        &a,
        &d,
        T::from_f64(low),
        T::from_f64(high),
        &mut out,
        &mut work,
    )
    .map_err(convert)?;
    out.truncate(found);
    Ok(wide(&out))
}
fn xnpv_u<T: Float>(
    rate: f64,
    rate_std_dev: f64,
    amounts: Vec<f64>,
    amount_std_devs: Vec<f64>,
    dates: Vec<Bound<'_, PyAny>>,
) -> PyResult<(f64, f64)> {
    let (a, s, d) = (
        conv::<T>(amounts),
        conv::<T>(amount_std_devs),
        days(&dates)?,
    );
    let (mut work, mut grad) = (zeros::<T>(a.len()), zeros::<T>(a.len() + 1));
    let r = dated::xnpv_u(
        T::from_f64(rate),
        T::from_f64(rate_std_dev),
        &a,
        &s,
        &d,
        &mut work,
        &mut grad,
    )
    .map_err(convert)?;
    Ok((r.value.to_f64(), r.std_dev.to_f64()))
}
fn xirr_u<T: Float>(
    amounts: Vec<f64>,
    amount_std_devs: Vec<f64>,
    dates: Vec<Bound<'_, PyAny>>,
    guess: f64,
) -> PyResult<(f64, f64)> {
    let (a, s, d) = (
        conv::<T>(amounts),
        conv::<T>(amount_std_devs),
        days(&dates)?,
    );
    let (mut work, mut grad) = (zeros::<T>(a.len()), zeros::<T>(a.len()));
    let r = dated::xirr_u(&a, &s, &d, T::from_f64(guess), &mut work, &mut grad).map_err(convert)?;
    Ok((r.value.to_f64(), r.std_dev.to_f64()))
}

macro_rules! dated_functions {
    ($($wide:ident, $single:ident, ($($arg:ident: $ty:ty),*) -> $ret:ty $(, $sig:tt)?;)+) => {
        mod py {
            use super::*;
            $(
                #[pyfunction]
                $(#[pyo3(signature = $sig)])?
                pub(super) fn $wide($($arg: $ty),*) -> PyResult<$ret> {
                    super::$wide::<f64>($($arg),*)
                }
                #[pyfunction]
                $(#[pyo3(signature = $sig)])?
                pub(super) fn $single($($arg: $ty),*) -> PyResult<$ret> {
                    super::$wide::<f32>($($arg),*)
                }
            )+
        }
        pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
            $(module.add_function(wrap_pyfunction!(py::$wide, module)?)?;
            module.add_function(wrap_pyfunction!(py::$single, module)?)?;)+
            Ok(())
        }
    };
}
dated_functions! {
    npv_dated, npv_dated_f32, (rate: f64, amounts: Vec<f64>, times: Vec<f64>) -> f64;
    irr_dated, irr_dated_f32, (amounts: Vec<f64>, times: Vec<f64>) -> f64;
    xnpv, xnpv_f32, (rate: f64, amounts: Vec<f64>, dates: Vec<Bound<'_, PyAny>>) -> f64;
    xnpv_with, xnpv_with_f32, (rate: f64, amounts: Vec<f64>, dates: Vec<Bound<'_, PyAny>>, year_days: f64) -> f64;
    xirr, xirr_f32, (amounts: Vec<f64>, dates: Vec<Bound<'_, PyAny>>, guess: f64) -> f64, (amounts, dates, guess = 0.1);
    xirr_all, xirr_all_f32, (amounts: Vec<f64>, dates: Vec<Bound<'_, PyAny>>, low: f64, high: f64) -> Vec<f64>;
    xnpv_u, xnpv_u_f32, (rate: f64, rate_std_dev: f64, amounts: Vec<f64>, amount_std_devs: Vec<f64>, dates: Vec<Bound<'_, PyAny>>) -> (f64, f64);
    xirr_u, xirr_u_f32, (amounts: Vec<f64>, amount_std_devs: Vec<f64>, dates: Vec<Bound<'_, PyAny>>, guess: f64) -> (f64, f64), (amounts, amount_std_devs, dates, guess = 0.1);
}
