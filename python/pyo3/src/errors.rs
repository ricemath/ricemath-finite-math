//! Stateless translation of core errors into typed Python exceptions.
use pyo3::{create_exception, exceptions::PyException, prelude::*};
use ricemath_finite_math::Error;

create_exception!(
    ricemath_finite_math_pyo3,
    FiniteMathError,
    PyException,
    "A finite math error."
);
create_exception!(
    ricemath_finite_math_pyo3,
    InvalidInputError,
    FiniteMathError,
    "An input is outside its domain."
);
create_exception!(
    ricemath_finite_math_pyo3,
    LengthMismatchError,
    FiniteMathError,
    "A slice has the wrong length."
);
create_exception!(
    ricemath_finite_math_pyo3,
    SingularError,
    FiniteMathError,
    "A matrix is singular."
);
create_exception!(
    ricemath_finite_math_pyo3,
    NoValueError,
    FiniteMathError,
    "The formula has no finite value."
);
create_exception!(
    ricemath_finite_math_pyo3,
    NoSolutionError,
    FiniteMathError,
    "The equation has no solution."
);

pub(crate) fn convert(error: Error) -> PyErr {
    Python::attach(|py| {
        let message = error.to_string();
        let (exception, status, status_name, name, reason, expected, found) = match error {
            Error::InvalidInput { name, reason } => (
                InvalidInputError::new_err(message),
                1,
                "invalid_input",
                name,
                reason,
                0,
                0,
            ),
            Error::LengthMismatch {
                name,
                expected,
                found,
            } => (
                LengthMismatchError::new_err(message),
                2,
                "length_mismatch",
                name,
                "",
                expected,
                found,
            ),
            Error::Singular => (SingularError::new_err(message), 3, "singular", "", "", 0, 0),
            Error::NoValue { reason } => (
                NoValueError::new_err(message),
                4,
                "no_value",
                "",
                reason,
                0,
                0,
            ),
            Error::NoSolution { reason } => (
                NoSolutionError::new_err(message),
                5,
                "no_solution",
                "",
                reason,
                0,
                0,
            ),
            _ => (
                FiniteMathError::new_err(message),
                8,
                "unknown_error",
                "",
                "",
                0,
                0,
            ),
        };
        let value = exception.value(py);
        let attributes = || -> PyResult<()> {
            value.setattr("status", status)?;
            value.setattr("status_name", status_name)?;
            value.setattr("name", name)?;
            value.setattr("reason", reason)?;
            value.setattr("expected", expected)?;
            value.setattr("found", found)
        };
        match attributes() {
            Ok(()) => exception,
            Err(error) => error,
        }
    })
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    module.add("FiniteMathError", py.get_type::<FiniteMathError>())?;
    module.add("InvalidInputError", py.get_type::<InvalidInputError>())?;
    module.add("LengthMismatchError", py.get_type::<LengthMismatchError>())?;
    module.add("SingularError", py.get_type::<SingularError>())?;
    module.add("NoValueError", py.get_type::<NoValueError>())?;
    module.add("NoSolutionError", py.get_type::<NoSolutionError>())
}
