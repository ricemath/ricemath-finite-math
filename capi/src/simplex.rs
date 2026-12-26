//! C exports for exact linear programming: `rm_finite_lp_solve` (doubles), `rm_finite_lp_solve_exact`
//! and `rm_finite_lp_solve_steps` (fractions as `int64` numerator and denominator arrays).
use super::{
    Fault, RM_FINITE_INVALID_INPUT, RM_FINITE_NO_VALUE, RM_FINITE_NULL_POINTER, RM_FINITE_PANIC,
    RmFiniteErrorDetail, fault_of, finish, make_code,
};
use core::panic::AssertUnwindSafe;
use ricemath_finite_math::Error;
use ricemath_finite_math::simplex::{
    Fraction, LpResult, LpStatus, MAX_DIM, Relation, Sense, Tableau, lp_solve, lp_solve_f64,
    lp_solve_steps, lp_work_len,
};
use std::panic::catch_unwind;

const ARGS: &[&str] = &["sense", "n", "m", "c", "a", "relations", "b", "status"];

fn fail(code: i32, field: &'static str, reason: &'static str) -> Fault {
    Fault {
        code,
        field,
        reason,
        ..fault_of(&Error::Singular, &[])
    }
}

fn null(name: &'static str) -> Fault {
    fail(
        make_code(RM_FINITE_NULL_POINTER, Some(name), ARGS),
        name,
        "the pointer is null",
    )
}

fn invalid(name: &'static str, reason: &'static str) -> Fault {
    fail(
        make_code(RM_FINITE_INVALID_INPUT, Some(name), ARGS),
        name,
        reason,
    )
}

// SAFETY (all readers): the caller promises `len` readable elements; null was checked.
fn input<'a, T>(p: *const T, len: usize, name: &'static str) -> Result<&'a [T], Fault> {
    if p.is_null() {
        Err(null(name))
    } else {
        // SAFETY: see above.
        Ok(unsafe { core::slice::from_raw_parts(p, len) })
    }
}

fn output<'a, T>(p: *mut T, len: usize, name: &'static str) -> Result<&'a mut [T], Fault> {
    if p.is_null() {
        Err(null(name))
    } else {
        // SAFETY: the caller promises `len` writable elements; null was checked.
        Ok(unsafe { core::slice::from_raw_parts_mut(p, len) })
    }
}

fn sense_of(code: i32) -> Result<Sense, Fault> {
    match code {
        0 => Ok(Sense::Maximize),
        1 => Ok(Sense::Minimize),
        _ => Err(invalid("sense", "must be 0 (maximize) or 1 (minimize)")),
    }
}

fn relations_of(p: *const i32, m: usize) -> Result<Vec<Relation>, Fault> {
    input(p, m, "relations")?
        .iter()
        .map(|r| match r {
            -1 => Ok(Relation::Le),
            0 => Ok(Relation::Eq),
            1 => Ok(Relation::Ge),
            _ => Err(invalid(
                "relations",
                "each must be -1 (<=), 0 (=) or 1 (>=)",
            )),
        })
        .collect()
}

fn dims(n: usize, m: usize) -> Result<(), Fault> {
    if n == 0 || n > MAX_DIM {
        return Err(invalid("n", "must be 1 to 64"));
    }
    if m == 0 || m > MAX_DIM {
        return Err(invalid("m", "must be 1 to 64"));
    }
    Ok(())
}

fn status_code(s: LpStatus) -> i32 {
    match s {
        LpStatus::Optimal => 0,
        LpStatus::Infeasible => 1,
        LpStatus::Unbounded => 2,
    }
}

fn guard(f: impl FnOnce() -> Result<(), Fault>) -> Result<(), Fault> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => Err(fail(
            RM_FINITE_PANIC,
            "",
            "the library had an internal error",
        )),
    }
}

fn core_fault(e: &Error) -> Fault {
    fault_of(e, ARGS)
}

fn frac_vec(num: &[i64], den: &[i64]) -> Result<Vec<Fraction>, Fault> {
    num.iter()
        .zip(den)
        .map(|(&p, &q)| {
            Fraction::new(i128::from(p), i128::from(q))
                .ok_or(Error::InvalidInput {
                    name: "den",
                    reason: "must not be 0",
                })
                .map_err(|e| core_fault(&e))
        })
        .collect()
}

fn put(num: &mut [i64], den: &mut [i64], v: &[Fraction]) -> Result<(), Fault> {
    for ((nu, de), f) in num.iter_mut().zip(den.iter_mut()).zip(v) {
        let (p, q) = (i64::try_from(f.numer()), i64::try_from(f.denom()));
        match (p, q) {
            (Ok(p), Ok(q)) => (*nu, *de) = (p, q),
            _ => {
                return Err(fail(
                    make_code(RM_FINITE_NO_VALUE, None, ARGS),
                    "",
                    "a result does not fit in 64 bits",
                ));
            }
        }
    }
    Ok(())
}

/// Solve with doubles. The doubles convert to exact fractions; results are the nearest doubles.
/// `a` is `m*n` row-major; `relations` are -1 (<=), 0 (=), 1 (>=); `sense` 0 maximize, 1 minimize.
/// `status` gets 0 optimal, 1 infeasible, 2 unbounded; the result arrays are written only when 0.
/// `x`, `reduced_cost`: n values; `slack`, `dual`: m values; `objective`: one value.
/// # Safety
/// Every non-null pointer is valid for the stated count and does not overlap another argument.
/// `detail` is null or one writable struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_finite_lp_solve(
    sense: i32,
    n: usize,
    m: usize,
    c: *const f64,
    a: *const f64,
    relations: *const i32,
    b: *const f64,
    status: *mut i32,
    x: *mut f64,
    objective: *mut f64,
    slack: *mut f64,
    dual: *mut f64,
    reduced_cost: *mut f64,
    detail: *mut RmFiniteErrorDetail,
) -> i32 {
    let r = guard(|| {
        let sense = sense_of(sense)?;
        dims(n, m)?;
        let len = n.checked_mul(m).ok_or_else(|| invalid("n", "too large"))?;
        let (c, a, b) = (input(c, n, "c")?, input(a, len, "a")?, input(b, m, "b")?);
        let rel = relations_of(relations, m)?;
        let st = output(status, 1, "status")?;
        let (x, obj) = (output(x, n, "x")?, output(objective, 1, "objective")?);
        let (sl, du) = (output(slack, m, "slack")?, output(dual, m, "dual")?);
        let rc = output(reduced_cost, n, "reduced_cost")?;
        let r = lp_solve_f64(sense, c, a, &rel, b).map_err(|e| core_fault(&e))?;
        if let Some(slot) = st.first_mut() {
            *slot = status_code(r.status);
        }
        if r.status == LpStatus::Optimal {
            x.copy_from_slice(&r.x);
            if let Some(slot) = obj.first_mut() {
                *slot = r.objective;
            }
            sl.copy_from_slice(&r.slack);
            du.copy_from_slice(&r.dual);
            rc.copy_from_slice(&r.reduced_cost);
        }
        Ok(())
    });
    finish(r, detail)
}

struct Exact {
    sense: Sense,
    c: Vec<Fraction>,
    a: Vec<Fraction>,
    rel: Vec<Relation>,
    b: Vec<Fraction>,
}

fn read_exact(
    sense: i32,
    n: usize,
    m: usize,
    c: (*const i64, *const i64),
    a: (*const i64, *const i64),
    relations: *const i32,
    b: (*const i64, *const i64),
) -> Result<Exact, Fault> {
    let sense = sense_of(sense)?;
    dims(n, m)?;
    let len = n.checked_mul(m).ok_or_else(|| invalid("n", "too large"))?;
    Ok(Exact {
        sense,
        c: frac_vec(input(c.0, n, "c_num")?, input(c.1, n, "c_den")?)?,
        a: frac_vec(input(a.0, len, "a_num")?, input(a.1, len, "a_den")?)?,
        rel: relations_of(relations, m)?,
        b: frac_vec(input(b.0, m, "b_num")?, input(b.1, m, "b_den")?)?,
    })
}

/// Pointers of the exact result: each array is a numerator and a denominator array.
#[repr(C)]
#[derive(Debug)]
pub struct RmFiniteLpExactOut {
    /// Solution, n fractions.
    pub x_num: *mut i64,
    /// Denominators of the solution.
    pub x_den: *mut i64,
    /// Objective, one fraction.
    pub objective_num: *mut i64,
    /// Objective denominator.
    pub objective_den: *mut i64,
    /// Slack, m fractions.
    pub slack_num: *mut i64,
    /// Slack denominators.
    pub slack_den: *mut i64,
    /// Dual values (shadow prices), m fractions.
    pub dual_num: *mut i64,
    /// Dual denominators.
    pub dual_den: *mut i64,
    /// Reduced costs, n fractions.
    pub reduced_cost_num: *mut i64,
    /// Reduced cost denominators.
    pub reduced_cost_den: *mut i64,
}

fn write_exact(r: &LpResult, o: &RmFiniteLpExactOut, n: usize, m: usize) -> Result<(), Fault> {
    put(
        output(o.x_num, n, "out")?,
        output(o.x_den, n, "out")?,
        r.x.get(..n).unwrap_or(&[]),
    )?;
    put(
        output(o.objective_num, 1, "out")?,
        output(o.objective_den, 1, "out")?,
        &[r.objective],
    )?;
    put(
        output(o.slack_num, m, "out")?,
        output(o.slack_den, m, "out")?,
        r.slack.get(..m).unwrap_or(&[]),
    )?;
    put(
        output(o.dual_num, m, "out")?,
        output(o.dual_den, m, "out")?,
        r.dual.get(..m).unwrap_or(&[]),
    )?;
    put(
        output(o.reduced_cost_num, n, "out")?,
        output(o.reduced_cost_den, n, "out")?,
        r.reduced_cost.get(..n).unwrap_or(&[]),
    )
}

/// Solve with exact fractions given as `int64` numerator and denominator arrays.
/// Layout and codes as `rm_finite_lp_solve`. A result that does not fit `int64` is an error.
/// # Safety
/// Every non-null pointer is valid for the stated count; `out` points to one struct whose
/// arrays are valid for their counts. `detail` is null or one writable struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_finite_lp_solve_exact(
    sense: i32,
    n: usize,
    m: usize,
    c_num: *const i64,
    c_den: *const i64,
    a_num: *const i64,
    a_den: *const i64,
    relations: *const i32,
    b_num: *const i64,
    b_den: *const i64,
    status: *mut i32,
    out: *const RmFiniteLpExactOut,
    detail: *mut RmFiniteErrorDetail,
) -> i32 {
    let r = guard(|| {
        let p = read_exact(
            sense,
            n,
            m,
            (c_num, c_den),
            (a_num, a_den),
            relations,
            (b_num, b_den),
        )?;
        let st = output(status, 1, "status")?;
        if out.is_null() {
            return Err(null("out"));
        }
        let mut work = vec![Fraction::ZERO; lp_work_len(m, n)];
        let r =
            lp_solve(p.sense, &p.c, &p.a, &p.rel, &p.b, &mut work).map_err(|e| core_fault(&e))?;
        if r.status == LpStatus::Optimal {
            // SAFETY: `out` is non-null and the caller promises a valid struct.
            write_exact(&r, unsafe { &*out }, n, m)?;
        }
        if let Some(slot) = st.first_mut() {
            *slot = status_code(r.status);
        }
        Ok(())
    });
    finish(r, detail)
}

/// Callback for each tableau: `user`, phase (1 or 2), `rows` and `cols` (the tableau has
/// `(rows+1) * (cols+1)` cells, row-major, last row is the cost row, last column the right side),
/// numerators, denominators, entering and leaving column or row (-1 for none).
/// Return 0 to go on; any other value stops the solve with an error.
pub type RmFiniteLpStepFn = Option<
    unsafe extern "C" fn(
        *mut core::ffi::c_void,
        i32,
        usize,
        usize,
        *const i64,
        *const i64,
        i64,
        i64,
    ) -> i32,
>;

/// Solve exactly and call `callback` for every tableau. Only the status is returned.
/// A panic inside the library is caught and becomes a code; the callback is C and must not unwind.
/// # Safety
/// As `rm_finite_lp_solve_exact`; `callback` and `user` are valid for the whole call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_finite_lp_solve_steps(
    sense: i32,
    n: usize,
    m: usize,
    c_num: *const i64,
    c_den: *const i64,
    a_num: *const i64,
    a_den: *const i64,
    relations: *const i32,
    b_num: *const i64,
    b_den: *const i64,
    callback: RmFiniteLpStepFn,
    user: *mut core::ffi::c_void,
    status: *mut i32,
    detail: *mut RmFiniteErrorDetail,
) -> i32 {
    let r = guard(|| {
        let p = read_exact(
            sense,
            n,
            m,
            (c_num, c_den),
            (a_num, a_den),
            relations,
            (b_num, b_den),
        )?;
        let st = output(status, 1, "status")?;
        let Some(cb) = callback else {
            return Err(null("callback"));
        };
        let mut work = vec![Fraction::ZERO; lp_work_len(m, n)];
        let mut stop: Option<Fault> = None;
        let r = lp_solve_steps(
            p.sense,
            &p.c,
            &p.a,
            &p.rel,
            &p.b,
            &mut work,
            |t: &Tableau<'_>, e, l| {
                if stop.is_some() {
                    return;
                }
                let (rows, cols) = (t.rows(), t.cols());
                let cells: Vec<Fraction> = (0..=rows)
                    .flat_map(|i| (0..=cols).map(move |j| (i, j)))
                    .map(|(i, j)| t.get(i, j))
                    .collect();
                let mut nu = vec![0_i64; cells.len()];
                let mut de = vec![1_i64; cells.len()];
                if let Err(f) = put(&mut nu, &mut de, &cells) {
                    stop = Some(f);
                    return;
                }
                let idx = |v: Option<usize>| v.and_then(|k| i64::try_from(k).ok()).unwrap_or(-1);
                // SAFETY: the caller promises a valid callback; the arrays live through the call.
                let rc = unsafe {
                    cb(
                        user,
                        i32::from(t.phase()),
                        rows,
                        cols,
                        nu.as_ptr(),
                        de.as_ptr(),
                        idx(e),
                        idx(l),
                    )
                };
                if rc != 0 {
                    stop = Some(fail(
                        make_code(RM_FINITE_INVALID_INPUT, Some("callback"), ARGS),
                        "callback",
                        "the callback asked to stop",
                    ));
                }
            },
        )
        .map_err(|e| core_fault(&e));
        if let Some(f) = stop {
            return Err(f);
        }
        if let Some(slot) = st.first_mut() {
            *slot = status_code(r?.status);
        }
        Ok(())
    });
    finish(r, detail)
}
