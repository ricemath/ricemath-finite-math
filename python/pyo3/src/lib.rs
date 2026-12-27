//! Python bindings for the finite mathematics core.
mod errors {
    //! Stateless translation of core errors into typed Python exceptions.
    use pyo3::{create_exception, exceptions::PyException, prelude::*};
    use ricemath_finite_math::Error;

    macro_rules! exceptions {
        ($($class:ident: $base:ident, $doc:literal;)+) => {
            $(create_exception!(pyrmathfinitemath._native_pyo3, $class, $base, $doc);)+
            pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
                $(module.add(stringify!($class), module.py().get_type::<$class>())?;)+
                module.add("NearLimitWarning", module.py().get_type::<NearLimitWarning>())?;
                Ok(())
            }
        };
    }
    create_exception!(
        pyrmathfinitemath._native_pyo3,
        NearLimitWarning,
        pyo3::exceptions::PyUserWarning,
        "An input is near a limit or a nearby corner of the model."
    );
    exceptions! {
        FiniteMathError: PyException, "A finite math error.";
        InvalidInputError: FiniteMathError, "An input is outside its domain.";
        LengthMismatchError: FiniteMathError, "A slice has the wrong length.";
        SingularError: FiniteMathError, "A matrix is singular.";
        NoValueError: FiniteMathError, "The formula has no finite value.";
        NoSolutionError: FiniteMathError, "The equation has no solution.";
    }

    /// The `RM_FINITE_*` status of a lane error.
    pub(crate) fn status(error: &Error) -> i32 {
        match error {
            Error::InvalidInput { .. } => 1,
            Error::LengthMismatch { .. } => 2,
            Error::Singular => 3,
            Error::NoValue { .. } => 4,
            Error::NoSolution { .. } => 5,
            _ => 8,
        }
    }

    pub(crate) fn convert(error: Error) -> PyErr {
        Python::attach(|py| {
            let message = error.to_string();
            let (exception, status, status_name) = match error {
                Error::InvalidInput { .. } => {
                    (InvalidInputError::new_err(message), 1, "invalid_input")
                }
                Error::LengthMismatch { .. } => {
                    (LengthMismatchError::new_err(message), 2, "length_mismatch")
                }
                Error::Singular => (SingularError::new_err(message), 3, "singular"),
                Error::NoValue { .. } => (NoValueError::new_err(message), 4, "no_value"),
                Error::NoSolution { .. } => (NoSolutionError::new_err(message), 5, "no_solution"),
                _ => (FiniteMathError::new_err(message), 8, "unknown_error"),
            };
            let (name, reason, expected, found) = match error {
                Error::InvalidInput { name, reason } => (name, reason, 0, 0),
                Error::LengthMismatch {
                    name,
                    expected,
                    found,
                } => (name, "", expected, found),
                Error::NoValue { reason } | Error::NoSolution { reason } => ("", reason, 0, 0),
                _ => ("", "", 0, 0),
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
}
mod arrays;
mod batch;
mod bonds;
mod dated;
mod keep;
mod scalar;
mod simplex;
mod tvm;
use pyo3::prelude::*;

#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", ricemath_finite_math::VERSION)?;
    // The one `When` IntEnum, shared with the ctypes layer: the compiled module exposes the same class.
    let when = module
        .py()
        .import("pyrmathfinitemath._when")?
        .getattr("When")?;
    module.add("When", when)?;
    errors::register(module)?;
    tvm::register(module)?;
    scalar::register(module)?;
    bonds::add_types(module)?;
    bonds::register(module)?;
    arrays::register(module)?;
    dated::register(module)?;
    batch::register(module)?;
    simplex::register(module)
}
