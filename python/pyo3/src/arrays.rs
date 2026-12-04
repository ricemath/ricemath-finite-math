//! Cash-flow, matrix and Markov functions over float sequences.
use crate::errors::convert;
use pyo3::prelude::*;
use ricemath_finite_math::{Float, absorbing, cash_flows, linsys, markov, matrix};

/// Converts a Python float list to the core float type.
pub(crate) fn conv<T: Float>(values: Vec<f64>) -> Vec<T> {
    values.into_iter().map(T::from_f64).collect()
}
fn wide<T: Float>(values: &[T]) -> Vec<f64> {
    values.iter().map(|&v| v.to_f64()).collect()
}
/// Work length: `expected * factor` only if the input has the expected length.
/// A wrong input length then reaches the core's own check with empty work arrays.
pub(crate) fn sized(expected: Option<usize>, have: usize, factor: usize) -> usize {
    expected.filter(|&e| e == have).map_or(0, |e| e * factor)
}
fn zeros<T: Float>(len: usize) -> Vec<T> {
    vec![T::ZERO; len]
}
fn npv<T: Float>(rate: f64, values: Vec<f64>) -> PyResult<f64> {
    let values = conv::<T>(values);
    cash_flows::npv(T::from_f64(rate), &values)
        .map(T::to_f64)
        .map_err(convert)
}
fn irr<T: Float>(values: Vec<f64>) -> PyResult<f64> {
    cash_flows::irr(&conv::<T>(values))
        .map(T::to_f64)
        .map_err(convert)
}
fn mirr<T: Float>(values: Vec<f64>, finance_rate: f64, reinvest_rate: f64) -> PyResult<f64> {
    let values = conv::<T>(values);
    cash_flows::mirr(
        &values,
        T::from_f64(finance_rate),
        T::from_f64(reinvest_rate),
    )
    .map(T::to_f64)
    .map_err(convert)
}
fn add<T: Float>(rows: usize, cols: usize, a: Vec<f64>, b: Vec<f64>) -> PyResult<Vec<f64>> {
    let (a, b) = (conv::<T>(a), conv::<T>(b));
    let mut out = zeros::<T>(sized(rows.checked_mul(cols), a.len(), 1));
    matrix::add(rows, cols, &a, &b, &mut out).map_err(convert)?;
    Ok(wide(&out))
}
pub(crate) fn multiply_core<T: Float>(
    dims: (usize, usize, usize),
    a: &[T],
    b: &[T],
    out: &mut [T],
) -> PyResult<()> {
    matrix::multiply(dims.0, dims.1, dims.2, a, b, out).map_err(convert)
}
fn multiply<T: Float>(
    m: usize,
    k: usize,
    p: usize,
    a: Vec<f64>,
    b: Vec<f64>,
) -> PyResult<Vec<f64>> {
    let (a, b) = (conv::<T>(a), conv::<T>(b));
    let fits = m.checked_mul(k) == Some(a.len()) && k.checked_mul(p) == Some(b.len());
    let mut out = zeros::<T>(m.checked_mul(p).filter(|_| fits).unwrap_or(0));
    multiply_core((m, k, p), &a, &b, &mut out)?;
    Ok(wide(&out))
}
pub(crate) fn power_core<T: Float>(n: usize, a: &[T], e: u32, out: &mut [T]) -> PyResult<()> {
    let mut work = zeros::<T>(sized(n.checked_mul(n), a.len(), 2));
    matrix::power(n, a, e, out, &mut work).map_err(convert)
}
fn power<T: Float>(n: usize, a: Vec<f64>, e: u32) -> PyResult<Vec<f64>> {
    let a = conv::<T>(a);
    let mut out = zeros::<T>(sized(n.checked_mul(n), a.len(), 1));
    power_core(n, &a, e, &mut out)?;
    Ok(wide(&out))
}
fn determinant<T: Float>(n: usize, a: Vec<f64>) -> PyResult<f64> {
    let a = conv::<T>(a);
    let mut work = zeros::<T>(sized(n.checked_mul(n), a.len(), 1));
    linsys::determinant(n, &a, &mut work)
        .map(T::to_f64)
        .map_err(convert)
}
fn solve<T: Float>(n: usize, a: Vec<f64>, b: Vec<f64>) -> PyResult<Vec<f64>> {
    let (a, b) = (conv::<T>(a), conv::<T>(b));
    let mut work = zeros::<T>(sized(n.checked_mul(n), a.len(), 1));
    let mut x = zeros::<T>(sized(Some(n), b.len(), 1));
    linsys::solve(n, &a, &b, &mut x, &mut work).map_err(convert)?;
    Ok(wide(&x))
}
fn inverse<T: Float>(n: usize, a: Vec<f64>) -> PyResult<Vec<f64>> {
    let a = conv::<T>(a);
    let size = n.checked_mul(n);
    let (mut out, mut work) = (
        zeros::<T>(sized(size, a.len(), 1)),
        zeros::<T>(sized(size, a.len(), 1)),
    );
    linsys::inverse(n, &a, &mut out, &mut work).map_err(convert)?;
    Ok(wide(&out))
}
fn is_row_stochastic<T: Float>(n: usize, p: Vec<f64>, tol: f64) -> PyResult<bool> {
    markov::is_row_stochastic(n, &conv::<T>(p), T::from_f64(tol)).map_err(convert)
}
pub(crate) fn distribution_core<T: Float>(
    n: usize,
    p: &[T],
    start: &[T],
    steps: u32,
    out: &mut [T],
) -> PyResult<()> {
    let ok = n.checked_mul(n) == Some(p.len()) && start.len() == n;
    let mut work = zeros::<T>(if ok { n } else { 0 });
    markov::distribution_after(n, p, start, steps, out, &mut work).map_err(convert)
}
fn distribution_after<T: Float>(
    n: usize,
    p: Vec<f64>,
    start: Vec<f64>,
    steps: u32,
) -> PyResult<Vec<f64>> {
    let (p, start) = (conv::<T>(p), conv::<T>(start));
    let mut out = zeros::<T>(sized(Some(n), start.len(), 1));
    distribution_core(n, &p, &start, steps, &mut out)?;
    Ok(wide(&out))
}
fn stationary_distribution<T: Float>(n: usize, p: Vec<f64>) -> PyResult<Vec<f64>> {
    let p = conv::<T>(p);
    let size = n.checked_mul(n);
    let ok = size == Some(p.len());
    let mut out = zeros::<T>(if ok { n } else { 0 });
    let mut work = zeros::<T>(if ok { 2 * p.len() + n } else { 0 });
    markov::stationary_distribution(n, &p, &mut out, &mut work).map_err(convert)?;
    Ok(wide(&out))
}
fn fundamental_matrix<T: Float>(t: usize, q: Vec<f64>) -> PyResult<Vec<f64>> {
    let q = conv::<T>(q);
    let size = t.checked_mul(t);
    let (mut out, mut work) = (
        zeros::<T>(sized(size, q.len(), 1)),
        zeros::<T>(sized(size, q.len(), 2)),
    );
    absorbing::fundamental_matrix(t, &q, &mut out, &mut work).map_err(convert)?;
    Ok(wide(&out))
}
fn expected_steps<T: Float>(t: usize, q: Vec<f64>) -> PyResult<Vec<f64>> {
    let q = conv::<T>(q);
    let size = t.checked_mul(t);
    let extra = if size == Some(q.len()) { t } else { 0 };
    let (mut out, mut work) = (
        zeros::<T>(extra),
        zeros::<T>(sized(size, q.len(), 2) + extra),
    );
    absorbing::expected_steps(t, &q, &mut out, &mut work).map_err(convert)?;
    Ok(wide(&out))
}
fn absorption_probabilities<T: Float>(
    t: usize,
    a: usize,
    q: Vec<f64>,
    r: Vec<f64>,
) -> PyResult<Vec<f64>> {
    let (q, r) = (conv::<T>(q), conv::<T>(r));
    let fits = t.checked_mul(t) == Some(q.len()) && t.checked_mul(a) == Some(r.len());
    let (mut out, mut work) = (
        zeros::<T>(if fits { r.len() } else { 0 }),
        zeros::<T>(if fits { 3 * q.len() } else { 0 }),
    );
    absorbing::absorption_probabilities(t, a, &q, &r, &mut out, &mut work).map_err(convert)?;
    Ok(wide(&out))
}

macro_rules! arrays {
    ($($wide:ident, $single:ident, ($($arg:ident: $ty:ty),*) -> $ret:ty;)+) => {
        mod py {
            use pyo3::prelude::*;
            $(
                #[pyfunction]
                pub(super) fn $wide($($arg: $ty),*) -> PyResult<$ret> {
                    super::$wide::<f64>($($arg),*)
                }
                #[pyfunction]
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
arrays! {
    npv, npv_f32, (rate: f64, values: Vec<f64>) -> f64;
    irr, irr_f32, (values: Vec<f64>) -> f64;
    mirr, mirr_f32, (values: Vec<f64>, finance_rate: f64, reinvest_rate: f64) -> f64;
    add, add_f32, (rows: usize, cols: usize, a: Vec<f64>, b: Vec<f64>) -> Vec<f64>;
    multiply, multiply_f32, (m: usize, k: usize, p: usize, a: Vec<f64>, b: Vec<f64>) -> Vec<f64>;
    power, power_f32, (n: usize, a: Vec<f64>, e: u32) -> Vec<f64>;
    determinant, determinant_f32, (n: usize, a: Vec<f64>) -> f64;
    solve, solve_f32, (n: usize, a: Vec<f64>, b: Vec<f64>) -> Vec<f64>;
    inverse, inverse_f32, (n: usize, a: Vec<f64>) -> Vec<f64>;
    is_row_stochastic, is_row_stochastic_f32, (n: usize, p: Vec<f64>, tol: f64) -> bool;
    distribution_after, distribution_after_f32, (n: usize, p: Vec<f64>, start: Vec<f64>, steps: u32) -> Vec<f64>;
    stationary_distribution, stationary_distribution_f32, (n: usize, p: Vec<f64>) -> Vec<f64>;
    fundamental_matrix, fundamental_matrix_f32, (t: usize, q: Vec<f64>) -> Vec<f64>;
    expected_steps, expected_steps_f32, (t: usize, q: Vec<f64>) -> Vec<f64>;
    absorption_probabilities, absorption_probabilities_f32, (t: usize, a: usize, q: Vec<f64>, r: Vec<f64>) -> Vec<f64>;
}
