#![cfg_attr(
    not(test),
    expect(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        reason = "test helper: a failed fixture row must panic with the full list of failed rows, and a malformed fixture file is a test-setup fault"
    )
)]
//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! A function test calls [`replay`] once per float type with the name of the function in the
//! fixture and a closure `|args, when| ...` that calls the function with the fixture arguments
//! (in the order of the spec field `args`; integer inputs are given as whole numbers, use
//! [`int`] or [`size`]) and returns the result as a `Vec` (one value for a scalar function,
//! the out slice for a matrix function). The helper replays every row of that function in
//! `tests/fixtures/finite.tsv` (f64) or `finite_f32.tsv` (f32) and checks it (the rules are in
//! the fixture header; `y` is the computed value, `eps` the machine epsilon of the type):
//!
//! - A row with `o = err:<Kind>[:<name>]` must give that error ([`tag`] names an error).
//! - Route O: each element `|y - o| <= k * eps * scale` (one scale, or one per element).
//! - Route X (where the row has `x`): `|y - x| <= k * eps * scale + |x - o|`.
//! - Every `y` is finite.
//!
//! It panics at the end with the list of every failed row, and returns the rows with their
//! computed values, so that a test can check the route P property of its spec. Items here are
//! used by some test files and not by others, so dead-code warnings are switched off for this
//! module only.

use std::fs;
use std::path::PathBuf;

use ricemath_finite_math::{Error, Float, When};

/// One data row of a fixture file.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub function: String,
    pub case: u32,
    pub when: Option<When>,
    pub args: Vec<f64>,
    /// The oracle values, or `Err(tag)` for an error row.
    pub o: Result<Vec<f64>, String>,
    pub scale: Vec<f64>,
    pub k: f64,
    pub p_tol: Option<f64>,
    pub x: Option<Vec<f64>>,
}

impl Row {
    /// The scale of element `i`.
    pub(crate) fn scale_at(&self, i: usize) -> f64 {
        let value = if self.scale.len() == 1 {
            self.scale.first().copied()
        } else {
            self.scale.get(i).copied()
        };
        assert!(value.is_some(), "missing scale at index {i}");
        value.unwrap_or(0.0)
    }
}

fn num(field: &str, line: &str) -> f64 {
    let parsed = field.parse::<f64>();
    assert!(
        parsed.is_ok(),
        "bad number {field:?} in {line:?}: {parsed:?}"
    );
    parsed.unwrap_or(0.0)
}

fn field<'a>(fields: &[&'a str], index: usize, name: &str, line: &str) -> &'a str {
    let value = fields.get(index).copied();
    assert!(value.is_some(), "{name}: bad row {line:?}");
    value.unwrap_or("")
}

fn list(field: &str, line: &str) -> Vec<f64> {
    field.split(',').map(|v| num(v, line)).collect()
}

/// The fixture file of the type `T`.
pub(crate) fn fixture_file<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "finite.tsv"
    } else {
        "finite_f32.tsv"
    }
}

/// Reads a fixture file of `tests/fixtures/` (lines starting with `#` are the header).
pub(crate) fn read(name: &str) -> Vec<Row> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path);
    assert!(text.is_ok(), "{}: {text:?}", path.display());
    let text = text.unwrap_or_default();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\tcase\twhen\targs\to\tscale\tk\tp_tol\tx";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 9, "{name}: bad row {line:?}");
            let o_field = field(&f, 4, name, line);
            let o = match o_field.strip_prefix("err:") {
                Some(tag) => Err(tag.to_string()),
                None => Ok(list(o_field, line)),
            };
            let case_field = field(&f, 1, name, line);
            let case = case_field.parse::<u32>();
            assert!(case.is_ok(), "{name}: bad case {case_field:?} in {line:?}");
            let scale_field = field(&f, 5, name, line);
            let k_field = field(&f, 6, name, line);
            let p_tol_field = field(&f, 7, name, line);
            let x_field = field(&f, 8, name, line);
            Row {
                function: field(&f, 0, name, line).to_string(),
                case: case.unwrap_or(0),
                when: match field(&f, 2, name, line) {
                    "end" => Some(When::End),
                    "begin" => Some(When::Begin),
                    _ => None,
                },
                args: list(field(&f, 3, name, line), line),
                o,
                scale: if scale_field == "-" {
                    vec![]
                } else {
                    list(scale_field, line)
                },
                k: if k_field == "-" {
                    0.0
                } else {
                    num(k_field, line)
                },
                p_tol: (p_tol_field != "-").then(|| num(p_tol_field, line)),
                x: (x_field != "-").then(|| list(x_field, line)),
            }
        })
        .collect()
}

/// The rows of `function` in the fixture file of `T`.
pub(crate) fn rows<T: Float>(function: &str) -> Vec<Row> {
    let file = fixture_file::<T>();
    let rows: Vec<Row> = read(file)
        .into_iter()
        .filter(|r| r.function == function)
        .collect();
    assert!(!rows.is_empty(), "{file}: no rows for {function}");
    rows
}

/// The fixture tag of an error: `InvalidInput:<name>`, `LengthMismatch:<name>`, `Singular`,
/// `NoValue`, `NoSolution`.
pub(crate) fn tag(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::LengthMismatch { name, .. } => format!("LengthMismatch:{name}"),
        Error::Singular => "Singular".to_string(),
        Error::NoValue { .. } => "NoValue".to_string(),
        Error::NoSolution { .. } => "NoSolution".to_string(),
        _ => format!("{e:?}"),
    }
}

/// A fixture argument that is a `u32` input.
pub(crate) fn int(v: f64) -> u32 {
    assert!(
        v >= 0.0 && v.fract() == 0.0 && v <= f64::from(u32::MAX),
        "not a u32: {v}"
    );
    // Display and parse preserve every validated integer, including negative zero.
    if v == 0.0 {
        0
    } else {
        let parsed = v.to_string().parse::<u32>();
        assert!(parsed.is_ok(), "validated u32: {v}");
        parsed.unwrap_or(0)
    }
}

/// A fixture argument that is a `usize` input.
pub(crate) fn size(v: f64) -> usize {
    int(v) as usize
}

/// The `When` of a row that has one.
pub(crate) fn when(row: &Row) -> When {
    assert!(row.when.is_some(), "the row has no when value");
    row.when.unwrap_or(When::End)
}

/// The result of a replay.
#[derive(Debug, Default)]
pub(crate) struct Report {
    /// Rows replayed.
    pub rows: usize,
    /// Error rows.
    pub errors: usize,
    /// The largest route O error, in units of `eps * scale`.
    pub max_o_err: f64,
    /// Each value row with its computed values (f64), for the route P checks.
    pub values: Vec<(Row, Vec<f64>)>,
}

/// Replays every row of `function` in the fixture file of `T` through `f`.
pub(crate) fn replay<T: Float, F: Fn(&[T], Option<When>) -> Result<Vec<T>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let file = fixture_file::<T>();
    let e = T::EPSILON.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for row in rows::<T>(function) {
        report.rows += 1;
        let args: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let at = format!("{function} case {} {:?} {:?}", row.case, row.when, row.args);
        let result = f(&args, row.when);
        let o = match &row.o {
            Err(want) => {
                report.errors += 1;
                match &result {
                    Err(got) if tag(got) == *want => {}
                    _ => failures.push(format!("{at}: expected err:{want}, got {result:?}")),
                }
                continue;
            }
            Ok(o) => o.clone(),
        };
        let y: Vec<f64> = match result {
            Ok(y) => y.into_iter().map(T::to_f64).collect(),
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        if y.len() != o.len() {
            failures.push(format!(
                "{at}: {} values, the fixture has {}",
                y.len(),
                o.len()
            ));
            continue;
        }
        for (i, (&yi, &oi)) in y.iter().zip(&o).enumerate() {
            let s = row.scale_at(i);
            if !yi.is_finite() {
                failures.push(format!("{at}: value {i} is {yi}"));
                continue;
            }
            let err = (yi - oi).abs();
            if s > 0.0 {
                report.max_o_err = report.max_o_err.max(err / (e * s));
            }
            if err > row.k * e * s {
                failures.push(format!(
                    "{at}: O: value {i} = {yi:e} vs oracle {oi:e} (bound {:e})",
                    row.k * e * s
                ));
            }
            if let Some(x) = &row.x {
                let xi = x.get(i).copied();
                assert!(xi.is_some(), "{at}: X: missing value {i}");
                let xi = xi.unwrap_or(0.0);
                let bound = row.k * e * s + (xi - oi).abs();
                if (yi - xi).abs() > bound {
                    failures.push(format!("{at}: X: value {i} = {yi:e} vs {xi:e}"));
                }
            }
        }
        report.values.push((row, y));
    }
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
