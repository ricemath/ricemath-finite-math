//! Time-value functions preserve the scalar core's input and result bits.
use pyo3::prelude::*;
use ricemath_finite_math::{Float, payment_parts, periods_rate, tvm};

/// Payment timing: the integer 0 (end) or 1 (begin), as the Python `When` `IntEnum` gives it.
pub(crate) fn when_of(when: i64) -> PyResult<ricemath_finite_math::When> {
    match when {
        0 => Ok(ricemath_finite_math::When::End),
        1 => Ok(ricemath_finite_math::When::Begin),
        _ => Err(pyo3::exceptions::PyValueError::new_err(
            "when must be 0 or 1",
        )),
    }
}
macro_rules! functions {
    ($($wide:ident, $single:ident, $module:ident::$core:ident, ($($arg:ident),*) $(, $per:ident, ($($tail:ident),*))?;)+) => {
        $(
            #[pyfunction(signature = ($($arg,)* $($per, $($tail,)*)? when=0))]
            fn $wide($($arg: f64,)* $($per: u32, $($tail: f64,)*)? when: i64) -> PyResult<f64> {
                $module::$core($($arg,)* $($per, $($tail,)*)? when_of(when)?).map_err(crate::errors::convert)
            }
            #[pyfunction(signature = ($($arg,)* $($per, $($tail,)*)? when=0))]
            fn $single($($arg: f64,)* $($per: u32, $($tail: f64,)*)? when: i64) -> PyResult<f64> {
                $module::$core($(f32::from_f64($arg),)* $($per, $(f32::from_f64($tail),)*)? when_of(when)?)
                    .map(f64::from).map_err(crate::errors::convert)
            }
        )+
        pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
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
