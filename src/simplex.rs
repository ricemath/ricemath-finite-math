//! Linear programming by the two-phase simplex method in exact fractions.
//!
//! Problem: maximize or minimize `c'x` subject to `a_i'x (<=, >= or =) b_i` and `x >= 0`, with `m`
//! rows and `n` variables, `1 <= m, n <= 64`. The numbers are [`Frac`] values: a fraction of two
//! `i128` integers. Every operation is checked: an overflow is [`Error::NoValue`], never a wrong
//! result. The caller gives the work memory (see [`lp_work_len`]); nothing is allocated.
//!
//! Method (written from general knowledge, no source code read): make every `b_i >= 0`; add a slack
//! for `<=`, a surplus and an artificial variable for `>=`, an artificial variable for `=`; phase 1
//! minimizes the sum of the artificial variables (a minimum above 0 is `Infeasible`); phase 2 uses the
//! true objective. Pivot rule: Bland's rule, so the method ends on degenerate problems.
//!
//! Dual values: `y_i` is the change of the optimal objective for a unit rise of `b_i` (the shadow
//! price). For maximization with `<=` rows `y_i >= 0`; for minimization with `>=` rows `y_i >= 0`.
//! Reduced cost: `r_j = c_j - sum_i y_i a_ij` (in the sense of the problem as given).
//! Strong duality: `sum b_i y_i` equals the objective.

use core::cmp::Ordering;

use crate::Error;
use crate::input::{at, at_mut};

/// The largest number of rows or variables.
pub const MAX_DIM: usize = 64;
const PIVOT_LIMIT: usize = 200_000;

fn overflow() -> Error {
    Error::NoValue {
        reason: "exact fraction overflow",
    }
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.wrapping_abs();
    b = b.wrapping_abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn u128_to_f64(u: u128) -> f64 {
    let b = u.to_le_bytes();
    let mut r = 0.0_f64;
    for k in (0..4).rev() {
        let w = b
            .get(4 * k..4 * k + 4)
            .and_then(|s| <[u8; 4]>::try_from(s).ok())
            .map_or(0, u32::from_le_bytes);
        r = r * 4_294_967_296.0 + f64::from(w);
    }
    r
}

/// An exact fraction `num / den` in lowest terms with `den > 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frac {
    num: i128,
    den: i128,
}

impl Frac {
    /// The fraction 0.
    pub const ZERO: Self = Self { num: 0, den: 1 };
    /// The fraction 1.
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// Make `num / den` in lowest terms.
    ///
    /// # Usage
    /// Build the data of a linear program.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::Frac;
    /// let h = Frac::new(2, 4).unwrap();
    /// assert_eq!((h.num(), h.den()), (1, 2));
    /// ```
    /// # See also
    /// [`Frac::from_int`].
    /// # Errors
    /// [`Error::InvalidInput`] when `den` is 0; [`Error::NoValue`] for `i128::MIN`.
    pub fn new(num: i128, den: i128) -> Result<Self, Error> {
        if den == 0 {
            return Err(Error::InvalidInput {
                name: "den",
                reason: "must not be 0",
            });
        }
        if num == i128::MIN || den == i128::MIN {
            return Err(overflow());
        }
        let g = gcd(num, den);
        let (mut n, mut d) = (num / g, den / g);
        if d < 0 {
            n = -n;
            d = -d;
        }
        Ok(Self { num: n, den: d })
    }

    /// The whole number `n` as a fraction.
    ///
    /// # Usage
    /// Build whole-number data.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::Frac;
    /// assert_eq!(Frac::from_int(3).den(), 1);
    /// ```
    /// # See also
    /// [`Frac::new`].
    #[must_use]
    pub fn from_int(n: i64) -> Self {
        Self {
            num: i128::from(n),
            den: 1,
        }
    }

    /// The numerator (sign of the fraction).
    #[must_use]
    pub fn num(&self) -> i128 {
        self.num
    }

    /// The denominator (more than 0).
    #[must_use]
    pub fn den(&self) -> i128 {
        self.den
    }

    /// The nearest `f64` (rounded; for display).
    ///
    /// # Usage
    /// Show an exact result as a float.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::Frac;
    /// assert_eq!(Frac::new(3, 2).unwrap().to_f64(), 1.5);
    /// ```
    /// # See also
    /// [`Frac::from_f64`].
    #[must_use]
    pub fn to_f64(&self) -> f64 {
        u128_to_f64(self.num.unsigned_abs()).copysign(if self.num < 0 { -1.0 } else { 1.0 })
            / u128_to_f64(self.den.unsigned_abs())
    }

    /// The exact fraction of a finite `f64` (denominator a power of 2).
    ///
    /// # Usage
    /// Whole numbers, halves and quarters are safe; floats with many binary digits can overflow.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::Frac;
    /// let q = Frac::from_f64(0.75).unwrap();
    /// assert_eq!((q.num(), q.den()), (3, 4));
    /// ```
    /// # See also
    /// [`Frac::to_f64`].
    /// # Errors
    /// [`Error::InvalidInput`] for NaN or infinity; [`Error::NoValue`] when the value does not fit.
    pub fn from_f64(x: f64) -> Result<Self, Error> {
        if !x.is_finite() {
            return Err(Error::InvalidInput {
                name: "x",
                reason: "must be finite",
            });
        }
        if x == 0.0 {
            return Ok(Self::ZERO);
        }
        let bits = x.to_bits();
        let sign: i128 = if bits >> 63 == 1 { -1 } else { 1 };
        let exp_bits = ((bits >> 52) & 0x7ff) as i32;
        let frac_bits = bits & ((1u64 << 52) - 1);
        let (mut m, mut e) = if exp_bits == 0 {
            (i128::from(frac_bits), -1074)
        } else {
            (i128::from(frac_bits | (1u64 << 52)), exp_bits - 1075)
        };
        let tz = i32::try_from(m.trailing_zeros()).map_err(|_| overflow())?;
        m >>= tz;
        e += tz;
        if e >= 0 {
            if e > 70 {
                return Err(overflow());
            }
            Ok(Self {
                num: sign * (m << e),
                den: 1,
            })
        } else {
            if -e > 125 {
                return Err(overflow());
            }
            Ok(Self {
                num: sign * m,
                den: 1i128 << (-e),
            })
        }
    }

    fn is_zero(&self) -> bool {
        self.num == 0
    }

    fn neg(self) -> Self {
        Self {
            num: -self.num,
            den: self.den,
        }
    }

    fn add(self, o: Self) -> Result<Self, Error> {
        let g = gcd(self.den, o.den);
        let (da, db) = (self.den / g, o.den / g);
        let n = self
            .num
            .checked_mul(db)
            .and_then(|x| o.num.checked_mul(da).and_then(|y| x.checked_add(y)))
            .ok_or_else(overflow)?;
        let d = self.den.checked_mul(db).ok_or_else(overflow)?;
        Self::new(n, d)
    }

    fn sub(self, o: Self) -> Result<Self, Error> {
        self.add(o.neg())
    }

    fn mul(self, o: Self) -> Result<Self, Error> {
        let g1 = gcd(self.num, o.den).max(1);
        let g2 = gcd(o.num, self.den).max(1);
        let n = (self.num / g1)
            .checked_mul(o.num / g2)
            .ok_or_else(overflow)?;
        let d = (self.den / g2)
            .checked_mul(o.den / g1)
            .ok_or_else(overflow)?;
        Self::new(n, d)
    }

    fn div(self, o: Self) -> Result<Self, Error> {
        // o is never 0 where this is called.
        let inv = if o.num < 0 {
            Self {
                num: -o.den,
                den: -o.num,
            }
        } else {
            Self {
                num: o.den,
                den: o.num,
            }
        };
        self.mul(inv)
    }

    fn cmp(&self, o: &Self) -> Result<Ordering, Error> {
        let l = self.num.checked_mul(o.den).ok_or_else(overflow)?;
        let r = o.num.checked_mul(self.den).ok_or_else(overflow)?;
        Ok(l.cmp(&r))
    }
}

/// Maximize or minimize.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    /// Maximize `c'x`.
    Maximize,
    /// Minimize `c'x`.
    Minimize,
}

/// The relation of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    /// `a_i'x <= b_i`.
    Le,
    /// `a_i'x >= b_i`.
    Ge,
    /// `a_i'x = b_i`.
    Eq,
}

/// The outcome of a solve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LpStatus {
    /// An optimum was found.
    Optimal,
    /// No `x >= 0` satisfies all rows.
    Infeasible,
    /// The objective is not bounded.
    Unbounded,
}

/// The exact result. Arrays hold `n` (variables) or `m` (rows) valid entries; the rest is 0.
/// For `Infeasible` and `Unbounded` only `status` and `pivots` are meaningful.
#[derive(Clone, Copy, Debug)]
pub struct LpResult {
    /// Status.
    pub status: LpStatus,
    /// Number of variables.
    pub n: usize,
    /// Number of rows.
    pub m: usize,
    /// The solution.
    pub x: [Frac; MAX_DIM],
    /// The objective value `c'x`.
    pub objective: Frac,
    /// Slack of each row: `b_i - a_i'x` (so `>= 0` for `<=` rows, `<= 0` for `>=` rows, 0 for `=`).
    pub slack: [Frac; MAX_DIM],
    /// Dual values (shadow prices) of each row.
    pub dual: [Frac; MAX_DIM],
    /// Reduced cost `c_j - sum_i y_i a_ij` of each variable.
    pub reduced_cost: [Frac; MAX_DIM],
    /// The final basis: column index of the basic variable of each row. Columns `0..n` are the
    /// variables, then slack and surplus columns, then artificial columns (a redundant row).
    pub basis: [usize; MAX_DIM],
    /// Number of pivots (both phases).
    pub pivots: usize,
    /// A non-basic variable has reduced cost 0 at the optimum.
    pub alternative_optima: bool,
}

/// A view of the tableau for a teaching tool.
#[derive(Clone, Copy, Debug)]
pub struct Tableau<'a> {
    cells: &'a [Frac],
    basis: &'a [Frac],
    stride: usize,
    m: usize,
    cols: usize,
    phase: u8,
}

impl Tableau<'_> {
    /// Number of constraint rows (the cost row is row `m`).
    #[must_use]
    pub fn rows(&self) -> usize {
        self.m
    }
    /// Number of columns without the right-hand side.
    #[must_use]
    pub fn cols(&self) -> usize {
        self.cols
    }
    /// The phase, 1 or 2.
    #[must_use]
    pub fn phase(&self) -> u8 {
        self.phase
    }
    /// Entry of row `i` (row `rows()` is the cost row `c_j - z_j` of the minimization form) and
    /// column `j`; `j == cols()` is the right-hand side (in the cost row: minus the objective of the minimization form, so +36 for a maximum of 36).
    #[must_use]
    pub fn get(&self, i: usize, j: usize) -> Frac {
        self.cells
            .get(i * self.stride + j)
            .copied()
            .unwrap_or(Frac::ZERO)
    }
    /// The basic column of row `i`.
    #[must_use]
    pub fn basis(&self, i: usize) -> usize {
        self.basis
            .get(i)
            .and_then(|f| usize::try_from(f.num).ok())
            .unwrap_or(0)
    }
}

/// Length of the work slice that [`lp_solve`] needs for `m` rows and `n` variables.
///
/// # Usage
/// Size the work slice.
/// # Examples
/// ```
/// use ricemath_finite_math::simplex::lp_work_len;
/// assert_eq!(lp_work_len(3, 2), 4 * 9 + 3);
/// ```
/// # See also
/// [`lp_solve`].
#[must_use]
pub fn lp_work_len(m: usize, n: usize) -> usize {
    (m + 1) * (n + 2 * m + 1) + m
}

@@CORE@@
/// Solve a linear program exactly.
///
/// `c` has `n` entries, `a` is row-major `m * n`, `relations` and `b` have `m` entries, and `work`
/// has at least [`lp_work_len`]`(m, n)` entries (its content is overwritten). `x >= 0` is implied.
///
/// # Usage
/// Shadow prices are in `dual`; see the module text for the sign rules.
/// # Examples
/// ```
/// use ricemath_finite_math::simplex::*;
/// let f = Frac::from_int;
/// let c = [f(3), f(5)];
/// let a = [f(1), f(0), f(0), f(2), f(3), f(2)];
/// let rel = [Relation::Le; 3];
/// let b = [f(4), f(12), f(18)];
/// let mut work = [Frac::ZERO; 64];
/// let r = lp_solve(Sense::Maximize, &c, &a, &rel, &b, &mut work).unwrap();
/// assert_eq!(r.status, LpStatus::Optimal);
/// assert_eq!(r.objective, f(36));
/// assert_eq!(r.x[1], f(6));
/// ```
/// # See also
/// [`lp_solve_steps`], [`lp_solve_f64`].
/// # Errors
/// [`Error::InvalidInput`] when `n` or `m` is outside 1 to 64; [`Error::LengthMismatch`] for `a`,
/// `relations` or `work`; [`Error::NoValue`] when an `i128` operation overflows.
pub fn lp_solve(
    sense: Sense,
    c: &[Frac],
    a: &[Frac],
    relations: &[Relation],
    b: &[Frac],
    work: &mut [Frac],
) -> Result<LpResult, Error> {
    solve_core(sense, c, a, relations, b, work, &mut |_, _, _| {})
}

/// Like [`lp_solve`], and calls `on_tableau(&tableau, entering, leaving)` before each pivot and at
/// the end (with `None, None`). `entering` is a column, `leaving` a row. When the problem is
/// unbounded the last call has `leaving == None` and `entering` set.
///
/// # Usage
/// Show each tableau of a textbook solution.
/// # Examples
/// ```
/// use ricemath_finite_math::simplex::*;
/// let f = Frac::from_int;
/// let mut work = [Frac::ZERO; 16];
/// let mut calls = 0;
/// let r = lp_solve_steps(Sense::Maximize, &[f(1)], &[f(1)], &[Relation::Le], &[f(2)],
///     &mut work, |_t, _e, _l| calls += 1).unwrap();
/// assert_eq!(r.objective, f(2));
/// assert_eq!(calls, 2);
/// ```
/// # See also
/// [`lp_solve`].
/// # Errors
/// As [`lp_solve`].
pub fn lp_solve_steps<F: FnMut(&Tableau<'_>, Option<usize>, Option<usize>)>(
    sense: Sense,
    c: &[Frac],
    a: &[Frac],
    relations: &[Relation],
    b: &[Frac],
    work: &mut [Frac],
    mut on_tableau: F,
) -> Result<LpResult, Error> {
    solve_core(sense, c, a, relations, b, work, &mut on_tableau)
}

/// The result of [`lp_solve_f64`]: the floats are the nearest `f64` of each exact value.
#[cfg(feature = "std")]
#[derive(Clone, Debug)]
pub struct LpResultF64 {
    /// Status.
    pub status: LpStatus,
    /// The solution.
    pub x: Vec<f64>,
    /// Objective value.
    pub objective: f64,
    /// Slack of each row.
    pub slack: Vec<f64>,
    /// Dual values of each row.
    pub dual: Vec<f64>,
    /// Reduced costs.
    pub reduced_cost: Vec<f64>,
    /// Final basis.
    pub basis: Vec<usize>,
    /// Pivot count.
    pub pivots: usize,
    /// Alternative optima exist.
    pub alternative_optima: bool,
}

/// Solve with float data: each float becomes its exact fraction, the solve is exact, and the
/// answer is returned as floats. Needs the `std` feature (it allocates the work memory).
///
/// Inputs with few binary digits (whole numbers, halves, quarters) are safe; general floats such
/// as `0.1` have a denominator of `2^55` and can overflow the `i128` type ([`Error::NoValue`]).
///
/// # Usage
/// A quick entry for float data.
/// # Examples
/// ```
/// use ricemath_finite_math::simplex::*;
/// let r = lp_solve_f64(Sense::Maximize, &[1.0], &[1.0], &[Relation::Le], &[2.5]).unwrap();
/// assert_eq!(r.objective, 2.5);
/// ```
/// # See also
/// [`lp_solve`].
/// # Errors
/// [`Error::InvalidInput`] for a non-finite input; the errors of [`lp_solve`].
#[cfg(feature = "std")]
pub fn lp_solve_f64(
    sense: Sense,
    c: &[f64],
    a: &[f64],
    relations: &[Relation],
    b: &[f64],
) -> Result<LpResultF64, Error> {
    let conv = |v: &[f64]| {
        v.iter()
            .map(|&x| Frac::from_f64(x))
            .collect::<Result<Vec<_>, _>>()
    };
    let (cf, af, bf) = (conv(c)?, conv(a)?, conv(b)?);
    let mut work = vec![Frac::ZERO; lp_work_len(b.len().min(MAX_DIM), c.len().min(MAX_DIM))];
    let r = lp_solve(sense, &cf, &af, relations, &bf, &mut work)?;
    let fl = |v: &[Frac]| v.iter().map(Frac::to_f64).collect::<Vec<_>>();
    Ok(LpResultF64 {
        status: r.status,
        x: fl(&r.x[..r.n]),
        objective: r.objective.to_f64(),
        slack: fl(&r.slack[..r.m]),
        dual: fl(&r.dual[..r.m]),
        reduced_cost: fl(&r.reduced_cost[..r.n]),
        basis: r.basis[..r.m].to_vec(),
        pivots: r.pivots,
        alternative_optima: r.alternative_optima,
    })
}
