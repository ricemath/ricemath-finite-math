//! Linear programming over Python numbers: floats, exact fractions and tableau steps.
use crate::errors::convert;
use pyo3::{prelude::*, types::PyList};
use ricemath_finite_math::{
    Error,
    simplex::{
        Fraction, LpResult, LpStatus, MAX_DIM, Relation, Sense, lp_solve, lp_solve_f64,
        lp_solve_steps, lp_work_len,
    },
};

/// The five arguments of a solve, moved in from Python.
struct Raw<T> {
    sense: i32,
    cost: Vec<T>,
    a: Vec<T>,
    relations: Vec<i32>,
    b: Vec<T>,
}

const STATUS_NAMES: [&str; 3] = ["optimal", "infeasible", "unbounded"];

fn invalid(name: &'static str, reason: &'static str) -> PyErr {
    convert(Error::InvalidInput { name, reason })
}
fn status_name(status: LpStatus) -> &'static str {
    match status {
        LpStatus::Optimal => STATUS_NAMES[0],
        LpStatus::Infeasible => STATUS_NAMES[1],
        LpStatus::Unbounded => STATUS_NAMES[2],
    }
}
/// Checks the shapes the way the ctypes layer does and converts the integer codes.
fn shape(
    sense: i32,
    n: usize,
    a: usize,
    relations: &[i32],
    m: usize,
) -> PyResult<(Sense, Vec<Relation>)> {
    let sense = match sense {
        0 => Sense::Maximize,
        1 => Sense::Minimize,
        _ => return Err(invalid("sense", "must be 0 (maximize) or 1 (minimize)")),
    };
    if !(1..=MAX_DIM).contains(&n) || !(1..=MAX_DIM).contains(&m) {
        return Err(invalid("n", "n and m must be 1 to 64"));
    }
    if a != n * m || relations.len() != m {
        return Err(invalid(
            "a",
            "a needs m*n values and relations needs m codes",
        ));
    }
    let relations = relations
        .iter()
        .map(|&code| match code {
            -1 => Ok(Relation::Le),
            0 => Ok(Relation::Eq),
            1 => Ok(Relation::Ge),
            _ => Err(invalid("relations", "a code must be -1, 0 or 1")),
        })
        .collect::<PyResult<Vec<_>>>()?;
    Ok((sense, relations))
}
fn fractions(py: Python<'_>, values: &[Bound<'_, PyAny>]) -> PyResult<Vec<Fraction>> {
    let fraction = py.import("fractions")?.getattr("Fraction")?;
    values
        .iter()
        .map(|value| {
            let parsed = fraction.call1((value,))?;
            let num: i64 = parsed.getattr("numerator")?.extract()?;
            let den: i64 = parsed.getattr("denominator")?.extract()?;
            Fraction::new(i128::from(num), i128::from(den))
                .ok_or(Error::InvalidInput {
                    name: "den",
                    reason: "must not be 0",
                })
                .map_err(convert)
        })
        .collect()
}
fn make_fraction(py: Python<'_>, value: Fraction) -> PyResult<Bound<'_, PyAny>> {
    py.import("fractions")?
        .getattr("Fraction")?
        .call1((value.numer(), value.denom()))
}
fn fraction_list<'py>(
    py: Python<'py>,
    values: &[Fraction],
    count: usize,
) -> PyResult<Bound<'py, PyList>> {
    PyList::new(
        py,
        values
            .iter()
            .take(count)
            .map(|&v| make_fraction(py, v))
            .collect::<PyResult<Vec<_>>>()?,
    )
}
fn lp_result<'py>(py: Python<'py>, fields: [Bound<'py, PyAny>; 6]) -> PyResult<Bound<'py, PyAny>> {
    let class = py
        .import("pyrmathfinitemath._native_pyo3")?
        .getattr("LpResult")?;
    class.call1(pyo3::types::PyTuple::new(py, fields)?)
}
fn empty_result(py: Python<'_>, status: LpStatus) -> PyResult<Bound<'_, PyAny>> {
    lp_result(
        py,
        [
            status_name(status).into_pyobject(py)?.into_any(),
            PyList::empty(py).into_any(),
            py.None().into_bound(py),
            PyList::empty(py).into_any(),
            PyList::empty(py).into_any(),
            PyList::empty(py).into_any(),
        ],
    )
}

/// Solve with doubles; the matrix is row-major `m * n`.
#[pyfunction]
#[pyo3(name = "lp_solve")]
fn solve_float(
    py: Python<'_>,
    sense: i32,
    cost: Vec<f64>,
    a: Vec<f64>,
    relations: Vec<i32>,
    b: Vec<f64>,
) -> PyResult<Bound<'_, PyAny>> {
    let raw = Raw {
        sense,
        cost,
        a,
        relations,
        b,
    };
    let (sense, relations) = shape(
        raw.sense,
        raw.cost.len(),
        raw.a.len(),
        &raw.relations,
        raw.b.len(),
    )?;
    let result = lp_solve_f64(sense, &raw.cost, &raw.a, &relations, &raw.b).map_err(convert)?;
    if result.status != LpStatus::Optimal {
        return empty_result(py, result.status);
    }
    lp_result(
        py,
        [
            status_name(result.status).into_pyobject(py)?.into_any(),
            PyList::new(py, result.x)?.into_any(),
            result.objective.into_pyobject(py)?.into_any(),
            PyList::new(py, result.slack)?.into_any(),
            PyList::new(py, result.dual)?.into_any(),
            PyList::new(py, result.reduced_cost)?.into_any(),
        ],
    )
}

struct Exact {
    sense: Sense,
    cost: Vec<Fraction>,
    a: Vec<Fraction>,
    relations: Vec<Relation>,
    b: Vec<Fraction>,
    work: Vec<Fraction>,
}
fn exact<'py>(py: Python<'py>, raw: &Raw<Bound<'py, PyAny>>) -> PyResult<Exact> {
    let (sense, relations) = shape(
        raw.sense,
        raw.cost.len(),
        raw.a.len(),
        &raw.relations,
        raw.b.len(),
    )?;
    Ok(Exact {
        sense,
        cost: fractions(py, &raw.cost)?,
        a: fractions(py, &raw.a)?,
        relations,
        b: fractions(py, &raw.b)?,
        work: vec![Fraction::ZERO; lp_work_len(raw.b.len(), raw.cost.len())],
    })
}

/// Solve in exact fractions: `Fraction`, `int` or `str` in, `Fraction` out.
#[pyfunction]
#[pyo3(name = "lp_solve_exact")]
fn solve_exact<'py>(
    py: Python<'py>,
    sense: i32,
    cost: Vec<Bound<'py, PyAny>>,
    a: Vec<Bound<'py, PyAny>>,
    relations: Vec<i32>,
    b: Vec<Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let raw = Raw {
        sense,
        cost,
        a,
        relations,
        b,
    };
    let mut e = exact(py, &raw)?;
    let r: LpResult =
        lp_solve(e.sense, &e.cost, &e.a, &e.relations, &e.b, &mut e.work).map_err(convert)?;
    if r.status != LpStatus::Optimal {
        return empty_result(py, r.status);
    }
    lp_result(
        py,
        [
            status_name(r.status).into_pyobject(py)?.into_any(),
            fraction_list(py, &r.x, r.n)?.into_any(),
            make_fraction(py, r.objective)?,
            fraction_list(py, &r.slack, r.m)?.into_any(),
            fraction_list(py, &r.dual, r.m)?.into_any(),
            fraction_list(py, &r.reduced_cost, r.n)?.into_any(),
        ],
    )
}

/// Solve and call `callback(phase, rows, cols, cells, entering, leaving)` for each tableau.
#[pyfunction]
#[pyo3(name = "lp_solve_steps")]
fn solve_steps<'py>(
    py: Python<'py>,
    sense: i32,
    cost: Vec<Bound<'py, PyAny>>,
    a: Vec<Bound<'py, PyAny>>,
    relations: Vec<i32>,
    b: Vec<Bound<'py, PyAny>>,
    callback: &Bound<'py, PyAny>,
) -> PyResult<&'static str> {
    let raw = Raw {
        sense,
        cost,
        a,
        relations,
        b,
    };
    let mut e = exact(py, &raw)?;
    let mut failure: Option<PyErr> = None;
    let mut stopped = false;
    let index = |v: Option<usize>| v.and_then(|k| i64::try_from(k).ok()).unwrap_or(-1);
    let result = lp_solve_steps(
        e.sense,
        &e.cost,
        &e.a,
        &e.relations,
        &e.b,
        &mut e.work,
        |t, entering, leaving| {
            if failure.is_some() || stopped {
                return;
            }
            let (rows, cols) = (t.rows(), t.cols());
            let step = || -> PyResult<bool> {
                let mut cells = Vec::with_capacity((rows + 1) * (cols + 1));
                for i in 0..=rows {
                    for j in 0..=cols {
                        cells.push(make_fraction(py, t.get(i, j))?);
                    }
                }
                callback
                    .call1((
                        t.phase(),
                        rows,
                        cols,
                        PyList::new(py, cells)?,
                        index(entering),
                        index(leaving),
                    ))?
                    .is_truthy()
            };
            match step() {
                Ok(asked) => stopped = asked,
                Err(error) => failure = Some(error),
            }
        },
    );
    if let Some(error) = failure {
        return Err(error);
    }
    let r = result.map_err(convert)?;
    if stopped {
        return Err(invalid("callback", "the callback asked to stop"));
    }
    Ok(status_name(r.status))
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let fields = ["status", "x", "objective", "slack", "dual", "reduced_cost"];
    let class = py
        .import("collections")?
        .getattr("namedtuple")?
        .call1(("LpResult", fields))?;
    class.setattr("__module__", "pyrmathfinitemath._native_pyo3")?;
    module.add("LpResult", class)?;
    for (name, value) in [
        ("MAXIMIZE", 0),
        ("MINIMIZE", 1),
        ("LE", -1),
        ("EQ", 0),
        ("GE", 1),
    ] {
        module.add(name, value)?;
    }
    module.add_function(wrap_pyfunction!(solve_float, module)?)?;
    module.add_function(wrap_pyfunction!(solve_exact, module)?)?;
    module.add_function(wrap_pyfunction!(solve_steps, module)?)
}
