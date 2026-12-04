//! Buffer-protocol batch functions; every buffer is checked before anything is written.
use crate::arrays::{distribution_core, multiply_core, power_core};
use crate::errors::{convert, status};
use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyBufferError;
use pyo3::prelude::*;
use ricemath_finite_math::batch::{self, BatchError};
use ricemath_finite_math::{Error, Float};

/// Opens one buffer of the element format `T`; wrong format raises `BufferError`.
fn open<T: Element>(obj: &Bound<'_, PyAny>, name: &str, write: bool) -> PyResult<PyBuffer<T>> {
    let buffer = PyBuffer::<T>::get(obj)?;
    if !buffer.is_c_contiguous() {
        return Err(PyBufferError::new_err(format!(
            "{name} must be C-contiguous"
        )));
    }
    if write && buffer.readonly() {
        return Err(PyBufferError::new_err(format!("{name} must be writable")));
    }
    Ok(buffer)
}
fn batch_error(error: BatchError) -> PyErr {
    match error {
        BatchError::LengthMismatch {
            name,
            expected,
            found,
        } => convert(Error::LengthMismatch {
            name,
            expected,
            found,
        }),
        _ => convert(Error::NoValue {
            reason: "unknown batch error",
        }),
    }
}
/// Writes the lane results to the two out buffers, after all checks have passed.
fn store<T: Float + Element>(
    py: Python<'_>,
    lanes: &[Result<T, Error>],
    out_value: &PyBuffer<T>,
    out_status: &PyBuffer<i32>,
) -> PyResult<()> {
    let values: Vec<T> = lanes
        .iter()
        .map(|lane| lane.as_ref().map_or(T::from_f64(f64::NAN), |&v| v))
        .collect();
    let codes: Vec<i32> = lanes
        .iter()
        .map(|lane| lane.as_ref().err().map_or(0, status))
        .collect();
    out_value.copy_from_slice(py, &values)?;
    out_status.copy_from_slice(py, &codes)
}
/// Opens the two out buffers and returns the lane count; shapes must agree.
fn outputs<T: Element>(
    out_value: &Bound<'_, PyAny>,
    out_status: &Bound<'_, PyAny>,
) -> PyResult<(PyBuffer<T>, PyBuffer<i32>)> {
    let value = open::<T>(out_value, "out_value", true)?;
    let codes = open::<i32>(out_status, "out_status", true)?;
    if codes.item_count() != value.item_count() {
        return Err(convert(Error::LengthMismatch {
            name: "out_status",
            expected: value.item_count(),
            found: codes.item_count(),
        }));
    }
    Ok((value, codes))
}
fn simple_interest_lanes<T: Float + Element + Send + Sync>(
    py: Python<'_>,
    args: [&Bound<'_, PyAny>; 5],
) -> PyResult<()> {
    let [principal, rate, time, out_value, out_status] = args;
    let (principal, rate, time) = (
        open::<T>(principal, "principal", false)?,
        open::<T>(rate, "rate", false)?,
        open::<T>(time, "time", false)?,
    );
    let (out_value, out_status) = outputs::<T>(out_value, out_status)?;
    let (principal, rate, time) = (principal.to_vec(py)?, rate.to_vec(py)?, time.to_vec(py)?);
    let mut lanes = vec![Ok(T::ZERO); out_value.item_count()];
    py.detach(|| batch::simple_interest_batch(&principal, &rate, &time, &mut lanes))
        .map_err(batch_error)?;
    store(py, &lanes, &out_value, &out_status)
}
fn straight_line_lanes<T: Float + Element + Send + Sync>(
    py: Python<'_>,
    args: [&Bound<'_, PyAny>; 5],
) -> PyResult<()> {
    let [cost, salvage, life, out_value, out_status] = args;
    let (cost, salvage, life) = (
        open::<T>(cost, "cost", false)?,
        open::<T>(salvage, "salvage", false)?,
        open::<u32>(life, "life", false)?,
    );
    let (out_value, out_status) = outputs::<T>(out_value, out_status)?;
    let (cost, salvage, life) = (cost.to_vec(py)?, salvage.to_vec(py)?, life.to_vec(py)?);
    let mut lanes = vec![Ok(T::ZERO); out_value.item_count()];
    py.detach(|| batch::straight_line_batch(&cost, &salvage, &life, &mut lanes))
        .map_err(batch_error)?;
    store(py, &lanes, &out_value, &out_status)
}
/// Reads the inputs, runs `core` on a copy of `out`, and writes `out` only on success.
fn into_out<T: Float + Element, const N: usize>(
    py: Python<'_>,
    inputs: [(&str, &Bound<'_, PyAny>); N],
    out: &Bound<'_, PyAny>,
    core: impl FnOnce(&[Vec<T>; N], &mut [T]) -> PyResult<()>,
) -> PyResult<()> {
    let mut vectors: [Vec<T>; N] = core::array::from_fn(|_| Vec::new());
    for (slot, (name, input)) in vectors.iter_mut().zip(inputs) {
        *slot = open::<T>(input, name, false)?.to_vec(py)?;
    }
    let out = open::<T>(out, "out", true)?;
    let mut result = out.to_vec(py)?;
    core(&vectors, &mut result)?;
    out.copy_from_slice(py, &result)
}

macro_rules! lanes {
    ($($wide:ident, $single:ident, $imp:ident, ($($arg:ident),*);)+) => {
        $(
            #[pyfunction]
            fn $wide(py: Python<'_>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<()> {
                $imp::<f64>(py, [$($arg),*])
            }
            #[pyfunction]
            fn $single(py: Python<'_>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<()> {
                $imp::<f32>(py, [$($arg),*])
            }
        )+
    };
}
lanes! {
    simple_interest_batch, simple_interest_batch_f32, simple_interest_lanes,
        (principal, rate, time, out_value, out_status);
    straight_line_batch, straight_line_batch_f32, straight_line_lanes,
        (cost, salvage, life, out_value, out_status);
}

macro_rules! intos {
    ($($wide:ident, $single:ident, ($($arg:ident: $ty:ty),*), ($($buf:ident),+), $body:expr;)+) => {
        $(
            #[pyfunction]
            fn $wide(py: Python<'_>, $($arg: $ty,)* out: &Bound<'_, PyAny>) -> PyResult<()> {
                into_out::<f64, _>(py, [$((stringify!($buf), $buf)),+], out, $body)
            }
            #[pyfunction]
            fn $single(py: Python<'_>, $($arg: $ty,)* out: &Bound<'_, PyAny>) -> PyResult<()> {
                into_out::<f32, _>(py, [$((stringify!($buf), $buf)),+], out, $body)
            }
        )+
        pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
            module.add_function(wrap_pyfunction!(batch_kernel, module)?)?;
            module.add_function(wrap_pyfunction!(simple_interest_batch, module)?)?;
            module.add_function(wrap_pyfunction!(simple_interest_batch_f32, module)?)?;
            module.add_function(wrap_pyfunction!(straight_line_batch, module)?)?;
            module.add_function(wrap_pyfunction!(straight_line_batch_f32, module)?)?;
            $(module.add_function(wrap_pyfunction!($wide, module)?)?;
            module.add_function(wrap_pyfunction!($single, module)?)?;)+
            Ok(())
        }
    };
}
/// Name of the active arithmetic kernel.
#[pyfunction]
fn batch_kernel() -> &'static str {
    batch::batch_kernel()
}
intos! {
    multiply_into, multiply_into_f32,
        (m: usize, k: usize, p: usize, a: &Bound<'_, PyAny>, b: &Bound<'_, PyAny>), (a, b),
        |[a, b], out| multiply_core((m, k, p), a, b, out);
    power_into, power_into_f32, (n: usize, a: &Bound<'_, PyAny>, e: u32), (a),
        |[a], out| power_core(n, a, e, out);
    distribution_after_into, distribution_after_into_f32,
        (n: usize, p: &Bound<'_, PyAny>, start: &Bound<'_, PyAny>, steps: u32), (p, start),
        |[p, start], out| distribution_core(n, p, start, steps, out);
}
