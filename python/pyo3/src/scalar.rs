//! Scalar functions preserve the core's input and result bits in f64 and f32.
use crate::tvm::When;
use pyo3::prelude::*;
use ricemath_finite_math::Float;

/// Narrows a Python-side argument to the type the core function expects.
pub(crate) trait Narrow<T> {
    /// Converts the argument.
    fn narrow(self) -> T;
}
impl Narrow<f64> for f64 {
    fn narrow(self) -> f64 {
        self
    }
}
impl Narrow<f32> for f64 {
    fn narrow(self) -> f32 {
        f32::from_f64(self)
    }
}
impl Narrow<u32> for u32 {
    fn narrow(self) -> u32 {
        self
    }
}

/// One loan payment.
#[derive(Clone, Copy, Debug, PartialEq)]
#[pyclass(frozen, eq, get_all, module = "pyrmathfinitemath._native_pyo3")]
pub(crate) struct Period {
    number: u32,
    payment: f64,
    interest: f64,
    principal: f64,
    balance: f64,
}
fn periods<T: Float>(rate: T, nper: u32, principal: T) -> PyResult<Vec<Period>> {
    let rows =
        ricemath_finite_math::schedule(rate, nper, principal).map_err(crate::errors::convert)?;
    Ok(rows
        .map(|p| Period {
            number: p.number,
            payment: p.payment.to_f64(),
            interest: p.interest.to_f64(),
            principal: p.principal.to_f64(),
            balance: p.balance.to_f64(),
        })
        .collect())
}
#[pyfunction]
fn schedule(rate: f64, nper: u32, principal: f64) -> PyResult<Vec<Period>> {
    periods::<f64>(rate, nper, principal)
}
#[pyfunction]
fn schedule_f32(rate: f64, nper: u32, principal: f64) -> PyResult<Vec<Period>> {
    periods::<f32>(rate.narrow(), nper, principal.narrow())
}

macro_rules! scalars {
    ($($wide:ident, $single:ident, ($($arg:ident: $ty:ident),*) $(, $w:ident)?;)+) => {
        $(
            #[pyfunction]
            #[pyo3(signature = ($($arg,)* $($w = When::End)?))]
            fn $wide($($arg: $ty,)* $($w: When)?) -> PyResult<f64> {
                ricemath_finite_math::$wide::<f64>($($arg.narrow(),)* $($w.into())?)
                    .map_err(crate::errors::convert)
            }
            #[pyfunction]
            #[pyo3(signature = ($($arg,)* $($w = When::End)?))]
            fn $single($($arg: $ty,)* $($w: When)?) -> PyResult<f64> {
                ricemath_finite_math::$wide::<f32>($($arg.narrow(),)* $($w.into())?)
                    .map(f64::from).map_err(crate::errors::convert)
            }
        )+
        pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
            module.add_class::<Period>()?;
            module.add_function(wrap_pyfunction!(schedule, module)?)?;
            module.add_function(wrap_pyfunction!(schedule_f32, module)?)?;
            $(module.add_function(wrap_pyfunction!($wide, module)?)?;
            module.add_function(wrap_pyfunction!($single, module)?)?;)+
            Ok(())
        }
    };
}
scalars! {
    simple_interest, simple_interest_f32, (principal: f64, rate: f64, time: f64);
    compound_amount, compound_amount_f32, (principal: f64, annual_rate: f64, periods_per_year: u32, years: f64);
    continuous_amount, continuous_amount_f32, (principal: f64, annual_rate: f64, years: f64);
    effective_rate, effective_rate_f32, (nominal_rate: f64, periods_per_year: u32);
    nominal_rate, nominal_rate_f32, (effective_rate: f64, periods_per_year: u32);
    time_to_multiple, time_to_multiple_f32, (rate: f64, multiple: f64);
    annuity_pv, annuity_pv_f32, (rate: f64, nper: f64, payment: f64), when;
    annuity_fv, annuity_fv_f32, (rate: f64, nper: f64, payment: f64), when;
    growing_annuity_pv, growing_annuity_pv_f32, (rate: f64, growth: f64, nper: f64, payment: f64);
    perpetuity, perpetuity_f32, (rate: f64, payment: f64), when;
    growing_perpetuity, growing_perpetuity_f32, (rate: f64, growth: f64, payment: f64);
    sinking_fund_payment, sinking_fund_payment_f32, (rate: f64, nper: f64, future_value: f64), when;
    straight_line, straight_line_f32, (cost: f64, salvage: f64, life: u32);
    declining_balance, declining_balance_f32, (cost: f64, salvage: f64, life: u32, period: u32);
    double_declining_balance, double_declining_balance_f32, (cost: f64, salvage: f64, life: u32, period: u32);
    sum_of_years_digits, sum_of_years_digits_f32, (cost: f64, salvage: f64, life: u32, period: u32);
    balance_after, balance_after_f32, (rate: f64, nper: u32, principal: f64, k: u32);
    total_interest, total_interest_f32, (rate: f64, nper: u32, principal: f64);
    total_paid, total_paid_f32, (rate: f64, nper: u32, principal: f64);
}
