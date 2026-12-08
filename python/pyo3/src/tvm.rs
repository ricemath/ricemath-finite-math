//! Time-value functions preserve the scalar core's input and result bits.
use pyo3::prelude::*;
use ricemath_finite_math::{Float, payment_parts, periods_rate, tvm};

/// Payment timing within each period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[pyclass(eq, eq_int, from_py_object, module = "pyrmathfinitemath._native_pyo3")]
pub(crate) enum When {
    /// Payments at the end of the period.
    #[pyo3(name = "END")]
    End = 0,
    /// Payments at the beginning of the period.
    #[pyo3(name = "BEGIN")]
    Begin = 1,
}
impl From<When> for ricemath_finite_math::When {
    fn from(when: When) -> Self {
        match when {
            When::End => Self::End,
            When::Begin => Self::Begin,
        }
    }
}
macro_rules! functions {
    ($($wide:ident, $single:ident, $module:ident::$core:ident, ($($arg:ident),*) $(, $per:ident, ($($tail:ident),*))?;)+) => {
        $(
            #[pyfunction(signature = ($($arg,)* $($per, $($tail,)*)? when=When::End))]
            fn $wide($($arg: f64,)* $($per: u32, $($tail: f64,)*)? when: When) -> PyResult<f64> {
                $module::$core($($arg,)* $($per, $($tail,)*)? when.into()).map_err(crate::errors::convert)
            }
            #[pyfunction(signature = ($($arg,)* $($per, $($tail,)*)? when=When::End))]
            fn $single($($arg: f64,)* $($per: u32, $($tail: f64,)*)? when: When) -> PyResult<f64> {
                $module::$core($(f32::from_f64($arg),)* $($per, $(f32::from_f64($tail),)*)? when.into())
                    .map(f64::from).map_err(crate::errors::convert)
            }
        )+
        pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
            module.add_class::<When>()?;
            $(module.add_function(wrap_pyfunction!($wide, module)?)?;
            module.add_function(wrap_pyfunction!($single, module)?)?;)+
            Ok(())
        }
    };
}
functions! {
    fv, fv_f32, tvm::fv, (rate, nper, pmt, pv);
    pv, pv_f32, tvm::pv, (rate, nper, pmt, fv);
    pmt, pmt_f32, tvm::pmt, (rate, nper, pv, fv);
    nper, nper_f32, periods_rate::nper, (rate, pmt, pv, fv);
    rate, rate_f32, periods_rate::rate, (nper, pmt, pv, fv);
    ipmt, ipmt_f32, payment_parts::ipmt, (rate), per, (nper, pv, fv);
    ppmt, ppmt_f32, payment_parts::ppmt, (rate), per, (nper, pv, fv);
}
