//! The shared calculation of the uncertain calls: variance, correlation check and warnings.

use crate::Float;
use crate::uncertain::{
    Limit, Probe, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};

/// The inputs of one shared calculation.
pub(crate) struct Call<'a, T, const N: usize> {
    /// The result of the plain call; its bits are the value.
    pub plain: T,
    pub x: [T; N],
    pub sd: [T; N],
    pub corr: Option<&'a [[T; N]; N]>,
    pub names: [&'static str; N],
    pub limits: [Option<Limit>; N],
    /// True for a `_propagate` call: the gradient is promised also for an exact input.
    pub promise: bool,
}

/// Exact test for zero (the formula has a limit form there).
pub(crate) fn is_zero(v: f64) -> bool {
    Float::abs(v) <= 0.0
}

/// Standard deviation of a linear form, retaining the direct sum when it is finite.
pub(crate) fn linear_sd<const N: usize>(g: &[f64; N], u: &[f64; N], r: &[[f64; N]; N]) -> f64 {
    let mut var = 0.0;
    for i in 0..N {
        let ui = at1(u, i);
        if ui <= 0.0 {
            continue;
        }
        for j in 0..N {
            let uj = at1(u, j);
            let rho = at2(r, i, j);
            if uj > 0.0 && rho != 0.0 {
                var += at1(g, i) * at1(g, j) * ui * uj * rho;
            }
        }
    }
    if var.is_finite() {
        return <f64 as Float>::sqrt(var.max(0.0));
    }
    let mut m = 0.0_f64;
    for i in 0..N {
        let product = at1(g, i) * at1(u, i);
        if !product.is_finite() {
            return f64::INFINITY;
        }
        m = m.max(product.abs());
    }
    if m == 0.0 {
        return 0.0;
    }
    let mut scaled = 0.0;
    for i in 0..N {
        let ui = at1(u, i);
        if ui <= 0.0 {
            continue;
        }
        for j in 0..N {
            let uj = at1(u, j);
            let rho = at2(r, i, j);
            if uj > 0.0 && rho != 0.0 {
                scaled += (at1(g, i) * ui / m) * (at1(g, j) * uj / m) * rho;
            }
        }
    }
    let normalized = scaled.max(0.0);
    if !normalized.is_finite() {
        return f64::INFINITY;
    }
    m * <f64 as Float>::sqrt(normalized)
}

fn at1<const N: usize>(a: &[f64; N], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(0.0)
}

fn at2<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).map_or(0.0, |row| at1(row, j))
}

fn put1<const N: usize>(a: &mut [f64; N], i: usize, v: f64) {
    if let Some(slot) = a.get_mut(i) {
        *slot = v;
    }
}

fn put2<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(row) = m.get_mut(i) {
        put1(row, j, v);
    }
}

fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if (at2(r, i, i) - 1.0).abs() > 0.0 {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            let (a, b) = (at2(r, i, j), at2(r, j, i));
            if a.is_nan() || (a - b).abs() > 0.0 {
                return bad("is not symmetric");
            }
        }
    }
    // LDL^T with a tolerance: a pivot below -tol, or a zero pivot with a non-zero column, fails.
    let tol = 1e-12;
    let mut lower = [[0.0_f64; N]; N];
    let mut piv = [0.0_f64; N];
    for j in 0..N {
        let mut pj = at2(r, j, j);
        for k in 0..j {
            pj -= at2(&lower, j, k) * at2(&lower, j, k) * at1(&piv, k);
        }
        if pj < -tol {
            return bad("is not positive semidefinite");
        }
        put1(&mut piv, j, if pj < tol { 0.0 } else { pj });
        for i in (j + 1)..N {
            let mut s = at2(r, i, j);
            for k in 0..j {
                s -= at2(&lower, i, k) * at2(&lower, j, k) * at1(&piv, k);
            }
            if at1(&piv, j) <= 0.0 {
                if s.abs() > 1e-9 {
                    return bad("is not positive semidefinite");
                }
                put2(&mut lower, i, j, 0.0);
            } else {
                put2(&mut lower, i, j, s / at1(&piv, j));
            }
        }
    }
    Ok(())
}

/// The near-limit warning for the first input whose 2 sigma range leaves its limit.
fn limit_warning<T: Float, const N: usize>(
    c: &Call<'_, T, N>,
    xv: &[f64; N],
    u: &[f64; N],
) -> Option<Warning> {
    for (i, (lim, name)) in c.limits.iter().zip(c.names.iter()).enumerate() {
        let ui = at1(u, i);
        let Some(l) = lim else {
            continue;
        };
        if ui > 0.0 {
            let lo = at1(xv, i) - 2.0 * ui;
            if lo < l.at || (l.strict && lo <= l.at) {
                return Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: name,
                });
            }
        }
    }
    None
}

/// The shared calculation of a call with one output.
pub(crate) fn propagate<T: Float, const N: usize>(
    c: &Call<'_, T, N>,
    probe: impl Fn(&[f64; N], &[f64; N], &[[f64; N]; N]) -> Probe<N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let mut u = [0.0_f64; N];
    let mut xv = [0.0_f64; N];
    for (i, name) in c.names.iter().enumerate() {
        let s = c.sd.get(i).map_or(0.0, |v| v.to_f64());
        if s.is_nan() || !s.is_finite() || s < 0.0 {
            return Err(UncertainError::BadStdDev { input: name });
        }
        put1(&mut u, i, s);
        put1(&mut xv, i, c.x.get(i).map_or(0.0, |v| v.to_f64()));
    }
    let mut r = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..N {
            let v = match c.corr {
                Some(m) => m
                    .get(i)
                    .and_then(|row| row.get(j))
                    .map_or(0.0, |v| v.to_f64()),
                None => f64::from(u8::from(i == j)),
            };
            put2(&mut r, i, j, v);
        }
    }
    if c.corr.is_some() {
        check_correlation(&r)?;
    }
    let p = probe(&xv, &u, &r);
    for (i, name) in c.names.iter().enumerate() {
        let (gi, ui) = (at1(&p.grad, i), at1(&u, i));
        if !gi.is_finite() && (ui > 0.0 || c.promise) {
            return Err(UncertainError::Unavailable(Unavailable { reason: name }));
        }
    }
    let std = linear_sd(&p.grad, &u, &r);
    if !std.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    let mut warning = limit_warning(c, &xv, &u);
    if let (None, Some(name)) = (warning, p.corner) {
        warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: name,
        });
    }
    let mut gradient = [T::ZERO; N];
    for (slot, g) in gradient.iter_mut().zip(p.grad.iter()) {
        *slot = T::from_f64(*g);
    }
    Ok(Propagated {
        output: Uncertain {
            value: c.plain,
            std_dev: T::from_f64(std),
            warning,
        },
        gradient,
    })
}

/// Standard deviation of `a - b` for inputs `i` and `j` with the correlation `rho`.
pub(crate) fn sd_diff<const N: usize>(u: &[f64; N], i: usize, j: usize, rho: f64) -> f64 {
    let (a, b) = (at1(u, i), at1(u, j));
    <f64 as Float>::sqrt((a * a + b * b - 2.0 * rho * a * b).max(0.0))
}
