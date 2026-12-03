//! Python bindings for the finite mathematics core.
mod errors;
mod tvm;
use pyo3::prelude::*;

#[pymodule]
fn ricemath_finite_math_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", ricemath_finite_math::VERSION)?;
    errors::register(module)?;
    tvm::register(module)
}
